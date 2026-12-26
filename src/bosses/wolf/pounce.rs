//! Pounce: the Alpha springs in a long arc OVER her prey, landing past them on a marked circle.
//!
//! The danger is the flight lane she crosses (a strip from her spot to the landing) and the
//! landing circle itself; the circle sits a few blocks beyond the mark, so backpedalling into
//! it is a mistake. Both are drawn exactly where they hurt, lock in the last ticks, then she
//! leaps; a shield facing her or the landing blocks it (Physical).
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave};
use crate::common::cine::tell::Voices;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};

pub const CONFIG: &str = "\
[pounce]
# A leap over the mark to a landing circle beyond it; the flight lane and the landing both hurt.
range = 30.0
over = 5.0
lane_damage = 12.0
land_damage = 16.0
radius = 3.6
weight = 1.1
";

const CALL: Score = &[
    hit(0, "entity.wolf.growl", 0.6, 4.0),
    hit(0, "entity.wolf.step", 0.55, 3.5),
    roll(3, "entity.wolf.pant", 0.85, 3.0, 4, 3, 0.08),
    hit(10, "entity.wolf.howl", 0.7, 3.5),
];
const SPRING: Score = &[
    hit(0, "entity.wolf.growl", 0.5, 5.0),
    hit(0, "entity.wolf.attack", 0.6, 4.0),
    hit(1, "entity.wolf.step", 0.5, 4.0),
];
const LAND: Score = &[
    hit(0, "item.mace.smash_ground", 0.6, 4.5),
    hit(0, "entity.wolf.growl", 0.55, 4.0),
    hit(1, "block.snow.break", 0.6, 4.0),
];

const LAND_BLAST: Blast = Blast {
    radius: 3.2,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:poof", 4), ("minecraft:crit", 2)],
    sound: "minecraft:item.mace.smash_ground",
};

const LANE_HALF: f64 = 1.5;
const LEAP: i32 = 10;

enum Phase {
    Aim,
    Leap,
    Tail,
}

pub struct Pounce {
    from: P,
    dir: [f64; 2],
    length: f64,
    landing: P,
    over: f64,
    range: f64,
    radius: f64,
    lane_damage: f32,
    land_damage: f32,
    focus: Option<u32>,
    left: i32,
    total: i32,
    phase: Phase,
    leap_left: i32,
    leap_from: P,
    locked: bool,
    voices: Voices,
    tail: i32,
    tick: i32,
}

impl Pounce {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>) -> Option<Self> {
        let range = aim::value("pounce.range", 30.0, 4.0, 64.0);
        let target = cx.aim_at(focus, range)?;
        let from = aim::ground(cx, cx.position()?);
        let dir = shape::flat_dir(from, target);
        let over = aim::value("pounce.over", 5.0, 2.0, 9.0);
        let landing = landing(cx, from, dir, target, over);
        let length = shape::flat_distance(from, landing);
        let left = aim::windup(rng, 16, 6, 0.25) + PALETTE.lock;
        let mut voices = Voices::default();
        if let Some(eyes) = cx.eyes() {
            voices.play(eyes, CALL);
        }
        Some(Self {
            from,
            dir,
            length,
            landing,
            over,
            range,
            radius: aim::value("pounce.radius", 3.6, 1.2, 6.0),
            lane_damage: aim::value("pounce.lane_damage", 12.0, 0.0, 1000.0) as f32,
            land_damage: aim::value("pounce.land_damage", 16.0, 0.0, 1000.0) as f32,
            focus,
            left,
            total: left,
            phase: Phase::Aim,
            leap_left: 0,
            leap_from: from,
            locked: false,
            voices,
            tail: 6,
            tick: 0,
        })
    }

    fn telegraph(&self, cx: &mut Ctx<'_>, left: i32) {
        let pts = aim::lane_points(self.from, self.dir, self.length, LANE_HALF);
        PALETTE.draw(cx, &pts, left);
        let circle = aim::circle_points(self.landing, self.radius, left.max(1), self.total.max(1));
        PALETTE.draw(cx, &circle, left);
    }
}

