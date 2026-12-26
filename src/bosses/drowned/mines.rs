//! Barnacle Mines: the Captain scatters spiked sea mines across the arena floor. Each mine is
//! planted on a small spot: it arms with a blue ring that locks brass, then sits armed (a brass
//! trigger ring inside a wider danger ring) until a player steps inside its trigger radius — it
//! detonates in its drawn blast circle for soul damage and a shove — or until it fizzles out after
//! a few seconds. Several are scattered around the prey, one after another. Don't step on the
//! inner ring.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit};
use crate::common::cine::stage::{self, Shockwave};
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::{danger, hit_disc, landing, mark_points, score, BRINE, BRASS, NAME};

pub const CONFIG: &str = "\
[barnacle_mines]
# Mines scattered around the prey: they arm (arm_seconds), then detonate when a player steps inside
# trigger_radius (blast_radius, soul damage falloff to edge_share, shove) or fizzle after
# armed_seconds. Below half health one more mine.
range = 44.0
mines = 3
mines_enraged = 4
arm_seconds = 0.8
armed_seconds = 4.0
trigger_radius = 1.9
blast_radius = 2.9
damage = 13.0
edge_share = 0.5
push = 0.6
lift = 0.4
";

const OPEN: Score = &[
    hit(0, "block.chain.place", 0.9, 3.5),
    hit(0, "block.conduit.ambient", 0.6, 3.0),
    hit(4, "entity.drowned.ambient", 0.8, 3.0),
];
const ARM: Score = &[
    hit(0, "block.chain.place", 1.4, 2.5),
    hit(1, "entity.drowned.shoot", 1.2, 2.5),
];
const BOOM: Score = &[
    hit(0, "entity.generic.explode", 0.6, 4.5),
    hit(0, "entity.drowned.shoot", 0.7, 3.5),
    hit(1, "block.glass.break", 0.9, 3.0),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    count: usize,
    arm: i32,
    armed: i32,
    trigger: f64,
    blast: f64,
    damage: f32,
    edge: f32,
    push: f64,
    lift: f64,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let ticks = |key: &str, default: f64| -> i32 {
            (v.ranged(key, default, 0.05, 20.0) * 20.0).round() as i32
        };
        let arm = ticks("barnacle_mines.arm_seconds", 0.8);
        let armed = ticks("barnacle_mines.armed_seconds", 4.0);
        let key = if enraged { "barnacle_mines.mines_enraged" } else { "barnacle_mines.mines" };
        Self {
            range: v.ranged("barnacle_mines.range", 44.0, 8.0, 64.0),
            count: v.ranged(key, if enraged { 4.0 } else { 3.0 }, 1.0, 8.0) as usize,
            arm: if enraged {
                (arm as f64 * 0.84).round() as i32
            } else {
                arm
            },
            armed,
            trigger: v.ranged("barnacle_mines.trigger_radius", 1.9, 0.5, 5.0),
            blast: v.ranged("barnacle_mines.blast_radius", 2.9, 1.0, 8.0),
            damage: v.ranged("barnacle_mines.damage", 13.0, 0.0, 1000.0) as f32,
            edge: v.ranged("barnacle_mines.edge_share", 0.5, 0.0, 1.0) as f32,
            push: v.ranged("barnacle_mines.push", 0.6, 0.0, 4.0),
            lift: v.ranged("barnacle_mines.lift", 0.4, 0.0, 3.0),
        }
    }
}

enum State {
    Arming { left: i32 },
    Armed { left: i32 },
}

struct Mine {
    at: P,
    state: State,
    prop: Option<Prop>,
}

pub struct BarnacleMines {
    settings: Settings,
    k: f64,
    spots: Vec<P>,
    mines: Vec<Mine>,
    gap: i32,
    tick: i32,
    sound: Vec<(P, Playing)>,
}

