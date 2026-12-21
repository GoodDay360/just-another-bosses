//! Powder Roll: the Guardian curls into a rolling snowball and bowls down a marked lane.
//!
//! The lane is cover-limited and locks in the last ticks; then it rolls from end to end (the
//! lane is Physical, blockable facing where it started), and smashes up in a burst at the far
//! end (Physical, blockable facing the crash).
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
[powder_roll]
# A cover-limited lane the Guardian rolls down, crashing in a burst at the far end.
range = 26.0
length = 12.0
damage = 8.0
crash_damage = 8.0
crash_radius = 3.0
width = 2.6
weight = 1.0
";

const CALL: Score = &[
    hit(0, "block.snow.break", 0.55, 4.0),
    hit(0, "entity.snowball.throw", 0.5, 3.5),
    roll(3, "block.powder_snow.place", 0.55, 3.0, 5, 3, 0.09),
    hit(12, "item.goat_horn.sound.0", 0.55, 3.5),
];
const RUN: Score = &[
    hit(0, "entity.snow_golem.ambient", 0.5, 4.5),
    roll(0, "block.snow.break", 0.6, 4.0, 5, 1, 0.08),
    roll(1, "block.powder_snow.step", 0.7, 3.5, 4, 2, 0.05),
];
const CRASH: Score = &[
    hit(0, "item.mace.smash_ground", 0.55, 5.0),
    hit(0, "block.snow.break", 0.55, 4.5),
    hit(1, "entity.generic.explode", 0.7, 4.0),
];

const CRASH_BLAST: Blast = Blast {
    radius: 3.4,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:snowflake", 5), ("minecraft:poof", 3)],
    sound: "minecraft:item.mace.smash_ground",
};

const SPEED: f64 = 1.7;

enum Phase {
    Aim,
    Roll,
    Tail,
}

pub struct PowderRoll {
    from: P,
    dir: [f64; 2],
    length: f64,
    half: f64,
    damage: f32,
    crash_damage: f32,
    crash_radius: f64,
    max_len: f64,
    range: f64,
    focus: Option<u32>,
    left: i32,
    phase: Phase,
    head: f64,
    struck: Vec<u32>,
    locked: bool,
    voices: Voices,
    tail: i32,
    tick: i32,
}

impl PowderRoll {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, _enraged: bool) -> Option<Self> {
        let range = aim::value("powder_roll.range", 26.0, 4.0, 64.0);
        let target = cx.aim_at(focus, range)?;
        let from = aim::ground(cx, cx.position()?);
        let dir = shape::flat_dir(from, target);
        let max_len = aim::value("powder_roll.length", 12.0, 4.0, 22.0);
        let length = aim::lane_cover(cx, from, dir, max_len, 2.0).max(3.0);
        let left = aim::windup(rng, 20, 6, 0.2) + PALETTE.lock;
        let mut voices = Voices::default();
        if let Some(eyes) = cx.eyes() {
            voices.play(eyes, CALL);
        }
        Some(Self {
            from,
            dir,
            length,
            half: aim::value("powder_roll.width", 2.6, 1.0, 5.0) * 0.5,
            damage: aim::value("powder_roll.damage", 8.0, 0.0, 1000.0) as f32,
            crash_damage: aim::value("powder_roll.crash_damage", 8.0, 0.0, 1000.0) as f32,
            crash_radius: aim::value("powder_roll.crash_radius", 3.0, 1.2, 6.0),
            max_len,
            range,
            focus,
            left,
            phase: Phase::Aim,
            head: 0.0,
            struck: Vec::new(),
            locked: false,
            voices,
            tail: 8,
            tick: 0,
        })
    }
}

impl Attack for PowderRoll {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        match self.phase {
            Phase::Aim => {
                if self.left > PALETTE.lock
                    && let Some(target) = cx.aim_at(self.focus, self.range)
                {
                    if let Some(me) = cx.position() {
                        self.from = aim::ground(cx, me);
                    }
                    self.dir = shape::flat_dir(self.from, target);
                    self.length = aim::lane_cover(cx, self.from, self.dir, self.max_len, 2.0).max(3.0);
                }
                let pts = aim::lane_points(self.from, self.dir, self.length, self.half);
                PALETTE.draw(cx, &pts, self.left);
                if self.left == PALETTE.lock && !self.locked {
                    self.locked = true;
                    sound::play(cx.host, cx.level, "entity.snow_golem.ambient", shape::up(self.from, 0.8), 2.8, 1.1, Tier::Danger);
                }
                self.left -= 1;
                if self.left == 0 {
                    self.phase = Phase::Roll;
                    self.head = 0.0;
                    self.voices.play(shape::up(self.from, 0.6), RUN);
                }
            }
            Phase::Roll => {
                let prev = self.head;
                self.head = (self.head + SPEED).min(self.length);
                let seg_from = shape::ahead(self.from, self.dir, prev);
                let seg_to = shape::ahead(self.from, self.dir, self.head);
                let mid = shape::lerp(seg_from, seg_to, 0.5);
                let blow = Blow::new(self.damage, Kind::Physical).push(1.0, 0.3);
                for (entity, at) in aim::near(cx, mid, (self.head - prev) * 0.5 + self.half + 1.2) {
                    if self.struck.contains(&entity.id()) {
                        continue;
                    }
                    let dx = at[0] - self.from[0];
                    let dz = at[2] - self.from[2];
                    let along = dx * self.dir[0] + dz * self.dir[1];
                    let across = (dz * self.dir[0] - dx * self.dir[1]).abs();
                    if across <= self.half
                        && along >= prev - 0.15
                        && along <= self.head + 0.15
                        && at[1] >= self.from[1] - 1.0
                        && at[1] <= self.from[1] + 3.0
                    {
                        self.struck.push(entity.id());
                        strike::land(cx, entity, self.from, blow, None);
                    }
                }
                let pos = shape::ahead(self.from, self.dir, self.head);
                cx.entity.teleport_to(cx.host, pos, None);
                if self.tick % 2 == 0 {
                    look::puff(cx.host, cx.level, &Look::of(Pt::Snowflake).spread(0.4, 0.25, 0.4).count(6), shape::up(pos, 0.5), Tier::Show);
                    look::puff(cx.host, cx.level, &Look::of(Pt::Poof).spread(0.3, 0.2, 0.3).count(3), shape::up(pos, 0.2), Tier::Ambient);
                }
                if self.head >= self.length {
                    let end = aim::ground(cx, shape::ahead(self.from, self.dir, self.length));
                    let blow = Blow::new(self.crash_damage, Kind::Physical).push(0.8, 0.3);
                    strike::disc(cx, end, self.crash_radius, 3.0, blow, 0.6, None);
                    impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(end, 0.6), &CRASH_BLAST, Tier::Show);
                    stage::play(cx.host, cx.dimension, Shockwave::new(end, self.crash_radius + 2.0, 9, Look::of(Pt::Snowflake).count(2)).trail(Look::of(Pt::Poof)));
                    let ring = shape::ring(shape::up(end, 0.0), self.crash_radius * 0.6, 7, 0.0);
                    Spikes::erupt(cx.host, cx.dimension, "minecraft:snow_block", &ring, 1.5, 0.6, 2, 12, 8, rng);
                    sound::play(cx.host, cx.level, "item.mace.smash_ground", shape::up(end, 0.4), 3.2, 0.65, Tier::Danger);
                    sound::play(cx.host, cx.level, "block.snow.break", shape::up(end, 0.4), 3.0, 0.65, Tier::Danger);
                    self.voices.play(shape::up(end, 0.4), CRASH);
                    self.phase = Phase::Tail;
                    self.tail = 8;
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
