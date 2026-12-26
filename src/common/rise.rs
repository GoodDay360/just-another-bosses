//! The shared arrival of a rising phase and the rift that opens before it.
//!
//! Every boss with a second phase falls for real, then the Rift tears open where it fell and
//! the next phase steps out (`common::phases`). The prelude ([`RiftRise`]) plays in the last
//! seconds of the silence: the boss's own icon spirals into a dark seam of portal light, the
//! seam widens, and the rift bursts. Then [`play_rise`] plays the arrival: a roar, its health
//! refilling from empty, a closing ring of souls and a shockwave that throws everyone back.
//!
//! Each boss passes its own icon, glow colour and voice, so every rift looks and sounds like
//! the boss it belongs to. The Wither's own rebirth (`bosses::wither::rebirth`) stays its own.
use mod_api::{
    ExplosionCalculator, ExplosionInteraction, ExplosionSettings, LevelRef, ServerHost,
};

use crate::common::boss::{Ctx, lift};
use crate::common::fx;
use crate::common::phases::{Phase, Prelude};

/// Ticks a rising phase spends on its arrival (roar, ring, shockwave).
pub const RISE_TICKS: i32 = 60;
/// The ticks its health bar takes to refill from empty.
const REFILL: i32 = 40;
/// The tick its shockwave goes off.
const SHOCKWAVE_AT: i32 = 44;
const SHOCKWAVE_RADIUS: f32 = 7.0;
const SHOCKWAVE_KNOCKBACK: f32 = 1.6;

/// One tick of the arrival into `phase`: a roar and its new name, its health refilling from
/// empty, souls drawn in, then a shockwave. `sound` is the boss's own voice.
pub fn play_rise(cx: &mut Ctx<'_>, tick: i32, phase: &Phase, sound: &str, key: &str) {
    if tick == 0 {
        let style = crate::common::magic::style(key);
        let ground = cx
            .position()
            .map(|p| crate::common::magic::ground(p, 0.06))
            .unwrap_or([0.0, 0.0, 0.0]);
        crate::common::cine::stage::play(
            cx.host,
            cx.dimension,
            crate::common::magic::MagicCircle::new(ground, style, RISE_TICKS)
                .with_sound()
                .sized(crate::common::magic::radius(key)),
        );
        crate::common::cine::stage::play(
            cx.host,
            cx.dimension,
            crate::common::magic::Sigil::new(ground, style, RISE_TICKS, crate::common::magic::radius(key)),
        );
    }
    let (Some(particles), Some(at)) = (fx::particles(), cx.eyes()) else {
        return;
    };
    if tick == 0 {
        crate::common::phases::apply_name(cx.host, cx.entity, phase);
        crate::common::phases::apply_size(cx.host, cx.living, phase);
        fx::sound(cx.host, cx.level, sound, at, 5.0, 0.8);
        fx::burst(cx.host, cx.level, particles.soul, at, [1.5; 3], 0.1, 60);
        fx::burst(
            cx.host,
            cx.level,
            particles.large_smoke,
            at,
            [1.0; 3],
            0.05,
            30,
        );
        // Its health starts empty and refills as it rises.
        cx.living.set_health(cx.host, 1.0);
    }
    if tick <= REFILL {
        let max = cx.living.max_health(&*cx.host).unwrap_or(20.0);
        let health = max * (tick as f32 / REFILL as f32).max(1.0 / max);
        cx.living.set_health(cx.host, health);
    }
    if tick < SHOCKWAVE_AT {
        // Souls drawn in on a shrinking ring.
        let r = 6.0 * (1.0 - tick as f64 / SHOCKWAVE_AT as f64) + 0.5;
        let ring = fx::ring(at, r, 14, tick as f64 * 0.3);
        fx::points(cx.host, cx.level, particles.soul, &ring);
        fx::burst(
            cx.host,
            cx.level,
            particles.sculk_soul,
            at,
            [0.5; 3],
            0.01,
            2,
        );
    } else if tick == SHOCKWAVE_AT {
        // A push, not a hit: no damage, no blocks broken.
        let calculator = ExplosionCalculator {
            explodes_blocks: false,
            damages_entities: false,
            knockback_multiplier: Some(SHOCKWAVE_KNOCKBACK),
            immune_blocks: None,
        };
        let blast = ExplosionSettings {
            calculator: Some(calculator),
            ..ExplosionSettings::default()
        };
        let _ = cx.level.explode(
            cx.host,
            Some(cx.entity),
            at,
            SHOCKWAVE_RADIUS,
            false,
            ExplosionInteraction::None,
            blast,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.warden.sonic_boom",
            at,
            4.0,
            0.7,
        );
    } else {
        // The wave rolls outward.
        let r = 1.5 + (tick - SHOCKWAVE_AT) as f64 * 1.2;
        let ring = fx::ring(lift(at, -1.0), r, 32, 0.0);
        fx::points(cx.host, cx.level, particles.soul_fire_flame, &ring);
    }
}

