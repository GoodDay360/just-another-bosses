//! Body Slam: the Slime leaps up and comes down on the marked circle.
//!
//! The circle tracks the mark until it locks, then the slam (Physical, blockable facing its
//! landing: a shield held up overhead or toward the shadow holds). A landed slam pops slime
//! morsels out around the crater — one, two below half health, and one more once it is big
//! (three Devour stacks). Players can grab them first; the Slime can eat them to grow.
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
use super::devour::{self, Devour};

pub const CONFIG: &str = "\
[body_slam]
# A leap and slam onto the marked circle; leaves slime morsels for the Slime to eat.
range = 30.0
damage = 16.0
radius = 5.4
weight = 1.0
";

const CALL: Score = &[
    hit(0, "entity.slime.squish", 0.6, 4.0),
    hit(0, "entity.slime.jump", 0.55, 3.5),
    roll(3, "entity.slime.squish", 0.7, 3.0, 4, 3, 0.08),
    hit(12, "item.goat_horn.sound.2", 0.55, 3.5),
];
const SPRING: Score = &[
    hit(0, "entity.slime.jump", 0.45, 5.0),
    hit(1, "entity.slime.attack", 0.6, 4.0),
];
const LAND: Score = &[
    hit(0, "block.slime_block.break", 0.5, 5.0),
    hit(0, "item.mace.smash_ground", 0.55, 4.5),
    hit(1, "entity.slime.squish", 0.5, 4.5),
    roll(2, "block.slime_block.fall", 0.6, 4.0, 4, 2, 0.06),
];

const SLAM_BLAST: Blast = Blast {
    radius: 4.8,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:item_slime", 5), ("minecraft:poof", 3)],
    sound: "minecraft:block.slime_block.break",
};

const LEAP: i32 = 12;

enum Phase {
    Aim,
    Leap,
    Tail,
}

pub struct BodySlam {
    devour: Devour,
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

impl BodySlam {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool, devour: Devour) -> Option<Self> {
        let range = aim::value("body_slam.range", 30.0, 4.0, 64.0);
        let target = cx.aim_at(focus, range)?;
        let center = aim::ground(cx, target);
        let left = aim::windup(rng, 18, 6, 0.25) + PALETTE.lock;
        let mut voices = Voices::default();
        if let Some(eyes) = cx.eyes() {
            voices.play(eyes, CALL);
        }
        let base = aim::value("body_slam.radius", 5.4, 2.0, 9.0);
        let base_damage = aim::value("body_slam.damage", 16.0, 0.0, 1000.0);
        let _ = enraged;
        Some(Self {
            radius: devour.widen(base),
            damage: (base_damage * devour.power()) as f32,
            devour,
            center,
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

impl Attack for BodySlam {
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
                if self.left % 3 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::dust(aim::AIM, 1.2).spread(self.radius * 0.4, 0.1, self.radius * 0.4).count(3),
                        shape::up(self.center, 0.15),
                        Tier::Ambient,
                    );
                }
                if self.left == PALETTE.lock && !self.locked {
                    self.locked = true;
                    sound::play(cx.host, cx.level, "entity.slime.attack", shape::up(self.center, 0.5), 2.8, 1.1, Tier::Danger);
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
                // The circle stays drawn (locked) until the slam.
                let pts = aim::circle_points(self.center, self.radius, 1, self.total.max(1));
                PALETTE.draw(cx, &pts, 1);
                self.leap_left -= 1;
                let p = 1.0 - self.leap_left.max(0) as f64 / LEAP as f64;
                let mut at = shape::lerp(self.leap_from, self.center, p);
                at[1] += (p * std::f64::consts::PI).sin() * 4.5;
                cx.entity.teleport_to(cx.host, at, None);
                if self.tick % 2 == 0 {
                    look::puff(cx.host, cx.level, &Look::of(Pt::ItemSlime).spread(0.3, 0.2, 0.3).count(4), at, Tier::Show);
                }
                if self.leap_left <= 0 {
                    cx.entity.teleport_to(cx.host, self.center, None);
                    let blow = Blow::new(self.damage, Kind::Physical).push(0.9, 0.4);
                    strike::disc(cx, self.center, self.radius, 3.2, blow, 0.55, None);
                    impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(self.center, 0.8), &SLAM_BLAST, Tier::Show);
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Shockwave::new(self.center, self.radius + 2.0, 10, Look::of(Pt::ItemSlime).count(2))
                            .trail(Look::dust(aim::AIM, 1.2)),
                    );
                    let ring = shape::ring(shape::up(self.center, 0.0), self.radius * 0.6, 8, 0.0);
                    Spikes::erupt(cx.host, cx.dimension, "minecraft:slime_block", &ring, 1.4, 0.7, 2, 14, 8, rng);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::ItemSlime).spread(self.radius * 0.5, 0.5, self.radius * 0.5).speed(0.1).count(20),
                        shape::up(self.center, 0.6),
                        Tier::Show,
                    );
                    sound::play(cx.host, cx.level, "block.slime_block.break", shape::up(self.center, 0.4), 3.4, 0.6, Tier::Danger);
                    sound::play(cx.host, cx.level, "item.mace.smash_ground", shape::up(self.center, 0.3), 2.8, 0.6, Tier::Danger);
                    self.voices.play(shape::up(self.center, 0.4), LAND);
                    // Slime morsels pop out around the crater.
                    let low = cx.health_fraction() <= 0.5;
                    let n = 1 + usize::from(low) + usize::from(self.devour.stacks() >= 3);
                    let ticks = (aim::value("devour.morsel_seconds", 12.0, 3.0, 60.0) * 20.0).round() as i32;
                    devour::scatter(cx, self.center, n, ticks, &self.devour, rng);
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
