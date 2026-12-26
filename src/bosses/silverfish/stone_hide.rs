//! Stone Hide: the Infested Nest's signature. It pulls itself into a wall block and becomes
//! that block — a cube of the local stone, rooted where it stood, invisible underneath.
//!
//! While hidden it is a block in the arena, betraying itself only by the grit crumbling off it,
//! the chitter from inside and the way it trembles every few breaths. **Break the block**:
//! strike it (its hitbox) enough times and it cracks open — the Nest spills out, dazed and
//! exposed for a long punish window. Blasting it out with area damage works too (any damage
//! taken while hidden flushes it early). If nobody finds it in time it simply slips back out
//! with a short recovery.
use mod_api::{ActiveEffect, ServerHost, Tag};

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Debris, Shockwave};
use crate::common::cine::tell::Voices;
use crate::common::fx;
use crate::common::rng::Rng;
use crate::common::strikes;

use super::aim::{self, PALETTE};

pub const CONFIG: &str = "\
[stone_hide]
# It merges into a wall block. Break the block (hits) to flush it out and stagger it; any
# damage dealt while hidden flushes it early. If nobody finds it in time it slips out.
hits = 3
hide_seconds = 4.5
stagger_seconds = 2.8
weight = 1.2
";

const CALL: Score = &[
    hit(0, "entity.silverfish.ambient", 0.6, 4.0),
    hit(0, "block.stone.place", 0.55, 3.5),
    roll(3, "block.stone.hit", 0.7, 3.0, 4, 3, 0.08),
    hit(12, "item.goat_horn.sound.2", 0.55, 3.5),
];
const MERGE: Score = &[
    hit(0, "block.stone.place", 0.5, 4.5),
    hit(1, "entity.silverfish.ambient", 0.45, 4.0),
    roll(2, "block.gravel.place", 0.7, 3.0, 3, 3, 0.06),
];
const CRACK: Score = &[
    hit(0, "block.stone.hit", 0.5, 4.0),
    hit(0, "entity.silverfish.hurt", 0.75, 3.5),
    roll(1, "block.stone.break", 0.6, 3.5, 3, 2, 0.08),
];
const FLUSH: Score = &[
    hit(0, "block.stone.break", 0.5, 5.0),
    hit(0, "entity.silverfish.ambient", 0.55, 4.5),
    hit(1, "item.mace.smash_ground", 0.6, 4.0),
    hit(2, "block.gravel.break", 0.55, 3.5),
];
const SLIP: Score = &[
    hit(0, "block.stone.place", 0.65, 3.5),
    hit(0, "entity.silverfish.ambient", 0.7, 3.5),
    hit(2, "block.stone.hit", 0.8, 3.0),
];

/// The cube's size (a little larger than the 5x silverfish).
const CUBE: [f32; 3] = [1.8, 1.7, 1.8];
const HITBOX: (f32, f32) = (1.9, 1.7);

enum Phase {
    Merge,
    Hidden,
    Stagger,
    Tail,
}

pub struct StoneHide {
    owner: u32,
    at: P,
    block: &'static str,
    phase: Phase,
    left: i32,
    total: i32,
    hide_left: i32,
    hits_left: i32,
    stagger_left: i32,
    prop: Option<Prop>,
    hitbox: Option<u32>,
    hp_at_hide: f32,
    locked: bool,
    tick: i32,
    voices: Voices,
}

