//! Hour Hand: the Timekeeper's arm becomes the clock's hand. A half-disc of clock face lights
//! up facing its mark; then the hand (a blade `half_width` either side of the arm) swings across
//! it from one edge to the other, and whatever it passes is cut (Physical, blockable facing the
//! Timekeeper). Stand behind it or at the far edge of the face.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Slash};
use crate::common::cine::tell::Voices;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};

pub const CONFIG: &str = "\
[hour_hand]
# A half-disc of clock face facing the mark; the hand swings across it, cutting what it passes.
# The blade is half_width either side of the arm; the drawn corridor is exactly what cuts.
range = 26.0
radius = 8.0
half_width = 0.9
damage = 12.5
sweep_seconds = 1.15
weight = 1.0
";

const CALL: Score = &[
    hit(0, "block.bell.resonate", 0.6, 4.0),
    hit(0, "block.copper_bulb.turn_on", 0.6, 3.5),
    roll(3, "block.copper_grate.place", 0.65, 3.0, 4, 3, 0.08),
    hit(12, "item.goat_horn.sound.5", 0.55, 3.5),
];
const SWING: Score = &[
    hit(0, "entity.player.attack.sweep", 0.5, 5.0),
    hit(0, "block.bell.resonate", 0.65, 4.0),
    roll(1, "block.copper_grate.hit", 0.7, 4.0, 3, 2, 0.08),
];

enum Phase {
    Aim,
    Sweep,
    Tail,
}

pub struct HourHand {
    center: P,
    dir: [f64; 2],
    radius: f64,
    half_width: f64,
    damage: f32,
    range: f64,
    focus: Option<u32>,
    left: i32,
    phase: Phase,
    sweep_t: i32,
    sweep_total: i32,
    struck: Vec<u32>,
    locked: bool,
    voices: Voices,
    tail: i32,
    tick: i32,
}

impl HourHand {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>) -> Option<Self> {
        let range = aim::value("hour_hand.range", 26.0, 4.0, 64.0);
        let target = cx.aim_at(focus, range)?;
        let center = aim::ground(cx, cx.position()?);
        let dir = shape::flat_dir(center, target);
        let left = aim::windup(rng, 18, 5, 0.15) + PALETTE.lock;
        let mut voices = Voices::default();
        if let Some(eyes) = cx.eyes() {
            voices.play(eyes, CALL);
        }
        let sweep = (aim::value("hour_hand.sweep_seconds", 1.15, 0.4, 4.0) * 20.0).round() as i32;
        Some(Self {
            center,
            dir,
            radius: aim::value("hour_hand.radius", 8.0, 3.0, 12.0),
            half_width: aim::value("hour_hand.half_width", 0.9, 0.2, 4.0),
            damage: aim::value("hour_hand.damage", 12.5, 0.0, 1000.0) as f32,
            range,
            focus,
            left,
            phase: Phase::Aim,
            sweep_t: 0,
            sweep_total: sweep.max(8),
            struck: Vec::new(),
            locked: false,
            voices,
            tail: 6,
            tick: 0,
        })
    }

    fn angle_of(dir: [f64; 2]) -> f64 {
        dir[1].atan2(dir[0])
    }
}

