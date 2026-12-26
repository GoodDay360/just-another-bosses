//! Arc Discharge: the Timekeeper's core flares and arcs of lightning lash out in a ring
//! around its body. It discharges twice, a beat apart (Soul; through armour, unblockable):
//! stay out of the drawn ring.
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
[arc_discharge]
# A ring around the Timekeeper discharges twice, a beat apart (Soul, unblockable).
radius = 6.2
damage = 10.5
pulses = 2
weight = 1.0
";

const CALL: Score = &[
    hit(0, "block.copper_bulb.turn_on", 0.5, 4.0),
    hit(0, "entity.lightning_bolt.impact", 0.7, 3.5),
    roll(3, "block.copper_grate.break", 0.6, 3.0, 4, 2, 0.08),
    hit(10, "item.goat_horn.sound.3", 0.55, 3.5),
];
const ZAP: Score = &[
    hit(0, "entity.lightning_bolt.impact", 0.55, 5.0),
    hit(0, "block.copper_bulb.break", 0.6, 4.0),
    roll(1, "block.copper_grate.hit", 0.7, 3.5, 3, 2, 0.08),
];

const ARC_BLAST: Blast = Blast {
    radius: 3.4,
    centre: "minecraft:explosion_emitter",
    scatter: &[("minecraft:electric_spark", 5), ("minecraft:large_smoke", 2)],
    sound: "minecraft:entity.lightning_bolt.impact",
};

const PULSE_GAP: i32 = 12;

enum Phase {
    Windup,
    Between { left: i32 },
    Tail,
}

pub struct ArcDischarge {
    center: P,
    radius: f64,
    damage: f32,
    pulses_left: u8,
    left: i32,
    total: i32,
    phase: Phase,
    locked: bool,
    voices: Voices,
    tail: i32,
    tick: i32,
}

impl ArcDischarge {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, enraged: bool) -> Option<Self> {
        let center = aim::ground(cx, cx.position()?);
        let left = aim::windup(rng, 16, 5, 0.2) + PALETTE.lock;
        let mut voices = Voices::default();
        voices.play(shape::up(center, 1.0), CALL);
        let _ = enraged;
        Some(Self {
            center,
            radius: aim::value("arc_discharge.radius", 6.2, 2.0, 10.0),
            damage: aim::value("arc_discharge.damage", 10.5, 0.0, 1000.0) as f32,
            pulses_left: aim::value("arc_discharge.pulses", 2.0, 1.0, 4.0) as u8,
            left,
            total: left,
            phase: Phase::Windup,
            locked: false,
            voices,
            tail: 6,
            tick: 0,
        })
    }

    fn pulse(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let center = self.center;
        let radius = self.radius;
        let blow = Blow::new(self.damage, Kind::Soul).push(0.8, 0.35);
        strike::disc(cx, center, radius, 3.2, blow, 0.65, None);
        impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(center, 0.8), &ARC_BLAST, Tier::Show);
        stage::play(cx.host, cx.dimension, Shockwave::new(center, radius + 1.5, 9, Look::of(Pt::ElectricSpark).count(2)).trail(Look::of(Pt::LargeSmoke)));
        for k in 0..7 {
            let a = k as f64 / 7.0 * std::f64::consts::TAU + rng.unit() * 0.4;
            let dir = [a.cos(), a.sin()];
            let from = shape::up(center, 0.8);
            let to = shape::ahead(from, dir, radius * rng.range(0.7, 1.0));
            stage::play(cx.host, cx.dimension, stage::Beam { from, to, ticks: 3, look: Look::of(Pt::ElectricSpark).count(2), density: 2.5, t: 0 });
        }
        sound::play(cx.host, cx.level, "entity.lightning_bolt.impact", shape::up(center, 0.8), 3.4, 0.7, Tier::Danger);
        sound::play(cx.host, cx.level, "block.copper_bulb.break", shape::up(center, 0.8), 3.0, 0.8, Tier::Danger);
        self.voices.play(shape::up(center, 0.8), ZAP);
    }
}

impl Attack for ArcDischarge {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        match self.phase {
            Phase::Windup => {
                if let Some(me) = cx.position() {
                    self.center = aim::ground(cx, me);
                }
                let pts = aim::circle_points(self.center, self.radius, self.left, self.total);
                PALETTE.draw(cx, &pts, self.left);
                if self.tick % 3 == 0 {
                    let pts = shape::ring(shape::up(self.center, 0.15), 0.8 + 0.3 * ((self.tick as f64) * 0.4).sin(), 10, 0.0);
                    look::draw(cx.host, cx.level, &Look::of(Pt::ElectricSpark), &pts, Tier::Ambient);
                }
                if self.left == PALETTE.lock && !self.locked {
                    self.locked = true;
                    sound::play(cx.host, cx.level, "block.copper_bulb.turn_on", shape::up(self.center, 0.8), 3.0, 1.3, Tier::Danger);
                }
                self.left -= 1;
                if self.left <= 0 {
                    self.pulse(cx, rng);
                    self.pulses_left = self.pulses_left.saturating_sub(1);
                    if self.pulses_left > 0 {
                        self.phase = Phase::Between { left: PULSE_GAP };
                    } else {
                        self.phase = Phase::Tail;
                        self.tail = 6;
                    }
                }
            }
            Phase::Between { left } => {
                if let Some(me) = cx.position() {
                    self.center = aim::ground(cx, me);
                }
                // The second pulse winds up (locked, since it is short).
                let pts = aim::circle_points(self.center, self.radius, left.max(1), PULSE_GAP);
                PALETTE.draw(cx, &pts, left.max(1));
                if left <= 1 {
                    self.pulse(cx, rng);
                    self.pulses_left = self.pulses_left.saturating_sub(1);
                    if self.pulses_left > 0 {
                        self.phase = Phase::Between { left: PULSE_GAP };
                    } else {
                        self.phase = Phase::Tail;
                        self.tail = 6;
                    }
                } else {
                    self.phase = Phase::Between { left: left - 1 };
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