impl StoneHide {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng) -> Option<Self> {
        let at = aim::ground(cx, cx.position()?);
        let block = aim::disguise_for(cx, at);
        let left = aim::windup(rng, 10, 4, 0.0) + PALETTE.lock;
        let mut voices = Voices::default();
        if let Some(eyes) = cx.eyes() {
            voices.play(eyes, CALL);
        }
        Some(Self {
            owner: cx.entity.id(),
            at,
            block,
            phase: Phase::Merge,
            left,
            total: left,
            hide_left: (aim::value("stone_hide.hide_seconds", 4.5, 1.0, 20.0) * 20.0).round() as i32,
            hits_left: aim::value("stone_hide.hits", 3.0, 1.0, 10.0) as i32,
            stagger_left: 0,
            prop: None,
            hitbox: None,
            hp_at_hide: 0.0,
            locked: false,
            tick: 0,
            voices,
        })
    }

    fn vanish_effect(&self, cx: &mut Ctx<'_>) {
        if let Some(key) = cx.host.effect_key("minecraft:invisibility") {
            let effect = ActiveEffect::new(key, 600, 0, true, false, false);
            cx.living.add_effect(cx.host, &effect);
        }
    }

    fn show_effect(&self, host: &mut dyn ServerHost) {
        if let Some(key) = host.effect_key("minecraft:invisibility")
            && let Some(living) = host.entity(self.owner).and_then(|e| host.living(e))
        {
            living.remove_effect(host, key);
        }
    }

    fn merge(&mut self, cx: &mut Ctx<'_>) {
        self.phase = Phase::Hidden;
        self.vanish_effect(cx);
        self.hp_at_hide = cx.living.health(&*cx.host).unwrap_or(0.0);
        self.prop = Prop::spawn(
            cx.host,
            cx.dimension,
            Body::Block(self.block),
            shape::up(self.at, 0.85),
            [0.0, 0.0],
            Pose::block_centred(CUBE),
            Style::plain().glide(2),
        );
        let Tag::Compound(hitbox) = fx::compound(vec![
            ("width", fx::float(HITBOX.0)),
            ("height", fx::float(HITBOX.1)),
            ("response", Tag::Byte(1)),
            ("Tags", Tag::List(vec![fx::string(crate::FX_TAG)])),
        ]) else {
            return;
        };
        self.hitbox = fx::summon_helper(cx.host, cx.dimension, "minecraft:interaction", self.at, hitbox);
        if let Some(id) = self.hitbox {
            strikes::watch(id);
        }
        look::puff(
            cx.host,
            cx.level,
            &Look::block(self.block).spread(0.6, 0.6, 0.6).speed(0.15).count(18),
            shape::up(self.at, 0.8),
            Tier::Show,
        );
        sound::play(cx.host, cx.level, "block.stone.place", shape::up(self.at, 0.8), 3.0, 0.6, Tier::Danger);
        sound::play(cx.host, cx.level, "entity.silverfish.ambient", shape::up(self.at, 0.8), 2.4, 0.75, Tier::Danger);
        self.voices.play(shape::up(self.at, 0.8), MERGE);
    }

    fn flush(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, flushed: bool) {
        if let Some(prop) = self.prop.take() {
            prop.remove(cx.host);
        }
        if let Some(id) = self.hitbox.take() {
            strikes::forget(id);
            fx::discard_helper(cx.host, id);
        }
        self.show_effect(cx.host);
        let at = shape::up(self.at, 0.8);
        look::puff(cx.host, cx.level, &Look::block(self.block).spread(0.7, 0.7, 0.7).speed(0.2).count(26), at, Tier::Show);
        look::puff(cx.host, cx.level, &Look::of(Pt::LargeSmoke).spread(0.6, 0.5, 0.6).count(12), at, Tier::Show);
        if flushed {
            Debris::burst(cx.host, cx.dimension, self.block, shape::up(self.at, 0.6), 9, 0.65, 0.32, rng);
            stage::play(
                cx.host,
                cx.dimension,
                Shockwave::new(self.at, 3.5, 8, Look::dust(super::aim::LOCKED, 1.4)).trail(Look::of(Pt::Poof)),
            );
            sound::play(cx.host, cx.level, "block.stone.break", at, 3.4, 0.6, Tier::Danger);
            sound::play(cx.host, cx.level, "item.mace.smash_ground", shape::up(self.at, 0.2), 2.6, 0.6, Tier::Danger);
            self.voices.play(at, FLUSH);
            self.stagger_left = (aim::value("stone_hide.stagger_seconds", 2.8, 0.5, 8.0) * 20.0).round() as i32;
            self.phase = Phase::Stagger;
        } else {
            sound::play(cx.host, cx.level, "block.stone.hit", at, 2.2, 0.8, Tier::Danger);
            sound::play(cx.host, cx.level, "entity.silverfish.ambient", at, 2.2, 1.05, Tier::Danger);
            self.voices.play(at, SLIP);
            self.stagger_left = 8;
            self.phase = Phase::Tail;
        }
    }
}

