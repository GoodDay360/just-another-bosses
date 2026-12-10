//! The Warden's rebirth: the silence between its phases. A ring of sculk shriekers tears out
//! of the ground, an oversized sculk catalyst swells at its heart, and echo shards circle it.
//! All of it is display entities, removed as the new body rises.
use mod_api::{LevelRef, ServerHost};

use crate::common::boss::lift;
use crate::common::fx;
use crate::common::phases::Prelude;

/// The prelude's length. The phase's silence is 6 s (120 ticks): this fills the last 5 s.
const TICKS: i32 = 100;
/// The ring of shriekers, and its radius.
const RING: usize = 8;
const RING_RADIUS: f64 = 3.0;
/// Ticks a piece takes to glide up out of the ground.
const GLIDE: i32 = 4;
/// The oversized catalyst at its heart.
const CORE_AT: i32 = 6;
const CORE_DEPTH: f64 = 3.0;
const CORE_SCALE: f32 = 2.2;
/// The echo shards that circle the heart.
const SHARDS_AT: i32 = 55;
const SHARD_RADIUS: f64 = 2.0;
const SHARD_HEIGHT: f64 = 1.8;
const SHARD_SCALE: f32 = 0.8;
const SHARD_GLIDE: i32 = 2;
/// The sculk's light.
const GLOW: i32 = 0x0a5a5a;
/// The heartbeat's first gap, and its last.
const BEAT_SLOW: i32 = 14;
const BEAT_FAST: i32 = 5;

pub struct Rebirth {
    ring: [Option<u32>; RING],
    core: Option<u32>,
    shards: [Option<u32>; 3],
    next_beat: i32,
}

impl Rebirth {
    pub fn new() -> Self {
        Self {
            ring: [None; RING],
            core: None,
            shards: [None; 3],
            next_beat: 0,
        }
    }
}

