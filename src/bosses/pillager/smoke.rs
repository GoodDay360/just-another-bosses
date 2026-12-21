//! Smoke Step: the Raid Captain throws down a smoke charge and reappears behind its mark,
//! crossbow already coming up. A utility move, no damage: it resets the range and the rhythm.
//!
//! Below half health it leaves a decoy behind in the smoke (a raised crossbow and a feint
//! shot) that lures a dodge out of the wrong place.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Keyframed, Rain};
use crate::common::config;
use crate::common::rng::Rng;

use super::aim::{self, AIM};

pub const CONFIG: &str = "\
[smoke_step]
# How far behind its mark it reappears, and how long the smoke charge takes to go off.
distance = 9.0
seconds = 0.6
";

const THROW: Score = &[
    hit(0, "block.fire.extinguish", 0.6, 4.0),
    hit(0, "item.firecharge.use", 0.65, 3.5),
    roll(3, "block.powder_snow.step", 0.9, 2.5, 4, 3, 0.1),
    hit(8, "entity.enderman.teleport", 0.6, 4.0),
];
const PUFF: Score = &[
    hit(0, "entity.enderman.teleport", 0.55, 4.5),
    hit(1, "block.fire.extinguish", 0.5, 4.0),
    roll(2, "block.powder_snow.break", 0.8, 2.5, 4, 3, 0.06),
];
const FEINT: Score = &[
    hit(0, "item.crossbow.loading_end", 0.6, 3.5),
    hit(6, "item.crossbow.shoot", 0.55, 4.0),
    hit(7, "entity.arrow.shoot", 0.6, 3.5),
];

pub struct Smoke {
    to: P,
    left: i32,
    total: i32,
    stepped: bool,
    tail: i32,
    decoy: bool,
    voices: Voices,
}

#[derive(Default)]
struct Voices(Vec<(P, sound::Playing)>);

impl Voices {
    fn play(&mut self, at: P, score: Score) {
        self.0.push((at, sound::Playing::new(score)));
    }
    fn tick(&mut self, host: &mut dyn ServerHost, level: mod_api::LevelRef) {
        self.0.retain_mut(|(at, playing)| playing.tick(host, level, *at));
    }
}

impl Smoke {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, target: u32, enraged: bool) -> Option<Self> {
        let values = config::current(super::NAME);
        let distance = values.ranged("smoke_step.distance", 9.0, 3.0, 30.0);
        let left = ((values.ranged("smoke_step.seconds", 0.6, 0.1, 3.0) * 20.0).round() as i32).max(2);
        let me = cx.position()?;
        let aim_at = cx.aim_at(Some(target), 44.0)?;
        let to = landing(cx, me, aim_at, distance)?;
        let mut voices = Voices::default();
        voices.play(cx.eyes().unwrap_or(me), THROW);
        let _ = rng;
        let total = left;
        Some(Self {
            to,
            left,
            total,
            stepped: false,
            tail: 4,
            decoy: enraged,
            voices,
        })
    }
}

/// Pick an open spot behind (or beside) the mark to come out at.
fn landing(cx: &Ctx<'_>, me: P, target: P, distance: f64) -> Option<P> {
    let toward = shape::flat_dir(me, target);
    let dirs = [
        toward,
        shape::turn(toward, 0.9),
        shape::turn(toward, -0.9),
        shape::turn(toward, 2.2),
        shape::turn(toward, -2.2),
    ];
    for dir in dirs {
        let flat = shape::ahead(target, dir, distance);
        if let Some(at) = cx.ground_below([flat[0], flat[1] + 2.0, flat[2]], 4.0, 10.0)
            && aim::open_at(cx, at, 2.6)
        {
            return Some(at);
        }
    }
    None
}

impl Attack for Smoke {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        if self.left > 0 {
            self.left -= 1;
            // The smoke charge: grey powder curling at its feet as the wind-up runs out.
            if self.left % 2 == 0
                && let Some(me) = cx.position()
            {
                let k = 1.0 - self.left as f64 / self.total.max(1) as f64;
                let pts = shape::ring(shape::up(aim::ground(cx, me), 0.2), 0.8 + 1.4 * k, 10, self.left as f64 * 0.2);
                look::draw(cx.host, cx.level, &Look::dust(AIM, 1.2), &pts, Tier::Danger);
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::LargeSmoke).spread(0.6 + 0.8 * k, 0.4, 0.6 + 0.8 * k).count(3),
                    shape::up(me, 0.6),
                    Tier::Ambient,
                );
            }
            return Progress::Running;
        }
        if !self.stepped {
            self.stepped = true;
            let Some(from) = cx.position() else {
                return Progress::Done;
            };
            // Vanish.
            stage::play(
                cx.host,
                cx.dimension,
                Rain {
                    center: shape::up(from, 0.6),
                    radius: 1.8,
                    height: 1.5,
                    rate: 8,
                    ticks: 24,
                    look: Look::of(Pt::LargeSmoke).spread(0.05, 0.05, 0.05).count(2).speed(0.015),
                    t: 0,
                },
            );
            look::puff(cx.host, cx.level, &Look::of(Pt::LargeSmoke).spread(1.0, 1.0, 1.0).count(26), shape::up(from, 0.9), Tier::Show);
            look::puff(cx.host, cx.level, &Look::dust(AIM, 1.6).spread(0.9, 0.9, 0.9).count(14), shape::up(from, 0.9), Tier::Show);
            self.voices.play(from, PUFF);
            if self.decoy {
                // The decoy: a crossbow hanging in the smoke that seems to take aim and fire.
                let target = cx.aim_at(None, 44.0).unwrap_or(from);
                let yaw = shape::yaw_of(shape::flat_dir(from, target));
                let raised = Pose::sized(1.8).turned(shape::quat([0.0, 0.0, 1.0], -0.25));
                if let Some(prop) = Prop::spawn(
                    cx.host,
                    cx.dimension,
                    Body::Item("minecraft:crossbow"),
                    shape::up(from, 1.3),
                    [yaw, 0.0],
                    raised,
                    Style::glowing(AIM as i32).glide(1),
                ) {
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Keyframed::new(prop, vec![(8, raised.turned(shape::quat([0.0, 1.0, 0.0], 0.12))), (14, Pose::sized(0.01))], 0),
                    );
                }
                stage::play(cx.host, cx.dimension, stage::Sound::new(shape::up(from, 1.2), FEINT));
            }
            // Out of the smoke, behind the mark.
            cx.entity.teleport_to(cx.host, self.to, None);
            if let Some(me) = cx.position() {
                look::puff(cx.host, cx.level, &Look::of(Pt::LargeSmoke).spread(0.9, 1.0, 0.9).count(22), shape::up(me, 0.9), Tier::Show);
                look::puff(cx.host, cx.level, &Look::dust(AIM, 1.4).spread(0.7, 0.8, 0.7).count(10), shape::up(me, 0.9), Tier::Show);
                sound::play(cx.host, cx.level, "entity.enderman.teleport", shape::up(me, 1.2), 2.2, 0.7, Tier::Danger);
            }
        }
        self.voices.tick(cx.host, cx.level);
        self.tail -= 1;
        if self.tail <= 0 {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
