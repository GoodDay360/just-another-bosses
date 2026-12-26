//! Ceiling Drop: the Stalker climbs a silk thread to the roof above her mark and drops onto
//! it, venom first.
//!
//! The circle on the ground tracks the mark until it locks; while it locks she hangs from a
//! silk thread overhead (a shield raised overhead stops the fall — Physical). Whoever is in
//! the circle when she lands is bitten with venom. Below half health she drops, then climbs
//! straight back up for a second, quicker drop on the mark's new position.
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
use super::venom;

pub const CONFIG: &str = "\
[ceiling_drop]
# She hangs from the roof and drops onto the marked circle; below half health a second drop
# follows on the mark's new position.
range = 30.0
damage = 16.0
radius = 4.25
weight = 1.0
";

const CLIMB: Score = &[
    hit(0, "entity.cave_spider.ambient", 0.55, 4.0),
    hit(0, "entity.spider.step", 0.55, 3.5),
    roll(2, "block.cobweb.place", 0.8, 3.0, 4, 3, 0.09),
    hit(10, "entity.spider.hiss", 0.85, 3.5),
];
const DROP: Score = &[
    hit(0, "entity.spider.hiss", 0.5, 5.0),
    hit(0, "entity.arrow.shoot", 0.6, 4.0),
    hit(1, "item.mace.smash_ground", 0.6, 4.5),
];
const LAND: Score = &[
    hit(0, "item.mace.smash_ground", 0.55, 4.5),
    hit(0, "entity.cave_spider.ambient", 0.55, 4.5),
    hit(1, "entity.spider.ambient", 0.5, 4.0),
];

const DROP_BLAST: Blast = Blast {
    radius: 3.4,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:poof", 4), ("minecraft:cobweb", 2)],
    sound: "minecraft:item.mace.smash_ground",
};

/// How high above the ground she hangs before dropping.
const HANG: f64 = 7.0;

enum Phase {
    Hang,
    Fall,
    Tail,
}

pub struct CeilingDrop {
    owner: u32,
    center: P,
    hang: P,
    radius: f64,
    damage: f32,
    range: f64,
    focus: Option<u32>,
    left: i32,
    total: i32,
    drops_left: u8,
    phase: Phase,
    fall_left: i32,
    hung: bool,
    locked: bool,
    voices: Voices,
    tail: i32,
    tick: i32,
}

impl CeilingDrop {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let range = aim::value("ceiling_drop.range", 30.0, 4.0, 64.0);
        let target = cx.aim_at(focus, range)?;
        let center = aim::ground(cx, target);
        let left = aim::windup(rng, 19, 6, 0.2) + PALETTE.lock;
        let mut voices = Voices::default();
        if let Some(eyes) = cx.eyes() {
            voices.play(eyes, CLIMB);
        }
        let me = aim::ground(cx, cx.position()?);
        Some(Self {
            owner: cx.entity.id(),
            center,
            hang: hang_point(cx, me),
            radius: aim::value("ceiling_drop.radius", 4.25, 1.2, 8.0),
            damage: aim::value("ceiling_drop.damage", 16.0, 0.0, 1000.0) as f32,
            range,
            focus,
            left,
            total: left,
            drops_left: if enraged { 2 } else { 1 },
            phase: Phase::Hang,
            fall_left: 0,
            hung: false,
            locked: false,
            voices,
            tail: 5,
            tick: 0,
        })
    }
}

/// Where she hangs: under a low ceiling if there is one, else `HANG` blocks up.
fn hang_point(cx: &Ctx<'_>, at: P) -> P {
    let y = match aim::ceiling_above(cx, at, HANG + 0.5) {
        Some(top) => (top - 1.4).max(at[1] + 2.2),
        None => at[1] + HANG,
    };
    [at[0], y, at[2]]
}

impl Attack for CeilingDrop {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        match self.phase {
            Phase::Hang => {
                if self.left > PALETTE.lock
                    && let Some(target) = cx.aim_at(self.focus, self.range)
                {
                    self.center = aim::ground(cx, target);
                    if let Some(me) = cx.position() {
                        self.hang = hang_point(cx, aim::ground(cx, me));
                    }
                }
                // The silk thread she climbs, and the marked landing circle.
                let ground_at = aim::ground(cx, self.hang);
                let pts_line = shape::line(shape::up(ground_at, 0.4), self.hang, 10);
                look::draw(cx.host, cx.level, &Look::dust(aim::AIM, 1.0), &pts_line, Tier::Ambient);
                let pts = aim::circle_points(self.center, self.radius, self.left, self.total);
                PALETTE.draw(cx, &pts, self.left);
                if self.left == PALETTE.lock && !self.locked {
                    self.locked = true;
                    sound::play(cx.host, cx.level, "entity.spider.hiss", self.hang, 2.8, 1.15, Tier::Danger);
                }
                if self.left <= PALETTE.lock && !self.hung && self.left > 0 {
                    self.hung = true;
                    cx.entity.teleport_to(cx.host, self.hang, None);
                    look::puff(cx.host, cx.level, &Look::of(Pt::Poof).spread(0.4, 0.4, 0.4).count(10), self.hang, Tier::Show);
                    sound::play(cx.host, cx.level, "block.cobweb.place", self.hang, 2.4, 0.9, Tier::Danger);
                }
                self.left -= 1;
                if self.left == 0 {
                    self.phase = Phase::Fall;
                    self.fall_left = 6;
                    self.voices.play(self.hang, DROP);
                }
            }
            Phase::Fall => {
                self.fall_left -= 1;
                let p = 1.0 - self.fall_left.max(0) as f64 / 6.0;
                let at = shape::lerp(self.hang, self.center, p);
                cx.entity.teleport_to(cx.host, at, None);
                if self.tick % 2 == 0 {
                    look::puff(cx.host, cx.level, &Look::dust(aim::LOCKED, 1.4).spread(0.25, 0.25, 0.25).count(5), at, Tier::Show);
                }
                if self.fall_left <= 0 {
                    cx.entity.teleport_to(cx.host, self.center, None);
                    let blow = Blow::new(self.damage, Kind::Physical).push(0.6, 0.3);
                    for (entity, _) in aim::near(cx, self.center, self.radius) {
                        if strike::land(cx, entity, self.hang, blow, None) {
                            venom::bite(self.owner, entity.id());
                        }
                    }
                    impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(self.center, 0.8), &DROP_BLAST, Tier::Show);
                    stage::play(cx.host, cx.dimension, Shockwave::new(self.center, self.radius + 2.0, 8, Look::dust(aim::LOCKED, 1.4)).trail(Look::of(Pt::Poof)));
                    look::puff(cx.host, cx.level, &Look::of(Pt::SporeAir).spread(0.8, 0.4, 0.8).speed(0.12).count(16), shape::up(self.center, 0.6), Tier::Show);
                    sound::play(cx.host, cx.level, "item.mace.smash_ground", shape::up(self.center, 0.3), 3.0, 0.65, Tier::Danger);
                    self.voices.play(self.center, LAND);
                    if self.drops_left > 1 {
                        self.drops_left -= 1;
                        let _ = rng;
                        if let Some(target) = cx.aim_at(self.focus, self.range) {
                            self.center = aim::ground(cx, target);
                        }
                        self.hang = hang_point(cx, self.center);
                        self.left = aim::windup(rng, 10, 4, 0.2) + PALETTE.lock;
                        self.total = self.left;
                        self.hung = false;
                        self.locked = false;
                        self.phase = Phase::Hang;
                    } else {
                        self.phase = Phase::Tail;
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