/// Where she lands: `over` blocks past the mark along the same line, grounded.
fn landing(cx: &Ctx<'_>, from: P, dir: [f64; 2], target: P, over: f64) -> P {
    let d = shape::flat_distance(from, target) + over;
    let flat = shape::ahead(from, dir, d);
    cx.ground_below([flat[0], flat[1] + 2.0, flat[2]], 4.0, 8.0).unwrap_or(flat)
}

impl Attack for Pounce {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        match self.phase {
            Phase::Aim => {
                if self.left > PALETTE.lock
                    && let Some(target) = cx.aim_at(self.focus, self.range)
                {
                    if let Some(at) = cx.position() {
                        self.from = aim::ground(cx, at);
                        self.dir = shape::flat_dir(self.from, target);
                        let d = shape::flat_distance(self.from, target) + self.over;
                        let flat = shape::ahead(self.from, self.dir, d);
                        self.landing = cx
                            .ground_below([flat[0], flat[1] + 2.0, flat[2]], 4.0, 8.0)
                            .unwrap_or(flat);
                        self.length = shape::flat_distance(self.from, self.landing);
                    }
                }
                self.telegraph(cx, self.left);
                if self.left == PALETTE.lock && !self.locked {
                    self.locked = true;
                    sound::play(cx.host, cx.level, "entity.wolf.growl", shape::up(self.landing, 0.6), 2.6, 1.15, Tier::Danger);
                }
                self.left -= 1;
                if self.left == 0 {
                    self.leap_from = cx.position().unwrap_or(self.from);
                    self.leap_left = LEAP;
                    self.phase = Phase::Leap;
                    self.voices.play(shape::up(self.from, 0.6), SPRING);
                }
            }
            Phase::Leap => {
                // The lane and circle stay drawn (locked) until she lands.
                self.telegraph(cx, 1);
                self.leap_left -= 1;
                let p = 1.0 - self.leap_left.max(0) as f64 / LEAP as f64;
                let mut at = shape::lerp(self.leap_from, self.landing, p);
                at[1] += (p * std::f64::consts::PI).sin() * 3.0;
                cx.entity.teleport_to(cx.host, at, None);
                if self.tick % 2 == 0 {
                    look::puff(cx.host, cx.level, &Look::dust(aim::LOCKED, 1.4).spread(0.25, 0.2, 0.25).count(5), at, Tier::Show);
                }
                if self.leap_left <= 0 {
                    cx.entity.teleport_to(cx.host, self.landing, None);
                    // The flight lane then the landing circle.
                    let lane_blow = Blow::new(self.lane_damage, Kind::Physical).push(0.5, 0.2);
                    let struck = strike::lane(cx, self.from, self.dir, self.length, LANE_HALF, 2.6, lane_blow, None);
                    let land_blow = Blow::new(self.land_damage, Kind::Physical).push(0.8, 0.35);
                    let landed = strike::disc(cx, self.landing, self.radius, 3.0, land_blow, 0.6, None);
                    let _ = (&struck, &landed);
                    impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(self.landing, 0.6), &LAND_BLAST, Tier::Show);
                    stage::play(cx.host, cx.dimension, Shockwave::new(self.landing, self.radius + 2.0, 8, Look::dust(aim::LOCKED, 1.4)).trail(Look::of(Pt::Poof)));
                    look::puff(cx.host, cx.level, &Look::dust(aim::AIM, 1.6).spread(0.8, 0.3, 0.8).speed(0.15).count(18), shape::up(self.landing, 0.4), Tier::Show);
                    sound::play(cx.host, cx.level, "item.mace.smash_ground", shape::up(self.landing, 0.3), 3.0, 0.65, Tier::Danger);
                    self.voices.play(shape::up(self.landing, 0.4), LAND);
                    let _ = rng;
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
