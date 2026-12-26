//! Black Flame: the Cinder Knight points its blade and blight fire erupts in a cluster of
//! marked circles around its target.
//!
//! The circles track the target until they lock (blight green, then pale blight-white). They
//! then erupt one after another, `stagger_ticks` apart, each a burst of black flame and soul
//! fire: **soul** damage to everyone inside (armor and shields don't help; step out of the
//! marks — and mind that the last ones erupt a moment after the first). In its second wind one
//! more circle joins the cluster.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::hit::{self, LOCK};
use super::{NAME, REACH};

pub const CONFIG: &str = "\
[black_flame]
# Black Flame: a cluster of marked circles around the target that erupt in turn (soul).
damage = 11.0
marks = 3
radius = 2.2
spread = 2.4
wind_up_ticks = 20
wind_up_jitter = 6
stagger_ticks = 6
";

struct Settings {
    damage: f32,
    marks: usize,
    radius: f64,
    spread: f64,
    wind: i32,
    jitter: i32,
    stagger: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            damage: v.ranged("black_flame.damage", 11.0, 0.0, 500.0) as f32,
            marks: v.ranged("black_flame.marks", 3.0, 1.0, 8.0) as usize,
            radius: v.ranged("black_flame.radius", 2.2, 0.4, 6.0),
            spread: v.ranged("black_flame.spread", 2.4, 0.4, 8.0),
            wind: v.ranged("black_flame.wind_up_ticks", 20.0, 4.0, 200.0) as i32,
            jitter: v.ranged("black_flame.wind_up_jitter", 6.0, 0.0, 100.0) as i32,
            stagger: v.ranged("black_flame.stagger_ticks", 6.0, 1.0, 40.0) as i32,
        }
    }
}

const CUE: Score = &[
    hit(0, "entity.wither_skeleton.ambient", 0.55, 3.5),
    hit(0, "entity.wither.shoot", 0.65, 3.0),
    roll(4, "block.soul_sand.break", 0.65, 2.0, 3, 4, 0.06),
];
const ERUPT: Score = &[
    hit(0, "entity.blaze.shoot", 0.6, 3.0),
    hit(0, "block.soul_fire.ambient", 0.6, 2.5),
    roll(2, "block.fire.extinguish", 0.7, 2.0, 2, 3, -0.05),
];

const DARK_BLAST: Blast = Blast {
    radius: 3.0,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:soul", 3), ("minecraft:large_smoke", 2), ("minecraft:smoke", 2)],
    sound: "minecraft:entity.blaze.shoot",
};

enum Step {
    Wind {
        left: i32,
        spots: Vec<P>,
    },
    Erupt {
        t: i32,
        spots: Vec<P>,
    },
    Leave {
        left: i32,
    },
}

pub struct BlackFlame {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl BlackFlame {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
    ) -> Option<Self> {
        cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let wind = tell::windup(rng, settings.wind, settings.jitter, 0.2).max(LOCK + 2);
        let marks = settings.marks + usize::from(enraged);
        let spots = layout(cx, aim, marks, settings.spread * k);
        let me = cx.position().unwrap_or(aim);
        let mut flame = Self {
            settings,
            k,
            focus,
            step: Step::Wind { left: wind, spots },
            sound: Vec::new(),
            tick: 0,
        };
        flame.sound
            .push((shape::up(me, 1.6 * k), Playing::new(CUE)));
        Some(flame)
    }

