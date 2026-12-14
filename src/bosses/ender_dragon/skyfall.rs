//! Skyfall: the dragon leaves the island for a moment and comes down on everything that is still
//! out in the open, leaving only the fountain's own circle safe.
//!
//! The safe ring is drawn first, in pale light, and stays drawn while the sky darkens: stand in
//! it and nothing happens, stand anywhere else within the ring's reach and the island answers.
//! Soul damage, heavy; a shield does not stop it. It is the last phase's one great move, once.
use std::collections::HashSet;

use crate::common::boss::{Attack, Ctx, Progress, lift};
use crate::common::config;
use crate::common::damage;
use crate::common::fx;
use crate::common::rng::Rng;

use super::art;
use super::effects;

const LOCK: i32 = 10;
const DIVE: i32 = 8;
const AFTER: i32 = 22;
const RISE: f64 = 30.0;
const KIND: damage::Kind = damage::Kind::Soul;
/// The fountain, at the island's centre.
const PIVOT: [f64; 3] = [0.0, 65.0, 0.0];
/// The ward of crystals that rises along the safe ring while the sky gathers.
const WARD: usize = 12;
const WARD_ITEM: &str = "minecraft:end_crystal";
const WARD_SCALE: f32 = 1.2;
const WARD_GLOW: i32 = 0xCFE0FF;

pub const CONFIG: &str = "\
[skyfall]
# How likely it is picked against its other attacks (their weights add up; 0 turns it off).
weight = 1.0
# Only picked once the phase is below this share of its health.
below_health = 0.5
# Seconds the safe ring is drawn before the island answers.
charge_seconds = 3.5
# The radius that stays safe (the fountain's island-top circle).
safe_radius = 13.0
# Everything outside the safe radius and inside this one takes the hit.
radius = 70.0
# Damage. A shield does not stop it.
damage = 14.0
# How hard the wave pushes.
knockback = 1.4
";

struct Settings {
    charge: i32,
    safe_radius: f64,
    radius: f64,
    damage: f32,
    knockback: f32,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(super::NAME);
        let key = |name: &str| format!("skyfall.{name}");
        Self {
            charge: (values.ranged(&key("charge_seconds"), 3.5, 0.5, 30.0) * 20.0) as i32,
            safe_radius: values.ranged(&key("safe_radius"), 13.0, 1.0, 100.0),
            radius: values.ranged(&key("radius"), 70.0, 5.0, 200.0),
            damage: values.ranged(&key("damage"), 14.0, 0.0, 1000.0) as f32,
            knockback: values.ranged(&key("knockback"), 1.4, 0.0, 10.0) as f32,
        }
    }
}

pub struct Skyfall {
    tick: i32,
    settings: Settings,
    pivot: [f64; 3],
    high: [f64; 3],
    ward: Vec<u32>,
    fired: bool,
    hit: HashSet<u32>,
}

impl Skyfall {
    pub fn start(cx: &mut Ctx<'_>, _rng: &mut Rng) -> Option<Self> {
        if cx.fighter_entities(super::REACH).is_empty() {
            return None;
        }
        let pivot = art::ground(cx, PIVOT);
        let high = lift(pivot, RISE);
        let position = cx.position()?;
        let high = if position[1] > pivot[1] + 6.0 { position } else { high };
        cx.entity.teleport_to(cx.host, high, None);
        cx.entity.set_velocity(cx.host, [0.0, 0.0, 0.0]);
        if let Some(dragon) = cx.host.dragon(cx.entity) {
            dragon.set_phase(cx.host, mod_api::DragonPhase::Hover);
        }
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.ender_dragon.flap",
            high,
            6.0,
            0.5,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:item.goat_horn.sound.5",
            pivot,
            6.0,
            0.5,
        );
        let settings = Settings::load();
        let mut ward = Vec::with_capacity(WARD);
        for i in 0..WARD {
            let a = i as f64 / WARD as f64 * std::f64::consts::TAU;
            let at = [
                pivot[0] + settings.safe_radius * a.cos(),
                pivot[1] + 0.8,
                pivot[2] + settings.safe_radius * a.sin(),
            ];
            ward.extend(art::display(cx, WARD_ITEM, WARD_SCALE, WARD_GLOW, at, 2));
        }
        Some(Self {
            tick: 0,
            settings,
            pivot,
            high,
            ward,
            fired: false,
            hit: HashSet::new(),
        })
    }
}

