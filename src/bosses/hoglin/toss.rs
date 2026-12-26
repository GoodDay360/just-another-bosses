//! Toss (second wind only): the Crimson Hoglin hooks its tusks under a target in front of it
//! and flicks them high into the air.
//!
//! A short, wide lane in front of it is drawn (blood rose tracking, pale rose-white locked).
//! Whoever stands in it when the head comes up takes a light physical blow and is thrown
//! **upward** hard (strong lift, small push) — easy prey for a follow-up Gore or Stampede, and
//! a way to knock players off high ground. Physical, blockable. Then it lowers its head again:
//! a short settle.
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
[toss]
# Toss (second wind): a tusk hook that flings everyone in a short lane high into the air.
damage = 12.0
push = 0.8
lift = 1.05
wind_up_ticks = 17
wind_up_jitter = 5
length = 2.5
half_width = 1.15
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
            damage: v.ranged("toss.damage", 12.0, 0.0, 500.0) as f32,
            push: v.ranged("toss.push", 0.8, 0.0, 10.0),
            lift: v.ranged("toss.lift", 1.05, 0.0, 4.0),
            wind: v.ranged("toss.wind_up_ticks", 17.0, 4.0, 200.0) as i32,
            jitter: v.ranged("toss.wind_up_jitter", 5.0, 0.0, 100.0) as i32,
            length: v.ranged("toss.length", 2.5, 0.5, 8.0),
            half: v.ranged("toss.half_width", 1.15, 0.2, 5.0),
        }
    }
}

const SETTLE: i32 = 9;

const CUE: Score = &[
    hit(0, "entity.hoglin.angry", 0.55, 3.5),
    hit(0, "entity.hoglin.ambient", 0.6, 3.0),
    roll(4, "entity.hoglin.step", 0.6, 2.5, 2, 5, 0.05),
];
const FLING: Score = &[
    hit(0, "entity.hoglin.attack", 0.6, 3.5),
    hit(0, "entity.player.attack.knockback", 0.65, 3.0),
    hit(1, "item.trident.riptide_1", 0.7, 2.5),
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

pub struct Toss {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl Toss {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>) -> Option<Self> {
        let me = cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let wind = tell::windup(rng, settings.wind, settings.jitter, 0.25).max(LOCK + 2);
        let dir = shape::flat_dir(me, aim);
        let mut toss = Self {
            settings,
            k,
            focus,
            step: Step::Wind { left: wind, dir },
            sound: Vec::new(),
            tick: 0,
        };
        toss.sound
            .push((shape::up(me, 1.4 * k), Playing::new(CUE)));
        Some(toss)
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for Toss {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let Some(me) = cx.position() else {
            return Progress::Done;
        };
        let k = self.k;
        let half = self.settings.half * k;
        let len = self.settings.length * k;
        let step = std::mem::replace(&mut self.step, Step::Settle { left: 0 });
        match step {
            Step::Wind { left, mut dir } => {
                let locked = left <= LOCK;
                if !locked
                    && let Some(aim) = cx.aim_at(self.focus, REACH * 1.5)
                {
                    dir = shape::flat_dir(me, aim);
                }
                let pts = hit::lane_points(me, dir, len, half);
                hit::danger(cx, &pts, locked);
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "entity.hoglin.hurt",
                        shape::up(me, 1.2 * k),
                        1.8,
                        0.7,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    let blow = Blow::new(self.settings.damage, Kind::Physical)
                        .push(self.settings.push, self.settings.lift);
                    hit::lane_hit(cx, me, dir, len, half, 2.6 * k, blow);
                    // The head flicks up: dust and motion along the hook.
                    let flick = shape::line(
                        shape::up(shape::ahead(me, dir, 0.3), 0.5 * k),
                        shape::up(shape::ahead(me, dir, len * 0.7), 1.8 * k),
                        8,
                    );
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Crit).spread(0.15, 0.15, 0.15).count(2),
                        &flick,
                        Tier::Show,
                    );
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::LargeSmoke).spread(half * 0.5, 0.25, half * 0.5).speed(0.05).count(8),
                        shape::up(shape::ahead(me, dir, len * 0.5), 0.4),
                        Tier::Show,
                    );
                    self.sound
                        .push((shape::up(me, 1.3 * k), Playing::new(FLING)));
                    self.step = Step::Settle { left: SETTLE };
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
