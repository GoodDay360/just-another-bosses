//! Fist Slam: the Iron Warden brings its forearms down in front of it, once or twice.
//!
//! The strip in front of it is drawn (cold iron grey, pale steel locked) along the line to its
//! target. Physical and blockable; a raised shield facing it holds. When it is exposed (all its
//! plates gone) its arms come down faster and always twice. A short settle after the last blow.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::hit::{self, LOCK};
use super::REACH;

pub const CONFIG: &str = "\
[fist_slam]
# Fist Slam: a physical front slam (sometimes twice; always twice when exposed). Blockable.
damage = 17.0
push = 0.8
lift = 0.3
length = 2.5
half_width = 1.35
wind_up_ticks = 11
wind_up_jitter = 3
";

struct Settings {
    damage: f32,
    push: f64,
    lift: f64,
    length: f64,
    half: f64,
    wind: i32,
    jitter: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(super::NAME);
        Self {
            damage: v.ranged("fist_slam.damage", 17.0, 0.0, 1000.0) as f32,
            push: v.ranged("fist_slam.push", 0.8, 0.0, 10.0),
            lift: v.ranged("fist_slam.lift", 0.3, 0.0, 4.0),
            length: v.ranged("fist_slam.length", 2.5, 0.5, 8.0),
            half: v.ranged("fist_slam.half_width", 1.35, 0.2, 6.0),
            wind: v.ranged("fist_slam.wind_up_ticks", 11.0, 4.0, 100.0) as i32,
            jitter: v.ranged("fist_slam.wind_up_jitter", 3.0, 0.0, 50.0) as i32,
        }
    }
}

const CUE: Score = &[
    hit(0, "entity.iron_golem.attack", 0.55, 4.0),
    hit(0, "block.metal.place", 0.7, 3.0),
    roll(3, "entity.iron_golem.step", 0.5, 3.0, 2, 4, 0.05),
];
const SLAM: Score = &[
    hit(0, "entity.iron_golem.attack", 0.6, 3.5),
    hit(0, "block.anvil.land", 0.6, 3.0),
    hit(1, "block.stone.break", 0.6, 2.5),
];

enum Step {
    Wind {
        left: i32,
        dir: [f64; 2],
    },
    Leave {
        left: i32,
    },
}

pub struct FistSlam {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    exposed: bool,
    beat: u8,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl FistSlam {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        exposed: bool,
    ) -> Option<Self> {
        let me = cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let mut wind = tell::windup(rng, settings.wind, settings.jitter, 0.2).max(LOCK + 2);
        if exposed {
            wind = ((wind * 3) / 4).max(LOCK + 2);
        }
        let dir = shape::flat_dir(me, aim);
        let mut fist = Self {
            settings,
            k,
            focus,
            exposed,
            beat: 0,
            step: Step::Wind { left: wind, dir },
            sound: Vec::new(),
            tick: 0,
        };
        fist.sound
            .push((shape::up(me, 1.6 * k), Playing::new(CUE)));
        Some(fist)
    }

    fn cut(&mut self, cx: &mut Ctx<'_>, me: P, dir: [f64; 2]) {
        let k = self.k;
        let len = self.settings.length * k;
        let half = self.settings.half * k;
        let blow = Blow::new(self.settings.damage, Kind::Physical)
            .push(self.settings.push, self.settings.lift);
        hit::lane_hit(cx, me, dir, len, half, 2.6 * k, blow);
        let start = shape::up(shape::ahead(me, dir, 0.4), 1.2 * k);
        let end = shape::up(shape::ahead(me, dir, len), 0.6 * k);
        let trail = shape::line(start, end, 10);
        look::draw(
            cx.host,
            cx.level,
            &Look::of(Pt::EnchantedHit).spread(0.2, 0.2, 0.2).count(2),
            &trail,
            Tier::Show,
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::LargeSmoke).spread(half * 0.6, 0.25, half * 0.6).speed(0.05).count(8),
            shape::up(shape::ahead(me, dir, len * 0.7), 0.4),
            Tier::Show,
        );
        impact::flash(cx.host, cx.level, shape::up(shape::ahead(me, dir, len * 0.7), 0.5), 0xEEF2F7, Tier::Show);
        self.sound.push((shape::up(me, 1.4 * k), Playing::new(SLAM)));
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for FistSlam {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        let Some(me) = cx.position() else {
            return Progress::Done;
        };
        let k = self.k;
        let len = self.settings.length * k;
        let half = self.settings.half * k;
        let step = std::mem::replace(&mut self.step, Step::Leave { left: 1 });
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
                        "block.anvil.place",
                        shape::up(me, 1.4 * k),
                        1.8,
                        0.6,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    self.cut(cx, me, dir);
                    self.beat += 1;
                    let twice = self.exposed || rng.unit() < 0.6;
                    if self.beat == 1 && twice {
                        let wind = if self.exposed { 6 } else { 8 };
                        self.step = Step::Wind {
                            left: wind.max(LOCK + 1),
                            dir,
                        };
                    } else {
                        self.step = Step::Leave { left: 6 };
                    }
                } else {
                    self.step = Step::Wind { left: left - 1, dir };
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
