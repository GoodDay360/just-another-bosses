//! Breath of the End: the dragon hangs in the air and pours the End's own breath down a cone.
//!
//! The cone is drawn on the ground from under the dragon toward its target: its two edges and
//! its far arc are exactly what hurts. The breath re-hits whoever stays inside once a second
//! (`damage` each time), so leaving the cone ends the damage; soul magic, a shield can't stop it.
//! It is a phase-2 escalator (below half its own bar) and part of the last phase's kit.
use std::collections::HashSet;

use crate::common::boss::{Attack, Ctx, Progress, lift};
use crate::common::config;
use crate::common::damage;
use crate::common::fx;
use crate::common::rng::Rng;

use super::art;
use super::effects::{self, sparks};

const LOCK: i32 = 10;
const INTERVAL: i32 = 20;
const KIND: damage::Kind = damage::Kind::Soul;

pub const CONFIG: &str = "\
[breath_of_the_end]
# How likely it is picked against its other attacks (their weights add up; 0 turns it off).
weight = 1.0
# In phase 2 it is only used below this share of the phase's health (0 to 1); in phase 3 always.
below_health = 0.5
# Seconds of wind-up, and how long the breath lasts.
charge_seconds = 1.6
seconds = 3.0
# How far the cone reaches, and its half-angle in degrees.
range = 22.0
half_angle_degrees = 26
# Damage each second to whoever stays inside it.
damage = 6.0
";

struct Settings {
    charge: i32,
    duration: i32,
    range: f64,
    half_angle: f64,
    damage: f32,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(super::NAME);
        let key = |name: &str| format!("breath_of_the_end.{name}");
        Self {
            charge: (values.ranged(&key("charge_seconds"), 1.6, 0.0, 30.0) * 20.0) as i32,
            duration: (values.ranged(&key("seconds"), 3.0, 0.2, 30.0) * 20.0) as i32,
            range: values.ranged(&key("range"), 22.0, 4.0, 60.0),
            half_angle: values.ranged(&key("half_angle_degrees"), 26.0, 5.0, 80.0),
            damage: values.ranged(&key("damage"), 6.0, 0.0, 1000.0) as f32,
        }
    }

    fn tan(&self) -> f64 {
        self.half_angle.to_radians().tan()
    }
}

pub struct Breath {
    tick: i32,
    settings: Settings,
    apex: [f64; 3],
    forward: [f64; 2],
    /// The tick the breath begins.
    hit: HashSet<u32>,
}

