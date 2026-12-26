//! The Fuse: the Fuse Creeper's signature. Its hiss counts down to a detonation.
//!
//! The fuse runs the whole fight. It is drawn as a ring the size of its blast closing on the
//! Creeper and heard as a hiss climbing in pitch. When it runs out, it detonates once: a wide
//! Physical blast (a shield facing it holds; so does being out of its ring), and the fuse
//! re-lights.
//!
//! Two things move it. **Knockback resets it**: any real shove on the Creeper (a hit's
//! knockback, a punch, an explosion's push — horizontal speed above `knockback_speed`) snaps
//! the fuse back to full. **Blasts charge it**: each of its own explosions knocks ticks off the
//! fuse (`charge`), so its attacks wind it closer to going off.
//!
//! The state is per boss entity id, one entry for the fight, taken out of the lock around
//! host calls, and removed in the presence's `clean_up`.
use std::sync::Mutex;

use crate::common::boss::Ctx;
use crate::common::config;

/// What happened to the fuse this tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    None,
    /// Knocked back: the fuse was reset to full.
    Reset,
    /// The fuse ran out: it detonates now, then re-lights.
    Detonated,
}

struct State {
    owner: u32,
    left: i32,
    /// Ticks the "charged" flash has left (after an own blast fed the fuse).
    flash: i32,
    /// Ticks before another knockback can reset the fuse (one reset per shove).
    guard: i32,
}

static FUSES: Mutex<Vec<State>> = Mutex::new(Vec::new());

fn fuses() -> std::sync::MutexGuard<'static, Vec<State>> {
    FUSES.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn cfg(key: &str, default: f64, lo: f64, hi: f64) -> f64 {
    config::current(super::NAME).ranged(&format!("fuse.{key}"), default, lo, hi)
}

/// The full length of the fuse in ticks (`fuse.seconds`).
pub fn total_ticks() -> i32 {
    (cfg("seconds", 6.0, 2.0, 30.0) * 20.0).round() as i32
}

/// Ticks taken off the fuse by one of its own blasts (`fuse.charge_seconds`).
pub fn charge_ticks() -> i32 {
    (cfg("charge_seconds", 1.5, 0.0, 10.0) * 20.0).round() as i32
}

/// The detonation's radius and damage (its own keys: the Fuse move has its own blast).
pub fn blast_radius() -> f64 {
    cfg("detonate_radius", 9.5, 2.0, 16.0)
}

pub fn blast_damage() -> f32 {
    cfg("detonate_damage", 15.0, 0.0, 1000.0) as f32
}

/// Starts the fuse for `owner` (full, if new).
pub fn ensure(owner: u32) {
    let mut list = fuses();
    if !list.iter().any(|s| s.owner == owner) {
        list.push(State {
            owner,
            left: total_ticks().max(1),
            flash: 0,
            guard: 0,
        });
    }
}

/// Drops `owner`'s fuse (the fight ended).
pub fn remove(owner: u32) {
    fuses().retain(|s| s.owner != owner);
}

/// How many ticks remain before the fuse runs out, and how long the fuse is.
pub fn remaining(owner: u32) -> i32 {
    fuses().iter().find(|s| s.owner == owner).map_or(0, |s| s.left.max(0))
}

pub fn flash(owner: u32) -> i32 {
    fuses().iter().find(|s| s.owner == owner).map_or(0, |s| s.flash)
}

/// One of its own blasts feeds the fuse: `ticks` off the countdown (never below a short grace
/// so the detonation always has a last-moment tell).
pub fn charge(cx: &mut Ctx<'_>, ticks: i32) {
    let owner = cx.entity.id();
    let mut list = fuses();
    let total = total_ticks().max(1);
    let Some(s) = list.iter_mut().find(|s| s.owner == owner) else {
        return;
    };
    let _ = &total;
    let floor = cfg("grace_seconds", 0.5, 0.1, 3.0).round() as i32;
    s.left = (s.left - ticks.max(0)).max(floor.max(1));
    s.flash = 10;
}

/// Ticks the fuse: knockback detection (horizontal velocity), countdown, detonation.
pub fn tick(cx: &mut Ctx<'_>, owner: u32) -> Event {
    let speed = cfg("knockback_speed", 0.32, 0.1, 2.0);
    let velocity = cx.entity.velocity(&*cx.host);
    let horizontal = velocity.map_or(0.0, |v| (v[0] * v[0] + v[2] * v[2]).sqrt());
    let mut list = fuses();
    let total = total_ticks().max(1);
    let Some(s) = list.iter_mut().find(|s| s.owner == owner) else {
        return Event::None;
    };
    if s.flash > 0 {
        s.flash -= 1;
    }
    if s.guard > 0 {
        s.guard -= 1;
    }
    if horizontal > speed && s.guard == 0 {
        // Knocked back: the fuse is reset.
        s.left = total;
        s.guard = 8;
        return Event::Reset;
    }
    if s.left > total {
        s.left = total;
    }
    s.left -= 1;
    if s.left <= 0 {
        s.left = total;
        return Event::Detonated;
    }
    Event::None
}
