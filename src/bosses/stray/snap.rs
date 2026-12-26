//! Glacial Snap: below half health, anyone who hugs the archer gets a ring of ice spikes
//! bursting out of the ground around it.
//!
//! A short, fast wind-up and a hard shove outward: it buys the archer room and gives a melee
//! player a clear reason to respect the opening after its big shots.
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
use super::cold::{self, Queue};

pub const CONFIG: &str = "\
[snap]
# Below half health: a ring of ice bursts out around the archer, shoving away what stands there.
radius = 8.0
damage = 10.0
";

const CALL: Score = &[
    hit(0, "entity.stray.hurt", 0.55, 4.0),
    hit(0, "block.snow.place", 0.5, 3.5),
    roll(3, "block.glass.place", 0.5, 3.0, 4, 3, 0.12),
    hit(10, "item.goat_horn.sound.6", 0.55, 3.5),
];
const BURST: Score = &[
    hit(0, "block.glass.break", 0.5, 5.0),
    hit(0, "entity.generic.explode", 0.65, 4.0),
    roll(1, "block.snow.break", 0.5, 4.0, 5, 2, 0.08),
];

const SNAP_BLAST: Blast = Blast {
    radius: 4.0,
    centre: "minecraft:explosion_emitter",
    scatter: &[("minecraft:snowflake", 4), ("minecraft:large_smoke", 2)],
    sound: "minecraft:block.glass.break",
};

pub struct GlacialSnap {
    center: P,
    left: i32,
    total: i32,
    locked: bool,
    radius: f64,
    damage: f32,
    voices: Voices,
    queue: Queue,
    done: bool,
    after: i32,
}

impl GlacialSnap {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, queue: Queue) -> Option<Self> {
        let center = aim::ground(cx, cx.position()?);
        let radius = aim::value("snap.radius", 8.0, 2.0, 12.0);
        let mut voices = Voices::default();
        voices.play(center, CALL);
        let left = aim::windup(rng, 13, 5, 0.25) + PALETTE.lock;
        Some(Self {
            center,
            left,
            total: left,
            locked: false,
            radius,
            damage: aim::value("snap.damage", 10.0, 0.0, 1000.0) as f32,
            voices,
            queue,
            done: false,
            after: 0,
        })
    }
}

impl Attack for GlacialSnap {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        if !self.done {
            if self.left > 0 {
                if let Some(at) = cx.position() {
                    self.center = aim::ground(cx, at);
                }
                let pts = shape::ring(shape::up(self.center, 0.16), self.radius, 30, self.left as f64 * 0.12);
                let inner = shape::ring(shape::up(self.center, 0.16), self.radius * (1.0 - self.left as f64 / self.total.max(1) as f64), 12, 0.0);
                PALETTE.draw(cx, &pts, self.left);
                if self.left > 1 {
                    PALETTE.draw(cx, &inner, self.left);
                }
                if self.left == PALETTE.lock && !self.locked {
                    self.locked = true;
                    sound::play(cx.host, cx.level, "block.glass.place", shape::up(self.center, 0.5), 2.6, 1.7, Tier::Danger);
                }
                self.left -= 1;
                if self.left == 0 {
                    self.done = true;
                    let blow = Blow::new(self.damage, Kind::Physical).push(1.6, 0.55);
                    for entity in strike::disc(cx, self.center, self.radius, 3.5, blow, 0.6, None) {
                        cold::chill(&self.queue, entity.id(), 1);
                    }
                    let ring = shape::ring(shape::up(self.center, 0.0), self.radius * 0.72, 10, 0.0);
                    Spikes::erupt(cx.host, cx.dimension, "minecraft:packed_ice", &ring, 2.4, 0.7, 2, 16, 9, rng);
                    stage::play(cx.host, cx.dimension, Shockwave::new(self.center, self.radius + 2.5, 10, Look::of(Pt::Snowflake).count(2)).trail(Look::dust(aim::AIM, 1.3)));
                    impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(self.center, 1.0), &SNAP_BLAST, Tier::Show);
                    look::puff(cx.host, cx.level, &Look::dust(aim::LOCKED, 2.0).spread(self.radius * 0.5, 1.0, self.radius * 0.5).count(30), shape::up(self.center, 1.0), Tier::Show);
                    self.voices.play(self.center, BURST);
                    self.after = 6;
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
