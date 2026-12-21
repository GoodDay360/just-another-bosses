//! Obsidian pillars the Rift Seer tears out of the floor (Pillar Take).
//!
//! They stand for a few seconds as block-display columns and are real terrain for **The Gaze**:
//! the stare's line of sight is tested against them, so ducking behind a standing pillar breaks
//! it. The Presence ticks them (lifting, holding, sinking) and removes every pillar its boss
//! raised when the fight ends; nothing is left behind if the Seer dies or leaves mid-pillar.
use std::sync::Mutex;

use mod_api::ServerHost;

use crate::common::boss::Ctx;
use crate::common::cine::budget::Tier;
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};

pub const BLOCK: &str = "minecraft:obsidian";
const GLOW: i32 = 0xB46BFF;

struct Pillar {
    owner: u32,
    at: P,
    width: f64,
    height: f64,
    prop: Prop,
    left: i32,
    raised: bool,
    sinking: bool,
}

static PILLARS: Mutex<Vec<Pillar>> = Mutex::new(Vec::new());

fn lock() -> std::sync::MutexGuard<'static, Vec<Pillar>> {
    PILLARS.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Raises a pillar at `at` for `ticks`: `width` across and `height` tall (already scaled).
pub fn raise(cx: &mut Ctx<'_>, at: P, width: f64, height: f64, ticks: i32) {
    let pose = Pose::block([width as f32, 0.05, width as f32]);
    let Some(prop) = Prop::spawn(
        cx.host,
        cx.dimension,
        Body::Block(BLOCK),
        at,
        [0.0, 0.0],
        pose,
        Style::glowing(GLOW).glide(2),
    ) else {
        return;
    };
    lock().push(Pillar {
        owner: cx.entity.id(),
        at,
        width,
        height,
        prop,
        left: ticks.max(1),
        raised: false,
        sinking: false,
    });
}

/// One tick of every standing pillar: grow, hold, sink, and remove when spent.
pub fn tick(cx: &mut Ctx<'_>) {
    let mut entries = {
        let mut guard = lock();
        std::mem::take(&mut *guard)
    };
    let mut keep = Vec::with_capacity(entries.len());
    for mut pillar in entries.drain(..) {
        if !pillar.raised {
            pillar.raised = true;
            let full = Pose::block([pillar.width as f32, pillar.height as f32, pillar.width as f32]);
            pillar.prop.pose(cx.host, full, 3, Tier::Show);
        }
        pillar.left -= 1;
        if pillar.left <= 12 && !pillar.sinking {
            pillar.sinking = true;
            let flat = Pose::block([pillar.width as f32, 0.02, pillar.width as f32]);
            pillar.prop.pose(cx.host, flat, 10, Tier::Show);
        }
        if pillar.left <= 0 {
            pillar.prop.remove(cx.host);
        } else {
            keep.push(pillar);
        }
    }
    lock().extend(keep);
}

/// Every pillar `owner` raised goes at once (its boss died, left or the server stopped).
pub fn clear_boss(host: &mut dyn ServerHost, owner: u32) {
    let mut guard = lock();
    let mut kept = Vec::with_capacity(guard.len());
    for pillar in guard.drain(..) {
        if pillar.owner == owner {
            pillar.prop.remove(host);
        } else {
            kept.push(pillar);
        }
    }
    *guard = kept;
}

/// Whether a standing pillar stands across the line from `from` to `to`.
pub fn blocks_line(from: P, to: P) -> bool {
    let guard = lock();
    if guard.is_empty() {
        return false;
    }
    let delta = shape::sub(to, from);
    let len = shape::len(delta);
    if len < 0.2 {
        return false;
    }
    let steps = (len / 0.45).ceil() as i32;
    for i in 1..steps {
        let p = shape::lerp(from, to, i as f64 / steps as f64);
        for pillar in guard.iter() {
            let r = pillar.width * 0.5 + 0.45;
            if shape::flat_distance(p, pillar.at) <= r
                && p[1] >= pillar.at[1] - 0.2
                && p[1] <= pillar.at[1] + pillar.height + 0.3
            {
                return true;
            }
        }
    }
    false
}
