//! Fearless Charge: the Fearless Zoglin puts its head down and runs.
//!
//! The lane is drawn from it toward its target, **ending at the first solid wall in its way**
//! (burnt orange while it follows, pale ember once locked). It runs the whole lane and does not
//! stop for anyone in it: everyone in the lane is run down once (physical, blockable) and it
//! keeps going. Only the wall stops it — and the wall **dazes** it for `daze_ticks`, the
//! opening. A run that finds no wall inside `length` skids to a short stop instead.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Debris, Shockwave};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::hit::{self, LOCK};
use super::{NAME, REACH};

pub const CONFIG: &str = "\
[fearless_charge]
# Fearless Charge: an unstoppable straight run down a lane; only a wall stops it, and the wall
# dazes it. Everyone on the lane is run down once. Physical, blockable.
damage = 15.0
push = 1.2
lift = 0.4
wind_up_ticks = 16
wind_up_jitter = 5
speed = 1.6
length = 7.0
half_width = 1.4
daze_ticks = 60
";

struct Settings {
    damage: f32,
    push: f64,
    lift: f64,
    wind: i32,
    jitter: i32,
    speed: f64,
    length: f64,
    half: f64,
    daze: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            damage: v.ranged("fearless_charge.damage", 15.0, 0.0, 1000.0) as f32,
            push: v.ranged("fearless_charge.push", 1.2, 0.0, 10.0),
            lift: v.ranged("fearless_charge.lift", 0.4, 0.0, 4.0),
            wind: v.ranged("fearless_charge.wind_up_ticks", 16.0, 4.0, 200.0) as i32,
            jitter: v.ranged("fearless_charge.wind_up_jitter", 5.0, 0.0, 100.0) as i32,
            speed: v.ranged("fearless_charge.speed", 1.6, 0.2, 8.0),
            length: v.ranged("fearless_charge.length", 7.0, 1.0, 20.0),
            half: v.ranged("fearless_charge.half_width", 1.4, 0.2, 6.0),
            daze: v.ranged("fearless_charge.daze_ticks", 60.0, 10.0, 300.0) as i32,
        }
    }
}

const CUE: Score = &[
    hit(0, "entity.zoglin.angry", 0.55, 4.0),
    hit(0, "entity.hoglin.angry", 0.6, 3.5),
    roll(3, "entity.zoglin.step", 0.55, 3.0, 4, 4, 0.05),
    hit(12, "item.goat_horn.sound.6", 0.55, 4.0),
];
const LAUNCH: Score = &[
    hit(0, "entity.zoglin.attack", 0.6, 4.0),
    hit(0, "item.trident.riptide_3", 0.65, 3.0),
];
const CRASH: Score = &[
    hit(0, "entity.generic.explode", 0.55, 4.0),
    hit(0, "item.mace.smash_ground_heavy", 0.55, 4.0),
    roll(2, "block.netherrack.break", 0.6, 3.0, 3, 3, -0.05),
];

enum Step {
    Wind {
        left: i32,
        dir: [f64; 2],
    },
    Run {
        dir: [f64; 2],
        len: f64,
        wall: bool,
        dist: f64,
        from: P,
    },
    Daze {
        left: i32,
    },
    Skid {
        left: i32,
    },
    Leave {
        left: i32,
    },
}

