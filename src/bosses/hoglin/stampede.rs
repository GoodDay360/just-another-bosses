//! Stampede Run: **Herd Momentum** — the Crimson Hoglin paws the ground, bellows, and runs its
//! herd straight through you.
//!
//! While it paws, the lane it is aiming down **turns toward the target only slowly**
//! (`turn_degrees_per_tick`): it cannot turn tightly. Keep circling it and the drawn lane lags
//! behind you; stop and it centres on you. The lane is cut short by the first solid wall in its
//! way. When it locks, the Hoglin runs the whole drawn lane, **building speed** as it goes, and
//! cuts everyone still inside it once (physical, blockable, thrown forward).
//!
//! If the lane ends at a wall, the run ends in the wall: the Hoglin is **dazed** for
//! `daze_ticks` (fully open — the wall-daze weakness). A run that merely reaches its far end
//! skids to a short stop. Bait the turn into trees, pillars and walls.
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
[stampede_run]
# Stampede Run: he paws while the lane turns slowly toward you (it cannot turn tightly), then
# runs the whole lane, building speed. A wall stops him: dazed and open.
damage = 12.0
push = 1.2
lift = 0.4
wind_up_ticks = 26
wind_up_jitter = 8
turn_degrees_per_tick = 3.5
length = 7.0
half_width = 1.1
# Blocks per tick at the start and end of the run (times bulk).
speed_start = 0.55
speed_end = 1.15
daze_ticks = 55
";

struct Settings {
    damage: f32,
    push: f64,
    lift: f64,
    wind: i32,
    jitter: i32,
    turn: f64,
    length: f64,
    half: f64,
    speed_start: f64,
    speed_end: f64,
    daze: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            damage: v.ranged("stampede_run.damage", 12.0, 0.0, 1000.0) as f32,
            push: v.ranged("stampede_run.push", 1.2, 0.0, 10.0),
            lift: v.ranged("stampede_run.lift", 0.4, 0.0, 4.0),
            wind: v.ranged("stampede_run.wind_up_ticks", 26.0, 4.0, 200.0) as i32,
            jitter: v.ranged("stampede_run.wind_up_jitter", 8.0, 0.0, 100.0) as i32,
            turn: v.ranged("stampede_run.turn_degrees_per_tick", 3.5, 0.2, 30.0),
            length: v.ranged("stampede_run.length", 7.0, 2.0, 20.0),
            half: v.ranged("stampede_run.half_width", 1.1, 0.2, 6.0),
            speed_start: v.ranged("stampede_run.speed_start", 0.55, 0.1, 4.0),
            speed_end: v.ranged("stampede_run.speed_end", 1.15, 0.2, 6.0),
            daze: v.ranged("stampede_run.daze_ticks", 55.0, 10.0, 300.0) as i32,
        }
    }
}

const CUE: Score = &[
    hit(0, "entity.hoglin.angry", 0.5, 4.0),
    roll(2, "entity.hoglin.step", 0.55, 3.0, 4, 4, 0.05),
    hit(12, "item.goat_horn.sound.5", 0.5, 4.0),
    hit(20, "entity.hoglin.attack", 0.6, 3.5),
];
const LAUNCH: Score = &[
    hit(0, "entity.hoglin.hurt", 0.55, 4.0),
    hit(0, "entity.ravager.roar", 0.6, 3.5),
    roll(1, "entity.hoglin.step", 0.5, 3.5, 4, 2, 0.05),
];
const CRASH: Score = &[
    hit(0, "entity.generic.explode", 0.55, 4.0),
    hit(0, "item.mace.smash_ground_heavy", 0.55, 4.0),
    roll(2, "block.wood.break", 0.55, 3.0, 3, 3, -0.05),
];

/// The angle from unit `dir` to unit `desired` is turned by at most `max_rad` radians.
fn turn_toward(dir: [f64; 2], desired: [f64; 2], max_rad: f64) -> [f64; 2] {
    let cross = dir[0] * desired[1] - dir[1] * desired[0];
    let dot = dir[0] * desired[0] + dir[1] * desired[1];
    let angle = cross.atan2(dot);
    shape::turn(dir, angle.clamp(-max_rad, max_rad))
}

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

pub struct StampedeRun {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    enraged: bool,
    hit_ids: Vec<u32>,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl StampedeRun {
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
        let mut run = Self {
            settings,
            k,
            focus,
            enraged,
            hit_ids: Vec::new(),
            step: Step::Wind { left: wind, dir },
            sound: Vec::new(),
            tick: 0,
        };
        run.sound
            .push((shape::up(me, 1.6 * k), Playing::new(CUE)));
        Some(run)
    }

    /// The lane, its edge, and the chevron ticks that show which way the run goes.
    fn draw(&self, cx: &mut Ctx<'_>, me: P, dir: [f64; 2], len: f64, locked: bool) {
        let half = self.settings.half * self.k;
        let mut pts = hit::lane_points(me, dir, len.max(0.4), half);
        let side = [-dir[1], dir[0]];
        for t in [0.34, 0.67, 0.95] {
            let at = shape::ahead(shape::up(me, 0.12), dir, len * t);
            let w = half * 0.5;
            pts.push([at[0] + side[0] * w, at[1], at[2] + side[1] * w]);
            pts.push([at[0] - side[0] * w, at[1], at[2] - side[1] * w]);
        }
        hit::danger(cx, &pts, locked);
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for StampedeRun {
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
                    // It can only swing its head so far each tick.
                    let desired = shape::flat_dir(me, aim);
                    dir = turn_toward(dir, desired, self.settings.turn.to_radians());
                }
                let len = hit::trace_len(cx, me, dir, max_len, half, height);
                let wall = len < max_len - 0.15;
                self.draw(cx, me, dir, len, locked);
                // It paws the ground, kicking up dust.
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
                        "entity.hoglin.hurt",
                        shape::up(me, 1.2 * k),
                        2.2,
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
                let speed = (self.settings.speed_start
                    + (self.settings.speed_end - self.settings.speed_start) * p)
                    * k
                    * boost;
                let travel = speed.min(len - dist);
                let next = shape::ahead(from, dir, dist + travel);
                cx.entity
                    .teleport_to(cx.host, next, Some([shape::yaw_of(dir), 0.0]));
                // Whoever is still on the lane ahead of the crest is run down once.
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
                    if strike::land(cx, entity, from, blow, None)
                        && let Some(pos) = entity.position(&*cx.host)
                    {
                        hit::hit_sparks(cx, pos);
                    }
                }
                // Dust and hoofbeats along the run.
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::LargeSmoke).spread(half * 0.5, 0.25, half * 0.5).speed(0.04).count(5),
                    shape::up(next, 0.3),
                    Tier::Show,
                );
                if self.tick % 2 == 0 {
                    sound::play(
                        cx.host,
                        cx.level,
                        "entity.hoglin.step",
                        next,
                        2.2,
                        0.75,
                        Tier::Ambient,
                    );
                }
                let new_dist = dist + travel;
                if new_dist >= len - 1e-6 {
                    if wall {
                        // Run into the wall: dazed and open.
                        impact::flash(cx.host, cx.level, shape::up(next, 1.2), 0xFFE0E8, Tier::Show);
                        stage::play(
                            cx.host,
                            cx.dimension,
                            Shockwave::new(next, half + 3.0, 12, hit::AIM),
                        );
                        Debris::burst(
                            cx.host,
                            cx.dimension,
                            "minecraft:crimson_stem",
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
                        self.step = Step::Skid { left: 10 };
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
                // Reeling: smoke and circling heads.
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
