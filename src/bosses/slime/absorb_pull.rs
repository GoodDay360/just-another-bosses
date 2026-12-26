//! Absorb Pull: the Slime stretches wide and sucks everything in a ring toward its mouth.
//!
//! No damage: everything standing in the marked ring (and every slime morsel lying in it) is
//! dragged toward the Slime for a moment. What it drags in it gets to eat — so grab the
//! morsels or leave the ring before it inhales. Its body is the centre of the pull, so the
//! ring is the danger zone of being grabbed, not of being hurt.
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
use super::devour::Devour;

pub const CONFIG: &str = "\
[absorb_pull]
# A marked ring; everything in it is dragged toward the Slime (no damage).
range = 30.0
radius = 11.0
pull_seconds = 0.8
weight = 1.0
";

const CALL: Score = &[
    hit(0, "entity.slime.squish", 0.5, 4.0),
    roll(0, "block.slime_block.step", 0.6, 3.5, 5, 3, 0.08),
    hit(12, "item.goat_horn.sound.1", 0.55, 3.5),
];
const INHALE: Score = &[
    hit(0, "entity.slime.attack", 0.45, 5.0),
    roll(0, "entity.slime.squish", 0.55, 4.0, 5, 2, 0.06),
    hit(1, "block.slime_block.fall", 0.6, 4.0),
];

/// How hard the pull drags each tick (added to motion).
const PULL: f64 = 0.24;

enum Phase {
    Swell,
    Pull,
    Tail,
}

pub struct AbsorbPull {
    devour: Devour,
    center: P,
    radius: f64,
    focus: Option<u32>,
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

impl AbsorbPull {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, devour: Devour) -> Option<Self> {
        let center = aim::ground(cx, cx.position()?);
        let range = aim::value("absorb_pull.range", 30.0, 4.0, 64.0);
        cx.aim_at(focus, range)?;
        let left = aim::windup(rng, 18, 6, 0.2) + PALETTE.lock;
        let mut voices = Voices::default();
        voices.play(shape::up(center, 0.5), CALL);
        let pull = (aim::value("absorb_pull.pull_seconds", 0.8, 0.2, 3.0) * 20.0).round() as i32;
        let _ = rng;
        Some(Self {
            devour,
            center,
            radius: aim::value("absorb_pull.radius", 11.0, 3.0, 16.0),
            focus,
            left,
            total: left,
            phase: Phase::Swell,
            pull_left: 0,
            pull_total: pull.max(4),
            locked: false,
            voices,
            tail: 5,
            tick: 0,
        })
    }
}

impl Attack for AbsorbPull {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        match self.phase {
            Phase::Swell => {
                if let Some(at) = cx.position() {
                    self.center = aim::ground(cx, at);
                }
                let _ = self.focus;
                let k = 1.0 - self.left as f64 / self.total.max(1) as f64;
                let outer = shape::ring(shape::up(self.center, 0.12), self.radius, 40, self.left as f64 * 0.1);
                PALETTE.draw(cx, &outer, self.left);
                for j in 0..3 {
                    let r = self.radius * (1.0 - 0.28 * j as f64) * (0.35 + 0.65 * k);
                    let pts = shape::ring(shape::up(self.center, 0.15), r.max(0.5), 20, -self.left as f64 * (0.15 + 0.05 * j as f64));
                    look::draw(cx.host, cx.level, &Look::dust(aim::AIM, 1.1), &pts, Tier::Ambient);
                }
                if self.left == PALETTE.lock && !self.locked {
                    self.locked = true;
                    sound::play(cx.host, cx.level, "entity.slime.attack", shape::up(self.center, 0.6), 3.0, 0.9, Tier::Danger);
                }
                self.left -= 1;
                if self.left == 0 {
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
                            look: Look::dust(aim::LOCKED, 1.3).count(2),
                            t: 0,
                        },
                    );
                    self.voices.play(shape::up(self.center, 0.5), INHALE);
                }
            }
            Phase::Pull => {
                if let Some(at) = cx.position() {
                    self.center = aim::ground(cx, at);
                }
                let center = self.center;
                let radius = self.radius;
                // The danger ring stays drawn while it inhales (follows its body).
                let ring = shape::ring(shape::up(center, 0.12), radius, 36, self.pull_left as f64 * 0.2);
                look::draw(cx.host, cx.level, &Look::dust(aim::LOCKED, 1.5), &ring, Tier::Danger);
                for (entity, at) in aim::near(cx, center, radius) {
                    let d = shape::flat_distance(at, center);
                    if d < 1.2 {
                        continue;
                    }
                    let dir = shape::flat_dir(at, center);
                    let k = PULL * (0.55 + 0.45 * (1.0 - d / radius).clamp(0.0, 1.0));
                    entity.push(cx.host, [dir[0] * k, 0.015, dir[1] * k]);
                    if self.tick % 2 == 0 {
                        let trail = shape::line(shape::up(at, 0.7), shape::up(shape::ahead(at, dir, 1.6), 0.7), 5);
                        look::draw(cx.host, cx.level, &Look::dust(aim::LOCKED, 1.1), &trail, Tier::Ambient);
                    }
                }
                // Morsels in the ring are dragged in too.
                for id in self.devour.morsel_ids() {
                    let Some(entity) = cx.host.entity(id) else { continue };
                    let Some(at) = entity.position(&*cx.host) else { continue };
                    let d = shape::flat_distance(at, center);
                    if d > radius || d < 0.6 {
                        continue;
                    }
                    let dir = shape::flat_dir(at, center);
                    let k = 0.38 * (0.5 + 0.5 * (1.0 - d / radius).clamp(0.0, 1.0));
                    entity.push(cx.host, [dir[0] * k, 0.02, dir[1] * k]);
                }
                if self.tick % 4 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::ItemSlime).spread(0.6, 0.4, 0.6).count(4),
                        shape::up(center, 0.8),
                        Tier::Ambient,
                    );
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
