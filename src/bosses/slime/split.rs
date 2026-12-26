//! Split: below half health the Slime pinches off a brood of little slimes out of its own body.
//!
//! The ring closes, the Slime squashes, and `split.count` size-one slimes hop out around it as
//! helpers of the fight (cleared with it). They are small and burst easily — clear them before
//! the Slime splits again.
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

use super::aim::{self, AddList, PALETTE};
use super::KIND;

pub const CONFIG: &str = "\
[split]
# Below half health: how many small slimes it splits off, and the rest before it can again.
count = 3
cooldown_seconds = 15.0
weight = 1.0
";

const CALL: Score = &[
    hit(0, "entity.slime.squish", 0.55, 4.0),
    roll(0, "entity.slime.jump", 0.65, 3.0, 4, 3, 0.08),
    hit(10, "item.goat_horn.sound.6", 0.55, 3.5),
];
const BURST: Score = &[
    hit(0, "block.slime_block.break", 0.55, 4.5),
    hit(0, "entity.slime.attack", 0.6, 4.0),
    roll(2, "entity.slime.squish", 0.7, 3.5, 4, 2, 0.08),
];

/// A size-1 slime's NBT so the brood never splits again.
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
    adds: AddList,
    center: P,
    voices: Voices,
    done: bool,
    after: i32,
    locked: bool,
    tick: i32,
}

impl Split {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, count: usize, adds: AddList) -> Option<Self> {
        let center = aim::ground(cx, cx.position()?);
        let left = aim::windup(rng, 12, 4, 0.0) + PALETTE.lock;
        let mut voices = Voices::default();
        voices.play(shape::up(center, 0.5), CALL);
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

impl Attack for Split {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        if !self.done {
            if let Some(me) = cx.position() {
                self.center = aim::ground(cx, me);
            }
            if self.left > 0 {
                let pts = aim::circle_points(self.center, 2.8, self.left, self.total);
                PALETTE.draw(cx, &pts, self.left);
                if self.left == PALETTE.lock && !self.locked {
                    self.locked = true;
                    sound::play(cx.host, cx.level, "entity.slime.squish", shape::up(self.center, 0.5), 2.8, 0.85, Tier::Danger);
                }
                self.left -= 1;
                if self.left == 0 {
                    self.done = true;
                    self.after = 8;
                    let ids = moves::summon_adds(cx, KIND, self.count, 2.8);
                    for id in &ids {
                        if let Some(entity) = cx.host.entity(*id) {
                            entity.merge_nbt(cx.host, size_one());
                        }
                        if let Some(at) = cx.host.entity(*id).and_then(|e| e.position(&*cx.host)) {
                            look::puff(cx.host, cx.level, &Look::of(Pt::ItemSlime).spread(0.4, 0.4, 0.4).count(10), shape::up(at, 0.4), Tier::Show);
                        }
                    }
                    if let Ok(mut list) = self.adds.lock() {
                        list.extend(ids.iter().copied());
                    }
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Shockwave::new(self.center, 4.5, 8, Look::of(Pt::ItemSlime).count(2)).trail(Look::dust(aim::AIM, 1.2)),
                    );
                    sound::play(cx.host, cx.level, "block.slime_block.break", shape::up(self.center, 0.4), 3.0, 0.75, Tier::Danger);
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
