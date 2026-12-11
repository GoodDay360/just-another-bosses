//! The Hollow's stomp: it crouches in a marked ring, leaps, and slams back down onto the same
//! spot. Steel: armor helps, a raised shield blocks the landing.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress, block, guarding_against, lift};
use crate::common::cue::{self, Cue, Playing};
use crate::common::damage;
use crate::common::fx;
use crate::common::rng::Rng;

use super::Tuning;

const KIND: damage::Kind = damage::Kind::Physical;
/// The ability's signature.
const CUE: Cue = &[
    cue::layer(0, "entity.zombie.attack_iron_door", 0.6, 2.0),
    cue::layer(0, "block.anvil.land", 0.7, 1.5),
    cue::layer(0, "entity.generic.explode", 0.8, 0.8),
];

enum Step {
    Crouch { left: i32 },
    Jump { t: i32 },
    Fall { t: i32 },
    Done,
}

pub struct Stomp {
    spot: [f64; 3],
    step: Step,
    cue: Playing,
    tick: i32,
    tuning: Tuning,
}

impl Stomp {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, tuning: Tuning) -> Option<Self> {
        let spot = cx.position()?;
        let left = tuning.stomp_crouch + (rng.unit() * tuning.stomp_crouch_jitter as f64) as i32;
        if let Some(eyes) = cx.eyes() {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.zombie.attack_iron_door",
                eyes,
                3.0,
                0.5,
            );
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:block.anvil.land",
                eyes,
                2.0,
                0.5,
            );
        }
        Some(Self {
            spot,
            step: Step::Crouch { left },
            cue: Playing::new(CUE),
            tick: 0,
            tuning,
        })
    }

    /// The charge ring on the ground: an outer wall at the impact size, a closing inner ring,
    /// and a low soul wash. Orange just before the leap.
    fn ring(&self, cx: &mut Ctx<'_>, warning: bool) {
        let Some(particles) = fx::particles() else {
            return;
        };
        let center = [self.spot[0], self.spot[1] + 0.05, self.spot[2]];
        let t = self.tick as f64;
        let outer = fx::ring(center, self.tuning.stomp_radius, 64, t * 0.03);
        fx::points(
            cx.host,
            cx.level,
            if warning {
                particles.flame
            } else {
                particles.sculk_soul
            },
            &outer,
        );
        let closing = fx::ring(
            lift(center, 0.4),
            self.tuning.stomp_radius * 0.55,
            40,
            -t * 0.12,
        );
        fx::points(cx.host, cx.level, particles.soul_fire_flame, &closing);
        let wash = fx::ring(
            lift(center, 0.15),
            self.tuning.stomp_radius * 0.85,
            48,
            t * 0.06,
        );
        fx::points(cx.host, cx.level, particles.soul, &wash);
        // A soul column roots the charge to the marked ground.
        if self.tick % 2 == 0 {
            let column = fx::line(lift(center, 0.2), lift(center, 5.0), 16);
            fx::points(cx.host, cx.level, particles.sculk_soul, &column);
        }
    }

    fn land(&mut self, cx: &mut Ctx<'_>) {
        let [x, y, z] = self.spot;
        let min = [
            x - self.tuning.stomp_radius,
            y - 2.0,
            z - self.tuning.stomp_radius,
        ];
        let max = [
            x + self.tuning.stomp_radius,
            y + 3.0,
            z + self.tuning.stomp_radius,
        ];
        for entity in cx
            .level
            .entities_in(&*cx.host, min, max)
            .unwrap_or_default()
        {
            if !cx.hits(entity) || cx.host.living(entity).is_none() {
                continue;
            }
            let Some(pos) = entity.position(&*cx.host) else {
                continue;
            };
            // Ground shockwave: a jump keeps the feet above it.
            if (pos[1] - y).abs() > self.tuning.stomp_ground {
                continue;
            }
            let horizontal = ((pos[0] - x).powi(2) + (pos[2] - z).powi(2)).sqrt();
            if horizontal > self.tuning.stomp_radius {
                continue;
            }
            if let Some(slot) = guarding_against(&*cx.host, entity, self.spot, KIND) {
                block(cx.host, cx.level, entity, slot, self.tuning.stomp_damage);
                continue;
            }
            KIND.hurt(
                cx.host,
                entity,
                self.tuning.stomp_damage,
                Some(cx.entity),
                Some(cx.entity),
            );
        }
        if let Some(particles) = fx::particles() {
            fx::burst(
                cx.host,
                cx.level,
                particles.large_smoke,
                self.spot,
                [2.0; 3],
                0.1,
                70,
            );
            fx::burst(
                cx.host,
                cx.level,
                particles.soul,
                self.spot,
                [1.5; 3],
                0.1,
                40,
            );
            fx::burst(
                cx.host,
                cx.level,
                particles.explosion,
                self.spot,
                [1.0; 3],
                0.0,
                3,
            );
            let ring = fx::ring(lift(self.spot, 0.2), self.tuning.stomp_radius, 48, 0.0);
            fx::points(cx.host, cx.level, particles.soul_fire_flame, &ring);
            // Expanding shockwave rings, a beat apart.
            for (index, radius) in [2.0, 4.0, 6.0, 8.0, self.tuning.stomp_radius]
                .iter()
                .enumerate()
            {
                let points = fx::ring(lift(self.spot, 0.15), *radius, 48, index as f64 * 0.25);
                let particle = if index % 2 == 0 {
                    particles.sculk_soul
                } else {
                    particles.soul_fire_flame
                };
                fx::points(cx.host, cx.level, particle, &points);
            }
            // Eight cracks thrown out across the ground.
            let mut rays = Vec::new();
            for index in 0..8 {
                let angle = index as f64 / 8.0 * std::f64::consts::TAU;
                let to = [
                    self.spot[0] + angle.cos() * self.tuning.stomp_radius,
                    self.spot[1] + 0.3,
                    self.spot[2] + angle.sin() * self.tuning.stomp_radius,
                ];
                rays.extend(fx::line(lift(self.spot, 0.3), to, 10));
            }
            fx::points(cx.host, cx.level, particles.flame, &rays);
            // A pillar of displaced souls and a high sonic ring.
            let column = fx::line(lift(self.spot, 0.5), lift(self.spot, 9.0), 28);
            fx::points(cx.host, cx.level, particles.sculk_soul, &column);
            let high = fx::ring(lift(self.spot, 1.2), 3.5, 36, 0.0);
            fx::points(cx.host, cx.level, particles.sonic_boom, &high);
            fx::burst(
                cx.host,
                cx.level,
                particles.sonic_boom,
                lift(self.spot, 1.0),
                [1.2; 3],
                0.05,
                30,
            );
        }
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:block.deepslate.break",
            self.spot,
            2.5,
            0.5,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.generic.explode",
            self.spot,
            4.0,
            0.6,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.iron_golem.attack",
            self.spot,
            3.0,
            0.5,
        );
    }
}

