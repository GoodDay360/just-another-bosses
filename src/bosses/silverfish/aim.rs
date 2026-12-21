//! The Infested Nest's shared palette and geometry: pale ash-grey stone while it aims, hot
//! rust once a danger locks in; the ground under its marks, and the block it hides as.
use mod_api::EntityRef;

use crate::common::boss::Ctx;
use crate::common::cine::look::Look;
use crate::common::cine::shape::{self, P};
use crate::common::cine::tell::{self, Palette};
use crate::common::config;
use crate::common::rng::Rng;

/// A danger still being aimed: pale ash-grey stone.
pub const AIM: u32 = 0xA8B0B8;
/// A danger locked in: hot rust.
pub const LOCKED: u32 = 0xFF5F2E;
/// The Nest's telegraph palette (grey stone aims, rust locks in the last 9 ticks).
pub const PALETTE: Palette = Palette::new(Look::dust(AIM, 1.5), Look::dust(LOCKED, 1.9), 9);

/// One of the Nest's tuning numbers from its config file.
pub fn value(key: &str, default: f64, lo: f64, hi: f64) -> f64 {
    config::current(super::NAME).ranged(key, default, lo, hi)
}

/// A wind-up that never keeps a beat: `least` plus up to `jitter`, sometimes held longer.
pub fn windup(rng: &mut Rng, least: i32, jitter: i32, hold_chance: f64) -> i32 {
    tell::windup(rng, least, jitter, hold_chance)
}

/// The ground under `at`.
pub fn ground(cx: &Ctx<'_>, at: P) -> P {
    cx.ground_below(shape::up(at, 1.0), 3.0, 8.0).unwrap_or(at)
}

/// Everyone the Nest may hit standing within `radius` of `at`.
pub fn near(cx: &Ctx<'_>, at: P, radius: f64) -> Vec<(EntityRef, P)> {
    let min = [at[0] - radius, at[1] - 1.0, at[2] - radius];
    let max = [at[0] + radius, at[1] + 3.0, at[2] + radius];
    cx.level
        .entities_in(&*cx.host, min, max)
        .unwrap_or_default()
        .into_iter()
        .filter(|e| cx.hits(*e))
        .filter_map(|e| Some((e, e.position(&*cx.host)?)))
        .filter(|(_, p)| shape::flat_distance(*p, at) <= radius)
        .collect()
}

/// The outline of a circle on the ground around `at` with a shrinking inner ring.
pub fn circle_points(at: P, radius: f64, left: i32, total: i32) -> Vec<P> {
    let ground = shape::up(at, 0.12);
    let n = ((radius * 8.0) as usize).clamp(12, 44);
    let mut pts = shape::ring(ground, radius, n, 0.0);
    let grow = 1.0 - (left - 1).max(0) as f64 / total.max(1) as f64;
    let inner = (radius * grow).max(0.25);
    pts.extend(shape::ring(ground, inner, ((n as f64) * grow) as usize + 4, left as f64 * 0.12));
    pts
}

/// The outline of a flat lane (both sides, far end and a dashed centre).
pub fn lane_points(from: P, dir: [f64; 2], length: f64, half: f64) -> Vec<P> {
    let mut pts = shape::strip(shape::up(from, 0.12), dir, length, half, 16, 3);
    let mut d = 0.9;
    while d < length {
        pts.push(shape::up(shape::ahead(from, dir, d), 0.12));
        d += 1.5;
    }
    pts
}

/// How far a lane from `from` along `dir` runs before solid cover stops it (at most `max`).
pub fn lane_cover(cx: &Ctx<'_>, from: P, dir: [f64; 2], max: f64, height: f64) -> f64 {
    let mut d = 0.5;
    while d <= max {
        let p = shape::ahead(from, dir, d);
        let body = [p[0] - 0.15, p[1] + 0.25, p[2] - 0.15, p[0] + 0.15, p[1] + height, p[2] + 0.15];
        if cx.level.has_collisions(&*cx.host, body).unwrap_or(false) {
            return (d - 0.5).clamp(0.5, max);
        }
        d += 0.5;
    }
    max
}

/// Wall-like blocks the Nest can hide as.
pub const DISGUISES: &[&str] = &[
    "minecraft:stone",
    "minecraft:cobblestone",
    "minecraft:mossy_cobblestone",
    "minecraft:stone_bricks",
    "minecraft:mossy_stone_bricks",
    "minecraft:cracked_stone_bricks",
    "minecraft:deepslate",
    "minecraft:cobbled_deepslate",
    "minecraft:andesite",
    "minecraft:diorite",
    "minecraft:granite",
    "minecraft:tuff",
    "minecraft:dripstone_block",
];

/// The stone around `at` that the Nest will merge into: the commonest wall block nearby, or
/// plain stone in the open.
pub fn disguise_for(cx: &Ctx<'_>, at: P) -> &'static str {
    let (bx, by, bz) = (at[0].floor() as i32, at[1].floor() as i32, at[2].floor() as i32);
    let mut counts: Vec<(&'static str, usize)> = Vec::new();
    for dx in -3..=3 {
        for dz in -3..=3 {
            for dy in -1..=2 {
                let Some(state) = cx.level.block_state(&*cx.host, [bx + dx, by + dy, bz + dz]) else {
                    continue;
                };
                let Some(name) = cx.host.block_state_string(state) else {
                    continue;
                };
                let base = name.split('[').next().unwrap_or(&name).to_owned();
                if let Some(block) = DISGUISES.iter().find(|b| **b == base) {
                    if let Some(slot) = counts.iter_mut().find(|(b, _)| *b == *block) {
                        slot.1 += 1;
                    } else {
                        counts.push((block, 1));
                    }
                }
            }
        }
    }
    counts
        .into_iter()
        .max_by_key(|(_, n)| *n)
        .map(|(b, _)| b)
        .unwrap_or("minecraft:stone")
}
