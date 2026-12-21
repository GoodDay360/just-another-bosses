//! Bounce: the Molten Cube springs up and comes down on the marked circle.
//!
//! The circle tracks the mark until it locks, then the landing (Physical; a shield facing the
//! shadow or raised overhead stops it). **The landing cracks its shell and cools it**: for a
//! few seconds it is crusted and takes full damage (its Crust & Core window).
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Debris, Shockwave, Spikes};
use crate::common::cine::tell::Voices;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};
use super::presence::crust_ticks;
use super::state;

pub const CONFIG: &str = "\
[bounce]
# A leap and slam onto the marked circle; the landing cools its shell (the Crust & Core window).
range = 30.0
damage = 12.0
radius = 4.6
weight = 1.0
";

const CALL: Score = &[
    hit(0, "entity.magma_cube.squish", 0.55, 4.0),
    hit(0, "entity.magma_cube.jump", 0.55, 3.5),
    roll(3, "block.lava.pop", 0.65, 3.0, 4, 3, 0.08),
    hit(12, "item.goat_horn.sound.2", 0.55, 3.5),
];
const SPRING: Score = &[
    hit(0, "entity.magma_cube.jump", 0.45, 5.0),
    hit(1, "entity.magma_cube.squish", 0.5, 4.5),
];
const LAND: Score = &[
    hit(0, "item.mace.smash_ground", 0.55, 5.0),
    hit(0, "entity.magma_cube.squish", 0.55, 4.5),
    hit(1, "block.magma_block.break", 0.6, 4.0),
    roll(2, "block.lava.pop", 0.65, 4.0, 3, 2, 0.06),
];

const SLAM_BLAST: Blast = Blast {
    radius: 4.2,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:flame", 4), ("minecraft:lava", 2), ("minecraft:large_smoke", 2)],
    sound: "minecraft:item.mace.smash_ground",
};

const LEAP: i32 = 12;

enum Phase {
    Aim,
    Leap,
    Tail,
}

pub struct Bounce {
    center: P,
    radius: f64,
    damage: f32,
    range: f64,
    focus: Option<u32>,
    left: i32,
    total: i32,
    phase: Phase,
    leap_from: P,
    leap_left: i32,
    locked: bool,
    voices: Voices,
    tail: i32,
    tick: i32,
}

impl Bounce {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let range = aim::value("bounce.range", 30.0, 4.0, 64.0);
        let target = cx.aim_at(focus, range)?;
        let center = aim::ground(cx, target);
        let left = aim::windup(rng, 20, 7, 0.25) + PALETTE.lock;
        let mut voices = Voices::default();
        if let Some(eyes) = cx.eyes() {
            voices.play(eyes, CALL);
        }
        let radius = aim::value("bounce.radius", 4.6, 2.0, 9.0) + if enraged { 0.4 } else { 0.0 };
        Some(Self {
            center,
            radius,
            damage: aim::value("bounce.damage", 12.0, 0.0, 1000.0) as f32,
            range,
            focus,
            left,
            total: left,
            phase: Phase::Aim,
            leap_from: cx.position().unwrap_or(center),
            leap_left: 0,
            locked: false,
            voices,
            tail: 6,
            tick: 0,
        })
    }
}

impl Attack for Bounce {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        match self.phase {
            Phase::Aim => {
                if self.left > PALETTE.lock
                    && let Some(target) = cx.aim_at(self.focus, self.range)
                {
                    self.center = aim::ground(cx, target);
                }
                let pts = aim::circle_points(self.center, self.radius, self.left, self.total);
                PALETTE.draw(cx, &pts, self.left);
                if self.left == PALETTE.lock && !self.locked {
                    self.locked = true;
                    sound::play(cx.host, cx.level, "entity.magma_cube.squish", shape::up(self.center, 0.5), 2.8, 1.05, Tier::Danger);
                }
                self.left -= 1;
                if self.left == 0 {
                    self.leap_from = cx.position().unwrap_or(self.center);
                    self.leap_left = LEAP;
                    self.phase = Phase::Leap;
                    self.voices.play(shape::up(self.center, 0.5), SPRING);
                }
            }
            Phase::Leap => {
                let pts = aim::circle_points(self.center, self.radius, 1, self.total.max(1));
                PALETTE.draw(cx, &pts, 1);
                self.leap_left -= 1;
                let p = 1.0 - self.leap_left.max(0) as f64 / LEAP as f64;
                let mut at = shape::lerp(self.leap_from, self.center, p);
                at[1] += (p * std::f64::consts::PI).sin() * 4.5;
                cx.entity.teleport_to(cx.host, at, None);
                if self.tick % 2 == 0 {
                    look::puff(cx.host, cx.level, &Look::of(Pt::Flame).spread(0.3, 0.2, 0.3).count(4), at, Tier::Show);
                }
                if self.leap_left <= 0 {
                    cx.entity.teleport_to(cx.host, self.center, None);
                    let blow = Blow::new(self.damage, Kind::Physical).push(0.9, 0.4);
                    strike::disc(cx, self.center, self.radius, 3.2, blow, 0.55, None);
                    impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(self.center, 0.8), &SLAM_BLAST, Tier::Show);
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Shockwave::new(self.center, self.radius + 2.0, 10, Look::of(Pt::Flame).count(2)).trail(Look::of(Pt::Lava)),
                    );
                    let ring = shape::ring(shape::up(self.center, 0.0), self.radius * 0.6, 8, 0.0);
                    Spikes::erupt(cx.host, cx.dimension, "minecraft:magma_block", &ring, 1.5, 0.7, 2, 14, 8, rng);
                    Debris::burst(cx.host, cx.dimension, "minecraft:magma_block", shape::up(self.center, 0.4), 6, 0.55, 0.28, rng);
                    sound::play(cx.host, cx.level, "item.mace.smash_ground", shape::up(self.center, 0.4), 3.4, 0.6, Tier::Danger);
                    sound::play(cx.host, cx.level, "entity.magma_cube.squish", shape::up(self.center, 0.4), 3.0, 0.6, Tier::Danger);
                    self.voices.play(shape::up(self.center, 0.4), LAND);
                    // The landing cools its shell: Crust & Core opens.
                    state::cool(cx, crust_ticks());
                    self.phase = Phase::Tail;
                    self.tail = 6;
                }
            }
            Phase::Tail => {
                self.tail -= 1;
                if self.tail <= 0 {
                    return Progress::Done;
                }
            }
        }
        self.voices.tick(cx.host, cx.level);
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