impl Attack for Stomp {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        let step = std::mem::replace(&mut self.step, Step::Done);
        self.step = match step {
            Step::Crouch { left } => {
                if self.tick % 3 == 0
                    && let Some(particles) = fx::particles()
                    && let Some(eyes) = cx.eyes()
                {
                    fx::burst(
                        cx.host,
                        cx.level,
                        particles.sculk_soul,
                        eyes,
                        [0.6; 3],
                        0.02,
                        4,
                    );
                    fx::burst(cx.host, cx.level, particles.smoke, eyes, [0.8; 3], 0.02, 3);
                }
                self.ring(cx, left <= self.tuning.stomp_warn);
                if left <= 1 {
                    fx::sound(
                        cx.host,
                        cx.level,
                        "minecraft:entity.zombie.ambient",
                        self.spot,
                        3.0,
                        0.6,
                    );
                    Step::Jump { t: 0 }
                } else {
                    Step::Crouch { left: left - 1 }
                }
            }
            Step::Jump { t } => {
                let p = (t + 1) as f64 / self.tuning.stomp_jump as f64;
                let at = [
                    self.spot[0],
                    self.spot[1]
                        + self.tuning.stomp_height * (p * std::f64::consts::FRAC_PI_2).sin(),
                    self.spot[2],
                ];
                cx.entity.teleport_to(cx.host, at, None);
                if let Some(particles) = fx::particles() {
                    fx::burst(
                        cx.host,
                        cx.level,
                        particles.large_smoke,
                        lift(at, 0.5),
                        [0.8; 3],
                        0.05,
                        10,
                    );
                    let ring = fx::ring(lift(at, 0.1), 2.5, 24, t as f64 * 0.2);
                    fx::points(cx.host, cx.level, particles.sculk_soul, &ring);
                    let trail = fx::line(lift(self.spot, 0.3), at, 16);
                    fx::points(cx.host, cx.level, particles.soul_fire_flame, &trail);
                }
                if t + 1 >= self.tuning.stomp_jump {
                    Step::Fall { t: 0 }
                } else {
                    Step::Jump { t: t + 1 }
                }
            }
            Step::Fall { t } => {
                let p = (t + 1) as f64 / self.tuning.stomp_fall as f64;
                let at = [
                    self.spot[0],
                    self.spot[1] + self.tuning.stomp_height * (1.0 - p * p),
                    self.spot[2],
                ];
                cx.entity.teleport_to(cx.host, at, None);
                self.ring(cx, true);
                if let Some(particles) = fx::particles() {
                    fx::burst(
                        cx.host,
                        cx.level,
                        particles.soul_fire_flame,
                        at,
                        [0.8; 3],
                        0.03,
                        6,
                    );
                    let trail = fx::line(lift(self.spot, 0.3), at, 14);
                    fx::points(cx.host, cx.level, particles.sculk_soul, &trail);
                }
                if t + 1 >= self.tuning.stomp_fall {
                    cx.entity.teleport_to(cx.host, self.spot, None);
                    self.land(cx);
                    Step::Done
                } else {
                    Step::Fall { t: t + 1 }
                }
            }
            Step::Done => Step::Done,
        };
        if matches!(self.step, Step::Done) {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
