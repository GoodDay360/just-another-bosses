//! The Grey Alpha's shared palette and geometry: pale moonlight while she aims, ember orange
//! once a danger locks in; the ground under her marks, and the checks her pack circle needs
//! (is the prey watching a wolf? is there a wall between them?).
use mod_api::EntityRef;

use crate::common::boss::Ctx;
use crate::common::cine::look::Look;
use crate::common::cine::shape::{self, P};
use crate::common::cine::tell::{self, Palette};
use crate::common::config;
use crate::common::rng::Rng;

/// A danger still being aimed: pale moonlight.
pub const AIM: u32 = 0x9FB8D8;
/// A danger locked in: ember orange.
pub const LOCKED: u32 = 0xFF8A3A;
/// The Alpha's telegraph palette (moonlight aims, ember locks in the last 9 ticks).
pub const PALETTE: Palette = Palette::new(Look::dust(AIM, 1.5), Look::dust(LOCKED, 1.9), 9);

/// One of the Alpha's tuning numbers from its config file.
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

/// Everyone the Alpha may hit standing within `radius` of `at`.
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
    let n = ((radius * 7.0) as usize).clamp(12, 44);
    let mut pts = shape::ring(ground, radius, n, 0.0);
    let grow = 1.0 - (left - 1).max(0) as f64 / total.max(1) as f64;
    let inner = (radius * grow).max(0.25);
    pts.extend(shape::ring(ground, inner, ((n as f64) * grow) as usize + 4, left as f64 * 0.12));
    pts
}

/// The outline of a flat lane (both sides, far end and a dashed centre).
pub fn lane_points(from: P, dir: [f64; 2], length: f64, half: f64) -> Vec<P> {
    let mut pts = shape::strip(shape::up(from, 0.12), dir, length, half, 18, 3);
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

/// Whether the whole line from `from` to `to` is clear of solid blocks (a wall between them).
pub fn path_clear(cx: &Ctx<'_>, from: P, to: P) -> bool {
    let len = shape::flat_distance(from, to);
    let steps = (len / 0.35).ceil().max(1.0) as i32;
    for i in 1..steps {
        let k = i as f64 / steps as f64;
        let x = from[0] + (to[0] - from[0]) * k;
        let y = from[1] + (to[1] - from[1]) * k + 0.9;
        let z = from[2] + (to[2] - from[2]) * k;
        let body = [x - 0.12, y - 0.3, z - 0.12, x + 0.12, y + 0.3, z + 0.12];
        if cx.level.has_collisions(&*cx.host, body).unwrap_or(false) {
            return false;
        }
    }
    true
}

/// Whether `entity` is watching `from` (its gaze within a generous cone of the direction to
/// it): the pack wolf is seen and will not pounce.
pub fn watching(cx: &Ctx<'_>, entity: EntityRef, from: P) -> bool {
    let (Some(at), Some(look)) = (entity.position(&*cx.host), entity.view_vector(&*cx.host)) else {
        return false;
    };
    let dx = from[0] - at[0];
    let dz = from[2] - at[2];
    let len = (dx * dx + dz * dz).sqrt();
    if len < 0.01 {
        return true;
    }
    (look[0] * dx + look[2] * dz) / len > 0.25
}

/// The pack answering the howl: `minecraft:wolf` helpers for a while (the shared sustain
/// registry expires and cleans them).
pub fn howl_wolves(cx: &mut Ctx<'_>, spots: &[P], ticks: i32) {
    let rgb = crate::common::cine::look::rgb_f(LOCKED);
    crate::common::neutral::sustain::summon(cx.host, cx.dimension, "minecraft:wolf", spots, ticks, rgb);
}