impl Attack for HourHand {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        match self.phase {
            Phase::Aim => {
                if self.left > PALETTE.lock
                    && let Some(target) = cx.aim_at(self.focus, self.range)
                {
                    if let Some(me) = cx.position() {
                        self.center = aim::ground(cx, me);
                    }
                    self.dir = shape::flat_dir(self.center, target);
                }
                let pts = aim::sector_points(self.center, self.dir, self.radius, std::f64::consts::PI);
                PALETTE.draw(cx, &pts, self.left);
                if self.left == PALETTE.lock && !self.locked {
                    self.locked = true;
                    sound::play(cx.host, cx.level, "block.copper_bell.resonate", shape::up(self.center, 1.0), 3.0, 0.9, Tier::Danger);
                }
                self.left -= 1;
                if self.left <= 0 {
                    self.phase = Phase::Sweep;
                    self.sweep_t = 0;
                    self.voices.play(shape::up(self.center, 1.0), SWING);
                }
            }
            Phase::Sweep => {
                let base = HourHand::angle_of(self.dir);
                let half = std::f64::consts::FRAC_PI_2;
                let prev = base - half + std::f64::consts::PI * self.sweep_t as f64 / self.sweep_total as f64;
                let next = base - half + std::f64::consts::PI * (self.sweep_t + 1) as f64 / self.sweep_total as f64;
                // The clock face drawn around the hand.
                let face = shape::ring(shape::up(self.center, 0.1), self.radius * 0.35, 10, 0.0);
                let face2 = shape::ring(shape::up(self.center, 0.1), self.radius, 28, 0.0);
                look::draw(cx.host, cx.level, &Look::dust(aim::AIM, 1.0), &face, Tier::Ambient);
                look::draw(cx.host, cx.level, &Look::dust(aim::AIM, 1.1), &face2, Tier::Ambient);
                let hand_dir = [next.cos(), next.sin()];
                let perp = [-hand_dir[1], hand_dir[0]];
                let base_at = shape::up(self.center, 0.7);
                let tip = shape::ahead(base_at, hand_dir, self.radius);
                let hw = self.half_width;
                let edge_a = shape::line(
                    shape::ahead(base_at, perp, hw),
                    shape::ahead(tip, perp, hw),
                    12,
                );
                let edge_b = shape::line(
                    shape::ahead(base_at, [-perp[0], -perp[1]], hw),
                    shape::ahead(tip, [-perp[0], -perp[1]], hw),
                    12,
                );
                let blade = Look::dust(aim::LOCKED, 1.7);
                look::draw(cx.host, cx.level, &blade, &shape::line(base_at, tip, 12), Tier::Danger);
                look::draw(cx.host, cx.level, &blade, &edge_a, Tier::Danger);
                look::draw(cx.host, cx.level, &blade, &edge_b, Tier::Danger);
                stage::play(
                    cx.host,
                    cx.dimension,
                    Slash {
                        center: shape::up(self.center, 0.8),
                        radius: self.radius,
                        from: [prev.cos(), prev.sin()],
                        sweep: next - prev + 0.04,
                        ticks: 2,
                        look: Look::dust(aim::LOCKED, 1.5).count(2),
                        depth: 3,
                        t: 0,
                    },
                );
                let blow = Blow::new(self.damage, Kind::Physical).push(1.1, 0.4);
                for (entity, at) in aim::near(cx, self.center, self.radius) {
                    if self.struck.contains(&entity.id()) {
                        continue;
                    }
                    let dx = at[0] - self.center[0];
                    let dz = at[2] - self.center[2];
                    let d = (dx * dx + dz * dz).sqrt();
                    if d > self.radius || at[1] < self.center[1] - 1.0 || at[1] > self.center[1] + 3.0 {
                        continue;
                    }
                    // The corridor drawn either side of the hand is exactly what cuts.
                    let along = dx * hand_dir[0] + dz * hand_dir[1];
                    let across = (dx * perp[0] + dz * perp[1]).abs();
                    let in_corridor = along >= 0.0 && along <= self.radius && across <= hw;
                    let mut a = dz.atan2(dx);
                    while a < -std::f64::consts::PI {
                        a += std::f64::consts::TAU;
                    }
                    let mut lo = prev;
                    let mut hi = next;
                    while lo < -std::f64::consts::PI {
                        lo += std::f64::consts::TAU;
                        hi += std::f64::consts::TAU;
                    }
                    let mut in_slice = false;
                    for shift in [-std::f64::consts::TAU, 0.0, std::f64::consts::TAU] {
                        if a + shift >= lo && a + shift <= hi + 0.06 {
                            in_slice = true;
                        }
                    }
                    if in_corridor || in_slice {
                        self.struck.push(entity.id());
                        strike::land(cx, entity, self.center, blow, None);
                    }
                }
                self.sweep_t += 1;
                if self.sweep_t >= self.sweep_total {
                    self.phase = Phase::Tail;
                    self.tail = 6;
                    let _ = rng;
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
