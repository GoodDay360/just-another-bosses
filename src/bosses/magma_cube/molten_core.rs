//! Molten Core: the Cube's core swells and its heat bursts outward in a ring.
//!
//! The danger is the **annulus** drawn on the ground: from the inner ring out to the outer ring
//! (Soul; through armour, unblockable). Hugging its shell inside the inner ring, or standing
//! outside the outer ring, is safe. The whole ring locks in the last ticks.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Spikes};
use crate::common::cine::tell::Voices;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};

pub const CONFIG: &str = "\
[molten_core]
# A ring (annulus) of heat bursts out from its core; the inside and the outside are safe.
inner = 2.7
outer = 8.2
damage = 12.0
weight = 1.0
";

const CALL: Score = &[
    hit(0, "entity.magma_cube.hurt", 0.5, 4.5),
    hit(0, "block.lava.pop", 0.5, 4.0),
    roll(3, "block.fire.ambient", 0.5, 3.0, 5, 3, 0.08),
    hit(14, "item.goat_horn.sound.4", 0.55, 3.5),
];
const BURST: Score = &[
    hit(0, "entity.generic.explode", 0.6, 5.0),
    hit(0, "block.lava.pop", 0.5, 4.5),
    roll(2, "block.fire.ambient", 0.5, 4.0, 4, 2, 0.06),
];

const CORE_BLAST: Blast = Blast {
    radius: 5.0,
    centre: "minecraft:explosion_emitter",
    scatter: &[("minecraft:flame", 5), ("minecraft:lava", 2)],
    sound: "minecraft:entity.generic.explode",
};

pub struct MoltenCore {
    center: P,
    inner: f64,
    outer: f64,
    damage: f32,
    left: i32,
    locked: bool,
    voices: Voices,
    tail: i32,
    done: bool,
    tick: i32,
}

impl MoltenCore {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, enraged: bool) -> Option<Self> {
        let center = aim::ground(cx, cx.position()?);
        let left = aim::windup(rng, 22, 6, 0.15) + PALETTE.lock;
        let mut voices = Voices::default();
        voices.play(shape::up(center, 0.5), CALL);
        let bump = if enraged { 0.6 } else { 0.0 };
        Some(Self {
            center,
            inner: aim::value("molten_core.inner", 2.7, 1.0, 5.0),
            outer: aim::value("molten_core.outer", 8.2, 3.0, 10.0) + bump,
            damage: aim::value("molten_core.damage", 12.0, 0.0, 1000.0) as f32,
            left,
            locked: false,
            voices,
            tail: 4,
            done: false,
            tick: 0,
        })
    }

    fn rings(&self, left: i32) -> Vec<P> {
        let c = shape::up(self.center, 0.12);
        let mut pts = shape::ring(c, self.outer, 40, left as f64 * 0.05);
        pts.extend(shape::ring(c, self.inner, 24, -left as f64 * 0.08));
        // Its core: a small pulsing ring in the middle.
        pts.extend(shape::ring(c, 0.7 + 0.3 * ((self.tick as f64) * 0.3).sin(), 10, 0.0));
        pts
    }
}

impl Attack for MoltenCore {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        if self.done {
            self.tail -= 1;
            self.voices.tick(cx.host, cx.level);
            if self.tail <= 0 {
                return Progress::Done;
            }
            return Progress::Running;
        }
        if let Some(me) = cx.position() {
            self.center = aim::ground(cx, me);
        }
        let left = self.left.max(1);
        let pts = self.rings(left);
        PALETTE.draw(cx, &pts, self.left);
        if self.tick % 3 == 0 {
            let mid = (self.inner + self.outer) * 0.5;
            let ring = shape::ring(shape::up(self.center, 0.15), mid, 24, self.tick as f64 * 0.15);
            look::draw(cx.host, cx.level, &Look::dust(aim::LOCKED, 1.2), &ring, Tier::Ambient);
        }
        if self.left == PALETTE.lock && !self.locked {
            self.locked = true;
            sound::play(cx.host, cx.level, "block.lava.pop", shape::up(self.center, 0.6), 3.0, 0.7, Tier::Danger);
        }
        self.left -= 1;
        if self.left <= 0 {
            self.done = true;
            self.tail = 4;
            let blow = Blow::new(self.damage, Kind::Soul).push(0.8, 0.3);
            for (entity, at) in aim::near(cx, self.center, self.outer) {
                let d = shape::flat_distance(at, self.center);
                if d >= self.inner && d <= self.outer {
                    strike::land(cx, entity, self.center, blow, None);
                }
            }
            // The band bursts: flame rings along both edges and between.
            let c = shape::up(self.center, 0.2);
            for k in 0..4 {
                let r = self.inner + (self.outer - self.inner) * k as f64 / 3.0;
                let ring = shape::ring(c, r, 30, k as f64 * 0.3);
                look::draw(cx.host, cx.level, &Look::of(Pt::Flame), &ring, Tier::Show);
            }
            let band = shape::ring(shape::up(self.center, 0.1), (self.inner + self.outer) * 0.5, 30, 0.0);
            look::draw(cx.host, cx.level, &Look::dust(aim::LOCKED, 2.0), &band, Tier::Show);
            let edge = shape::ring(shape::up(self.center, 0.0), self.outer * 0.92, 9, 0.0);
            Spikes::erupt(cx.host, cx.dimension, "minecraft:magma_block", &edge, 2.0, 0.7, 2, 16, 9, rng);
            stage::play(
                cx.host,
                cx.dimension,
                Shockwave::new(self.center, self.outer + 1.5, 11, Look::of(Pt::Flame).count(2)).trail(Look::of(Pt::Lava)),
            );
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(self.center, 0.7), &CORE_BLAST, Tier::Show);
            sound::play(cx.host, cx.level, "entity.generic.explode", shape::up(self.center, 0.5), 3.4, 0.6, Tier::Danger);
            sound::play(cx.host, cx.level, "block.lava.pop", shape::up(self.center, 0.5), 3.0, 0.55, Tier::Danger);
            self.voices.play(shape::up(self.center, 0.5), BURST);
        }
        self.voices.tick(cx.host, cx.level);
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
