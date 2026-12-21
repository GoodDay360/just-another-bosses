//! Swarm: the Nest calls the rest of itself out of the walls.
//!
//! A skittering chorus of silverfish rises from the stone around it and the brood pours out:
//! `swarm.count` silverfish (helpers of the Nest, cleared with the fight). Only called when
//! none of the brood is left alive.
use std::sync::{Arc, Mutex};

use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Shockwave};
use crate::common::cine::tell::Voices;
use crate::common::rng::Rng;
use crate::common::summoned::moves;

use super::aim::{self, PALETTE};
use super::KIND;

/// The brood the Nest has called, shared with its brain (which prunes and cleans it).
pub type AddList = Arc<Mutex<Vec<u32>>>;

pub const CONFIG: &str = "\
[swarm]
# How many of the brood answer the call, and the rest before it can call again.
count = 5
cooldown_seconds = 15.0
weight = 1.0
";

const CALL: Score = &[
    hit(0, "entity.silverfish.ambient", 0.55, 4.5),
    roll(0, "entity.silverfish.step", 0.7, 3.0, 6, 2, 0.12),
    roll(4, "entity.silverfish.ambient", 0.8, 3.0, 4, 3, 0.06),
    hit(12, "item.goat_horn.sound.4", 0.55, 3.5),
];
const ANSWER: Score = &[
    hit(0, "block.stone.break", 0.5, 5.0),
    roll(0, "entity.silverfish.ambient", 0.5, 4.0, 5, 2, 0.05),
    hit(1, "block.gravel.break", 0.55, 4.0),
];

pub struct Call {
    left: i32,
    total: i32,
    count: usize,
    adds: AddList,
    center: P,
    voices: Voices,
    done: bool,
    after: i32,
    locked: bool,
    tick: i32,
}

impl Call {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, count: usize, adds: AddList) -> Option<Self> {
        let center = aim::ground(cx, cx.position()?);
        let left = aim::windup(rng, 18, 5, 0.0) + PALETTE.lock;
        let mut voices = Voices::default();
        voices.play(shape::up(center, 0.4), CALL);
        Some(Self {
            left,
            total: left,
            count,
            adds,
            center,
            voices,
            done: false,
            after: 0,
            locked: false,
            tick: 0,
        })
    }
}

impl Attack for Call {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        if !self.done {
            if let Some(me) = cx.position() {
                self.center = aim::ground(cx, me);
            }
            if self.left > 0 {
                let k = 1.0 - self.left as f64 / self.total.max(1) as f64;
                let pts = shape::ring(shape::up(self.center, 0.14), 1.2 + 2.8 * k, 22, self.left as f64 * 0.2);
                PALETTE.draw(cx, &pts, self.left);
                if self.left % 3 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::block("minecraft:stone").spread(2.0, 0.1, 2.0).count(3),
                        shape::up(self.center, 0.1),
                        Tier::Ambient,
                    );
                }
                if self.left == PALETTE.lock && !self.locked {
                    self.locked = true;
                    sound::play(cx.host, cx.level, "entity.silverfish.ambient", shape::up(self.center, 0.5), 2.8, 0.85, Tier::Danger);
                }
                self.left -= 1;
                if self.left == 0 {
                    self.done = true;
                    self.after = 10;
                    let ids = moves::summon_adds(cx, KIND, self.count, 3.5);
                    if let Ok(mut list) = self.adds.lock() {
                        list.extend(ids.iter().copied());
                    }
                    for id in ids {
                        if let Some(at) = cx.host.entity(id).and_then(|e| e.position(&*cx.host)) {
                            look::puff(cx.host, cx.level, &Look::of(Pt::LargeSmoke).spread(0.4, 0.5, 0.4).count(10), shape::up(at, 0.3), Tier::Show);
                            look::puff(cx.host, cx.level, &Look::block("minecraft:stone").spread(0.4, 0.3, 0.4).count(8), shape::up(at, 0.3), Tier::Show);
                        }
                    }
                    stage::play(cx.host, cx.dimension, Shockwave::new(self.center, 6.0, 10, Look::block("minecraft:stone")).trail(Look::of(Pt::Poof)));
                    stage::play(cx.host, cx.dimension, Column::new(self.center, 6.0, 0.8, 6, 8, Look::block("minecraft:stone").spread(0.25, 0.3, 0.25).count(3)));
                    sound::play(cx.host, cx.level, "block.stone.break", shape::up(self.center, 0.4), 3.2, 0.6, Tier::Danger);
                    self.voices.play(shape::up(self.center, 0.4), ANSWER);
                    let _ = rng;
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
