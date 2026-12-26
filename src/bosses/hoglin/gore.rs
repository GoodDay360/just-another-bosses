//! Herd Gore: the Crimson Hoglin lowers its head, kicks forward and drives its tusks down a
//! short lane — and its herd answers from both flanks.
//!
//! Three short lanes fan out in front of it: the centre one tracks the target (blood rose
//! tracking, pale rose-white locked) and the two flanking lanes open at `spread_degrees` either
//! side. Each lane stops at the first solid cover. On the hit the Hoglin steps into the centre
//! lane and everything on any of the three takes a heavy physical blow (blockable) and is
//! pushed. Quicker than a Stampede Run and it keeps its footing; after it there is a short
//! settle — the opening.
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
[herd_gore]
# Herd Gore: three short tusk lanes fan out in front (the centre follows the target, the
# flanks open at spread_degrees either side). Physical, blockable.
damage = 16.0
push = 1.0
lift = 0.35
wind_up_ticks = 13
wind_up_jitter = 5
length = 3.0
half_width = 1.1
spread_degrees = 32.0
";

struct Settings {
    damage: f32,
    push: f64,
    lift: f64,
    wind: i32,
    jitter: i32,
    length: f64,
    half: f64,
    spread: f64,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            damage: v.ranged("herd_gore.damage", 16.0, 0.0, 1000.0) as f32,
            push: v.ranged("herd_gore.push", 1.0, 0.0, 10.0),
            lift: v.ranged("herd_gore.lift", 0.35, 0.0, 4.0),
            wind: v.ranged("herd_gore.wind_up_ticks", 13.0, 4.0, 200.0) as i32,
            jitter: v.ranged("herd_gore.wind_up_jitter", 5.0, 0.0, 100.0) as i32,
            length: v.ranged("herd_gore.length", 3.0, 0.5, 8.0),
            half: v.ranged("herd_gore.half_width", 1.1, 0.2, 5.0),
            spread: v
                .ranged("herd_gore.spread_degrees", 32.0, 10.0, 70.0)
                .to_radians(),
        }
    }
}

const SETTLE: i32 = 9;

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

/// `dir` turned by `angle` radians.
fn rotate(dir: [f64; 2], angle: f64) -> [f64; 2] {
    let (s, c) = angle.sin_cos();
    [dir[0] * c - dir[1] * s, dir[0] * s + dir[1] * c]
}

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

    /// The three lanes: the centre one from `me` along `dir`, and the two flanks offset to
    /// either side so the strips never overlap at the Hoglin's feet.
    fn lanes(&self, me: P, dir: [f64; 2]) -> [([f64; 2], P, f64); 3] {
        let half = self.settings.half * self.k;
        let offset = half * 1.15;
        let left = [-dir[1], dir[0]];
        let right = [dir[1], -dir[0]];
        [
            (dir, me, 1.0),
            (
                rotate(dir, self.settings.spread),
                shape::ahead(me, left, offset),
                0.85,
            ),
            (
                rotate(dir, -self.settings.spread),
                shape::ahead(me, right, offset),
                0.85,
            ),
        ]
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
                let lanes = self.lanes(me, dir);
                let mut lens = [0.0; 3];
                for (index, (lane_dir, from, factor)) in lanes.iter().enumerate() {
                    let len = hit::trace_len(
                        cx,
                        *from,
                        *lane_dir,
                        self.settings.length * factor * k,
                        half,
                        height,
                    );
                    lens[index] = len;
                    let pts = hit::lane_points(*from, *lane_dir, len.max(0.3), half);
                    hit::danger(cx, &pts, locked);
                }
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
                    if lens[0] < 0.8 {
                        self.step = Step::Settle { left: 4 };
                    } else {
                        // Step into the centre lane and drive the tusks down all three.
                        let blow = Blow::new(self.settings.damage, Kind::Physical)
                            .push(self.settings.push, self.settings.lift);
                        for (index, (lane_dir, from, _)) in lanes.iter().enumerate() {
                            if lens[index] >= 0.8 {
                                hit::lane_hit(cx, *from, *lane_dir, lens[index], half, 2.6 * k, blow);
                            }
                        }
                        let into = (lens[0] * 0.55).min(1.6 * k);
                        let at = shape::ahead(me, dir, into);
                        cx.entity
                            .teleport_to(cx.host, at, Some([shape::yaw_of(dir), 0.0]));
                        for (index, (lane_dir, from, _)) in lanes.iter().enumerate() {
                            if lens[index] < 0.8 {
                                continue;
                            }
                            let start = shape::up(shape::ahead(*from, *lane_dir, 0.5), 0.9 * k);
                            let end = shape::up(shape::ahead(*from, *lane_dir, lens[index]), 0.9 * k);
                            let trail = shape::line(start, end, 8);
                            look::draw(
                                cx.host,
                                cx.level,
                                &Look::of(Pt::Crit).spread(0.15, 0.15, 0.15).count(2),
                                &trail,
                                Tier::Show,
                            );
                        }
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
