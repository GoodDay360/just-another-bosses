//! Pounce: she marks a circle on the ground under her prey and leaps onto it in an arc.
//!
//! The circle follows the mark until it locks (silk-white, then soul-green for the last nine
//! ticks), then she springs. Below half health a landing is followed at once by a second,
//! shorter hop onto where the prey has moved to — don't run back in early.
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
# She leaps onto the marked circle; below half health a second shorter hop follows.
range = 34.0
damage = 14.0
radius = 4.2
weight = 1.0
";

const CALL: Score = &[
    hit(0, "entity.spider.step", 0.5, 4.0),
    hit(0, "entity.spider.ambient", 0.55, 3.5),
    roll(4, "entity.spider.step", 0.5, 3.0, 4, 3, 0.1),
    hit(10, "entity.spider.hiss", 0.65, 3.5),
];
const SPRING: Score = &[
    hit(0, "entity.spider.hiss", 0.5, 5.0),
    hit(0, "entity.arrow.shoot", 0.6, 4.0),
    hit(1, "entity.spider.step", 0.55, 4.0),
];
const LAND: Score = &[
    hit(0, "item.mace.smash_ground", 0.6, 4.5),
    hit(0, "block.cobweb.place", 0.55, 4.0),
    hit(1, "entity.spider.ambient", 0.55, 4.0),
];

const LAND_BLAST: Blast = Blast {
    radius: 3.5,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:poof", 4), ("minecraft:cobweb", 2)],
    sound: "minecraft:item.mace.smash_ground",
};

enum Phase {
    Aim,
    Leap,
    Tail,
}

pub struct Pounce {
    center: P,
    radius: f64,
    damage: f32,
    range: f64,
    focus: Option<u32>,
    left: i32,
    total: i32,
    hops_left: u8,
    hop: u8,
    phase: Phase,
    leap_from: P,
    leap_left: i32,
    leap_total: i32,
    locked: bool,
    voices: Voices,
    tail: i32,
    tick: i32,
}

impl Pounce {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let range = aim::value("pounce.range", 34.0, 4.0, 64.0);
        let target = cx.aim_at(focus, range)?;
        let center = aim::ground(cx, target);
        let left = aim::windup(rng, 22, 8, 0.25) + PALETTE.lock;
        let mut voices = Voices::default();
        if let Some(eyes) = cx.eyes() {
            voices.play(eyes, CALL);
        }
        Some(Self {
            center,
            radius: aim::value("pounce.radius", 4.2, 1.5, 10.0),
            damage: aim::value("pounce.damage", 14.0, 0.0, 1000.0) as f32,
            range,
            focus,
            left,
            total: left,
            hops_left: if enraged { 2 } else { 1 },
            hop: 0,
            phase: Phase::Aim,
            leap_from: cx.position().unwrap_or(center),
            leap_left: 0,
            leap_total: 12,
            locked: false,
            voices,
            tail: 6,
            tick: 0,
        })
    }
}

impl Attack for Pounce {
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
                    let a = cx.position();
                    if let Some(me) = a {
                        look::puff(cx.host, cx.level, &Look::dust(aim::AIM, 1.1).spread(0.3, 0.1, 0.3).count(2), shape::up(me, 0.2), Tier::Ambient);
                    }
                }
                if self.left == PALETTE.lock && !self.locked {
                    self.locked = true;
                    sound::play(cx.host, cx.level, "entity.spider.hiss", self.center, 2.6, 1.15, Tier::Danger);
                }
                self.left -= 1;
                if self.left == 0 {
                    self.leap_from = cx.position().unwrap_or(self.center);
                    self.leap_left = 12;
                    self.leap_total = 12;
                    if let Some(eyes) = cx.eyes() {
                        let _ = eyes;
                    }
                    self.voices.play(self.leap_from, SPRING);
                    self.phase = Phase::Leap;
                }
            }
            Phase::Leap => {
                self.leap_left -= 1;
                let p = 1.0 - (self.leap_left.max(0) as f64 / self.leap_total as f64);
                let mut at = shape::lerp(self.leap_from, self.center, p);
                at[1] += (p * std::f64::consts::PI).sin() * 3.2;
                cx.entity.teleport_to(cx.host, at, None);
                if self.tick % 2 == 0 {
                    look::puff(cx.host, cx.level, &Look::dust(aim::AIM, 1.4).spread(0.3, 0.2, 0.3).count(4), at, Tier::Show);
                }
                if self.leap_left <= 0 {
                    cx.entity.teleport_to(cx.host, self.center, None);
                    let dmg = if self.hop == 0 { self.damage } else { self.damage * 0.8 };
                    let blow = Blow::new(dmg, Kind::Physical).push(0.6, 0.3);
                    strike::disc(cx, self.center, self.radius, 3.5, blow, 0.6, None);
                    impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(self.center, 0.8), &LAND_BLAST, Tier::Show);
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Shockwave::new(self.center, self.radius + 2.0, 8, Look::dust(aim::AIM, 1.4)).trail(Look::of(Pt::Poof)),
                    );
                    look::puff(cx.host, cx.level, &Look::dust(aim::AIM, 1.7).spread(0.8, 0.3, 0.8).speed(0.15).count(20), shape::up(self.center, 0.4), Tier::Show);
                    sound::play(cx.host, cx.level, "item.mace.smash_ground", shape::up(self.center, 0.3), 3.0, 0.65, Tier::Danger);
                    self.voices.play(self.center, LAND);
                    if self.hops_left > 1 {
                        self.hops_left -= 1;
                        self.hop += 1;
                        let _ = rng;
                        let target = cx.aim_at(self.focus, self.range);
                        if let Some(t) = target {
                            self.center = aim::ground(cx, t);
                        }
                        self.left = aim::windup(rng, 12, 5, 0.25) + PALETTE.lock;
                        self.total = self.left;
                        self.locked = false;
                        self.phase = Phase::Aim;
                    } else {
                        self.phase = Phase::Tail;
                    }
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
