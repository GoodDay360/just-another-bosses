//! The Rimebound Archer's shared palette and geometry: how its dangers are drawn (cold blue
//! while it aims, frost-white once locked), the ground under a mark, and the two ways the
//! arena answers it — cover that stops a lane, and heat that melts its rime.
use std::sync::{Arc, Mutex};

use crate::common::boss::Ctx;
use crate::common::cine::look::Look;
use crate::common::cine::shape::{self, P};
use crate::common::cine::tell::{self, Palette};
use crate::common::config;
use crate::common::rng::Rng;

/// A danger still being aimed: cold blue.
pub const AIM: u32 = 0x7FC8F8;
/// A danger locked in: frost-white.
pub const LOCKED: u32 = 0xEAF8FF;
/// The archer's telegraph palette (blue aims, white locks in the last 9 ticks).
pub const PALETTE: Palette = Palette::new(Look::dust(AIM, 1.4), Look::dust(LOCKED, 1.8), 9);

/// The summoned watch, shared between the brain (which prunes and cleans it) and the call.
pub type AddList = Arc<Mutex<Vec<u32>>>;

/// One of the archer's tuning numbers from its config file.
pub fn value(key: &str, default: f64, lo: f64, hi: f64) -> f64 {
    config::current(super::NAME).ranged(key, default, lo, hi)
}

/// A wind-up that never keeps a beat: `least` plus up to `jitter`, sometimes held longer.
pub fn windup(rng: &mut Rng, least: i32, jitter: i32, hold_chance: f64) -> i32 {
    tell::windup(rng, least, jitter, hold_chance)
}

/// The ground under `at` (the archer stands on the surface, not inside it).
pub fn ground(cx: &Ctx<'_>, at: P) -> P {
    cx.ground_below(shape::up(at, 1.0), 3.0, 8.0).unwrap_or(at)
}

/// Whether `from` (an eye) can see `to` (another eye) through the terrain: cover blocks sight.
pub fn sight(cx: &Ctx<'_>, from: P, to: P) -> bool {
    let d = shape::sub(to, from);
    let len = shape::len(d);
    if len < 0.5 {
        return true;
    }
    let steps = (len / 0.4).ceil().max(1.0) as i32;
    for i in 1..steps {
        let p = shape::lerp(from, to, i as f64 / steps as f64);
        let body = [p[0] - 0.12, p[1] - 0.12, p[2] - 0.12, p[0] + 0.12, p[1] + 0.12, p[2] + 0.12];
        if cx.level.has_collisions(&*cx.host, body).unwrap_or(false) {
            return false;
        }
    }
    true
}

/// How far a lane from `from` along `dir` runs before solid cover stops it (at most `max`).
/// The telegraph is drawn at exactly this length, and so is the hit.
pub fn lane_cover(cx: &Ctx<'_>, from: P, dir: [f64; 2], max: f64, height: f64) -> f64 {
    let mut d = 0.5;
    while d <= max {
        let p = shape::ahead(from, dir, d);
        let body = [p[0] - 0.18, p[1] + 0.25, p[2] - 0.18, p[0] + 0.18, p[1] + height, p[2] + 0.18];
        if cx.level.has_collisions(&*cx.host, body).unwrap_or(false) {
            return (d - 0.5).clamp(0.5, max);
        }
        d += 0.5;
    }
    max
}

/// The outline of a flat lane (both sides, its far end and a dashed centre), the zone that
/// hurts.
pub fn lane_points(from: P, dir: [f64; 2], length: f64, half: f64) -> Vec<P> {
    let mut pts = shape::strip(shape::up(from, 0.12), dir, length, half, 18, 3);
    let tip = shape::ahead(from, dir, length);
    let mut d = 0.8;
    while d < length {
        pts.push(shape::up(shape::ahead(from, dir, d), 0.12));
        d += 1.4;
    }
    let _ = tip;
    pts
}

/// The edges and centre of a lane that follows the ground (`path`), drawn at `y + 0.12`.
pub fn path_points(path: &[P], dir: [f64; 2], half: f64) -> Vec<P> {
    let side = [-dir[1], dir[0]];
    let mut pts = Vec::new();
    for (i, p) in path.iter().enumerate() {
        let q = shape::up(*p, 0.12);
        pts.push([q[0] + side[0] * half, q[1], q[2] + side[1] * half]);
        pts.push([q[0] - side[0] * half, q[1], q[2] - side[1] * half]);
        if i % 2 == 0 {
            pts.push(q);
        }
    }
    pts
}

/// Whether a fire, torch, lava or the like burns within two blocks of `at` (heat melts rime).
pub fn near_heat(cx: &Ctx<'_>, at: P) -> bool {
    let (bx, by, bz) = (at[0].floor() as i32, at[1].floor() as i32, at[2].floor() as i32);
    for dx in [-2, 0, 2] {
        for dz in [-2, 0, 2] {
            for dy in [-1, 0, 1] {
                let Some(state) = cx.level.block_state(&*cx.host, [bx + dx, by + dy, bz + dz]) else {
                    continue;
                };
                let Some(name) = cx.host.block_state_string(state) else {
                    continue;
                };
                let base = name.split('[').next().unwrap_or(&name);
                if matches!(
                    base,
                    "minecraft:campfire"
                        | "minecraft:soul_campfire"
                        | "minecraft:fire"
                        | "minecraft:soul_fire"
                        | "minecraft:lava"
                        | "minecraft:magma_block"
                        | "minecraft:torch"
                        | "minecraft:wall_torch"
                        | "minecraft:soul_torch"
                        | "minecraft:soul_wall_torch"
                        | "minecraft:lantern"
                        | "minecraft:soul_lantern"
                        | "minecraft:furnace"
                        | "minecraft:blast_furnace"
                        | "minecraft:smoker"
                        | "minecraft:shroomlight"
                        | "minecraft:glowstone"
                        | "minecraft:jack_o_lantern"
                        | "minecraft:lava_cauldron"
                ) {
                    return true;
                }
            }
        }
    }
    false
}
