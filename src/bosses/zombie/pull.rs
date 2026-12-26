//! Soul Pull: the Hollow Lord opens his cloak and the dark breathes in.
//!
//! A wide disc is drawn around him (violet to soul-white). When it locks, every player inside
//! it that he can **see** is yanked toward him — solid cover breaks the pull, so pillars, walls
//! and corners are safe. A beat later a smaller disc at his feet locks, and then bursts: the
//! burst is **soul** damage, so armor and shields do not help; the only answer is to have been
//! behind cover, out of range, or quick enough to run clear once the pull drags you in.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress, lift};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::hit::{self, LOCK};
use super::{NAME, REACH};

pub const CONFIG: &str = "\
[soul_pull]
# Soul Pull: yanks everyone in the drawn disc that he can see (cover blocks it), then bursts.
# Radii in vanilla-humanoid units (x bulk).
burst_damage = 14.0
pull_radius = 5.25
burst_radius = 2.5
yank = 1.9
burst_wind_ticks = 11
";

#[derive(Clone, Copy)]
struct Settings {
    burst: f32,
    pull_radius: f64,
    burst_radius: f64,
    yank: f64,
    burst_wind: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            burst: v.ranged("soul_pull.burst_damage", 14.0, 0.0, 1000.0) as f32,
            pull_radius: v.ranged("soul_pull.pull_radius", 5.25, 1.0, 12.0),
            burst_radius: v.ranged("soul_pull.burst_radius", 2.5, 0.5, 10.0),
            yank: v.ranged("soul_pull.yank", 1.9, 0.0, 8.0),
            burst_wind: v.ranged("soul_pull.burst_wind_ticks", 11.0, 2.0, 60.0) as i32,
        }
    }
}

const CUE: Score = &[
    hit(0, "entity.zombie.ambient", 0.45, 4.0),
    roll(0, "entity.wither.hurt", 0.5, 2.5, 3, 7, 0.06),
    hit(6, "particle.soul_escape", 0.6, 2.5),
];
const YANK: Score = &[
    hit(0, "entity.wither.shoot", 0.55, 4.0),
    hit(0, "entity.enderman.teleport", 0.7, 2.5),
    roll(2, "particle.soul_escape", 0.6, 2.5, 3, 3, 0.08),
];
const BURST: Score = &[
    hit(0, "entity.generic.explode", 0.5, 4.0),
    hit(0, "entity.wither.hurt", 0.45, 4.0),
    hit(1, "entity.warden.sonic_boom", 0.6, 2.0),
    roll(3, "particle.soul_escape", 0.55, 2.5, 4, 3, 0.1),
];

const SOUL: Look = Look::of(Pt::Soul);
const SOUL_TRAIL: Look = Look::of(Pt::SculkSoul).spread(0.1, 0.1, 0.1).count(1);

enum Step {
    Wind {
        left: i32,
    },
    BurstWind {
        left: i32,
    },
    Leave {
        left: i32,
    },
}

pub struct SoulPull {
    settings: Settings,
    k: f64,
    me: P,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl SoulPull {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>) -> Option<Self> {
        cx.aim_at(focus, REACH)?;
        let me = cx.position()?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let wind = tell::windup(rng, 18, 6, 0.25).max(LOCK + 2);
        let mut pull = Self {
            settings,
            k,
            me,
            step: Step::Wind { left: wind },
            sound: Vec::new(),
            tick: 0,
        };
        pull.sound.push((lift(me, 1.5 * k), Playing::new(CUE)));
        stage::play(
            cx.host,
            cx.dimension,
            Vortex {
                center: lift(me, 1.2 * k),
                radius: settings.pull_radius * k,
                height: 1.5 * k,
                ticks: wind,
                arms: 8,
                inward: true,
                look: SOUL,
                t: 0,
            },
        );
        Some(pull)
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for SoulPull {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let me = self.me;
        let k = self.k;
        let height = 3.0 * k;
        let step = std::mem::replace(&mut self.step, Step::Leave { left: 0 });
        match step {
            Step::Wind { left } => {
                let locked = left <= LOCK;
                let radius = self.settings.pull_radius * k;
                let ground = shape::up(me, 0.12);
                let mut pts = shape::ring(ground, radius, 44, 0.0);
                pts.extend(shape::ring(ground, radius * 0.66, 28, self.tick as f64 * 0.08));
                pts.extend(shape::ring(ground, radius * 0.33, 18, -self.tick as f64 * 0.12));
                hit::danger(cx, &pts, locked);
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.anvil.place",
                        lift(me, 1.2 * k),
                        1.8,
                        0.5,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    // The yank: soul is pulled only through open air.
                    let eyes = cx.eyes().unwrap_or(lift(me, 1.6 * k));
                    let mut pulled = 0;
                    for (entity, at) in hit::around(cx, me, radius, height) {
                        let Some(eye) = entity.eye_position(&*cx.host) else {
                            continue;
                        };
                        let visible =
                            cx.level.line_of_sight(&*cx.host, eyes, eye) == Some(true);
                        if !visible {
                            continue;
                        }
                        let to = shape::flat_dir(at, me);
                        entity.push(
                            cx.host,
                            [to[0] * self.settings.yank, 0.26, to[1] * self.settings.yank],
                        );
                        let trail = shape::line(lift(at, 1.0), eyes, 10);
                        look::draw(cx.host, cx.level, &SOUL_TRAIL, &trail, Tier::Show);
                        pulled += 1;
                    }
                    let _ = pulled;
                    self.sound.push((lift(me, 1.4 * k), Playing::new(YANK)));
                    self.step = Step::BurstWind {
                        left: self.settings.burst_wind.max(2),
                    };
                } else {
                    self.step = Step::Wind { left: left - 1 };
                }
            }
            Step::BurstWind { left } => {
                let locked = left <= LOCK;
                let radius = self.settings.burst_radius * k;
                let pts = hit::disc_points(me, radius);
                hit::danger(cx, &pts, locked);
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "entity.wither.hurt",
                        lift(me, 1.0 * k),
                        1.8,
                        0.5,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    let blow = Blow::new(self.settings.burst, Kind::Soul).push(1.0, 0.5);
                    hit::disc_hit(cx, me, radius, 3.2 * k, blow);
                    let center = lift(me, 1.0 * k);
                    impact::flash(cx.host, cx.level, center, 0xD8F6FF, Tier::Show);
                    stage::play(cx.host, cx.dimension, Shockwave::new(me, radius + 2.5, 12, SOUL));
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Soul).spread(radius * 0.5, 0.6, radius * 0.5).speed(0.1).count(22),
                        center,
                        Tier::Show,
                    );
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::SculkSoul).spread(radius * 0.4, 0.5, radius * 0.4).speed(0.06).count(14),
                        center,
                        Tier::Show,
                    );
                    self.sound.push((center, Playing::new(BURST)));
                    self.step = Step::Leave { left: 10 };
                } else {
                    self.step = Step::BurstWind { left: left - 1 };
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
