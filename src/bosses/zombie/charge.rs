//! Court Charge: the Hollow Lord rears back and tears along a drawn lane at his target,
//! smashing breakable blocks in his way and crashing at the end.
//!
//! The lane (and the crash circle at its far end) is drawn while he winds up: violet while it
//! still follows the target, soul-white once locked. The charge itself is physical (a facing
//! shield holds, armor helps), the crash is a disc that hurts most at its centre. When a court
//! is up (`court`), his courtiers echo the charge a beat later in pale teal. After the crash he
//! stays bent over the ground for a moment: the opening.
use mod_api::ServerHost;

use crate::common::boss::{
    Attack, Ctx, Progress, blocked_by_unbreakable, break_path, distance, lift,
};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Debris, Shockwave};
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::court::{self, EchoKind};
use super::hit::{self, LOCK};
use super::{NAME, REACH};

pub const CONFIG: &str = "\
[court_charge]
# Court Charge: rears back, then tears down the lane and crashes at its end. Physical.
damage = 17.0
crash_damage = 15.0
crash_edge_share = 0.5
wind_up_ticks = 24
wind_up_jitter = 10
# Blocks per tick (times the boss's bulk), lane and crash sizes in vanilla-humanoid units.
lunge_speed = 1.3
path_half_width = 1.0
crash_radius = 1.6
overshoot = 1.5
";

#[derive(Clone, Copy)]
struct Settings {
    damage: f32,
    crash: f32,
    crash_edge: f32,
    wind: i32,
    jitter: i32,
    speed: f64,
    half: f64,
    crash_radius: f64,
    overshoot: f64,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            damage: v.ranged("court_charge.damage", 17.0, 0.0, 1000.0) as f32,
            crash: v.ranged("court_charge.crash_damage", 15.0, 0.0, 1000.0) as f32,
            crash_edge: v.ranged("court_charge.crash_edge_share", 0.5, 0.0, 1.0) as f32,
            wind: v.ranged("court_charge.wind_up_ticks", 24.0, 4.0, 200.0) as i32,
            jitter: v.ranged("court_charge.wind_up_jitter", 10.0, 0.0, 100.0) as i32,
            speed: v.ranged("court_charge.lunge_speed", 1.3, 0.2, 8.0),
            half: v.ranged("court_charge.path_half_width", 1.0, 0.2, 8.0),
            crash_radius: v.ranged("court_charge.crash_radius", 1.6, 0.3, 10.0),
            overshoot: v.ranged("court_charge.overshoot", 1.5, 0.0, 10.0),
        }
    }
}

const REAR_UP: f64 = 0.7;
const REAR_BACK: f64 = 1.1;
/// Ticks he needs after a crash to come up again.
const SETTLE: i32 = 14;

const CUE: Score = &[
    hit(0, "entity.zombie.ambient", 0.45, 4.0),
    roll(2, "entity.zombie.step", 0.5, 3.0, 3, 5, 0.04),
    hit(8, "item.goat_horn.sound.2", 0.55, 4.0),
    roll(12, "block.stone.break", 0.6, 2.0, 2, 6, 0.05),
];
const LAUNCH: Score = &[
    hit(0, "entity.zombie.hurt", 0.5, 4.0),
    hit(0, "item.trident.riptide_3", 0.65, 3.5),
    hit(0, "entity.player.attack.sweep", 0.5, 3.0),
];
const CRASH: Score = &[
    hit(0, "entity.generic.explode", 0.5, 4.0),
    hit(0, "item.mace.smash_ground_heavy", 0.5, 4.0),
    roll(3, "block.stone.break", 0.55, 2.5, 3, 3, -0.05),
];

const CRASH_BLAST: Blast = Blast {
    radius: 3.5,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:large_smoke", 3), ("minecraft:soul", 2), ("minecraft:poof", 1)],
    sound: "minecraft:entity.generic.explode",
};

