//! Gnaw: a close-range frenzy of three quick bites all around the Nest.
//!
//! Each bite is a fast ring around it, marked on the ground in the last ticks: bite, step out
//! of reach, or hold a shield to her. The first bite is the cheapest to escape; the third is
//! the heaviest.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::tell::{Palette, Voices};
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, AIM, LOCKED};

pub const CONFIG: &str = "\
[gnaw]
# Three quick bites all around the Nest; get out of its ring.
radius = 4.2
damage = 9.0
bits = 3
weight = 0.9
";

/// The bites are quick, so the ring locks only 4 ticks before each snap.
const FAST: Palette = Palette::new(Look::dust(AIM, 1.5), Look::dust(LOCKED, 1.9), 4);

const CALL: Score = &[
    hit(0, "entity.silverfish.ambient", 0.5, 4.0),
    hit(0, "entity.silverfish.step", 0.7, 3.0),
    roll(3, "entity.silverfish.ambient", 0.7, 3.0, 3, 3, 0.1),
    hit(10, "entity.player.attack.sweep", 0.8, 3.0),
];
const BITE: Score = &[
    hit(0, "entity.silverfish.hurt", 0.65, 4.0),
    hit(0, "block.stone.hit", 0.8, 3.0),
    hit(1, "entity.player.attack.strong", 0.9, 3.5),
];

const GNAW_BLAST: Blast = Blast {
    radius: 2.2,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:poof", 4), ("minecraft:crit", 2)],
    sound: "minecraft:entity.silverfish.hurt",
};

enum Phase {
    Windup,
    Tail,
}

pub struct Gnaw {
    center: P,
    radius: f64,
    damage: f32,
    left: i32,
    total: i32,
    bits_left: u8,
    phase: Phase,
    locked: bool,
    voices: Voices,
    tail: i32,
}

impl Gnaw {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, enraged: bool) -> Option<Self> {
        let center = aim::ground(cx, cx.position()?);
        let bits = aim::value("gnaw.bits", 3.0, 1.0, 6.0) as u8;
        let left = aim::windup(rng, 7, 3, 0.2) + FAST.lock;
        let mut voices = Voices::default();
        voices.play(shape::up(center, 0.5), CALL);
        let _ = enraged;
        Some(Self {
            center,
            radius: aim::value("gnaw.radius", 4.2, 1.5, 8.0),
            damage: aim::value("gnaw.damage", 9.0, 0.0, 1000.0) as f32,
            left,
            total: left,
            bits_left: bits.max(1),
            phase: Phase::Windup,
            locked: false,
            voices,
            tail: 4,
        })
    }
}

impl Attack for Gnaw {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        match self.phase {
            Phase::Windup => {
                if let Some(me) = cx.position() {
                    self.center = aim::ground(cx, me);
                }
                let pts = aim::circle_points(self.center, self.radius, self.left, self.total);
                FAST.draw(cx, &pts, self.left);
                if self.left == FAST.lock && !self.locked {
                    self.locked = true;
                    sound::play(cx.host, cx.level, "entity.silverfish.ambient", shape::up(self.center, 0.4), 2.6, 1.25, Tier::Danger);
                }
                self.left -= 1;
                if self.left == 0 {
                    let blow = Blow::new(self.damage, Kind::Physical).push(0.4, 0.15);
                    strike::disc(cx, self.center, self.radius, 3.0, blow, 0.7, None);
                    impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(self.center, 0.4), &GNAW_BLAST, Tier::Show);
                    look::puff(cx.host, cx.level, &Look::dust(LOCKED, 1.5).spread(self.radius * 0.5, 0.2, self.radius * 0.5).count(14), shape::up(self.center, 0.4), Tier::Show);
                    self.voices.play(shape::up(self.center, 0.4), BITE);
                    self.bits_left -= 1;
                    if self.bits_left == 0 {
                        self.phase = Phase::Tail;
                        self.tail = 4;
                    } else {
                        self.left = aim::windup(rng, 5, 2, 0.2) + FAST.lock;
                        self.total = self.left;
                        self.locked = false;
                    }
                }
            }
            Phase::Tail => {
                self.tail -= 1;
                if self.tail <= 0 {
                    self.voices.tick(cx.host, cx.level);
                    return Progress::Done;
                }
            }
        }
        self.voices.tick(cx.host, cx.level);
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