pub struct FearlessCharge {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    enraged: bool,
    hit_ids: Vec<u32>,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl FearlessCharge {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
    ) -> Option<Self> {
        let me = cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let wind = tell::windup(rng, settings.wind, settings.jitter, 0.2).max(LOCK + 2);
        let dir = shape::flat_dir(me, aim);
        let mut charge = Self {
            settings,
            k,
            focus,
            enraged,
            hit_ids: Vec::new(),
            step: Step::Wind { left: wind, dir },
            sound: Vec::new(),
            tick: 0,
        };
        charge
            .sound
            .push((shape::up(me, 1.6 * k), Playing::new(CUE)));
        Some(charge)
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for FearlessCharge {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let Some(me) = cx.position() else {
            return Progress::Done;
        };
        let k = self.k;
        let half = self.settings.half * k;
        let max_len = self.settings.length * k;
        let height = hit::body_height(cx);
        let step = std::mem::replace(&mut self.step, Step::Leave { left: 1 });
        match step {
            Step::Wind { left, mut dir } => {
                let locked = left <= LOCK;
                if !locked
                    && let Some(aim) = cx.aim_at(self.focus, REACH * 1.5)
                {
                    dir = shape::flat_dir(me, aim);
                }
                let len = hit::trace_len(cx, me, dir, max_len, half, height);
                let wall = len < max_len - 0.15;
                let pts = hit::lane_points(me, dir, len.max(0.4), half);
                hit::danger(cx, &pts, locked);
                // It paws and bellows.
                if self.tick % 3 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::LargeSmoke).spread(half * 0.4, 0.15, half * 0.4).speed(0.03).count(4),
                        shape::up(shape::ahead(me, dir, 0.5), 0.25),
                        Tier::Ambient,
                    );
                }
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "entity.zoglin.hurt",
                        shape::up(me, 1.4 * k),
                        2.0,
                        0.6,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    if len < 0.8 {
                        self.step = Step::Leave { left: 6 };
                    } else {
                        self.sound
                            .push((shape::up(me, 1.4 * k), Playing::new(LAUNCH)));
                        self.hit_ids.clear();
                        self.step = Step::Run {
                            dir,
                            len,
                            wall,
                            dist: 0.0,
                            from: me,
                        };
                    }
                } else {
                    self.step = Step::Wind { left: left - 1, dir };
                }
            }
            Step::Run {
                dir,
                len,
                wall,
                dist,
                from,
            } => {
                let boost = if self.enraged { 1.12 } else { 1.0 };
                let p = (dist / len.max(0.1)).clamp(0.0, 1.0);
                let speed = self.settings.speed * k * boost * (1.0 + 0.2 * p);
                let travel = speed.min(len - dist);
                let next = shape::ahead(from, dir, dist + travel);
                cx.entity
                    .teleport_to(cx.host, next, Some([shape::yaw_of(dir), 0.0]));
                let blow = Blow::new(self.settings.damage, Kind::Physical)
                    .push(self.settings.push, self.settings.lift);
                for (entity, at) in hit::around(cx, next, half, height) {
                    if self.hit_ids.contains(&entity.id()) {
                        continue;
                    }
                    if !strike::on_lane(from, dir, dist + travel + 0.5, half, at) {
                        continue;
                    }
                    self.hit_ids.push(entity.id());
                    if strike::land(cx, entity, from, blow, None) {
                        hit::hit_sparks(cx, at);
                    }
                }
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::LargeSmoke).spread(half * 0.5, 0.3, half * 0.5).speed(0.04).count(5),
                    shape::up(next, 0.35),
                    Tier::Show,
                );
                if self.tick % 2 == 0 {
                    sound::play(
                        cx.host,
                        cx.level,
                        "entity.zoglin.step",
                        next,
                        2.2,
                        0.75,
                        Tier::Ambient,
                    );
                }
                let new_dist = dist + travel;
                if new_dist >= len - 1e-6 {
                    if wall {
                        impact::flash(cx.host, cx.level, shape::up(next, 1.4), 0xFFE2C4, Tier::Show);
                        stage::play(
                            cx.host,
                            cx.dimension,
                            Shockwave::new(next, half + 3.0, 12, hit::AIM),
                        );
                        Debris::burst(
                            cx.host,
                            cx.dimension,
                            "minecraft:netherrack",
                            shape::up(next, 0.5),
                            5,
                            0.5,
                            0.3,
                            _rng,
                        );
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::LargeSmoke).spread(half, 0.6, half).speed(0.08).count(16),
                            shape::up(next, 1.2),
                            Tier::Show,
                        );
                        self.sound
                            .push((shape::up(next, 1.0), Playing::new(CRASH)));
                        self.step = Step::Daze {
                            left: self.settings.daze.max(10),
                        };
                    } else {
                        self.step = Step::Skid { left: 12 };
                    }
                } else {
                    self.step = Step::Run {
                        dir,
                        len,
                        wall,
                        dist: new_dist,
                        from,
                    };
                }
            }
            Step::Daze { left } => {
                if left % 5 == 0 {
                    let at = shape::up(me, 1.6 * k);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Poof).spread(0.6, 0.4, 0.6).speed(0.04).count(4),
                        at,
                        Tier::Ambient,
                    );
                    let ring = shape::ring(at, 0.9 * k, 8, left as f64 * 0.4);
                    look::draw(cx.host, cx.level, &Look::of(Pt::Crit), &ring, Tier::Ambient);
                }
                if left <= 1 {
                    self.tick_sounds(cx);
                    return Progress::Done;
                }
                self.step = Step::Daze { left: left - 1 };
            }
            Step::Skid { left } => {
                if left % 3 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::LargeSmoke).spread(0.5, 0.2, 0.5).speed(0.03).count(3),
                        shape::up(me, 0.3),
                        Tier::Ambient,
                    );
                }
                if left <= 1 {
                    self.tick_sounds(cx);
                    return Progress::Done;
                }
                self.step = Step::Skid { left: left - 1 };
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
