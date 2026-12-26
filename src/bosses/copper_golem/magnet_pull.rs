//! Magnet Pull: the magnet at the Timekeeper's core switches on. A marked ring lights up
//! around it; everything standing inside is dragged toward its body for a moment (no damage
//! itself — it pulls you into what comes next). Leave the ring, or brace against the pull.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Vortex};
use crate::common::cine::tell::Voices;
use crate::common::rng::Rng;

use super::aim::{self, PALETTE};

pub const CONFIG: &str = "\
[magnet_pull]
# A marked ring drags everything inside toward the Timekeeper's body (no damage).
radius = 9.5
pull_seconds = 0.85
# How hard the drag pulls each tick (added to motion).
pull_strength = 0.32
weight = 1.0
";

const CALL: Score = &[
    hit(0, "block.beacon.activate", 0.45, 4.0),
    hit(0, "entity.warden.sonic_charge", 0.65, 3.5),
    roll(4, "block.copper_bulb.turn_on", 0.6, 3.0, 4, 3, 0.08),
    hit(12, "item.goat_horn.sound.0", 0.55, 3.5),
];
const PULL: Score = &[
    hit(0, "entity.warden.sonic_charge", 0.5, 5.0),
    roll(0, "block.beacon.hum", 0.6, 3.5, 4, 3, 0.05),
    hit(1, "block.copper_bulb.turn_off", 0.65, 3.5),
];

enum Phase {
    Charge,
    Pull,
    Tail,
}

pub struct MagnetPull {
    center: P,
    radius: f64,
    strength: f64,
    left: i32,
    total: i32,
    phase: Phase,
    pull_left: i32,
    pull_total: i32,
    locked: bool,
    voices: Voices,
    tail: i32,
    tick: i32,
}

impl MagnetPull {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng) -> Option<Self> {
        let center = aim::ground(cx, cx.position()?);
        let left = aim::windup(rng, 18, 5, 0.15) + PALETTE.lock;
        let mut voices = Voices::default();
        voices.play(shape::up(center, 1.0), CALL);
        let pull = (aim::value("magnet_pull.pull_seconds", 0.85, 0.2, 3.0) * 20.0).round() as i32;
        Some(Self {
            center,
            radius: aim::value("magnet_pull.radius", 9.5, 3.0, 14.0),
            strength: aim::value("magnet_pull.pull_strength", 0.32, 0.0, 2.0),
            left,
            total: left,
            phase: Phase::Charge,
            pull_left: 0,
            pull_total: pull.max(4),
            locked: false,
            voices,
            tail: 5,
            tick: 0,
        })
    }
}

impl Attack for MagnetPull {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        match self.phase {
            Phase::Charge => {
                if let Some(me) = cx.position() {
                    self.center = aim::ground(cx, me);
                }
                let k = 1.0 - self.left as f64 / self.total.max(1) as f64;
                let outer = shape::ring(shape::up(self.center, 0.12), self.radius, 36, self.left as f64 * 0.1);
                PALETTE.draw(cx, &outer, self.left);
                for j in 0..3 {
                    let r = self.radius * (1.0 - 0.28 * j as f64) * (0.35 + 0.65 * k);
                    let pts = shape::ring(shape::up(self.center, 0.15), r.max(0.5), 20, -self.left as f64 * (0.15 + 0.05 * j as f64));
                    look::draw(cx.host, cx.level, &Look::dust(aim::AIM, 1.1), &pts, Tier::Ambient);
                }
                if self.left == PALETTE.lock && !self.locked {
                    self.locked = true;
                    sound::play(cx.host, cx.level, "entity.warden.sonic_charge", shape::up(self.center, 0.8), 3.0, 0.9, Tier::Danger);
                }
                self.left -= 1;
                if self.left <= 0 {
                    self.phase = Phase::Pull;
                    self.pull_left = self.pull_total;
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Vortex {
                            center: shape::up(self.center, 0.2),
                            radius: self.radius,
                            height: 2.4,
                            ticks: self.pull_total + 2,
                            arms: 7,
                            inward: true,
                            look: Look::of(Pt::ElectricSpark).count(2),
                            t: 0,
                        },
                    );
                    self.voices.play(shape::up(self.center, 0.8), PULL);
                }
            }
            Phase::Pull => {
                if let Some(me) = cx.position() {
                    self.center = aim::ground(cx, me);
                }
                let center = self.center;
                let radius = self.radius;
                let ring = shape::ring(shape::up(center, 0.12), radius, 34, self.pull_left as f64 * 0.2);
                look::draw(cx.host, cx.level, &Look::dust(aim::LOCKED, 1.5), &ring, Tier::Danger);
                for (entity, at) in aim::near(cx, center, radius) {
                    let d = shape::flat_distance(at, center);
                    if d < 1.2 {
                        continue;
                    }
                    let dir = shape::flat_dir(at, center);
                    let k = self.strength * (0.55 + 0.45 * (1.0 - d / radius).clamp(0.0, 1.0));
                    entity.push(cx.host, [dir[0] * k, 0.015, dir[1] * k]);
                    if self.tick % 2 == 0 {
                        let trail = shape::line(shape::up(at, 0.7), shape::up(shape::ahead(at, dir, 1.6), 0.7), 5);
                        look::draw(cx.host, cx.level, &Look::dust(aim::LOCKED, 1.1), &trail, Tier::Ambient);
                    }
                }
                self.pull_left -= 1;
                if self.pull_left <= 0 {
                    self.phase = Phase::Tail;
                    self.tail = 5;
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