impl BarnacleMines {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let target = landing(cx, cx.aim_at(focus, settings.range * 1.5)?);
        let mut spots = vec![target];
        let base = rng.range(0.0, std::f64::consts::TAU);
        for i in 1..settings.count.max(1) {
            let a = base + i as f64 / settings.count.max(1) as f64 * std::f64::consts::TAU;
            let r = rng.range(2.8, 4.4) * k;
            let raw = [
                target[0] + r * a.cos(),
                target[1],
                target[2] + r * a.sin(),
            ];
            let spot = cx.ground_below(shape::up(raw, 1.5), 2.5, 7.0).unwrap_or(raw);
            spots.push(spot);
        }
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        Some(Self {
            settings,
            k,
            spots,
            mines: Vec::new(),
            gap: 0,
            tick: 0,
            sound,
        })
    }

    fn plant(&mut self, cx: &mut Ctx<'_>, at: P) {
        let prop = Prop::spawn(
            cx.host,
            cx.dimension,
            Body::Block("minecraft:sea_lantern"),
            shape::up(at, 0.35),
            [0.0, 0.0],
            Pose::block([0.55, 0.55, 0.55]),
            Style::glowing(BRASS as i32).glide(2),
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Splash).spread(0.3, 0.2, 0.3).count(8),
            shape::up(at, 0.3),
            Tier::Show,
        );
        self.mines.push(Mine {
            at,
            state: State::Arming {
                left: self.settings.arm,
            },
            prop,
        });
    }

    fn detonate(&mut self, cx: &mut Ctx<'_>, at: P, i: usize) {
        let radius = self.settings.blast * self.k;
        let blow = Blow::new(self.settings.damage, Kind::Soul)
            .push(self.settings.push, self.settings.lift);
        let _ = hit_disc(cx, at, radius, 3.2 * self.k, at, blow, self.settings.edge);
        if let Some(prop) = self.mines[i].prop.take() {
            prop.remove(cx.host);
        }
        impact::flash(cx.host, cx.level, shape::up(at, 0.5), BRINE, Tier::Show);
        impact::blast(
            cx.host,
            cx.level,
            Some(cx.entity),
            shape::up(at, 0.4),
            &super::BRINE_BLAST,
            Tier::Show,
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(shape::up(at, 0.08), radius + 1.4, 8, Look::dust(BRINE, 1.7))
                .trail(Look::of(Pt::Splash)),
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::LargeSmoke).spread(radius * 0.5, 0.4, radius * 0.5).speed(0.05).count(18),
            shape::up(at, 0.5),
            Tier::Show,
        );
        score(&mut self.sound, shape::up(at, 0.6), BOOM);
    }
}

impl Attack for BarnacleMines {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        // Plant the next mine.
        if !self.spots.is_empty() {
            if self.gap > 0 {
                self.gap -= 1;
            } else if let Some(spot) = self.spots.first().copied() {
                self.spots.remove(0);
                self.plant(cx, spot);
                self.gap = 5;
            }
        }
        let trigger = self.settings.trigger * self.k;
        let blast = self.settings.blast * self.k;
        let players: Vec<P> = cx.fighters(64.0);
        let mut i = 0;
        while i < self.mines.len() {
            let at = self.mines[i].at;
            let state = std::mem::replace(&mut self.mines[i].state, State::Armed { left: 0 });
            self.mines[i].state = match state {
                State::Arming { left } => {
                    // Outer ring shows the blast reach; the inner ring fills as it arms.
                    let outer = shape::ring(shape::up(at, 0.12), blast, 18, 0.0);
                    look::draw(cx.host, cx.level, &Look::dust(super::DEPTH, 1.3), &outer, Tier::Show);
                    let points = mark_points(at, trigger, left.max(1), self.settings.arm);
                    danger(cx, &points, left.max(1));
                    if left <= 1 {
                        if let Some(eyes) = cx.eyes() {
                            score(&mut self.sound, eyes, ARM);
                        }
                        State::Armed {
                            left: self.settings.armed,
                        }
                    } else {
                        State::Arming { left: left - 1 }
                    }
                }
                State::Armed { left } => {
                    // Armed: the blast circle locks around the trigger ring.
                    let outer = mark_points(at, blast, 1, 1);
                    danger(cx, &outer, 1);
                    let inner = shape::ring(shape::up(at, 0.13), trigger, 14, self.tick as f64 * 0.15);
                    danger(cx, &inner, 1);
                    let tripped = players
                        .iter()
                        .any(|p| shape::flat_distance(*p, at) <= trigger && (p[1] - at[1]).abs() <= 2.5 * self.k);
                    if tripped {
                        self.detonate(cx, at, i);
                        self.mines.remove(i);
                        continue;
                    }
                    if left <= 1 {
                        // Fizzles out harmlessly.
                        if let Some(prop) = self.mines[i].prop.take() {
                            prop.remove(cx.host);
                        }
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::LargeSmoke).spread(0.25, 0.2, 0.25).count(6),
                            shape::up(at, 0.4),
                            Tier::Show,
                        );
                        self.mines.remove(i);
                        continue;
                    }
                    State::Armed { left: left - 1 }
                }
            };
            i += 1;
        }
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
        if self.spots.is_empty() && self.mines.is_empty() {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for mine in self.mines.drain(..) {
            if let Some(prop) = mine.prop {
                prop.remove(host);
            }
        }
    }
}
