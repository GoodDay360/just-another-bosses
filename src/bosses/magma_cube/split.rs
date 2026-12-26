//! Cinder Buds: below half health the Molten Cube cracks and pinches off volatile magma buds.
//!
//! The ring tightens around it, the shell splits, and `cinder_buds.count` small magma cubes hop
//! out as helpers of the fight. Each is a walking bomb: after `fuse_seconds` (or when a player
//! kills it) it bursts for Soul damage in `burst_radius` (handled by the presence's `state::age`
//! tick). It cannot call them again until the cooldown runs out.
use mod_api::{ServerHost, Tag};

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave};
use crate::common::cine::tell::Voices;
use crate::common::fx;
use crate::common::rng::Rng;
use crate::common::summoned::moves;

use super::aim::{self, PALETTE};
use super::state;
use super::KIND;

pub const CONFIG: &str = "\
[cinder_buds]
# Below half health: volatile magma buds hop out of its shell; each bursts after fuse_seconds
# (or when killed) for Soul damage in burst_radius.
count = 2
cooldown_seconds = 12.0
fuse_seconds = 3.0
burst_radius = 3.2
burst_damage = 9.0
weight = 1.0
";

const CALL: Score = &[
    hit(0, "entity.magma_cube.squish", 0.55, 4.0),
    roll(0, "block.magma_block.break", 0.6, 3.0, 4, 3, 0.08),
    hit(10, "item.goat_horn.sound.6", 0.55, 3.5),
];
const BURST: Score = &[
    hit(0, "block.magma_block.break", 0.55, 4.5),
    hit(0, "entity.magma_cube.squish", 0.6, 4.0),
    roll(2, "block.lava.pop", 0.7, 3.5, 3, 2, 0.08),
];

fn size_one() -> mod_api::Compound {
    let Tag::Compound(nbt) = fx::compound(vec![("Size", Tag::Int(1))]) else {
        unreachable!()
    };
    nbt
}

pub struct Split {
    left: i32,
    total: i32,
    count: usize,
    center: P,
    voices: Voices,
    done: bool,
    after: i32,
    locked: bool,
    tick: i32,
}

impl Split {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, enraged: bool) -> Option<Self> {
        if !enraged {
            return None;
        }
        let owner = cx.entity.id();
        if !state::split_ready(owner) {
            return None;
        }
        let count = aim::value("cinder_buds.count", 2.0, 1.0, 5.0) as usize;
        let center = aim::ground(cx, cx.position()?);
        let left = aim::windup(rng, 12, 4, 0.0) + PALETTE.lock;
        let mut voices = Voices::default();
        voices.play(shape::up(center, 0.5), CALL);
        Some(Self {
            left,
            total: left,
            count,
            center,
            voices,
            done: false,
            after: 0,
            locked: false,
            tick: 0,
        })
    }
}

impl Attack for Split {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        let owner = cx.entity.id();
        if !self.done {
            if let Some(me) = cx.position() {
                self.center = aim::ground(cx, me);
            }
            if self.left > 0 {
                let pts = aim::circle_points(self.center, 2.8, self.left, self.total);
                PALETTE.draw(cx, &pts, self.left);
                if self.left == PALETTE.lock && !self.locked {
                    self.locked = true;
                    sound::play(cx.host, cx.level, "entity.magma_cube.squish", shape::up(self.center, 0.5), 2.8, 0.8, Tier::Danger);
                }
                self.left -= 1;
                if self.left == 0 {
                    self.done = true;
                    self.after = 6;
                    state::split_cooldown(owner, (aim::value("cinder_buds.cooldown_seconds", 12.0, 3.0, 120.0) * 20.0).round() as i32);
                    let life = (aim::value("cinder_buds.fuse_seconds", 3.0, 1.0, 10.0) * 20.0).round() as i32;
                    let ids = moves::summon_adds(cx, KIND, self.count, 2.8);
                    for id in ids {
                        if let Some(entity) = cx.host.entity(id) {
                            entity.merge_nbt(cx.host, size_one());
                            if let Some(at) = entity.position(&*cx.host) {
                                look::puff(cx.host, cx.level, &Look::of(Pt::Flame).spread(0.4, 0.4, 0.4).count(8), shape::up(at, 0.4), Tier::Show);
                                look::puff(cx.host, cx.level, &Look::of(Pt::Lava).spread(0.3, 0.3, 0.3).count(4), shape::up(at, 0.4), Tier::Show);
                            }
                        }
                        state::push_add(owner, id, life);
                    }
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Shockwave::new(self.center, 4.5, 8, Look::of(Pt::Flame).count(2)).trail(Look::of(Pt::Lava)),
                    );
                    sound::play(cx.host, cx.level, "block.magma_block.break", shape::up(self.center, 0.4), 3.0, 0.7, Tier::Danger);
                    self.voices.play(shape::up(self.center, 0.4), BURST);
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
