//! Emerald Toss: the Rotting Villager digs into its coat and throws a handful of emeralds in
//! arcs around its target.
//!
//! Each landing spot is marked before they land: bright living green for a **good** trade,
//! dull rotting moss-green for a **bad** one (the same colours the emeralds glow once they are
//! on the ground; see `trade`). The trades themselves — who takes one, what it does — are the
//! brain's (`brain`); this move only tosses them. No damage of its own: the gamble is the hit.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::rng::Rng;

use super::hit::{self, BAD, GOOD, LOCK};
use super::trade::{self, Pending, Trade};
use super::REACH;

pub const CONFIG: &str = "\
[emerald_toss]
# Emerald Toss: emeralds arc to marked spots around the target; step on one to take the trade.
emeralds = 3
emeralds_enraged = 4
# Share of the emeralds that are good trades; the rest are bad (second wind: fewer good ones).
good_share = 0.5
good_share_enraged = 0.35
# How long a trade lies open before it closes, in seconds.
trade_seconds = 4.0
# How far the other spots fan out around the target, in vanilla-humanoid units x bulk.
spread = 2.0
";

/// Ticks the thrown emeralds spend in the air.
const FLIGHT: i32 = 10;
/// Where a trade can be picked up (flat radius from its emerald).
pub const PICK_RADIUS: f64 = 1.35;

struct Settings {
    emeralds: usize,
    emeralds_enraged: usize,
    good_share: f64,
    good_share_enraged: f64,
    seconds: f64,
    spread: f64,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(super::NAME);
        Self {
            emeralds: v.ranged("emerald_toss.emeralds", 3.0, 1.0, 8.0) as usize,
            emeralds_enraged: v.ranged("emerald_toss.emeralds_enraged", 4.0, 1.0, 10.0) as usize,
            good_share: v.ranged("emerald_toss.good_share", 0.5, 0.0, 1.0),
            good_share_enraged: v.ranged("emerald_toss.good_share_enraged", 0.35, 0.0, 1.0),
            seconds: v.ranged("emerald_toss.trade_seconds", 4.0, 1.0, 20.0),
            spread: v.ranged("emerald_toss.spread", 2.0, 0.4, 6.0),
        }
    }
}

const CUE: Score = &[
    hit(0, "entity.zombie_villager.ambient", 0.6, 3.5),
    hit(0, "entity.snowball.throw", 0.8, 2.5),
    hit(8, "entity.villager.trade", 0.7, 3.0),
];
const THROW: Score = &[
    hit(0, "entity.snowball.throw", 0.9, 2.5),
    roll(1, "entity.experience_orb.pickup", 1.1, 1.8, 3, 1, 0.1),
];

fn trade_look(good: bool) -> Look {
    if good {
        Look::dust(GOOD, 1.2)
    } else {
        Look::dust(BAD, 1.2)
    }
}

enum Step {
    Wind {
        left: i32,
        spots: Option<Vec<(P, bool)>>,
    },
    Fly {
        t: i32,
        spots: Vec<(P, bool)>,
    },
    Leave {
        left: i32,
    },
}

pub struct EmeraldToss {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    enraged: bool,
    board: Pending,
    hand: P,
    props: Vec<Prop>,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl EmeraldToss {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        board: Pending,
        enraged: bool,
    ) -> Option<Self> {
        let me = cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let k = hit::bulk(cx);
        let hand = shape::up(me, 1.5 * k);
        let wind = tell::windup(rng, 13, 5, 0.2).max(LOCK + 2);
        let settings = Settings::load();
        let mut toss = Self {
            settings,
            k,
            focus,
            enraged,
            board,
            hand,
            props: Vec::new(),
            step: Step::Wind {
                left: wind,
                spots: None,
            },
            sound: Vec::new(),
            tick: 0,
        };
        // The spots and their colours are fixed now; only where they sit follows the target
        // until they lock.
        let spots = toss.layout(cx, aim, rng);
        toss.step = Step::Wind {
            left: wind,
            spots: Some(spots),
        };
        toss.sound.push((hand, Playing::new(CUE)));
        Some(toss)
    }

    fn layout(&self, cx: &Ctx<'_>, aim: P, rng: &mut Rng) -> Vec<(P, bool)> {
        let k = self.k;
        let count = if self.enraged {
            self.settings.emeralds_enraged
        } else {
            self.settings.emeralds
        }
        .max(1);
        let share = if self.enraged {
            self.settings.good_share_enraged
        } else {
            self.settings.good_share
        };
        let good_count = (count as f64 * share).round() as usize;
        let good_count = if count >= 2 {
            good_count.clamp(1, count - 1)
        } else {
            good_count.min(count)
        };
        // Assemble the flags (good_count good, the rest bad), then shuffle them across spots.
        let mut flags: Vec<bool> = (0..count).map(|i| i < good_count).collect();
        for i in (1..flags.len()).rev() {
            let j = (rng.unit() * (i + 1) as f64) as usize;
            flags.swap(i, j.min(i));
        }
        let ground = cx.ground_below(shape::up(aim, 0.6), 2.0, 8.0).unwrap_or(aim);
        let mut spots = Vec::with_capacity(count);
        let phase = rng.unit() * std::f64::consts::TAU;
        for (i, good) in flags.into_iter().enumerate() {
            let at = if i == 0 {
                ground
            } else {
                let a = phase + i as f64 / (count - 1).max(1) as f64 * std::f64::consts::TAU;
                let r = self.settings.spread * k;
                let x = ground[0] + a.cos() * r;
                let z = ground[2] + a.sin() * r;
                cx.ground_below([x, ground[1] + 1.5, z], 3.0, 8.0)
                    .unwrap_or([x, ground[1], z])
            };
            spots.push((at, good));
        }
        spots
    }

