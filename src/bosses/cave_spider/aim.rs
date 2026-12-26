//! The Deep Stalker's shared palette and geometry: deep venom teal while it aims, acid
//! green once a danger locks in; the ground under its marks and the shapes it draws.
use mod_api::EntityRef;

use crate::common::boss::Ctx;
use crate::common::cine::look::Look;
use crate::common::cine::shape::{self, P};
use crate::common::cine::tell::{self, Palette};
use crate::common::config;
use crate::common::rng::Rng;

/// A danger still being aimed: deep venom teal.
pub const AIM: u32 = 0x3FA7A0;
/// A danger locked in: acid green.
pub const LOCKED: u32 = 0xC8F25A;
/// The Stalker's telegraph palette (teal aims, acid locks in the last 7 ticks).
pub const PALETTE: Palette = Palette::new(Look::dust(AIM, 1.5), Look::dust(LOCKED, 1.9), 7);

/// One of the Stalker's tuning numbers from its config file.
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

/// Everyone the Stalker may hit standing within `radius` of `at`.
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
    let n = ((radius * 7.0) as usize).clamp(12, 48);
    let mut pts = shape::ring(ground, radius, n, 0.0);
    let grow = 1.0 - (left - 1).max(0) as f64 / total.max(1) as f64;
    let inner = (radius * grow).max(0.25);
    pts.extend(shape::ring(ground, inner, ((n as f64) * grow) as usize + 4, left as f64 * 0.12));
    pts
}

/// The outline of a cone on the ground from `apex` along `dir`, `length` long and `width`
/// radians wide, with a closing arc.
pub fn cone_points(apex: P, dir: [f64; 2], length: f64, width: f64, close: f64) -> Vec<P> {
    let mut pts = shape::wedge(shape::up(apex, 0.12), dir, length, width, 30);
    if close < 0.999 {
        pts.extend(shape::arc(shape::up(apex, 0.12), length * close.clamp(0.08, 1.0), dir, width, 12));
    }
    pts
}

/// Whether `at` lies in the cone from `apex` along `dir`, within `length` and `half` radians.
pub fn in_cone(apex: P, dir: [f64; 2], length: f64, half: f64, at: P) -> bool {
    let dx = at[0] - apex[0];
    let dz = at[2] - apex[2];
    let d = (dx * dx + dz * dz).sqrt();
    if d > length || at[1] < apex[1] - 1.0 || at[1] > apex[1] + 3.0 {
        return false;
    }
    if d < 0.6 {
        return true;
    }
    let dot = (dx * dir[0] + dz * dir[1]) / d;
    dot >= half.cos()
}

/// Where the ceiling (or the highest solid over `at` up to `max_up`) sits; None in the open.
pub fn ceiling_above(cx: &Ctx<'_>, at: P, max_up: f64) -> Option<f64> {
    let mut d = 1.0;
    while d <= max_up {
        let probe = [at[0] - 0.3, at[1] + d, at[2] - 0.3, at[0] + 0.3, at[1] + d + 0.3, at[2] + 0.3];
        if cx.level.has_collisions(&*cx.host, probe).unwrap_or(false) {
            return Some(at[1] + d);
        }
        d += 0.5;
    }
    None
}

/// Where an egg sac hangs over `at`: just under a low ceiling if there is one, else a few
/// blocks up on a thread. Always within a standing player's reach.
pub fn sac_spot(cx: &Ctx<'_>, at: P) -> P {
    let base = ground(cx, at);
    let y = match ceiling_above(cx, base, 5.0) {
        Some(top) => (top - 0.6).min(base[1] + 3.4).max(base[1] + 2.0),
        None => base[1] + 3.0,
    };
    [base[0], y, base[2]]
}
