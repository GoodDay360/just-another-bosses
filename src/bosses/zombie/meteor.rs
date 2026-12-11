//! The Hollow at half health: it becomes a meteor. The lord turns invisible and is carried high
//! above a random nearby player by a glowing block display, then falls as one. It is a one-time
//! transformation, and the impact is a wide physical crater.
//!
//! The display is a helper (tagged `FX_TAG`) and is removed here, in `clean_up`, and by the
//! sweep if a crash saves it. The lord's invisibility is removed with it.
use mod_api::{ActiveEffect, HostBlockStates, ServerHost};

use crate::common::boss::{Attack, Ctx, Progress, distance, keeps_items, lift};
use crate::common::damage::Kind;
use crate::common::fx;
use crate::common::rng::Rng;

use super::Tuning;

const METEOR_GLOW: i32 = 0xFF6A00;

pub struct Meteor {
    boss: u32,
    spot: [f64; 3],
    /// The 45°-high point it appears at and hovers from.
    start: [f64; 3],
    display: Option<u32>,
    tick: i32,
    tuning: Tuning,
}

impl Meteor {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, tuning: Tuning) -> Option<Self> {
        let target = cx.pick_target(rng, tuning.meteor_range, None)?;
        let at = target.position(&*cx.host)?;
        let spot = cx.ground_below(at, 3.0, 10.0).unwrap_or(at);
        // A random direction, one `height` out and `height` up: a 45° approach.
        let angle = rng.unit() * std::f64::consts::TAU;
        let start = [
            spot[0] + angle.cos() * tuning.meteor_height,
            spot[1] + tuning.meteor_height,
            spot[2] + angle.sin() * tuning.meteor_height,
        ];
        // The lord is the meteor's core: hide the body and lift it with the display.
        if let Some(effect) = cx.host.effect_key("minecraft:invisibility") {
            let hide = ActiveEffect::new(effect, -1, 0, false, false, false);
            cx.living.add_effect(cx.host, &hide);
        }
        cx.entity.teleport_to(cx.host, start, None);
        let mut nbt = fx::block_display("minecraft:magma_block", METEOR_GLOW, 2);
        fx::set_transformation(
            &mut nbt,
            [0.0, 0.0, 0.0, 1.0],
            [-0.5, 0.0, -0.5],
            tuning.meteor_scale,
        );
        let display = fx::summon_helper(
            cx.host,
            cx.dimension,
            "minecraft:block_display",
            lift(start, 2.0),
            nbt,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.ender_dragon.growl",
            start,
            4.0,
            0.5,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.wither.spawn",
            start,
            3.0,
            0.6,
        );
        Some(Self {
            boss: cx.entity.id(),
            spot,
            start,
            display,
            tick: 0,
            tuning,
        })
    }

    fn move_display(&mut self, cx: &mut Ctx<'_>, at: [f64; 3]) {
        if let Some(display) = self.display.and_then(|id| cx.host.entity(id)) {
            display.teleport_to(cx.host, at, None);
        }
    }

    fn ring(&self, cx: &mut Ctx<'_>, warning: bool) {
        let Some(particles) = fx::particles() else {
            return;
        };
        let center = [self.spot[0], self.spot[1] + 0.1, self.spot[2]];
        let points = fx::ring(
            center,
            self.tuning.meteor_radius,
            64,
            self.tick as f64 * 0.05,
        );
        let particle = if warning {
            particles.flame
        } else {
            particles.soul
        };
        fx::points(cx.host, cx.level, particle, &points);
    }

    fn trail(&self, cx: &mut Ctx<'_>, at: [f64; 3]) {
        let Some(particles) = fx::particles() else {
            return;
        };
        fx::burst(cx.host, cx.level, particles.flame, at, [1.6; 3], 0.05, 22);
        fx::burst(
            cx.host,
            cx.level,
            particles.soul_fire_flame,
            at,
            [1.4; 3],
            0.05,
            18,
        );
        fx::burst(
            cx.host,
            cx.level,
            particles.large_smoke,
            at,
            [1.4; 3],
            0.03,
            18,
        );
        fx::burst(cx.host, cx.level, particles.smoke, at, [1.2; 3], 0.02, 10);
        if self.tick % 2 == 0 {
            fx::burst(cx.host, cx.level, particles.explosion, at, [0.8; 3], 0.0, 2);
        }
        // The long plume it drags behind it, toward where it came from.
        let (dx, dy, dz) = (
            self.start[0] - at[0],
            self.start[1] - at[1],
            self.start[2] - at[2],
        );
        let len = (dx * dx + dy * dy + dz * dz).sqrt().max(0.01);
        let (ux, uy, uz) = (dx / len, dy / len, dz / len);
        let plume = fx::line(
            lift(at, 1.0),
            [
                at[0] + ux * 14.0,
                at[1] + uy * 14.0 + 5.0,
                at[2] + uz * 14.0,
            ],
            28,
        );
        fx::points(cx.host, cx.level, particles.large_smoke, &plume);
        let fire = fx::line(
            lift(at, 0.8),
            [at[0] + ux * 6.0, at[1] + uy * 6.0 + 2.0, at[2] + uz * 6.0],
            16,
        );
        fx::points(cx.host, cx.level, particles.flame, &fire);
    }

    fn land(&mut self, cx: &mut Ctx<'_>) {
        let [x, y, z] = self.spot;
        let min = [
            x - self.tuning.meteor_radius,
            y - 3.0,
            z - self.tuning.meteor_radius,
        ];
        let max = [
            x + self.tuning.meteor_radius,
            y + 4.0,
            z + self.tuning.meteor_radius,
        ];
        for entity in cx
            .level
            .entities_in(&*cx.host, min, max)
            .unwrap_or_default()
        {
            if !cx.hits(entity) || cx.host.living(entity).is_none() {
                continue;
            }
            let Some(at) = entity.position(&*cx.host) else {
                continue;
            };
            let hit = distance(at, self.spot);
            if hit > self.tuning.meteor_radius {
                continue;
            }
            let falloff = 1.0 - (hit / self.tuning.meteor_radius) * 0.5;
            Kind::Physical.hurt(
                cx.host,
                entity,
                self.tuning.meteor_damage * falloff as f32,
                Some(cx.entity),
                Some(cx.entity),
            );
        }
        self.crater(cx);
        if let Some(particles) = fx::particles() {
            fx::burst(
                cx.host,
                cx.level,
                particles.explosion,
                self.spot,
                [4.0; 3],
                0.1,
                8,
            );
            fx::burst(
                cx.host,
                cx.level,
                particles.large_smoke,
                self.spot,
                [5.0; 3],
                0.1,
                220,
            );
            fx::burst(
                cx.host,
                cx.level,
                particles.soul_fire_flame,
                self.spot,
                [4.0; 3],
                0.1,
                140,
            );
            fx::burst(
                cx.host,
                cx.level,
                particles.flame,
                self.spot,
                [4.0; 3],
                0.1,
                100,
            );
            fx::burst(
                cx.host,
                cx.level,
                particles.sculk_soul,
                lift(self.spot, 1.0),
                [3.0; 3],
                0.1,
                80,
            );
            // The shockwave runs well past the damage ring.
            for (index, radius) in [4.0, 8.0, 12.0, 16.0].iter().enumerate() {
                let points = fx::ring(lift(self.spot, 0.2), *radius, 64, index as f64 * 0.3);
                let particle = if index % 2 == 0 {
                    particles.soul_fire_flame
                } else {
                    particles.flame
                };
                fx::points(cx.host, cx.level, particle, &points);
            }
            let pillar = fx::line(lift(self.spot, 0.5), lift(self.spot, 24.0), 40);
            fx::points(cx.host, cx.level, particles.sculk_soul, &pillar);
            for (height, radius) in [(4.0, 6.0), (8.0, 4.0), (12.0, 2.0)] {
                let dome = fx::ring(lift(self.spot, height), radius, 32, 0.0);
                fx::points(cx.host, cx.level, particles.large_smoke, &dome);
            }
            fx::burst(
                cx.host,
                cx.level,
                particles.sonic_boom,
                lift(self.spot, 1.5),
                [3.0; 3],
                0.05,
                70,
            );
        }
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.generic.explode",
            self.spot,
            8.0,
            0.4,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.warden.sonic_boom",
            self.spot,
            7.0,
            0.4,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.ender_dragon.growl",
            self.spot,
            6.0,
            0.4,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.lightning_bolt.thunder",
            self.spot,
            6.0,
            0.4,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.wither.break_block",
            self.spot,
            5.0,
            0.4,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:block.deepslate.break",
            self.spot,
            3.0,
            0.4,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.iron_golem.attack",
            self.spot,
            3.0,
            0.4,
        );
    }

    /// A shallow crater: breakable blocks around the impact are torn away with no drops.
    fn crater(&self, cx: &mut Ctx<'_>) {
        let feet = [self.spot[0], self.spot[1], self.spot[2]];
        let (x, y, z) = (
            feet[0].floor() as i32,
            feet[1].floor() as i32,
            feet[2].floor() as i32,
        );
        for dx in -self.tuning.meteor_crater..=self.tuning.meteor_crater {
            for dz in -self.tuning.meteor_crater..=self.tuning.meteor_crater {
                if dx * dx + dz * dz > self.tuning.meteor_crater * self.tuning.meteor_crater {
                    continue;
                }
                for dy in -1..=3 {
                    let at = [x + dx, y + dy, z + dz];
                    let Some(state) = cx.level.block_state(&*cx.host, at) else {
                        continue;
                    };
                    let states = cx.host.block_states();
                    if states.replaceable(state) != Some(false) {
                        continue;
                    }
                    if states.destroy_speed(state).is_some_and(|speed| speed < 0.0) {
                        continue;
                    }
                    if keeps_items(cx, state) {
                        continue;
                    }
                    let _ = cx.level.destroy_block(cx.host, at, false, None, false);
                }
            }
        }
    }

    fn remove_hide(&mut self, cx: &mut Ctx<'_>) {
        if let Some(effect) = cx.host.effect_key("minecraft:invisibility") {
            cx.living.remove_effect(cx.host, effect);
        }
    }
}