    fn draw_spots(cx: &mut Ctx<'_>, spots: &[(P, bool)], left: i32, tick: i32) {
        for (i, (at, good)) in spots.iter().enumerate() {
            let ground = shape::up(*at, 0.12);
            let mut pts = shape::ring(ground, PICK_RADIUS, 16, tick as f64 * 0.1 + i as f64);
            pts.extend(shape::ring(ground, 0.35, 8, -(tick as f64) * 0.14));
            let look = trade_look(*good);
            if left <= LOCK {
                look::draw(cx.host, cx.level, &look, &pts, Tier::Danger);
            } else {
                // While the target is still being tracked only the colour hints show.
                let dim = if *good {
                    Look::dust(GOOD, 0.8)
                } else {
                    Look::dust(BAD, 0.8)
                };
                look::draw(cx.host, cx.level, &dim, &pts, Tier::Danger);
            }
        }
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }

    fn remove_props(&mut self, host: &mut dyn ServerHost) {
        for prop in self.props.drain(..) {
            prop.remove(host);
        }
    }
}

impl Attack for EmeraldToss {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let Some(me) = cx.position() else {
            return Progress::Done;
        };
        let k = self.k;
        self.hand = shape::up(me, 1.5 * k);
        let step = std::mem::replace(&mut self.step, Step::Leave { left: 1 });
        match step {
            Step::Wind { left, mut spots } => {
                let locked = left <= LOCK;
                if !locked
                    && let Some(aim) = cx.aim_at(self.focus, REACH * 1.5)
                    && let Some(list) = spots.as_mut()
                    && let Some((first, _)) = list.first().copied()
                {
                    let ground = cx
                        .ground_below(shape::up(aim, 0.6), 2.0, 8.0)
                        .unwrap_or(aim);
                    let (dx, dz) = (ground[0] - first[0], ground[2] - first[2]);
                    for (at, _) in list.iter_mut() {
                        let (x, z) = (at[0] + dx, at[2] + dz);
                        *at = cx
                            .ground_below([x, at[1] + 1.5, z], 3.0, 8.0)
                            .unwrap_or([x, ground[1], z]);
                    }
                }
                if let Some(list) = &spots {
                    Self::draw_spots(cx, list, left, self.tick);
                }
                if let Some(prop) = &self.props.first() {
                    prop.glide(cx.host, shape::up(me, 1.5 * k), None);
                }
                if left == LOCK {
                    // The emerald appears in its hand a moment before the throw.
                    let pose = Pose::sized(0.7 * k as f32);
                    if let Some(prop) = Prop::spawn(
                        cx.host,
                        cx.dimension,
                        Body::Item("minecraft:emerald"),
                        self.hand,
                        [0.0, 0.0],
                        pose,
                        Style::glowing(GOOD as i32).glide(2),
                    ) {
                        self.props.push(prop);
                    }
                }
                if left <= 1 {
                    let list = spots.unwrap_or_default();
                    let list: Vec<(P, bool)> = list
                        .into_iter()
                        .filter(|(at, _)| shape::flat_distance(*at, self.hand) > 0.3)
                        .collect();
                    self.remove_props(cx.host);
                    for (_at, good) in list.iter() {
                        let pose = Pose::sized(0.8 * k as f32);
                        let style = Style::glowing(if *good { GOOD as i32 } else { BAD as i32 }).glide(2);
                        if let Some(prop) = Prop::spawn(
                            cx.host,
                            cx.dimension,
                            Body::Item("minecraft:emerald"),
                            self.hand,
                            [0.0, 0.0],
                            pose,
                            style,
                        ) {
                            self.props.push(prop);
                        }
                    }
                    self.sound.push((self.hand, Playing::new(THROW)));
                    self.step = Step::Fly { t: 0, spots: list };
                } else {
                    self.step = Step::Wind { left: left - 1, spots };
                }
            }
            Step::Fly { t, spots } => {
                let p = ((t + 1) as f64 / FLIGHT as f64).min(1.0);
                for (i, (at, _)) in spots.iter().enumerate() {
                    let from = self.hand;
                    let mut pos = shape::lerp(from, shape::up(*at, 0.9), p);
                    pos[1] += (p * std::f64::consts::PI).sin() * 1.4;
                    if let Some(prop) = self.props.get(i) {
                        prop.glide(cx.host, pos, None);
                    }
                    if self.tick % 2 == 0 {
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::Enchant).spread(0.1, 0.1, 0.1).count(1),
                            pos,
                            Tier::Show,
                        );
                    }
                }
                if t + 1 >= FLIGHT {
                    self.remove_props(cx.host);
                    let seconds = self.settings.seconds;
                    let ticks = (seconds * 20.0).round() as i32;
                    let mut pending = trade::lock(&self.board);
                    for (at, good) in &spots {
                        pending.push(Trade {
                            at: shape::up(*at, 0.55),
                            good: *good,
                            left: ticks,
                            total: ticks,
                        });
                    }
                    self.step = Step::Leave { left: 6 };
                } else {
                    self.step = Step::Fly { t: t + 1, spots };
                }
            }
            Step::Leave { left } => {
                if left <= 1 {
                    self.tick_sounds(cx);
                    return Progress::Done;
                }
                self.step = Step::Leave { left: left - 1 };
            }
        }
        self.tick_sounds(cx);
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        self.remove_props(host);
    }
}