impl Prelude for Rebirth {
    fn ticks(&self) -> i32 {
        TICKS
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
        let center = lift(at, 1.5);
        // Souls seeping up, faster as it comes together.
        let seep = 1 + t / 20;
        fx::burst(host, level, particles.sculk_soul, at, [1.4, 0.2, 1.4], 0.02, seep);
        if t % 3 == 0 {
            fx::burst(host, level, particles.soul, at, [1.6, 0.1, 1.6], 0.03, seep);
        }
        // A heartbeat, quickening.
        if t >= self.next_beat {
            let p = t as f32 / TICKS as f32;
            fx::sound(
                host,
                level,
                "minecraft:entity.warden.heartbeat",
                at,
                3.0,
                0.5 + 0.3 * p,
            );
            let gap = BEAT_SLOW - (BEAT_SLOW - BEAT_FAST) * t / TICKS;
            self.next_beat = t + gap;
        }
        // The ring of shriekers, tearing out one after another.
        for i in 0..RING {
            let start = i as i32 * 4;
            let angle = i as f64 / RING as f64 * std::f64::consts::TAU;
            let place = [
                at[0] + RING_RADIUS * angle.cos(),
                at[1],
                at[2] + RING_RADIUS * angle.sin(),
            ];
            if t == start {
                fx::sound(
                    host,
                    level,
                    "minecraft:block.sculk_shrieker.shriek",
                    place,
                    2.5,
                    0.7 + i as f32 * 0.05,
                );
                fx::burst(host, level, particles.sculk_soul, place, [0.3; 3], 0.05, 8);
                let nbt = fx::block_display("minecraft:sculk_shrieker", GLOW, GLIDE);
                self.ring[i] = fx::summon_helper(
                    host,
                    dimension,
                    "minecraft:block_display",
                    lift(place, -2.0),
                    nbt,
                );
            } else if t == start + 1 {
                if let Some(piece) = self.ring[i].and_then(|id| host.entity(id)) {
                    piece.teleport_to(host, place, None);
                }
            } else if t == start + GLIDE {
                fx::sound(
                    host,
                    level,
                    "minecraft:block.sculk.place",
                    lift(place, 0.5),
                    2.0,
                    0.6,
                );
            }
        }
        // The catalyst at its heart, rising out of the ground.
        if t == CORE_AT {
            fx::sound(
                host,
                level,
                "minecraft:block.sculk_catalyst.bloom",
                at,
                3.0,
                0.6,
            );
            let mut nbt =
                fx::block_display("minecraft:sculk_catalyst", GLOW, GLIDE + CORE_DEPTH as i32);
            fx::set_transformation(
                &mut nbt,
                [0.0, 0.0, 0.0, 1.0],
                [-CORE_SCALE * 0.5, 0.0, -CORE_SCALE * 0.5],
                CORE_SCALE,
            );
            self.core = fx::summon_helper(
                host,
                dimension,
                "minecraft:block_display",
                lift(at, -CORE_DEPTH),
                nbt,
            );
        } else if t == CORE_AT + 1 {
            if let Some(core) = self.core.and_then(|id| host.entity(id)) {
                core.teleport_to(host, at, None);
            }
        } else if t == CORE_AT + GLIDE + CORE_DEPTH as i32 {
            fx::sound(host, level, "minecraft:block.sculk.place", at, 3.0, 0.5);
            fx::burst(host, level, particles.sculk_soul, at, [0.8; 3], 0.05, 20);
        }
        // Echo shards circle the heart, then dive into it.
        if t == SHARDS_AT {
            for i in 0..3 {
                let nbt = fx::item_display("minecraft:echo_shard", SHARD_SCALE, GLOW, SHARD_GLIDE);
                self.shards[i] = fx::summon_helper(
                    host,
                    dimension,
                    "minecraft:item_display",
                    orbit(at, t, i),
                    nbt,
                );
            }
            fx::sound(
                host,
                level,
                "minecraft:block.sculk_shrieker.shriek",
                center,
                3.0,
                1.2,
            );
        }
        if t > SHARDS_AT {
            for i in 0..3 {
                let Some(shard) = self.shards[i].and_then(|id| host.entity(id)) else {
                    continue;
                };
                let to = if t >= TICKS - 8 {
                    let p = smooth((t - (TICKS - 8)) as f64 / 7.0);
                    lerp(orbit(at, t, i), center, p)
                } else {
                    orbit(at, t, i)
                };
                shard.teleport_to(host, to, Some([t as f32 * 28.0, 0.0]));
                if t % 2 == 0 {
                    fx::burst(host, level, particles.sculk_soul, to, [0.15; 3], 0.0, 1);
                }
            }
        }
        // The last beat: it comes together.
        if t == TICKS - 1 {
            fx::sound(
                host,
                level,
                "minecraft:entity.warden.sonic_charge",
                center,
                3.0,
                0.6,
            );
            fx::sound(
                host,
                level,
                "minecraft:entity.warden.roar",
                at,
                5.0,
                0.7,
            );
            fx::burst(host, level, particles.sculk_soul, center, [1.2; 3], 0.1, 40);
            let ring = fx::ring(center, 3.5, 24, 0.0);
            fx::points(host, level, particles.soul, &ring);
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for id in self.ring.iter_mut().filter_map(Option::take) {
            fx::discard_helper(host, id);
        }
        if let Some(id) = self.core.take() {
            fx::discard_helper(host, id);
        }
        for id in self.shards.iter_mut().filter_map(Option::take) {
            fx::discard_helper(host, id);
        }
    }
}

/// Where shard `i` circles at tick `t`.
fn orbit(at: [f64; 3], t: i32, i: usize) -> [f64; 3] {
    let angle = t as f64 * 0.12 + i as f64 * std::f64::consts::TAU / 3.0;
    let bob = (t as f64 * 0.2 + i as f64).sin() * 0.2;
    [
        at[0] + SHARD_RADIUS * angle.cos(),
        at[1] + SHARD_HEIGHT + bob,
        at[2] + SHARD_RADIUS * angle.sin(),
    ]
}

fn lerp(a: [f64; 3], b: [f64; 3], p: f64) -> [f64; 3] {
    [
        a[0] + (b[0] - a[0]) * p,
        a[1] + (b[1] - a[1]) * p,
        a[2] + (b[2] - a[2]) * p,
    ]
}

/// Eases 0..1 in and out.
fn smooth(p: f64) -> f64 {
    let p = p.clamp(0.0, 1.0);
    p * p * (3.0 - 2.0 * p)
}