impl Attack for Meteor {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        // The delay: it hangs high on its 45° line while the rumble plays, so the players lose
        // track of it and have to wonder where it will come from.
        if self.tick <= self.tuning.meteor_hover {
            let bob = (self.tick as f64 * 0.15).sin() * 0.7;
            let at = [self.start[0], self.start[1] + bob, self.start[2]];
            cx.entity.teleport_to(cx.host, at, None);
            self.move_display(cx, lift(at, 2.0));
            self.trail(cx, lift(at, 2.0));
            self.ring(cx, false);
            if self.tick % 10 == 0 {
                fx::sound(
                    cx.host,
                    cx.level,
                    "minecraft:entity.blaze.burn",
                    at,
                    2.4,
                    0.4,
                );
                fx::sound(
                    cx.host,
                    cx.level,
                    "minecraft:entity.warden.heartbeat",
                    at,
                    3.0,
                    0.3,
                );
            }
            return Progress::Running;
        }
        let p = ((self.tick - self.tuning.meteor_hover) as f64 / self.tuning.meteor_fall as f64)
            .min(1.0);
        let at = [
            self.start[0] + (self.spot[0] - self.start[0]) * p,
            self.start[1] + (self.spot[1] - self.start[1]) * p,
            self.start[2] + (self.spot[2] - self.start[2]) * p,
        ];
        cx.entity.teleport_to(cx.host, at, None);
        self.move_display(cx, lift(at, 2.0));
        self.trail(cx, lift(at, 2.0));
        self.ring(
            cx,
            self.tick
                > self.tuning.meteor_hover + self.tuning.meteor_fall - self.tuning.meteor_warn,
        );
        // A halo turns around the stone. Nothing points down at the landing: it must appear
        // out of the sky, not trace a line to where it will hit.
        if self.tick % 5 == 0
            && let Some(particles) = fx::particles()
        {
            let halo = fx::ring(at, 2.2, 24, self.tick as f64 * 0.3);
            fx::points(cx.host, cx.level, particles.sculk_soul, &halo);
        }
        if self.tick % 10 == 0 {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.blaze.burn",
                at,
                2.6,
                0.4,
            );
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.warden.heartbeat",
                at,
                3.0,
                0.3,
            );
        }
        if self.tick >= self.tuning.meteor_hover + self.tuning.meteor_fall {
            cx.entity.teleport_to(cx.host, self.spot, None);
            if let Some(display) = self.display.take() {
                fx::discard_helper(cx.host, display);
            }
            self.land(cx);
            self.remove_hide(cx);
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(display) = self.display.take() {
            fx::discard_helper(host, display);
        }
        if let Some(living) = host
            .entity(self.boss)
            .and_then(|entity| host.living(entity))
        {
            if let Some(effect) = host.effect_key("minecraft:invisibility") {
                living.remove_effect(host, effect);
            }
        }
        // The lord must not be left in the sky if the fight ends mid-fall.
        if let Some(entity) = host.entity(self.boss) {
            let _ = entity.teleport_to(host, self.spot, None);
        }
    }
}