impl Breath {
    /// Aims at `focus` (or the nearest fighter); None with nobody to aim at, or no ground.
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>) -> Option<Self> {
        let apex = art::under(cx)?;
        let aim = cx.aim_at(focus, super::REACH)?;
        let (dx, dz) = (aim[0] - apex[0], aim[2] - apex[2]);
        let len = (dx * dx + dz * dz).sqrt();
        let forward = if len > 0.5 {
            [dx / len, dz / len]
        } else {
            let a = rng.range(0.0, std::f64::consts::TAU);
            [a.cos(), a.sin()]
        };
        let settings = Settings::load();
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.ender_dragon.growl",
            apex,
            4.0,
            0.6,
        );
        Some(Self {
            tick: 0,
            settings,
            apex,
            forward,
            hit: HashSet::new(),
        })
    }

    /// The cone's far edge points and a sample of its inside.
    fn points(&self) -> (Vec<[f64; 3]>, Vec<[f64; 3]>) {
        let base = self.settings.range * self.settings.tan();
        let side = [-self.forward[1], self.forward[0]];
        let far = [
            self.apex[0] + self.forward[0] * self.settings.range,
            self.apex[1] + 0.1,
            self.apex[2] + self.forward[1] * self.settings.range,
        ];
        let mut edge = fx::line(
            lift(self.apex, 0.1),
            [far[0] + side[0] * base, far[1], far[2] + side[1] * base],
            18,
        );
        edge.extend(fx::line(
            lift(self.apex, 0.1),
            [far[0] - side[0] * base, far[1], far[2] - side[1] * base],
            18,
        ));
        // The far arc, from one edge to the other.
        let mut inside = Vec::new();
        for i in 0..=12 {
            let a = std::f64::consts::PI * (i as f64 / 12.0);
            let base_point = [
                far[0] + side[0] * base * a.cos(),
                far[1],
                far[2] + side[1] * base * a.cos(),
            ];
            let along = self.settings.range * (0.3 + 0.7 * (i as f64 / 12.0));
            inside.push([
                self.apex[0] + self.forward[0] * along,
                self.apex[1] + 0.6,
                self.apex[2] + self.forward[1] * along,
            ]);
            edge.push(base_point);
        }
        (edge, inside)
    }

    fn inside(&self, pos: [f64; 3]) -> bool {
        let (dx, dz) = (pos[0] - self.apex[0], pos[2] - self.apex[2]);
        let along = dx * self.forward[0] + dz * self.forward[1];
        if along < 0.0 || along > self.settings.range {
            return false;
        }
        let lateral = (dx * self.forward[1] - dz * self.forward[0]).abs();
        lateral <= along * self.settings.tan() + 0.8
    }

    /// One second of breath: everyone still inside takes it.
    fn burn(&mut self, cx: &mut Ctx<'_>) {
        let base = self.settings.range * self.settings.tan() + 1.0;
        let far = [
            self.apex[0] + self.forward[0] * self.settings.range,
            self.apex[1] + 5.0,
            self.apex[2] + self.forward[1] * self.settings.range,
        ];
        let min = [
            self.apex[0].min(far[0]) - base,
            self.apex[1] - 1.0,
            self.apex[2].min(far[2]) - base,
        ];
        let max = [
            self.apex[0].max(far[0]) + base,
            self.apex[1] + 1.0,
            self.apex[2].max(far[2]) + base,
        ];
        let entities = cx
            .level
            .entities_in(&*cx.host, min, max)
            .unwrap_or_default();
        for entity in entities {
            if !cx.hits(entity) {
                continue;
            }
            let Some(pos) = entity.position(&*cx.host) else {
                continue;
            };
            if !self.inside(pos) {
                continue;
            }
            let at = [pos[0], self.apex[1], pos[2]];
            if let Some(slot) = crate::common::boss::guarding_against(&*cx.host, entity, at, KIND) {
                crate::common::boss::block(cx.host, cx.level, entity, slot, self.settings.damage);
                continue;
            }
            KIND.hurt(
                cx.host,
                entity,
                self.settings.damage,
                Some(cx.entity),
                Some(cx.entity),
            );
            if let Some(sparks) = sparks() {
                effects::burst(
                    cx.host,
                    cx.level,
                    sparks.dragon_breath,
                    lift(pos, 1.0),
                    [0.4; 3],
                    0.05,
                    8,
                );
            }
        }
    }
}

impl Attack for Breath {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let t = self.tick;
        self.tick += 1;
        let charge = self.settings.charge;
        let breathing = t >= charge;
        let armed = breathing || t >= charge - LOCK;
        if t % 2 == 0 {
            let (edge, inside) = self.points();
            if let Some(sparks) = sparks() {
                if breathing {
                    effects::points(cx.host, cx.level, sparks.end_rod, &edge);
                    for at in inside.iter().step_by(2) {
                        effects::burst(
                            cx.host,
                            cx.level,
                            sparks.dragon_breath,
                            lift(*at, 0.4),
                            [0.6, 0.4, 0.6],
                            0.02,
                            3,
                        );
                    }
                } else {
                    for p in &edge {
                        effects::dust(
                            cx.host,
                            cx.level,
                            *p,
                            [0.1; 3],
                            0.0,
                            1,
                            effects::VOID,
                            1.2,
                        );
                    }
                    let _ = armed;
                }
            }
        }
        // While it charges, the breath gathers at its mouth.
        if !breathing
            && let (Some(eyes), Some(sparks)) = (cx.eyes(), sparks())
        {
            effects::burst(
                cx.host,
                cx.level,
                sparks.dragon_breath,
                eyes,
                [0.8; 3],
                0.03,
                4,
            );
        }
        if t == charge {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.ender_dragon.ambient",
                self.apex,
                5.0,
                0.7,
            );
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.breeze.shoot",
                self.apex,
                3.0,
                0.5,
            );
        }
        if breathing && (t - charge) % INTERVAL == 0 {
            self.hit.clear();
            self.burn(cx);
        }
        if t >= charge + self.settings.duration {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, _host: &mut dyn mod_api::ServerHost) {
        // It summons nothing.
    }
}
