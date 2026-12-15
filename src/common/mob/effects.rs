//! the common::mob brain's final-death burst: the body's icon pieces implode, then scatter and are gone.
//! The displays are the mod's helpers, so a crash or a quit with the burst playing is swept.
use std::sync::Mutex;

use mod_api::{ServerHost, Tag};

use crate::common::boss::{Ctx, lift};
use crate::common::fx;

use super::profile::Profile;

const IMPLODE: i32 = 15;
const SCATTER: i32 = 35;
/// The most death bursts with animated pieces at once: a sudden pile-up of deaths plays its
/// sound and particles, but does not keep spawning helpers.
const MAX_BURSTS: usize = 3;

struct Burst {
    dimension: String,
    center: [f64; 3],
    tick: i32,
    particle: super::profile::P,
    burst_particle: super::profile::P,
    sound: &'static str,
    pieces: Vec<u32>,
}

static BURSTS: Mutex<Vec<Burst>> = Mutex::new(Vec::new());

/// Starts the burst for a dying boss.
pub fn start_death(cx: &mut Ctx<'_>, profile: &'static Profile) {
    let Some(at) = cx.position() else {
        return;
    };
    let center = lift(at, 1.4);
    let animate = BURSTS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .len()
        < MAX_BURSTS;
    let display = profile.death.display.unwrap_or(profile.advancement.icon);
    let mut pieces = Vec::new();
    if animate {
        for index in 0..profile.death.pieces.max(1) {
            let angle = index as f64 / profile.death.pieces.max(1) as f64
                * std::f64::consts::TAU;
            let here = [
                center[0] + angle.cos() * 2.8,
                center[1] + (index % 5) as f64 * 0.8,
                center[2] + angle.sin() * 2.8,
            ];
            let mut nbt = if let Some(block) = display.strip_prefix("block:") {
                fx::block_display(block, profile.death.glow, 2)
            } else {
                fx::item_display(display, 0.8, profile.death.glow, 2)
            };
            nbt.insert("Glowing".into(), Tag::Byte(1));
            let kind = if display.starts_with("block:") {
                "minecraft:block_display"
            } else {
                "minecraft:item_display"
            };
            if let Some(id) = fx::summon_helper(cx.host, cx.dimension, kind, here, nbt) {
                pieces.push(id);
            }
        }
    }
    if let Some(key) = profile.death.particle.key() {
        fx::burst(cx.host, cx.level, key, center, [2.0; 3], 0.1, 60);
    }
    fx::sound(cx.host, cx.level, profile.death.sound, center, 4.0, 0.6);
    if !animate {
        return;
    }
    BURSTS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .push(Burst {
            dimension: cx.dimension.to_owned(),
            center,
            tick: 0,
            particle: profile.death.particle,
            burst_particle: profile.death.burst,
            sound: profile.death.sound,
            pieces,
        });
}

/// Ticks every burst; called from the server tick.
pub fn tick(host: &mut dyn ServerHost) {
    let bursts = {
        let mut bursts = BURSTS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        std::mem::take(&mut *bursts)
    };
    if bursts.is_empty() {
        return;
    }
    let mut keep = Vec::new();
    for mut burst in bursts {
        burst.tick += 1;
        let t = burst.tick;
        let total = IMPLODE + SCATTER;
        for (index, id) in burst.pieces.iter().enumerate() {
            let angle = index as f64 / burst.pieces.len().max(1) as f64
                * std::f64::consts::TAU;
            let at = if t <= IMPLODE {
                let p = t as f64 / IMPLODE as f64;
                [
                    burst.center[0] + angle.cos() * 2.8 * (1.0 - p),
                    burst.center[1] + (index % 5) as f64 * 0.8 * (1.0 - p),
                    burst.center[2] + angle.sin() * 2.8 * (1.0 - p),
                ]
            } else {
                let e = (t - IMPLODE) as f64;
                let speed = 0.25 + (index % 4) as f64 * 0.12;
                let up = 0.15 + (index % 3) as f64 * 0.1;
                [
                    burst.center[0] + angle.cos() * speed * e,
                    burst.center[1] + up * e - 0.015 * e * e,
                    burst.center[2] + angle.sin() * speed * e,
                ]
            };
            if let Some(entity) = host.entity(*id) {
                entity.teleport_to(
                    host,
                    at,
                    Some([t as f32 * 30.0 + index as f32 * 17.0, 0.0]),
                );
            }
        }
        if t >= total {
            for id in burst.pieces.drain(..) {
                fx::discard_helper(host, id);
            }
            continue;
        }
        if let Some(level) = host.level(&burst.dimension) {
            if t == IMPLODE {
                if let Some(key) = burst.burst_particle.key() {
                    fx::burst(host, level, key, burst.center, [2.4; 3], 0.1, 70);
                }
                if let Some(key) = burst.particle.key() {
                    fx::burst(host, level, key, burst.center, [1.8; 3], 0.1, 50);
                }
                fx::sound(host, level, burst.sound, burst.center, 4.0, 0.5);
            } else if t % 5 == 0
                && let Some(key) = burst.particle.key()
            {
                fx::burst(host, level, key, burst.center, [1.2; 3], 0.04, 12);
            }
        }
        keep.push(burst);
    }
    BURSTS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .extend(keep);
}

/// The server is stopping: remove every piece still playing.
pub fn forget(host: &mut dyn ServerHost) {
    let bursts = {
        let mut bursts = BURSTS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        std::mem::take(&mut *bursts)
    };
    for mut burst in bursts {
        for id in burst.pieces.drain(..) {
            fx::discard_helper(host, id);
        }
    }
}
