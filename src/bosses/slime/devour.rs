//! Devour: the Devouring Slime's signature. It eats loose slime morsels to grow.
//!
//! Attacks pop glowing slime balls onto the arena (real dropped-item entities: players can
//! pick them up to deny the slime, or the slime can walk over or pull them in). Each one it
//! eats is a Devour stack: it grows bigger and its body blows hit harder. Morsels expire if
//! nobody takes them.
use std::sync::{Arc, Mutex};

use mod_api::{ServerHost, Tag};

use crate::common::boss::Ctx;
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound;
use crate::common::fx;
use crate::common::rng::Rng;

use super::aim::{AIM, LOCKED};

/// The most stacks it grows to.
pub const MAX_STACKS: u8 = 5;

#[derive(Default)]
struct State {
    stacks: u8,
    /// Tracked morsels: entity id and ticks left before it spoils.
    morsels: Vec<(u32, i32)>,
}

/// The Slime's growth, shared between its brain and its moves.
#[derive(Clone, Default)]
pub struct Devour(Arc<Mutex<State>>);

impl Devour {
    pub fn stacks(&self) -> u8 {
        self.0.lock().map_or(0, |s| s.stacks)
    }

    /// Eats `n` morsels; returns the new stacks.
    pub fn add_stacks(&self, n: u8) -> u8 {
        let max = crate::common::config::current(super::NAME).count("devour.max_stacks", MAX_STACKS as usize, 1, 10) as u8;
        match self.0.lock() {
            Ok(mut s) => {
                s.stacks = s.stacks.saturating_add(n).min(max);
                s.stacks
            }
            Err(_) => 0,
        }
    }

    /// Its blows get stronger per stack.
    pub fn power(&self) -> f64 {
        let per = crate::common::config::current(super::NAME).ranged("devour.damage_per_stack", 0.06, 0.0, 1.0);
        1.0 + per * self.stacks() as f64
    }

    /// Its area grows a little per stack.
    pub fn widen(&self, base: f64) -> f64 {
        base + 0.3 * self.stacks() as f64
    }

    fn track(&self, id: u32, ticks: i32) {
        if let Ok(mut s) = self.0.lock() {
            s.morsels.push((id, ticks));
        }
    }

    /// The ids of the live morsels (for the pull).
    pub fn morsel_ids(&self) -> Vec<u32> {
        self.0.lock().map(|s| s.morsels.iter().map(|(id, _)| *id).collect()).unwrap_or_default()
    }

    /// Takes every tracked morsel id and empties the list (clean-up).
    pub fn take_morsels(&self) -> Vec<u32> {
        self.0
            .lock()
            .map(|mut s| {
                let ids = s.morsels.iter().map(|(id, _)| *id).collect();
                s.morsels.clear();
                ids
            })
            .unwrap_or_default()
    }
}

/// Pops a slime-ball morsel onto the ground at `at` with `velocity`, tracked for `ticks`.
pub fn spawn_morsel(host: &mut dyn ServerHost, dimension: &str, at: P, velocity: P, ticks: i32, devour: &Devour) -> Option<u32> {
    let Tag::Compound(nbt) = fx::compound(vec![
        (
            "Item",
            fx::compound(vec![("id", fx::string("minecraft:slime_ball")), ("count", Tag::Int(1))]),
        ),
        ("PickupDelay", Tag::Short(0)),
        ("Age", Tag::Short(0)),
        ("Tags", Tag::List(vec![fx::string(crate::FX_TAG)])),
    ]) else {
        return None;
    };
    let id = fx::summon_helper(host, dimension, "minecraft:item", at, nbt)?;
    if let Some(entity) = host.entity(id) {
        let _ = entity.set_velocity(host, velocity);
    }
    devour.track(id, ticks);
    Some(id)
}

/// Pops `count` morsels around `center`, out and up, on the ground. Returns how many spawned.
pub fn scatter(cx: &mut Ctx<'_>, center: P, count: usize, ticks: i32, devour: &Devour, rng: &mut Rng) -> usize {
    let mut born = 0;
    for i in 0..count {
        let a = i as f64 / count.max(1) as f64 * std::f64::consts::TAU + rng.unit() * 0.8;
        let r = 1.8 + rng.unit() * 1.6;
        let flat = [center[0] + r * a.cos(), center[1], center[2] + r * a.sin()];
        let at = cx.ground_below([flat[0], flat[1] + 2.0, flat[2]], 3.0, 6.0).unwrap_or(flat);
        let spot = shape::up(at, 0.5);
        let v = [a.cos() * 0.22, 0.28, a.sin() * 0.22];
        if spawn_morsel(cx.host, cx.dimension, spot, v, ticks, devour).is_some() {
            born += 1;
            look::puff(cx.host, cx.level, &Look::dust(LOCKED, 1.4).spread(0.2, 0.2, 0.2).count(6), spot, Tier::Show);
            sound::play(cx.host, cx.level, "entity.slime.attack", spot, 1.8, 1.3, Tier::Show);
        }
    }
    born
}

/// Ticks the tracked morsels: the slime eats any within `radius` of `boss_at` (count returned),
/// ones a player picked up are left to vanish, spoilt ones are removed, the rest age.
pub fn tick_morsels(cx: &mut Ctx<'_>, devour: &Devour, boss_at: P, radius: f64) -> u8 {
    let list: Vec<(u32, i32)> = match devour.0.lock() {
        Ok(s) => s.morsels.clone(),
        Err(_) => return 0,
    };
    let mut keep = Vec::new();
    let mut eaten: u32 = 0;
    for (id, left) in list {
        let Some(entity) = cx.host.entity(id) else {
            // Picked up by a player: denied.
            continue;
        };
        let Some(at) = entity.position(&*cx.host) else {
            if left > 1 {
                keep.push((id, left - 1));
            } else {
                fx::discard_helper(cx.host, id);
            }
            continue;
        };
        let close = shape::flat_distance(boss_at, at) <= radius && (at[1] - boss_at[1]).abs() < 2.6;
        if close {
            fx::discard_helper(cx.host, id);
            eaten += 1;
            let up = shape::up(at, 0.5);
            look::puff(cx.host, cx.level, &Look::dust(LOCKED, 1.6).spread(0.4, 0.5, 0.4).count(10), up, Tier::Show);
            look::puff(cx.host, cx.level, &Look::dust(AIM, 1.2).spread(0.3, 0.4, 0.3).count(6), up, Tier::Ambient);
            sound::play(cx.host, cx.level, "entity.slime.squish", up, 2.4, 1.2, Tier::Danger);
        } else if left <= 1 {
            fx::discard_helper(cx.host, id);
        } else {
            // A slow pulse so a resting morsel still reads as the slime's.
            if left % 14 == 0 {
                look::puff(cx.host, cx.level, &Look::dust(LOCKED, 1.2).spread(0.15, 0.2, 0.15).count(3), shape::up(at, 0.35), Tier::Ambient);
            }
            keep.push((id, left - 1));
        }
    }
    if let Ok(mut s) = devour.0.lock() {
        s.morsels = keep;
    }
    eaten.min(MAX_STACKS as u32) as u8
}