enum Step {
    WindUp { left: i32 },
    Lunge { t: i32, from: P, to: P },
    Settle { left: i32 },
}

pub struct CourtCharge {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    aim: P,
    start: P,
    hit_ids: Vec<u32>,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
    mimicked: bool,
}

impl CourtCharge {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>) -> Option<Self> {
        let from = cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let jitter = (rng.unit() * settings.jitter as f64) as i32;
        let wind = (settings.wind + jitter).max(LOCK + 2);
        let mut charge = Self {
            settings,
            k,
            focus,
            aim,
            start: from,
            hit_ids: Vec::new(),
            step: Step::WindUp { left: wind },
            sound: Vec::new(),
            tick: 0,
            mimicked: false,
        };
        charge.sound.push((lift(from, 1.2 * k), Playing::new(CUE)));
        Some(charge)
    }

    fn lunge_end(&self, cx: &Ctx<'_>, from: P) -> P {
        let (dx, dz) = (self.aim[0] - from[0], self.aim[2] - from[2]);
        let len = (dx * dx + dz * dz).sqrt().max(0.01);
        let reach = (len + self.settings.overshoot * self.k).min(14.0 * self.k);
        let dir = [dx / len, dz / len];
        let [width, height] = cx
            .entity
            .dimensions(&*cx.host)
            .unwrap_or([0.6 * 2.31, 4.5]);
        let half = width / 2.0;
        let mut end = from;
        let mut s = 0.5;
        while s <= reach {
            let y = from[1] + (self.aim[1] - from[1]) * (s / len).min(1.0);
            let at = [from[0] + dir[0] * s, y, from[2] + dir[1] * s];
            let body = [
                at[0] - half,
                at[1] + 0.05,
                at[2] - half,
                at[0] + half,
                at[1] + height,
                at[2] + half,
            ];
            if blocked_by_unbreakable(cx, body) {
                break;
            }
            end = at;
            s += 0.5;
        }
        end
    }

    fn telegraph(&self, cx: &mut Ctx<'_>, from: P, locked: bool, t: i32) {
        let to = self.lunge_end(cx, from);
        let ground = |p: P| [p[0], self.aim[1].min(from[1]) + 0.12, p[2]];
        let dir = shape::flat_dir(from, to);
        let len = shape::flat_distance(from, to);
        let mut pts = hit::lane_points(ground(from), dir, len, self.settings.half * self.k);
        // The crash ring turns in at the far end.
        let crash = shape::ring(ground(to), self.settings.crash_radius * self.k, 20, t as f64 * 0.15);
        pts.extend(crash);
        hit::danger(cx, &pts, locked);
    }

    /// Cuts anyone the moving body passes, once each; a shield facing the start of the lane holds.
    fn sweep(&mut self, cx: &mut Ctx<'_>, at: P, from: P, height: f64) {
        let half = self.settings.half * self.k;
        let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.8, 0.35);
        for (entity, _) in hit::around(cx, at, half, height) {
            if self.hit_ids.contains(&entity.id()) {
                continue;
            }
            self.hit_ids.push(entity.id());
            let took = strike::land(cx, entity, from, blow, None);
            if took
                && let Some(p) = entity.position(&*cx.host)
            {
                hit::hit_sparks(cx, p);
            }
        }
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for CourtCharge {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        let step = std::mem::replace(&mut self.step, Step::Settle { left: 1 });
        match step {
            Step::WindUp { left } => {
                let total = (self.settings.wind + self.settings.jitter).max(1) as f64;
                let p = (self.tick as f64 / total).min(1.0);
                // He rocks back onto his heels, the lane breathing with him.
                let away = {
                    let (dx, dz) = (self.start[0] - self.aim[0], self.start[2] - self.aim[2]);
                    let len = (dx * dx + dz * dz).sqrt().max(0.01);
                    [dx / len, dz / len]
                };
                let at = [
                    self.start[0] + away[0] * REAR_BACK * self.k * p,
                    self.start[1] + REAR_UP * self.k * p,
                    self.start[2] + away[1] * REAR_BACK * self.k * p,
                ];
                let yaw = shape::yaw_of([-away[0], -away[1]]);
                cx.entity.teleport_to(cx.host, at, Some([yaw, 0.0]));
                let locked = left <= LOCK;
                if !locked
                    && let Some(aim) = cx.aim_at(self.focus, REACH * 1.5)
                {
                    self.aim = aim;
                }
                self.telegraph(cx, at, locked, self.tick);
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.anvil.place",
                        at,
                        1.8,
                        0.55,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    let to = self.lunge_end(cx, at);
                    self.sound.push((lift(at, 1.0 * self.k), Playing::new(LAUNCH)));
                    self.hit_ids.clear();
                    if !self.mimicked {
                        self.mimicked = true;
                        court::mimic(cx, EchoKind::Charge, self.focus);
                    }
                    self.step = Step::Lunge { t: 0, from: at, to };
                } else {
                    self.step = Step::WindUp { left: left - 1 };
                }
            }
            Step::Lunge { t: step, from, to } => {
                let dist = distance(from, to);
                let speed = (self.settings.speed * self.k).max(0.5);
                let ticks = ((dist / speed).ceil() as i32).clamp(3, 24);
                let p = ((step + 1) as f64 / ticks as f64).min(1.0);
                let at = [
                    from[0] + (to[0] - from[0]) * p,
                    from[1] + (to[1] - from[1]) * p,
                    from[2] + (to[2] - from[2]) * p,
                ];
                let yaw = shape::yaw_of(shape::flat_dir(from, to));
                cx.entity.teleport_to(cx.host, at, Some([yaw, 0.0]));
                break_path(cx, at);
                let height = cx.entity.dimensions(&*cx.host).map_or(4.5, |d| d[1]);
                if let Some(particles) = crate::common::fx::particles() {
                    crate::common::fx::burst(
                        cx.host,
                        cx.level,
                        particles.soul_fire_flame,
                        lift(at, 1.0),
                        [0.8; 3],
                        0.05,
                        8,
                    );
                }
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::LargeSmoke).spread(0.6, 0.3, 0.6).speed(0.03).count(3),
                    lift(at, 0.4),
                    Tier::Show,
                );
                self.sweep(cx, at, from, height);
                if step + 1 < ticks {
                    self.step = Step::Lunge {
                        t: step + 1,
                        from,
                        to,
                    };
                } else {
                    // The crash.
                    let radius = self.settings.crash_radius * self.k;
                    let blow = Blow::new(self.settings.crash, Kind::Physical).push(1.1, 0.45);
                    strike::disc(cx, at, radius, height, blow, self.settings.crash_edge, None);
                    impact::blast(cx.host, cx.level, Some(cx.entity), lift(at, 0.4), &CRASH_BLAST, Tier::Show);
                    stage::play(cx.host, cx.dimension, Shockwave::new(at, radius + 3.0, 12, hit::AIM));
                    Debris::burst(cx.host, cx.dimension, "minecraft:stone", at, 4, 0.5, 0.3, rng);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Soul).spread(1.0, 0.4, 1.0).speed(0.08).count(16),
                        lift(at, 0.5),
                        Tier::Show,
                    );
                    self.sound.push((lift(at, 0.5), Playing::new(CRASH)));
                    self.step = Step::Settle { left: SETTLE };
                }
            }
            Step::Settle { left } => {
                if left % 5 == 0
                    && let Some(at) = cx.position()
                {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Smoke).spread(0.5, 0.25, 0.5).speed(0.02).count(3),
                        lift(at, 0.3),
                        Tier::Ambient,
                    );
                }
                if left <= 1 {
                    self.tick_sounds(cx);
                    return Progress::Done;
                }
                self.step = Step::Settle { left: left - 1 };
            }
        }
        self.tick_sounds(cx);
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