    fn draw_spots(&self, cx: &mut Ctx<'_>, spots: &[P], locked: bool) {
        let radius = self.settings.radius * self.k;
        for (i, spot) in spots.iter().enumerate() {
            let ground = shape::up(*spot, 0.12);
            let mut pts = shape::ring(ground, radius, 18, self.tick as f64 * 0.08 + i as f64);
            pts.extend(shape::ring(ground, radius * 0.5, 10, -(self.tick as f64) * 0.1));
            hit::danger(cx, &pts, locked);
        }
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

fn layout(cx: &Ctx<'_>, aim: P, marks: usize, spread: f64) -> Vec<P> {
    let ground = cx.ground_below(shape::up(aim, 0.6), 2.0, 8.0).unwrap_or(aim);
    let n = marks.max(1);
    let mut spots = Vec::with_capacity(n);
    spots.push(ground);
    for i in 0..n.saturating_sub(1) {
        let a = i as f64 / (n - 1).max(1) as f64 * std::f64::consts::TAU + 0.9;
        let x = ground[0] + a.cos() * spread;
        let z = ground[2] + a.sin() * spread;
        spots.push(
            cx.ground_below([x, ground[1] + 1.5, z], 3.0, 8.0)
                .unwrap_or([x, ground[1], z]),
        );
    }
    spots
}

impl Attack for BlackFlame {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let k = self.k;
        let radius = self.settings.radius * k;
        let step = std::mem::replace(&mut self.step, Step::Leave { left: 1 });
        match step {
            Step::Wind { left, mut spots } => {
                let locked = left <= LOCK;
                if !locked
                    && let Some(aim) = cx.aim_at(self.focus, REACH * 1.5)
                    && let Some(first) = spots.first().copied()
                {
                    let ground = cx
                        .ground_below(shape::up(aim, 0.6), 2.0, 8.0)
                        .unwrap_or(aim);
                    let (dx, dz) = (ground[0] - first[0], ground[2] - first[2]);
                    for spot in spots.iter_mut() {
                        let (x, z) = (spot[0] + dx, spot[2] + dz);
                        *spot = cx
                            .ground_below([x, spot[1] + 1.5, z], 3.0, 8.0)
                            .unwrap_or([x, ground[1], z]);
                    }
                }
                self.draw_spots(cx, &spots, locked);
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.soul_sand.break",
                        shape::up(spots[0], 0.6),
                        2.0,
                        0.55,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    self.step = Step::Erupt { t: 0, spots };
                } else {
                    self.step = Step::Wind { left: left - 1, spots };
                }
            }
            Step::Erupt { t, spots } => {
                let stagger = self.settings.stagger.max(1);
                let mut last = 0;
                for (i, spot) in spots.iter().enumerate() {
                    let when = i as i32 * stagger;
                    last = when;
                    if t == when {
                        // The mark erupts: black flame and soul fire.
                        let blow = Blow::new(self.settings.damage, Kind::Soul).push(0.35, 0.3);
                        hit::disc_hit(cx, *spot, radius, 2.6 * k, blow);
                        stage::play(
                            cx.host,
                            cx.dimension,
                            Column::new(
                                *spot,
                                4.5 * k,
                                0.55 * k,
                                4,
                                8,
                                Look::of(Pt::SoulFlame).spread(0.2, 0.4, 0.2),
                            ),
                        );
                        impact::blast(
                            cx.host,
                            cx.level,
                            Some(cx.entity),
                            shape::up(*spot, 0.5),
                            &DARK_BLAST,
                            Tier::Show,
                        );
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::LargeSmoke).spread(radius * 0.5, 0.6, radius * 0.5).speed(0.05).count(10),
                            shape::up(*spot, 0.7),
                            Tier::Show,
                        );
                        self.sound
                            .push((shape::up(*spot, 0.5), Playing::new(ERUPT)));
                    } else if when > t {
                        // The ones still to come keep counting down.
                        let left = when - t;
                        let ground = shape::up(*spot, 0.12);
                        let frac = (left as f64 / (stagger * spots.len() as i32).max(1) as f64).clamp(0.3, 1.0);
                        let mut pts = shape::ring(ground, radius, 16, t as f64 * 0.1 + i as f64);
                        pts.extend(shape::ring(ground, radius * frac * 0.5, 8, 0.0));
                        hit::danger(cx, &pts, left <= LOCK);
                    }
                }
                if t >= last {
                    self.step = Step::Leave { left: 8 };
                } else {
                    self.step = Step::Erupt { t: t + 1, spots };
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

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
