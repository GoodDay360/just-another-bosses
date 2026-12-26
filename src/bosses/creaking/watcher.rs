//! **The Watcher**: the Pale Creaking never slows or freezes — it fights and moves at all times.
//!
//! [`stared`] checks whether any player in the fight has the Creaking inside their view cone
//! (within `glare_cone_degrees` of their look direction, `glare_range` blocks away, with a clear
//! line of sight). While stared at, its heart is **exposed** and hits land in full; while
//! unobserved its bark hides the heart and it soaks `unobserved_soak` of every hit. Once the
//! heart is gone (phase 1) there is no soak left. `stalled` is kept as a no-op for the moves:
//! looking at it never holds it still.
//!
//! The tuned numbers live in the `[watcher]` section of `moves::CONFIG`.
use crate::common::boss::Ctx;
use crate::common::config;

fn value(key: &str, default: f64, lo: f64, hi: f64) -> f64 {
    config::current(super::NAME).ranged(key, default, lo, hi)
}

fn cos_half(deg: f64) -> f64 {
    (deg.to_radians() * 0.5).cos()
}

/// Whether any player in the fight is looking at `cx`'s boss right now.
pub fn stared(cx: &Ctx<'_>) -> bool {
    let Some(boss_eye) = cx.eyes() else {
        return false;
    };
    let cone = cos_half(value("watcher.glare_cone_degrees", 50.0, 10.0, 170.0));
    let range = value("watcher.glare_range", 24.0, 4.0, 64.0);
    let host = &*cx.host;
    for player in cx.fighter_entities(super::REACH) {
        let Some(eye) = player.eye_position(host) else {
            continue;
        };
        let (dx, dy, dz) = (boss_eye[0] - eye[0], boss_eye[1] - eye[1], boss_eye[2] - eye[2]);
        let len = (dx * dx + dy * dy + dz * dz).sqrt();
        if len > range || len < 1e-3 {
            continue;
        }
        let Some(look) = player.view_vector(host) else {
            continue;
        };
        let dot = (look[0] * dx + look[1] * dy + look[2] * dz) / len;
        if dot < cone {
            continue;
        }
        if cx.level.line_of_sight(host, eye, boss_eye) == Some(true) {
            return true;
        }
    }
    false
}

/// Looking at it no longer holds its moves still: the Creaking always advances its attacks.
pub fn stalled(_cx: &Ctx<'_>, _tick: i32, _phase: usize) -> bool {
    false
}

/// How much of a hit is soaked while the heart is hidden (heart phase, unobserved).
pub fn unobserved_soak() -> f32 {
    value("watcher.unobserved_soak", 0.5, 0.0, 1.0) as f32
}