impl Attack for Skyfall {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let t = self.tick;
        self.tick += 1;
        let charge = self.settings.charge;
        // Hold above the island until the ring is known, then dive straight down.
        if t < charge {
            if let Some(position) = cx.position() {
                if t % 4 == 0 {
                    cx.entity.teleport_to(
                        cx.host,
                        [self.high[0], (position[1] * 0.7 + self.high[1] * 0.3), self.high[2]],
                        None,
                    );
                    cx.entity.set_velocity(cx.host, [0.0, 0.0, 0.0]);
                }
            }
            if let Some(dragon) = cx.host.dragon(cx.entity) {
                dragon.set_phase(cx.host, mod_api::DragonPhase::Hover);
            }
        }
        // The ward of crystals rises around the safe ring as the dark closes in.
        if t < charge && t % 2 == 0 {
            let p = (t as f64 / charge.max(1) as f64).clamp(0.0, 1.0);
            for i in 0..self.ward.len() {
                let id = self.ward[i];
                let a = i as f64 / self.ward.len().max(1) as f64 * std::f64::consts::TAU
                    + t as f64 * 0.02;
                let at = [
                    self.pivot[0] + self.settings.safe_radius * a.cos(),
                    self.pivot[1] + 0.8 + 2.2 * p + 0.25 * (t as f64 * 0.2 + i as f64).sin(),
                    self.pivot[2] + self.settings.safe_radius * a.sin(),
                ];
                art::place(cx, id, at, (t * 9 + i as i32 * 30) as f32, 0.0);
            }
        }
        // The safe ring stays drawn in pale light for the whole charge.
        if t % 2 == 0 {
            let ring =
                fx::ring(lift(self.pivot, 0.2), self.settings.safe_radius, 36, t as f64 * 0.05);
            if let Some(sparks) = super::effects::sparks() {
                effects::dense(cx.host, cx.level, sparks.end_rod, &ring, 2, 0.15);
                if t < charge {
                    let wave = fx::ring(
                        lift(self.pivot, 0.1),
                        (t as f64 / charge as f64) * self.settings.radius,
                        28,
                        t as f64 * 0.05,
                    );
                    effects::dense(cx.host, cx.level, sparks.dragon_breath, &wave, 2, 0.3);
                }
            }
        }
        if t >= charge - LOCK && !self.fired {
            if let Some(sparks) = super::effects::sparks() {
                effects::burst(
                    cx.host,
                    cx.level,
                    sparks.explosion,
                    self.pivot,
                    [4.0; 3],
                    0.0,
                    40,
                );
            }
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.ender_dragon.growl",
                self.pivot,
                8.0,
                0.4,
            );
        }
        if t < charge + DIVE && t >= charge {
            let p = (t - charge + 1) as f64 / DIVE as f64;
            let y = self.high[1] * (1.0 - p) + (self.pivot[1] + 3.0) * p;
            cx.entity
                .teleport_to(cx.host, [self.pivot[0], y, self.pivot[2]], None);
            cx.entity.set_velocity(cx.host, [0.0, 0.0, 0.0]);
        }
        if t >= charge + DIVE && !self.fired {
            self.fired = true;
            for id in self.ward.drain(..) {
                fx::discard_helper(cx.host, id);
            }
            cx.entity
                .teleport_to(cx.host, lift(self.pivot, 3.0), None);
            if let Some(dragon) = cx.host.dragon(cx.entity) {
                dragon.set_phase(cx.host, mod_api::DragonPhase::Takeoff);
            }
            // The island answers: everything out in the open.
            art::impact(cx, self.pivot, true);
            cx.level
                .strike_lightning(cx.host, lift(self.pivot, 12.0), true);
            art::push(
                cx,
                self.pivot,
                self.settings.safe_radius as f32,
                self.settings.knockback,
            );
            let entities: Vec<[f64; 3]> = cx
                .fighters(super::REACH)
                .into_iter()
                .filter(|pos| {
                    let dx = pos[0] - self.pivot[0];
                    let dz = pos[2] - self.pivot[2];
                    let distance = (dx * dx + dz * dz).sqrt();
                    distance > self.settings.safe_radius && distance <= self.settings.radius
                })
                .collect();
            for pos in entities {
                if let Some(sparks) = super::effects::sparks() {
                    effects::burst(
                        cx.host,
                        cx.level,
                        sparks.explosion,
                        lift(pos, 1.0),
                        [1.2; 3],
                        0.0,
                        8,
                    );
                }
                let mut hit = std::mem::take(&mut self.hit);
                art::disc(
                    cx,
                    pos,
                    3.0,
                    2.0,
                    KIND,
                    self.settings.damage,
                    self.settings.damage,
                    &mut hit,
                );
                self.hit = hit;
            }
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.lightning_bolt.thunder",
                self.pivot,
                8.0,
                0.5,
            );
        }
        if self.fired && t >= charge + DIVE + AFTER {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, host: &mut dyn mod_api::ServerHost) {
        for id in self.ward.drain(..) {
            fx::discard_helper(host, id);
        }
    }
}
