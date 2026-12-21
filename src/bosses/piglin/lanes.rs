//! Golden Lanes: the Hoardkeeper rakes his axe across the vault floor and three parallel lanes
//! of gold split it open.
//!
//! The three lanes lie side by side along the line to his target, tracking until they lock
//! (gold, then pale gold-white). When they lock, all three flood with golden light at once:
//! physical damage on the lane, blockable. Step between the lanes or out of their reach.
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
[golden_lanes]
# Golden Lanes: three parallel lanes toward the target; all flood together. Physical, blockable.
damage = 10.0
lanes = 3
spacing = 1.4
length = 5.0
half_width = 0.45
wind_up_ticks = 24
wind_up_jitter = 6
";

struct Settings {
    damage: f32,
    lanes: usize,
    spacing: f64,
    length: f64,
    half: f64,
    wind: i32,
    jitter: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            damage: v.ranged("golden_lanes.damage", 10.0, 0.0, 500.0) as f32,
            lanes: v.ranged("golden_lanes.lanes", 3.0, 1.0, 7.0) as usize,
            spacing: v.ranged("golden_lanes.spacing", 1.4, 0.4, 5.0),
            length: v.ranged("golden_lanes.length", 5.0, 1.0, 12.0),
            half: v.ranged("golden_lanes.half_width", 0.45, 0.15, 3.0),
            wind: v.ranged("golden_lanes.wind_up_ticks", 24.0, 4.0, 200.0) as i32,
            jitter: v.ranged("golden_lanes.wind_up_jitter", 6.0, 0.0, 100.0) as i32,
        }
    }
}

const CUE: Score = &[
    hit(0, "entity.piglin.angry", 0.55, 3.5),
    hit(0, "block.anvil.use", 0.65, 3.0),
    roll(4, "entity.piglin_brute.angry", 0.6, 2.5, 2, 5, 0.05),
];
const FLOOD: Score = &[
    hit(0, "entity.piglin_brute.angry", 0.6, 3.5),
    hit(0, "block.netherite_block.break", 0.55, 3.0),
    roll(2, "entity.experience_orb.pickup", 0.8, 2.5, 3, 2, 0.08),
];

fn lane_from(me: P, dir: [f64; 2], i: usize, n: usize, spacing: f64) -> P {
    let perp = [-dir[1], dir[0]];
    let offset = (i as f64 - (n.saturating_sub(1)) as f64 / 2.0) * spacing;
    shape::ahead(me, perp, offset)
}

enum Step {
    Wind {
        left: i32,
        dir: [f64; 2],
        len: f64,
    },
    Leave {
        left: i32,
    },
}

pub struct GoldenLanes {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl GoldenLanes {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>) -> Option<Self> {
        let me = cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let wind = tell::windup(rng, settings.wind, settings.jitter, 0.2).max(LOCK + 2);
        let dir = shape::flat_dir(me, aim);
        let dist = shape::flat_distance(me, aim);
        let len = (dist + 1.5 * k).min(settings.length * k);
        let mut lanes = Self {
            settings,
            k,
            focus,
            step: Step::Wind { left: wind, dir, len },
            sound: Vec::new(),
            tick: 0,
        };
        lanes
            .sound
            .push((shape::up(me, 1.4 * k), Playing::new(CUE)));
        Some(lanes)
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for GoldenLanes {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let Some(me) = cx.position() else {
            return Progress::Done;
        };
        let k = self.k;
        let n = self.settings.lanes.max(1);
        let spacing = self.settings.spacing * k;
        let half = self.settings.half * k;
        let max_len = self.settings.length * k;
        let step = std::mem::replace(&mut self.step, Step::Leave { left: 1 });
        match step {
            Step::Wind {
                left,
                mut dir,
                mut len,
            } => {
                let locked = left <= LOCK;
                if !locked
                    && let Some(aim) = cx.aim_at(self.focus, REACH * 1.5)
                {
                    dir = shape::flat_dir(me, aim);
                    let dist = shape::flat_distance(me, aim);
                    len = (dist + 1.5 * k).min(max_len);
                }
                for i in 0..n {
                    let from = lane_from(me, dir, i, n, spacing);
                    let pts = hit::lane_points(from, dir, len, half);
                    hit::danger(cx, &pts, locked);
                }
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.anvil.place",
                        shape::up(me, 1.2 * k),
                        1.8,
                        0.6,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.5, 0.2);
                    for i in 0..n {
                        let from = lane_from(me, dir, i, n, spacing);
                        hit::lane_hit(cx, from, dir, len, half, 2.6 * k, blow);
                        let a = shape::up(shape::ahead(from, dir, 0.4), 0.2);
                        let b = shape::up(shape::ahead(from, dir, len), 0.2);
                        let line = shape::line(a, b, 12);
                        look::draw(cx.host, cx.level, &Look::of(Pt::Glow), &line, Tier::Show);
                    }
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::EnchantedHit)
                            .spread(spacing * n as f64 * 0.5, 0.2, half)
                            .speed(0.05)
                            .count(14),
                        shape::up(me, 0.4),
                        Tier::Show,
                    );
                    self.sound.push((shape::up(me, 0.6), Playing::new(FLOOD)));
                    self.step = Step::Leave { left: 10 };
                } else {
                    self.step = Step::Wind {
                        left: left - 1,
                        dir,
                        len,
                    };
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
