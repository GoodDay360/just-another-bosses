//! Alpha Howl: the Grey Alpha throws her head back and howls; the pack answers.
//!
//! The howl swells into a shockwave ring that rolls out from her feet to the marked outer
//! ring (Physical; a shield facing her stops it, and running outside the ring before it rolls
//! dodges it). The howl calls two of the pack into the fight (three below half health) and
//! fires her up with speed for a few seconds.
use mod_api::{ActiveEffect, ServerHost};

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Vortex};
use crate::common::cine::tell::Voices;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};

pub const CONFIG: &str = "\
[alpha_howl]
# A howl calls the pack (two wolves; three below half health) and rolls a shockwave ring out
# to the marked edge, then she runs white-hot for a few seconds.
radius = 8.8
damage = 12.0
wolves = 2
wolves_low = 3
speed_seconds = 6.0
weight = 0.9
";

const CALL: Score = &[
    hit(0, "entity.wolf.howl", 0.8, 4.5),
    hit(0, "entity.wolf.growl", 0.6, 3.5),
    roll(4, "entity.wolf.pant", 0.9, 2.5, 3, 4, 0.04),
    hit(14, "item.goat_horn.sound.4", 0.55, 3.5),
];
const RELEASE: Score = &[
    hit(0, "entity.wolf.howl", 0.5, 5.0),
    hit(0, "entity.generic.explode", 0.7, 4.0),
    hit(1, "entity.wolf.growl", 0.55, 4.5),
    roll(3, "entity.wolf.attack", 0.6, 4.0, 3, 2, 0.08),
];

/// Ticks the ring takes to roll out to its edge.
const RUSH: i32 = 16;

enum Phase {
    Swell,
    Rush,
    Tail,
}

pub struct AlphaHowl {
    owner: u32,
    center: P,
    radius: f64,
    damage: f32,
    focus: Option<u32>,
    left: i32,
    total: i32,
    phase: Phase,
    rush_left: i32,
    struck: Vec<u32>,
    wolves: usize,
    wolves_low: usize,
    speed_ticks: i32,
    locked: bool,
    voices: Voices,
    tail: i32,
    tick: i32,
}

impl AlphaHowl {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, _enraged: bool) -> Option<Self> {
        let center = aim::ground(cx, cx.position()?);
        let left = aim::windup(rng, 19, 6, 0.1) + PALETTE.lock;
        let mut voices = Voices::default();
        if let Some(eyes) = cx.eyes() {
            voices.play(eyes, CALL);
        }
        Some(Self {
            owner: cx.entity.id(),
            center,
            radius: aim::value("alpha_howl.radius", 8.8, 3.0, 12.0),
            damage: aim::value("alpha_howl.damage", 12.0, 0.0, 1000.0) as f32,
            focus,
            left,
            total: left,
            phase: Phase::Swell,
            rush_left: 0,
            struck: Vec::new(),
            wolves: aim::value("alpha_howl.wolves", 2.0, 0.0, 5.0) as usize,
            wolves_low: aim::value("alpha_howl.wolves_low", 3.0, 0.0, 5.0) as usize,
            speed_ticks: (aim::value("alpha_howl.speed_seconds", 6.0, 0.0, 20.0) * 20.0).round() as i32,
            locked: false,
            voices,
            tail: 6,
            tick: 0,
        })
    }
}

impl Attack for AlphaHowl {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        let _ = self.focus;
        match self.phase {
            Phase::Swell => {
                if let Some(at) = cx.position() {
                    self.center = aim::ground(cx, at);
                }
                let k = 1.0 - self.left as f64 / self.total.max(1) as f64;
                let outer = shape::ring(shape::up(self.center, 0.12), self.radius, 40, self.left as f64 * 0.08);
                PALETTE.draw(cx, &outer, self.left);
                let inner = shape::ring(shape::up(self.center, 0.12), (self.radius * k).max(0.4), 18, -self.left as f64 * 0.2);
                look::draw(cx.host, cx.level, &Look::dust(aim::AIM, 1.2), &inner, Tier::Danger);
                if self.left == PALETTE.lock && !self.locked {
                    self.locked = true;
                    sound::play(cx.host, cx.level, "entity.wolf.howl", shape::up(self.center, 1.0), 3.2, 1.1, Tier::Danger);
                }
                self.left -= 1;
                if self.left == 0 {
                    self.phase = Phase::Rush;
                    self.rush_left = RUSH;
                    // The pack answers out of the snow, and she runs hot.
                    let count = if cx.health_fraction() <= 0.5 { self.wolves_low } else { self.wolves };
                    let mut spots = Vec::new();
                    for i in 0..count {
                        let a = i as f64 / count.max(1) as f64 * std::f64::consts::TAU + rng.unit();
                        let flat = [self.center[0] + 4.0 * a.cos(), self.center[1], self.center[2] + 4.0 * a.sin()];
                        spots.push(cx.ground_below([flat[0], flat[1] + 2.0, flat[2]], 3.0, 6.0).unwrap_or(flat));
                    }
                    aim::howl_wolves(cx, &spots, 260);
                    for s in &spots {
                        look::puff(cx.host, cx.level, &Look::of(Pt::LargeSmoke).spread(0.4, 0.5, 0.4).count(12), shape::up(*s, 0.6), Tier::Show);
                        look::puff(cx.host, cx.level, &Look::dust(aim::LOCKED, 1.4).spread(0.3, 0.4, 0.3).count(8), shape::up(*s, 0.8), Tier::Show);
                    }
                    if let Some(key) = cx.host.effect_key("minecraft:speed") {
                        let effect = ActiveEffect::new(key, self.speed_ticks, 1, false, false, true);
                        cx.living.add_effect(cx.host, &effect);
                    }
                    stage::play(cx.host, cx.dimension, Vortex { center: shape::up(self.center, 0.2), radius: self.radius, height: 3.0, ticks: 12, arms: 6, inward: false, look: Look::dust(aim::LOCKED, 1.4).count(2), t: 0 });
                    self.voices.play(shape::up(self.center, 0.8), RELEASE);
                }
            }
            Phase::Rush => {
                let k = 1.0 - self.rush_left as f64 / RUSH as f64;
                let r = 0.8 + (self.radius - 0.8) * shape::ease_out(k);
                let ring = shape::ring(shape::up(self.center, 0.14), r, 40, 0.0);
                look::draw(cx.host, cx.level, &Look::dust(aim::LOCKED, 1.8), &ring, Tier::Danger);
                let trail = shape::ring(shape::up(self.center, 0.2), (r - 0.7).max(0.2), 24, 0.0);
                look::draw(cx.host, cx.level, &Look::dust(aim::AIM, 1.2), &trail, Tier::Show);
                let blow = Blow::new(self.damage, Kind::Physical).push(0.8, 0.3);
                for (entity, at) in aim::near(cx, self.center, r.min(self.radius)) {
                    if self.struck.contains(&entity.id()) {
                        continue;
                    }
                    let d = shape::flat_distance(at, self.center);
                    if d <= r && d >= r - 1.0 {
                        self.struck.push(entity.id());
                        strike::land(cx, entity, self.center, blow, None);
                    }
                }
                self.rush_left -= 1;
                if self.rush_left <= 0 {
                    self.phase = Phase::Tail;
                    self.tail = 6;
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

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(key) = host.effect_key("minecraft:speed")
            && let Some(living) = host.entity(self.owner).and_then(|e| host.living(e))
        {
            living.remove_effect(host, key);
        }
    }
}
