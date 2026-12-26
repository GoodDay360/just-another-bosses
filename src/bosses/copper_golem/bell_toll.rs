//! Bell Toll: the Timekeeper swings its arm and three strokes of the bell ring out as rings of
//! force rolling from its body (Physical, blockable facing it: a shield turned to it holds).
//! Ring 1, then ring 2, then ring 3, each a band that sweeps out to its reach. Ringing the
//! bell sets the storm's tempo: the next beats toll at half interval.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::Look;
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave};
use crate::common::cine::tell::Voices;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};
use super::storm;

pub const CONFIG: &str = "\
[bell_toll]
# Three ring strokes rolling out from the body; sets the storm's tempo faster for a few beats.
radius = 7.8
damage = 12.5
strokes = 3
weight = 1.0
";

const CALL: Score = &[
    hit(0, "block.bell.use", 0.55, 4.5),
    hit(0, "block.copper_bulb.turn_on", 0.6, 3.5),
    roll(2, "block.bell.resonate", 0.6, 3.5, 3, 4, 0.08),
    hit(12, "item.goat_horn.sound.1", 0.55, 3.5),
];
const STROKE: Score = &[
    hit(0, "block.bell.use", 0.5, 4.5),
    hit(0, "block.bell.resonate", 0.6, 3.5),
    hit(1, "entity.lightning_bolt.impact", 0.75, 3.0),
];

const RING_TICKS: i32 = 9;

enum Phase {
    Windup,
    Ring { stroke: u8, t: i32, gap: i32 },
    Tail,
}

pub struct BellToll {
    center: P,
    radius: f64,
    damage: f32,
    strokes: u8,
    left: i32,
    total: i32,
    phase: Phase,
    struck: Vec<u32>,
    locked: bool,
    voices: Voices,
    tail: i32,
}

impl BellToll {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng) -> Option<Self> {
        let center = aim::ground(cx, cx.position()?);
        let left = aim::windup(rng, 18, 5, 0.15) + PALETTE.lock;
        let mut voices = Voices::default();
        voices.play(shape::up(center, 1.0), CALL);
        Some(Self {
            center,
            radius: aim::value("bell_toll.radius", 7.8, 3.0, 12.0),
            damage: aim::value("bell_toll.damage", 12.5, 0.0, 1000.0) as f32,
            strokes: aim::value("bell_toll.strokes", 3.0, 1.0, 5.0) as u8,
            left,
            total: left,
            phase: Phase::Windup,
            struck: Vec::new(),
            locked: false,
            voices,
            tail: 6,
        })
    }
}

impl Attack for BellToll {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        match self.phase {
            Phase::Windup => {
                if let Some(me) = cx.position() {
                    self.center = aim::ground(cx, me);
                }
                let k = 1.0 - self.left as f64 / self.total.max(1) as f64;
                let pts = aim::circle_points(self.center, 1.4 + 2.6 * k, self.left, self.total);
                PALETTE.draw(cx, &pts, self.left);
                if self.left == PALETTE.lock && !self.locked {
                    self.locked = true;
                    sound::play(cx.host, cx.level, "block.bell.resonate", shape::up(self.center, 1.2), 3.0, 0.8, Tier::Danger);
                }
                self.left -= 1;
                if self.left <= 0 {
                    if let Some(owner) = cx.position().map(|_| cx.entity.id()) {
                        storm::hasten(owner, self.strokes);
                    }
                    self.phase = Phase::Ring { stroke: 0, t: 0, gap: 0 };
                }
            }
            Phase::Ring { stroke, t, gap } => {
                if gap > 0 {
                    let next = Phase::Ring { stroke, t: 0, gap: gap - 1 };
                    self.phase = next;
                    self.voices.tick(cx.host, cx.level);
                    return Progress::Running;
                }
                let r = 1.4 + (self.radius - 1.4) * shape::ease_out(t as f64 / RING_TICKS as f64);
                if t == 0 {
                    self.struck.clear();
                    self.voices.play(shape::up(self.center, 1.0), STROKE);
                    sound::play(cx.host, cx.level, "block.bell.use", shape::up(self.center, 1.2), 3.4, 0.9 + stroke as f32 * 0.12, Tier::Danger);
                }
                // The ring's band: exactly where the edge is.
                let ring = shape::ring(shape::up(self.center, 0.14), r, 34, 0.0);
                crate::common::cine::look::draw(cx.host, cx.level, &Look::dust(aim::LOCKED, 1.7), &ring, Tier::Danger);
                let blow = Blow::new(self.damage, Kind::Physical).push(0.8, 0.3);
                for (entity, at) in aim::near(cx, self.center, r) {
                    if self.struck.contains(&entity.id()) {
                        continue;
                    }
                    let d = shape::flat_distance(at, self.center);
                    if d >= r - 1.0 && d <= r {
                        self.struck.push(entity.id());
                        strike::land(cx, entity, self.center, blow, None);
                    }
                }
                let next_t = t + 1;
                if next_t > RING_TICKS {
                    if stroke + 1 < self.strokes {
                        self.phase = Phase::Ring { stroke: stroke + 1, t: 0, gap: 5 };
                    } else {
                        stage::play(cx.host, cx.dimension, Shockwave::new(self.center, self.radius + 2.0, 9, Look::dust(aim::LOCKED, 1.4)));
                        self.phase = Phase::Tail;
                        self.tail = 6;
                    }
                } else {
                    self.phase = Phase::Ring { stroke, t: next_t, gap: 0 };
                }
                let _ = rng;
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
