//! The Raid Captain's shared palette and geometry: raid red while it aims, gold-flare once a
//! danger is locked; the ground under a mark; the cover that stops its lanes; and a small
//! helper for the summoned raiders shared between the brain and the horn.
use std::sync::{Arc, Mutex};

use mod_api::{Compound, EntityRef, ServerHost, Tag};

use crate::common::boss::Ctx;
use crate::common::cine::look::Look;
use crate::common::cine::prop::Pose;
use crate::common::cine::shape::{self, P};
use crate::common::cine::tell::{self, Palette};
use crate::common::config;
use crate::common::fx;
use crate::common::rng::Rng;

/// A danger still being aimed: raid red.
pub const AIM: u32 = 0xC23B3B;
/// A danger locked in: gold flare.
pub const LOCKED: u32 = 0xFFD26A;
/// The captain's telegraph palette.
pub const PALETTE: Palette = Palette::new(Look::dust(AIM, 1.4), Look::dust(LOCKED, 1.8), 7);

/// The raised raiders, shared between the brain (which prunes and cleans them) and the call.
pub type AddList = Arc<Mutex<Vec<u32>>>;

/// One of the captain's tuning numbers from its config file.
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

/// Everyone the captain may hit standing within `radius` of `at`.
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

/// How far a lane from `from` along `dir` runs before solid cover stops the bolt (at most
/// `max`). The telegraph is drawn at exactly this length, and so is the hit.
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

/// A reticle on the ground at `at`: its ring, a shrinking inner ring and a crosshair.
pub fn reticle(at: P, radius: f64, left: i32, total: i32) -> Vec<P> {
    let ground = shape::up(at, 0.12);
    let n = ((radius * 7.0) as usize).clamp(12, 44);
    let mut pts = shape::ring(ground, radius, n, 0.0);
    let grow = 1.0 - (left - 1).max(0) as f64 / total.max(1) as f64;
    let inner = (radius * grow).max(0.25);
    pts.extend(shape::ring(ground, inner, ((n as f64) * grow) as usize + 4, left as f64 * 0.12));
    pts.extend(shape::line(shape::ahead(at, [1.0, 0.0], -radius), shape::ahead(at, [1.0, 0.0], radius), 7).into_iter().map(|p| shape::up(p, 0.12)));
    pts.extend(shape::line(shape::ahead(at, [0.0, 1.0], -radius), shape::ahead(at, [0.0, 1.0], radius), 7).into_iter().map(|p| shape::up(p, 0.12)));
    pts
}

/// An arrow display's pose: the model lies along its flight.
pub fn arrow_pose(scale: f32) -> Pose {
    Pose::sized(scale).turned(shape::quat([0.0, 0.0, 1.0], -std::f32::consts::FRAC_PI_4))
}

/// Blow up a freshly summoned raider (or a horn bearer) with the helper NBT, optionally
/// glowing gold and named. Returns its id.
pub fn summon_raider(host: &mut dyn ServerHost, dimension: &str, at: P, glow: bool, name: Option<&str>) -> Option<u32> {
    let mut nbt: Compound = fx::helper_mob();
    if glow {
        nbt.insert("Glowing".into(), Tag::Byte(1));
    }
    if let Some(name) = name {
        nbt.insert(
            "CustomName".into(),
            fx::string(&format!("{{\"text\":\"{name}\",\"color\":\"gold\"}}")),
        );
        nbt.insert("CustomNameVisible".into(), Tag::Byte(1));
    }
    fx::summon_helper(host, dimension, super::KIND, at, nbt)
}

/// Whether `at` is open ground (not inside a wall) for a body `height` tall.
pub fn open_at(cx: &Ctx<'_>, at: P, height: f64) -> bool {
    let body = [at[0] - 0.3, at[1] + 0.1, at[2] - 0.3, at[0] + 0.3, at[1] + height, at[2] + 0.3];
    !cx.level.has_collisions(&*cx.host, body).unwrap_or(true)
}
