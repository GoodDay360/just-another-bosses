//! Frenzy Run: below half health the Alpha tears straight down a marked lane.
//!
//! The lane is cut short by solid cover and locks in the last ticks; then she runs it from her
//! end to the far end in a few ticks, her body the danger (Physical; a shield facing where she
//! started stops it). Step off the lane — or hold a shield to her — before she comes.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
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
[frenzy]
# Below half health: a long lane that she runs down, her body the danger.
range = 30.0
length = 18.0
damage = 11.0
width = 1.8
weight = 1.0
";

const CALL: Score = &[
    hit(0, "entity.wolf.growl", 0.5, 4.0),
    roll(0, "entity.wolf.step", 0.55, 3.5, 4, 2, 0.1),
    hit(6, "entity.wolf.attack", 0.85, 3.5),
    hit(12, "entity.wolf.growl", 0.75, 4.0),
];
const RUN: Score = &[
    hit(0, "entity.wolf.growl", 0.5, 5.0),
    roll(0, "entity.wolf.step", 0.5, 4.0, 6, 1, 0.08),
    roll(1, "entity.wolf.attack", 0.55, 4.0, 3, 3, 0.06),
];

const RUN_SPEED: f64 = 1.7;

enum Phase {
    Aim,
    Rush,
    Tail,
}

pub struct FrenzyRun {
    from: P,
    dir: [f64; 2],
    length: f64,
    half: f64,
    damage: f32,
    range: f64,
    max_len: f64,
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

impl FrenzyRun {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        if !enraged {
            return None;
        }
        let range = aim::value("frenzy.range", 30.0, 4.0, 64.0);
        let target = cx.aim_at(focus, range)?;
        let from = aim::ground(cx, cx.position()?);
        let dir = shape::flat_dir(from, target);
        let want = aim::value("frenzy.length", 18.0, 6.0, 30.0);
        let length = aim::lane_cover(cx, from, dir, want, 2.2).max(4.0);
        let left = aim::windup(rng, 18, 6, 0.2) + PALETTE.lock;
        let mut voices = Voices::default();
        if let Some(eyes) = cx.eyes() {
            voices.play(eyes, CALL);
        }
        Some(Self {
            from,
            dir,
            length,
            half: aim::value("frenzy.width", 1.8, 0.6, 4.0) * 0.5,
            damage: aim::value("frenzy.damage", 11.0, 0.0, 1000.0) as f32,
            range,
            max_len: want,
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

fn offset_ground(cx: &Ctx<'_>, at: P) -> P {
    cx.ground_below([at[0], at[1] + 1.0, at[2]], 2.0, 4.0).unwrap_or(at)
}

impl Attack for FrenzyRun {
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
                        self.length = aim::lane_cover(cx, self.from, self.dir, self.max_len, 2.2).max(4.0);
                    }
                }
                let pts = aim::lane_points(self.from, self.dir, self.length, self.half);
                PALETTE.draw(cx, &pts, self.left);
                if self.left == PALETTE.lock && !self.locked {
                    self.locked = true;
                    sound::play(cx.host, cx.level, "entity.wolf.howl", shape::up(self.from, 0.8), 2.8, 1.25, Tier::Danger);
                }
                self.left -= 1;
                if self.left == 0 {
                    self.phase = Phase::Rush;
                    self.head = 0.0;
                    self.voices.play(shape::up(self.from, 0.6), RUN);
                }
            }
            Phase::Rush => {
                let prev = self.head;
                self.head = (self.head + RUN_SPEED).min(self.length);
                let seg_from = shape::ahead(self.from, self.dir, prev);
                let seg_to = shape::ahead(self.from, self.dir, self.head);
                let mid = shape::lerp(seg_from, seg_to, 0.5);
                let blow = Blow::new(self.damage, Kind::Physical).push(0.9, 0.3);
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
                // She runs down the lane herself.
                let pos = shape::ahead(self.from, self.dir, self.head);
                cx.entity.teleport_to(cx.host, pos, None);
                if self.tick % 2 == 0 {
                    look::puff(cx.host, cx.level, &Look::dust(aim::LOCKED, 1.4).spread(0.3, 0.25, 0.3).count(5), shape::up(pos, 0.5), Tier::Show);
                    look::puff(cx.host, cx.level, &Look::of(Pt::Poof).spread(0.3, 0.2, 0.3).count(3), shape::up(pos, 0.2), Tier::Ambient);
                }
                if self.head >= self.length {
                    let tip = offset_ground(cx, shape::ahead(self.from, self.dir, self.length));
                    stage::play(cx.host, cx.dimension, Shockwave::new(tip, 3.0, 6, Look::of(Pt::Poof)));
                    let _ = rng;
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