/// The rift opening before a phase rises: the boss's icon spirals into a dark seam of portal
/// light, the seam widens, and the rift bursts as the next phase steps out.
pub struct RiftRise {
    icon: &'static str,
    glow: i32,
    sound: &'static str,
    pieces: Vec<u32>,
    opened: bool,
}

impl RiftRise {
    pub fn new(icon: &'static str, glow: i32, sound: &'static str) -> Self {
        Self {
            icon,
            glow,
            sound,
            pieces: Vec::new(),
            opened: false,
        }
    }
}

impl Prelude for RiftRise {
    fn ticks(&self) -> i32 {
        70
    }

    fn tick(
        &mut self,
        host: &mut dyn ServerHost,
        dimension: &str,
        level: LevelRef,
        at: [f64; 3],
        t: i32,
    ) {
        let Some(particles) = fx::particles() else {
            return;
        };
        let total = self.ticks();
        if t == 0 {
            for index in 0..16 {
                let angle = index as f64 / 16.0 * std::f64::consts::TAU;
                let spot = [
                    at[0] + angle.cos() * 4.5,
                    at[1] + 0.6 + (index % 4) as f64 * 0.8,
                    at[2] + angle.sin() * 4.5,
                ];
                let nbt = fx::item_display(self.icon, 1.0, self.glow, 2);
                if let Some(id) =
                    fx::summon_helper(host, dimension, "minecraft:item_display", spot, nbt)
                {
                    self.pieces.push(id);
                }
            }
            fx::sound(host, level, self.sound, at, 5.0, 0.6);
            fx::sound(host, level, "minecraft:block.end_portal.spawn", at, 2.5, 0.6);
            fx::burst(host, level, particles.reverse_portal, at, [1.5; 3], 0.1, 50);
            fx::burst(host, level, particles.large_smoke, at, [1.5; 3], 0.05, 30);
        }
        let p = (t as f64 / total as f64).clamp(0.0, 1.0);
        let radius = 4.5 * (1.0 - p) + 0.35;
        for (index, id) in self.pieces.iter().enumerate() {
            let angle = index as f64 / 16.0 * std::f64::consts::TAU + t as f64 * 0.16;
            let spot = [
                at[0] + angle.cos() * radius,
                at[1] + 0.6 + (index % 4) as f64 * 0.8 * (1.0 - p) + p * 2.2,
                at[2] + angle.sin() * radius,
            ];
            if let Some(entity) = host.entity(*id) {
                entity.teleport_to(
                    host,
                    spot,
                    Some([t as f32 * 20.0 + index as f32 * 30.0, 0.0]),
                );
            }
        }
        if t % 3 == 0 {
            let ring = fx::ring(
                [at[0], at[1] + 0.12, at[2]],
                radius,
                16,
                -t as f64 * 0.2,
            );
            fx::points(host, level, particles.reverse_portal, &ring);
        }
        // The rift tears open in the last third: a vertical seam of portal light.
        if t == total * 2 / 3 && !self.opened {
            self.opened = true;
            let seam: Vec<[f64; 3]> = (0..10)
                .map(|i| [at[0], at[1] + 0.4 + i as f64 * 0.45, at[2]])
                .collect();
            fx::points(host, level, particles.reverse_portal, &seam);
            fx::points(host, level, particles.soul, &seam);
            fx::sound(host, level, "minecraft:block.end_portal.spawn", at, 3.0, 0.8);
        }
        if t + 1 >= total {
            fx::burst(host, level, particles.explosion, at, [1.0; 3], 0.0, 3);
            fx::burst(host, level, particles.large_smoke, at, [1.8; 3], 0.1, 60);
            fx::burst(host, level, particles.reverse_portal, at, [1.4; 3], 0.12, 40);
            fx::sound(host, level, self.sound, at, 4.0, 0.5);
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for id in self.pieces.drain(..) {
            fx::discard_helper(host, id);
        }
    }
}
