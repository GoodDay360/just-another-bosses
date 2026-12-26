//! Cinder Wave: the Cinder Knight sweeps its blade and sends a rolling wave of blight flame
//! down a lane.
//!
//! The lane is drawn from the Knight toward its target (blight green tracking, pale blight-white
//! locked). Then a front of soul fire rolls the length of the lane over `travel_ticks`: whoever
//! the front catches inside the lane burns once for **soul** damage (armor and shields don't
//! help; step off the drawn lane). When a soulfire wave meets the end of its lane it gutters
//! out.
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
use crate::common::strike::{self, Blow};

use super::hit::{self, LOCK, SOUL_FLAME};
use super::{NAME, REACH};

pub const CONFIG: &str = "\
[cinder_wave]
# Cinder Wave: a front of soul fire rolls along a drawn lane; stand off it.
damage = 11.0
wind_up_ticks = 18
wind_up_jitter = 6
length = 7.0
half_width = 1.2
travel_ticks = 16
";

struct Settings {
    damage: f32,
    wind: i32,
    jitter: i32,
    length: f64,
    half: f64,
    travel: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            damage: v.ranged("cinder_wave.damage", 11.0, 0.0, 500.0) as f32,
            wind: v.ranged("cinder_wave.wind_up_ticks", 18.0, 4.0, 200.0) as i32,
            jitter: v.ranged("cinder_wave.wind_up_jitter", 6.0, 0.0, 100.0) as i32,
            length: v.ranged("cinder_wave.length", 7.0, 1.0, 14.0),
            half: v.ranged("cinder_wave.half_width", 1.2, 0.2, 5.0),
            travel: v.ranged("cinder_wave.travel_ticks", 16.0, 4.0, 80.0) as i32,
        }
    }
}

const CUE: Score = &[
    hit(0, "entity.wither_skeleton.ambient", 0.55, 3.5),
    hit(0, "entity.blaze.shoot", 0.65, 3.0),
    roll(3, "block.fire.ambient", 0.6, 2.5, 3, 4, 0.05),
];
const ROLL: Score = &[
    hit(0, "entity.wither.shoot", 0.6, 3.5),
    roll(0, "entity.blaze.burn", 0.6, 2.5, 5, 3, 0.04),
];
const WHOOSH: Score = &[
    hit(0, "entity.blaze.shoot", 0.7, 3.0),
    hit(0, "entity.wither_skeleton.attack", 0.65, 3.0),
];

enum Step {
    Wind {
        left: i32,
        dir: [f64; 2],
    },
    Travel {
        t: i32,
        dir: [f64; 2],
    },
    Leave {
        left: i32,
    },
}

pub struct CinderWave {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    enraged: bool,
    hit_ids: Vec<u32>,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl CinderWave {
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
        let wind = tell::windup(rng, settings.wind, settings.jitter, 0.25).max(LOCK + 2);
        let dir = shape::flat_dir(me, aim);
        let mut wave = Self {
            settings,
            k,
            focus,
            enraged,
            hit_ids: Vec::new(),
            step: Step::Wind { left: wind, dir },
            sound: Vec::new(),
            tick: 0,
        };
        wave.sound
            .push((shape::up(me, 1.8 * k), Playing::new(CUE)));
        Some(wave)
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for CinderWave {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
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
                        "entity.blaze.shoot",
                        shape::up(me, 1.2 * k),
                        1.8,
                        0.7,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    self.sound
                        .push((shape::up(me, 1.4 * k), Playing::new(ROLL)));
                    self.hit_ids.clear();
                    self.step = Step::Travel { t: 0, dir };
                } else {
                    self.step = Step::Wind { left: left - 1, dir };
                }
            }
            Step::Travel { t, dir } => {
                if t == 0 {
                    self.sound
                        .push((shape::up(me, 1.4 * k), Playing::new(WHOOSH)));
                }
                let base = self.settings.travel.max(4);
                let ticks = if self.enraged { (base * 4 / 5).max(4) } else { base };
                let p = ((t + 1) as f64 / ticks as f64).min(1.0);
                let front = shape::ahead(me, dir, len * p);
                // What still lies ahead of the front is drawn locked; the front itself glows.
                let rest = len * (1.0 - p);
                if rest > 0.4 {
                    let pts = hit::lane_points(front, dir, rest, half);
                    look::draw(cx.host, cx.level, &hit::LOCKED, &pts, Tier::Danger);
                }
                let side = [-dir[1] * half, 0.0, dir[0] * half];
                let g = shape::up(front, 0.15);
                let band = shape::line(shape::sub(g, side), shape::add(g, side), 9);
                look::draw(cx.host, cx.level, &Look::of(Pt::SoulFlame), &band, Tier::Show);
                look::puff(
                    cx.host,
                    cx.level,
                    &SOUL_FLAME.spread(half * 0.7, 0.5, half * 0.7).count(6),
                    shape::up(front, 0.5),
                    Tier::Show,
                );
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::LargeSmoke).spread(half * 0.5, 0.4, half * 0.5).count(4),
                    shape::up(front, 0.3),
                    Tier::Ambient,
                );
                // The front cuts whoever it passes, once.
                let blow = Blow::new(self.settings.damage, Kind::Soul).push(0.4, 0.15);
                for (entity, at) in hit::around(cx, front, half + 0.5, 2.4 * k) {
                    if self.hit_ids.contains(&entity.id()) {
                        continue;
                    }
                    if !strike::on_lane(me, dir, len * p + 0.3, half, at) {
                        continue;
                    }
                    self.hit_ids.push(entity.id());
                    if strike::land(cx, entity, me, blow, None) {
                        hit::hit_sparks(cx, at);
                    }
                }
                if p >= 1.0 {
                    let end = shape::ahead(me, dir, len);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::LargeSmoke).spread(half, 0.4, half).speed(0.04).count(8),
                        shape::up(end, 0.4),
                        Tier::Show,
                    );
                    self.step = Step::Leave { left: 8 };
                } else {
                    self.step = Step::Travel { t: t + 1, dir };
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
