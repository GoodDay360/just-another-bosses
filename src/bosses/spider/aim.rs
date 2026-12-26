//! The Silk Widow's shared palette and geometry: pale silk while she aims, soul-green once a
//! danger locks in; the ground under her marks; and the circles that show what hurts.
use mod_api::{ActiveEffect, EntityRef};

use crate::common::boss::Ctx;
use crate::common::cine::look::Look;
use crate::common::cine::shape::{self, P};
use crate::common::cine::tell::{self, Palette};
use crate::common::config;
use crate::common::rng::Rng;

/// A danger still being aimed: pale silk.
pub const AIM: u32 = 0xCFE8DC;
/// A danger locked in: soul-green (the venom in the silk).
pub const LOCKED: u32 = 0x9CFF7A;
/// The Widow's telegraph palette (silk aims, green locks in the last 7 ticks).
pub const PALETTE: Palette = Palette::new(Look::dust(AIM, 1.5), Look::dust(LOCKED, 1.9), 7);

/// One of the Widow's tuning numbers from its config file.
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

/// Everyone the Widow may hit standing within `radius` of `at` (from 1 below to 3 above).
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

/// The outline of a circle on the ground around `at` and a shrinking inner ring.
pub fn circle_points(at: P, radius: f64, left: i32, total: i32) -> Vec<P> {
    let ground = shape::up(at, 0.12);
    let n = ((radius * 7.0) as usize).clamp(12, 48);
    let mut pts = shape::ring(ground, radius, n, 0.0);
    let grow = 1.0 - (left - 1).max(0) as f64 / total.max(1) as f64;
    let inner = (radius * grow).max(0.25);
    pts.extend(shape::ring(ground, inner, ((n as f64) * grow) as usize + 4, left as f64 * 0.12));
    pts
}



/// Applies vanilla `effect` at `amp` for `ticks` to `entity`, through `cx`.
pub fn lay(cx: &mut Ctx<'_>, entity: EntityRef, effect: &str, ticks: i32, amp: i32) {
    let Some(living) = cx.host.living(entity) else { return };
    let Some(key) = cx.host.effect_key(effect) else { return };
    let active = ActiveEffect::new(key, ticks, amp, false, false, true);
    living.add_effect(cx.host, &active);
}


