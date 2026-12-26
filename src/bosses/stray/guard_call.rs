//! Long Watch: the archer calls the rest of its old watch to the post.
//!
//! A great frost horn sounds over the lane, a ring of rime pulses out of its feet, and the
//! watch answers out of the snow: the other archers of the post, still holding a door no one
//! remembers. Only one watch is alive at a time; clear them and the horn can call again.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Rain, Shockwave, Vortex};
use crate::common::cine::tell::Voices;
use crate::common::rng::Rng;
use crate::common::summoned::moves;

use super::aim::{self, AddList, PALETTE};
use super::cold::Queue;
use super::KIND;

const CALL: Score = &[
    hit(0, "item.goat_horn.sound.5", 0.5, 5.0),
    hit(0, "entity.stray.ambient", 0.55, 4.0),
    roll(6, "block.snow.place", 0.5, 3.0, 6, 3, 0.07),
    roll(14, "entity.skeleton.ambient", 0.7, 3.0, 2, 6, 0.06),
];
const ANSWER: Score = &[
    hit(0, "block.glass.break", 0.6, 4.0),
    hit(0, "entity.stray.ambient", 0.5, 4.0),
    hit(1, "entity.generic.explode", 0.8, 3.0),
    roll(3, "block.snow.break", 0.6, 3.0, 4, 2, 0.05),
];

pub struct LongWatch {
    left: i32,
    total: i32,
    count: usize,
    adds: AddList,
    queue: Queue,
    center: P,
    voices: Voices,
    done: bool,
    after: i32,
}

impl LongWatch {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, count: usize, adds: AddList, queue: Queue) -> Option<Self> {
        let center = aim::ground(cx, cx.position()?);
        let left = aim::windup(rng, 17, 5, 0.0) + PALETTE.lock;
        let mut voices = Voices::default();
        if let Some(eyes) = cx.eyes() {
            voices.play(eyes, CALL);
        }
        Some(Self {
            left,
            total: left,
            count,
            adds,
            queue,
            center,
            voices,
            done: false,
            after: 0,
        })
    }
}

impl Attack for LongWatch {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        let _ = &self.queue;
        if !self.done {
            if let Some(at) = cx.position() {
                self.center = aim::ground(cx, at);
            }
            if self.left > 0 {
                let grow = 1.0 - self.left as f64 / self.total.max(1) as f64;
                let pts = shape::ring(shape::up(self.center, 0.2), 1.5 + 2.5 * grow, 18, self.left as f64 * 0.15);
                PALETTE.draw(cx, &pts, self.left);
                if self.left == PALETTE.lock {
                    sound::play(cx.host, cx.level, "block.glass.place", shape::up(self.center, 1.0), 2.6, 1.6, Tier::Danger);
                }
                self.left -= 1;
                if self.left == 0 {
                    self.done = true;
                    let ids = moves::summon_adds(cx, KIND, self.count, 3.5);
                    if let Ok(mut list) = self.adds.lock() {
                        list.extend(ids.iter().copied());
                    }
                    let eyes = cx.eyes().unwrap_or(shape::up(self.center, 1.2));
                    self.voices.play(shape::up(self.center, 1.0), ANSWER);
                    stage::play(cx.host, cx.dimension, Vortex { center: shape::up(self.center, 0.3), radius: 5.0, height: 3.0, ticks: 26, arms: 5, inward: true, look: Look::of(Pt::Snowflake).count(2), t: 0 });
                    stage::play(cx.host, cx.dimension, Shockwave::new(self.center, 6.5, 12, Look::of(Pt::Snowflake).count(3)).trail(Look::dust(aim::AIM, 1.2)));
                    stage::play(cx.host, cx.dimension, Column::new(self.center, 8.0, 0.8, 6, 8, Look::of(Pt::Snowflake).spread(0.25, 0.4, 0.25).count(3)));
                    stage::play(cx.host, cx.dimension, Rain { center: shape::up(self.center, 0.0), radius: 6.0, height: 5.0, rate: 4, ticks: 40, look: Look::of(Pt::Snowflake).count(2), t: 0 });
                    for id in ids {
                        if let Some(at) = cx.host.entity(id).and_then(|e| e.position(&*cx.host)) {
                            look::puff(cx.host, cx.level, &Look::of(Pt::Snowflake).spread(0.5, 0.8, 0.5).speed(0.1).count(20), shape::up(at, 0.8), Tier::Show);
                        }
                    }
                    let _ = eyes;
                    let _ = rng;
                    self.after = 10;
                }
            }
        } else if self.after > 0 {
            self.after -= 1;
        }
        self.voices.tick(cx.host, cx.level);
        if self.done && self.after <= 0 {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
