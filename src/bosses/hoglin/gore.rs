//! Gore: the Crimson Hoglin lowers its head, kicks forward and drives its tusks along a short
//! lane.
//!
//! The lane is drawn from it toward the target (blood rose tracking, pale rose-white locked)
//! and stops at the first solid cover. On the hit it steps into the lane and everything on it
//! takes a heavy physical blow (blockable) and is pushed. Quicker than a Stampede Run and it
//! keeps its footing; after it there is a short settle — the opening.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::hit::{self, LOCK};
use super::{NAME, REACH};

pub const CONFIG: &str = "\
[gore]
# Gore: a short, precise tusk thrust down a lane that stops at cover. Physical, blockable.
damage = 14.0
push = 1.0
lift = 0.35
wind_up_ticks = 16
wind_up_jitter = 6
length = 2.4
half_width = 0.85
";

struct Settings {
    damage: f32,
    push: f64,
    lift: f64,
    wind: i32,
    jitter: i32,
    length: f64,
    half: f64,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            damage: v.ranged("gore.damage", 14.0, 0.0, 1000.0) as f32,
            push: v.ranged("gore.push", 1.0, 0.0, 10.0),
            lift: v.ranged("gore.lift", 0.35, 0.0, 4.0),
            wind: v.ranged("gore.wind_up_ticks", 16.0, 4.0, 200.0) as i32,
            jitter: v.ranged("gore.wind_up_jitter", 6.0, 0.0, 100.0) as i32,
            length: v.ranged("gore.length", 2.4, 0.5, 8.0),
            half: v.ranged("gore.half_width", 0.85, 0.2, 5.0),
        }
    }
}

const SETTLE: i32 = 12;

const CUE: Score = &[
    hit(0, "entity.hoglin.angry", 0.6, 3.5),
    hit(0, "entity.hoglin.attack", 0.7, 3.0),
    roll(2, "entity.hoglin.step", 0.65, 2.5, 2, 4, 0.05),
];
const THRUST: Score = &[
    hit(0, "entity.hoglin.attack", 0.55, 3.5),
    hit(0, "entity.ravager.attack", 0.6, 3.0),
    hit(1, "item.trident.hit_ground", 0.55, 2.5),
];

enum Step {
    Wind {
        left: i32,
        dir: [f64; 2],
    },
    Settle {
        left: i32,
    },
}

pub struct Gore {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl Gore {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>) -> Option<Self> {
        let me = cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let wind = tell::windup(rng, settings.wind, settings.jitter, 0.25).max(LOCK + 2);
        let dir = shape::flat_dir(me, aim);
        let mut gore = Self {
            settings,
            k,
            focus,
            step: Step::Wind { left: wind, dir },
            sound: Vec::new(),
            tick: 0,
        };
        gore.sound
            .push((shape::up(me, 1.4 * k), Playing::new(CUE)));
        Some(gore)
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for Gore {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let Some(me) = cx.position() else {
            return Progress::Done;
        };
        let k = self.k;
        let half = self.settings.half * k;
        let height = hit::body_height(cx);
        let step = std::mem::replace(&mut self.step, Step::Settle { left: 0 });
        match step {
            Step::Wind { left, mut dir } => {
                let locked = left <= LOCK;
                if !locked
                    && let Some(aim) = cx.aim_at(self.focus, REACH * 1.5)
                {
                    dir = shape::flat_dir(me, aim);
                }
                let len = hit::trace_len(cx, me, dir, self.settings.length * k, half, height);
                let pts = hit::lane_points(me, dir, len.max(0.3), half);
                hit::danger(cx, &pts, locked);
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "entity.hoglin.hurt",
                        shape::up(me, 1.2 * k),
                        1.8,
                        0.75,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    if len < 0.8 {
                        self.step = Step::Settle { left: 4 };
                    } else {
                        // Step into the lane and drive the tusks down it.
                        let blow = Blow::new(self.settings.damage, Kind::Physical)
                            .push(self.settings.push, self.settings.lift);
                        hit::lane_hit(cx, me, dir, len, half, 2.6 * k, blow);
                        let into = (len * 0.55).min(1.6 * k);
                        let at = shape::ahead(me, dir, into);
                        cx.entity
                            .teleport_to(cx.host, at, Some([shape::yaw_of(dir), 0.0]));
                        let start = shape::up(shape::ahead(me, dir, 0.5), 0.9 * k);
                        let end = shape::up(shape::ahead(me, dir, len), 0.9 * k);
                        let trail = shape::line(start, end, 8);
                        look::draw(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::Crit).spread(0.15, 0.15, 0.15).count(2),
                            &trail,
                            Tier::Show,
                        );
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::LargeSmoke).spread(half * 0.6, 0.2, half * 0.6).speed(0.04).count(6),
                            shape::up(at, 0.3),
                            Tier::Show,
                        );
                        self.sound
                            .push((shape::up(me, 1.3 * k), Playing::new(THRUST)));
                        self.step = Step::Settle { left: SETTLE };
                    }
                } else {
                    self.step = Step::Wind { left: left - 1, dir };
                }
            }
            Step::Settle { left } => {
                if left % 4 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Smoke).spread(0.5, 0.2, 0.5).speed(0.02).count(2),
                        shape::up(me, 0.3),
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
