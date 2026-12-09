//! The Wither rebuilding itself between phases, the way players build one: four soul sand
//! blocks rise out of the dark into a T, three wither skeleton skulls circle it and slam down
//! one by one, and as the third lands the next phase rises (`super::rise`).
//!
//! Plays at the spot it fell, in the last seconds of the silence (`phases::Prelude`): there's
//! no Wither then, so everything is display entities and particles. Souls seep up the whole
//! time, faster as it comes together; each piece arrives in a burst.
//!
//! Its soul fire burns: a ring on the ground marks the zone, and once it has shown for a
//! moment, players inside take a hit every second until the Wither rises (never enough to kill
//! outright; stepping out is safe).
use crate::common::config;
use crate::common::damage;
use std::f64::consts::TAU;

use mod_api::{LevelRef, ServerHost};

use crate::common::boss::lift;
use crate::common::fx;
use crate::common::phases::Prelude;

/// Its length, in ticks: it ends as the next phase rises.
pub const TICKS: i32 = 290;

/// The T, from the spot it fell: the stem, then the bar from the middle out.
const BLOCKS: [[f64; 3]; 4] = [
    [0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [-1.0, 1.0, 0.0],
    [1.0, 1.0, 0.0],
];
/// The ticks each block appears, and how far below its place it starts.
const BLOCK_AT: [i32; 4] = [30, 62, 90, 118];
const BLOCK_DEPTH: f64 = 3.0;
/// Ticks a block takes to rise into place.
const BLOCK_GLIDE: i32 = 26;
const BLOCK: &str = "minecraft:soul_sand";

/// The tick the skulls appear, circling; the ticks each slams onto its block.
const SKULLS_AT: i32 = 150;
const SLAM_AT: [i32; 3] = [200, 228, 256];
/// Before its slam a skull leaves the circle: it drifts over its block for `GATHER` ticks,
/// hangs there trembling, `HOVER_HEIGHT` above it, then drops. `HOVER` ticks in all.
const HOVER: i32 = 22;
const GATHER: i32 = 10;
const HOVER_HEIGHT: f64 = 2.5;
const ORBIT_RADIUS: f64 = 4.0;
const ORBIT_HEIGHT: f64 = 3.5;
/// Radians per tick the skulls circle.
const ORBIT_SPEED: f64 = 0.12;
const SKULL: &str = "minecraft:wither_skeleton_skull";
const SKULL_SCALE: f32 = 2.0;
/// Ticks between a skull's teleports while it circles (smooth), and as it slams (fast).
const SKULL_GLIDE: i32 = 2;

/// The soul-blue glow of every piece.
const GLOW: i32 = 0x3FE0FF;

/// Heartbeats: the first and the shortest gap between them, in ticks.
const BEAT_SLOW: i32 = 32;
const BEAT_FAST: i32 = 10;

pub const CONFIG: &str = "\
[rebirth]
# While the Wither rebuilds itself, soul fire burns around it: players inside this radius
# (blocks, shown by a ring) take this much damage every second (armor doesn't help). 0 for none.
aura_radius = 6.0
aura_damage = 4.0
";

/// Ticks the ring shows before it burns, and between its hits.
const AURA_GRACE: i32 = 20;
const AURA_EVERY: i32 = 20;
/// How far above and below the spot the aura reaches.
const AURA_HEIGHT: f64 = 4.0;
/// Soul fire: soul damage (armor doesn't help).
const AURA_KIND: damage::Kind = damage::Kind::Soul;

#[derive(Default)]
pub struct Rebirth {
    /// The aura's radius and damage per hit, read when it starts.
    aura_radius: f64,
    aura_damage: f32,
    blocks: [Option<u32>; 4],
    skulls: [Option<u32>; 3],
    /// The tick of the next heartbeat.
    next_beat: i32,
}

impl Rebirth {
    pub fn new() -> Self {
        let values = config::current(super::NAME);
        Self {
            aura_radius: values.ranged("rebirth.aura_radius", 6.0, 0.0, 64.0),
            aura_damage: values.ranged("rebirth.aura_damage", 4.0, 0.0, 1000.0) as f32,
            ..Self::default()
        }
    }

    /// The burning ring, and its hit on the players inside once a second.
    fn aura(
        &self,
        host: &mut dyn ServerHost,
        level: LevelRef,
        at: [f64; 3],
        t: i32,
        flame: mod_api::ParticleKey,
    ) {
        if self.aura_radius <= 0.0 || self.aura_damage <= 0.0 {
            return;
        }
        if t % 3 == 0 {
            let n = (self.aura_radius * 6.0) as usize;
            let ring = fx::ring(lift(at, 0.1), self.aura_radius, n, t as f64 * 0.05);
            fx::points(host, level, flame, &ring);
        }
        if t < AURA_GRACE || (t - AURA_GRACE) % AURA_EVERY != 0 {
            return;
        }
        let players = level.online_players(&*host).unwrap_or_default();
        for player in players {
            let playing = player.is_creative(&*host) == Some(false)
                && player.is_spectator(&*host) == Some(false);
            let Some(pos) = player.entity().position(&*host) else {
                continue;
            };
            let flat = ((pos[0] - at[0]).powi(2) + (pos[2] - at[2]).powi(2)).sqrt();
            if playing && flat <= self.aura_radius && (pos[1] - at[1]).abs() <= AURA_HEIGHT {
                player.entity().hurt(
                    host,
                    AURA_KIND.damage_type(false),
                    self.aura_damage,
                    None,
                    None,
                );
                fx::sound(
                    host,
                    level,
                    "minecraft:block.soul_sand.break",
                    pos,
                    1.0,
                    0.5,
                );
            }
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
        self.aura(host, level, at, t, particles.soul_fire_flame);

        // Souls seeping up out of the ground, faster as it comes together.
        let seep = 1 + t / 20;
        fx::burst(
            host,
            level,
            particles.sculk_soul,
            at,
            [1.2, 0.2, 1.2],
            0.02,
            seep,
        );
        if t % 3 == 0 {
            fx::burst(host, level, particles.soul, at, [1.5, 0.1, 1.5], 0.03, seep);
        }
        if t == 0 {
            fx::sound(host, level, "minecraft:particle.soul_escape", at, 3.0, 0.5);
        }
        // A heartbeat, quickening as the body comes together.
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

        // The soul sand rises into a T.
        for (i, &start) in BLOCK_AT.iter().enumerate() {
            let place = add(at, BLOCKS[i]);
            if t == start {
                fx::sound(
                    host,
                    level,
                    "minecraft:block.soul_sand.break",
                    place,
                    2.5,
                    0.5,
                );
                let nbt = fx::block_display(BLOCK, GLOW, BLOCK_GLIDE);
                let below = lift(place, -BLOCK_DEPTH);
                self.blocks[i] =
                    fx::summon_helper(host, dimension, "minecraft:block_display", below, nbt);
            } else if t == start + 1 {
                // A tick after it appears, so the client glides it up.
                if let Some(block) = self.blocks[i].and_then(|id| host.entity(id)) {
                    block.teleport_to(host, place, None);
                }
            } else if t > start && t < start + BLOCK_GLIDE {
                // A trail of souls as it rises.
                let p = (t - start) as f64 / BLOCK_GLIDE as f64;
                let rising = lift(place, -BLOCK_DEPTH * (1.0 - p) + 0.5);
                fx::burst(
                    host,
                    level,
                    particles.soul_fire_flame,
                    rising,
                    [0.4, 0.2, 0.4],
                    0.01,
                    3,
                );
            } else if t == start + BLOCK_GLIDE {
                // Locked in place.
                let middle = lift(place, 0.5);
                fx::sound(
                    host,
                    level,
                    "minecraft:block.soul_sand.place",
                    middle,
                    3.0,
                    0.6,
                );
                fx::sound(
                    host,
                    level,
                    "minecraft:block.respawn_anchor.charge",
                    middle,
                    1.5,
                    0.6 + i as f32 * 0.15,
                );
                fx::burst(host, level, particles.soul, middle, [0.5; 3], 0.05, 12);
                fx::burst(
                    host,
                    level,
                    particles.large_smoke,
                    middle,
                    [0.4; 3],
                    0.02,
                    4,
                );
            }
        }

        // The skulls circle it, then slam down one by one.
        if t == SKULLS_AT {
            fx::sound(
                host,
                level,
                "minecraft:entity.wither.ambient",
                center,
                3.0,
                0.5,
            );
            for i in 0..3 {
                let from = orbit(at, t, i);
                fx::burst(
                    host,
                    level,
                    particles.soul_fire_flame,
                    from,
                    [0.3; 3],
                    0.05,
                    10,
                );
                let nbt = fx::item_display(SKULL, SKULL_SCALE, GLOW, SKULL_GLIDE);
                self.skulls[i] =
                    fx::summon_helper(host, dimension, "minecraft:item_display", from, nbt);
            }
        }
        if t > SKULLS_AT {
            for i in 0..3 {
                let Some(skull) = self.skulls[i].and_then(|id| host.entity(id)) else {
                    continue;
                };
                // On top of its block of the T's bar.
                let seat = lift(add(at, BLOCKS[i + 1]), 1.5);
                let hover_from = SLAM_AT[i] - HOVER;
                let above = lift(seat, HOVER_HEIGHT);
                if t < hover_from {
                    let from = orbit(at, t, i);
                    let yaw = ((t as f64 * ORBIT_SPEED).to_degrees() % 360.0) as f32;
                    skull.teleport_to(host, from, Some([yaw, 0.0]));
                    fx::burst(
                        host,
                        level,
                        particles.soul_fire_flame,
                        from,
                        [0.15; 3],
                        0.0,
                        1,
                    );
                } else if t < SLAM_AT[i] {
                    let k = t - hover_from;
                    let to = if k < GATHER {
                        // Drifting out of the circle to hang over its block.
                        let p = smooth((k + 1) as f64 / GATHER as f64);
                        lerp(orbit(at, hover_from, i), above, p)
                    } else {
                        // Trembling harder and harder.
                        let shake = 0.04 + 0.01 * (k - GATHER) as f64;
                        let side = if k % 2 == 0 { shake } else { -shake };
                        [above[0] + side, above[1], above[2] - side]
                    };
                    skull.teleport_to(host, to, Some([0.0, 0.0]));
                    if k == GATHER {
                        fx::sound(
                            host,
                            level,
                            "minecraft:entity.wither_skeleton.ambient",
                            to,
                            2.5,
                            0.5,
                        );
                    }
                    if k >= GATHER {
                        fx::burst(host, level, particles.soul, to, [0.3; 3], 0.02, 2);
                        fx::burst(
                            host,
                            level,
                            particles.soul_fire_flame,
                            to,
                            [0.2; 3],
                            0.01,
                            1,
                        );
                    }
                } else if t == SLAM_AT[i] {
                    skull.teleport_to(host, seat, Some([0.0, 0.0]));
                    fx::points(host, level, particles.soul, &fx::line(above, seat, 10));
                } else if t == SLAM_AT[i] + SKULL_GLIDE {
                    fx::sound(
                        host,
                        level,
                        "minecraft:entity.wither.break_block",
                        seat,
                        2.0,
                        0.6,
                    );
                    fx::sound(host, level, "minecraft:entity.wither.shoot", seat, 2.5, 0.5);
                    fx::burst(
                        host,
                        level,
                        particles.soul_fire_flame,
                        seat,
                        [0.4; 3],
                        0.08,
                        20,
                    );
                    fx::burst(host, level, particles.sculk_soul, seat, [0.3; 3], 0.05, 10);
                    let ring = fx::ring(lift(seat, -0.4), 1.2, 16, 0.0);
                    fx::points(host, level, particles.soul, &ring);
                }
            }
        }

        // Complete: soul fire swirls in, tighter and tighter, until it rises.
        let last = SLAM_AT[2] + SKULL_GLIDE;
        if t == last {
            fx::sound(
                host,
                level,
                "minecraft:block.respawn_anchor.set_spawn",
                center,
                3.0,
                0.5,
            );
        }
        if t > last {
            let p = (t - last) as f64 / (TICKS - last) as f64;
            let ring = fx::ring(center, 3.5 * (1.0 - p) + 0.3, 20, t as f64 * 0.4);
            fx::points(host, level, particles.soul_fire_flame, &ring);
            fx::burst(host, level, particles.sculk_soul, center, [0.6; 3], 0.02, 4);
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for id in self
            .blocks
            .iter_mut()
            .chain(self.skulls.iter_mut())
            .filter_map(Option::take)
        {
            fx::discard_helper(host, id);
        }
    }
}

/// Where skull `i` circles at tick `t`.
fn orbit(at: [f64; 3], t: i32, i: usize) -> [f64; 3] {
    let angle = t as f64 * ORBIT_SPEED + i as f64 * TAU / 3.0;
    let bob = (t as f64 * 0.3 + i as f64).sin() * 0.3;
    [
        at[0] + ORBIT_RADIUS * angle.cos(),
        at[1] + ORBIT_HEIGHT + bob,
        at[2] + ORBIT_RADIUS * angle.sin(),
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

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_piece_lands_before_the_rise() {
        assert!(BLOCK_AT.iter().all(|&at| at + BLOCK_GLIDE < SKULLS_AT));
        assert!(
            SLAM_AT
                .windows(2)
                .all(|w| w[0] + SKULL_GLIDE < w[1] - HOVER)
        );
        assert!(SLAM_AT[0] - HOVER > SKULLS_AT && GATHER < HOVER);
        assert!(SLAM_AT[2] + SKULL_GLIDE < TICKS);
    }
}