impl Attack for StoneHide {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        match self.phase {
            Phase::Merge => {
                if let Some(me) = cx.position() {
                    self.at = aim::ground(cx, me);
                }
                // The shiver before it sinks in: a ring closing on its body.
                let k = 1.0 - self.left as f64 / self.total.max(1) as f64;
                let pts = shape::ring(shape::up(self.at, 0.12), 3.2 * (1.0 - k) + 0.5, 20, self.left as f64 * 0.15);
                PALETTE.draw(cx, &pts, self.left);
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::block(self.block).spread(0.4, 0.5, 0.4).count(3),
                    shape::up(self.at, 0.7),
                    Tier::Ambient,
                );
                if self.left == PALETTE.lock && !self.locked {
                    self.locked = true;
                    sound::play(cx.host, cx.level, "block.stone.hit", shape::up(self.at, 0.6), 2.4, 0.7, Tier::Danger);
                }
                self.left -= 1;
                if self.left == 0 {
                    self.merge(cx);
                }
            }
            Phase::Hidden => {
                if self.hide_left <= 0 {
                    self.flush(cx, rng, false);
                } else {
                    self.hide_left -= 1;
                    // Slow tremor and grit: the block gives itself away to anyone watching.
                    if let Some(prop) = &mut self.prop {
                        if self.tick % 14 == 0 {
                            let jiggle = if (self.tick / 14) % 2 == 0 { [0.05, 0.0, 0.0] } else { [-0.05, 0.0, 0.0] };
                            prop.pose(cx.host, Pose::block_centred(CUBE).moved(jiggle), 3, Tier::Show);
                        }
                        if self.tick % 14 == 5 {
                            prop.pose(cx.host, Pose::block_centred(CUBE), 3, Tier::Show);
                        }
                    }
                    if self.tick % 4 == 0 {
                        let sx = (self.tick as f64 * 1.3).sin() * 0.6;
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::block(self.block).spread(0.35, 0.4, 0.35).count(2),
                            shape::up(self.at, 1.5),
                            Tier::Ambient,
                        );
                        let _ = sx;
                    }
                    if self.tick % 26 == 3 {
                        let pitch = 0.8 + ((self.tick as f64 * 0.7).sin().abs() * 0.3) as f32;
                        sound::play(cx.host, cx.level, "entity.silverfish.ambient", shape::up(self.at, 0.7), 1.4, pitch, Tier::Ambient);
                    }
                    // Break the block: each strike cracks it; the last one spills it out.
                    if let Some(id) = self.hitbox
                        && strikes::take(id)
                    {
                        self.hits_left -= 1;
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::block(self.block).spread(0.4, 0.4, 0.4).speed(0.2).count(12),
                            shape::up(self.at, 0.9),
                            Tier::Show,
                        );
                        sound::play(cx.host, cx.level, "block.stone.hit", shape::up(self.at, 0.9), 2.6, 0.75, Tier::Danger);
                        if let Some(prop) = &mut self.prop {
                            prop.pose(cx.host, Pose::block_centred(CUBE).moved([0.09, 0.0, 0.05]), 2, Tier::Show);
                        }
                        self.voices.play(shape::up(self.at, 0.9), CRACK);
                        if self.hits_left <= 0 {
                            self.flush(cx, rng, true);
                        }
                    } else if cx.living.health(&*cx.host).is_some_and(|h| h < self.hp_at_hide - 0.001) {
                        // Blasted out by area damage (or a swing that found it).
                        self.flush(cx, rng, true);
                    }
                }
            }
            Phase::Stagger => {
                // Dazed and exposed: the punish window.
                if self.tick % 4 == 0 {
                    let pts = shape::ring(shape::up(self.at, 1.2), 0.9, 6, self.tick as f64 * 0.25);
                    look::draw(cx.host, cx.level, &Look::of(Pt::Poof), &pts, Tier::Show);
                }
                self.stagger_left -= 1;
                if self.stagger_left <= 0 {
                    self.phase = Phase::Tail;
                    self.stagger_left = 2;
                }
            }
            Phase::Tail => {
                self.stagger_left -= 1;
                if self.stagger_left <= 0 {
                    self.voices.tick(cx.host, cx.level);
                    return Progress::Done;
                }
            }
        }
        self.voices.tick(cx.host, cx.level);
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(prop) = self.prop.take() {
            prop.remove(host);
        }
        if let Some(id) = self.hitbox.take() {
            strikes::forget(id);
            fx::discard_helper(host, id);
        }
        self.show_effect(host);
    }
}
