//! Landing a blow on an area: who is inside it, the shield check, the damage and the push. The
//! area tested here is exactly the one an attack draws (see "Readable telegraphs" in
//! `CLAUDE.md`): flat shapes measured on the ground, with a height band above it.
//!
//! Only `Ctx::hits` entities are touched: players and the mob the boss is after.
use mod_api::EntityRef;

use crate::common::boss::{Ctx, block, guarding_against};
use crate::common::cine::shape::{self, P};
use crate::common::damage::Kind;

/// A blow: its damage and kind, and how hard it throws (away from `from`, and up).
#[derive(Clone, Copy, Debug)]
pub struct Blow {
    pub damage: f32,
    pub kind: Kind,
    pub push: f64,
    pub lift: f64,
}

impl Blow {
    pub const fn new(damage: f32, kind: Kind) -> Self {
        Self {
            damage,
            kind,
            push: 0.6,
            lift: 0.3,
        }
    }

    pub const fn push(self, push: f64, lift: f64) -> Self {
        Self { push, lift, ..self }
    }
}

/// Deals `blow` to `entity`, coming from `from` (a shield facing `from` blocks a physical one),
/// credited to the boss, dealt by `direct` (a prop) or the boss. True when it took damage.
pub fn land(cx: &mut Ctx<'_>, entity: EntityRef, from: P, blow: Blow, direct: Option<EntityRef>) -> bool {
    let Some(at) = entity.position(&*cx.host) else {
        return false;
    };
    let guard = guarding_against(&*cx.host, entity, from, blow.kind);
    let took = match guard {
        Some(slot) => {
            block(cx.host, cx.level, entity, slot, blow.damage);
            false
        }
        None => blow
            .kind
            .hurt(cx.host, entity, blow.damage, direct.or(Some(cx.entity)), Some(cx.entity)),
    };
    let dir = shape::flat_dir(from, at);
    let k = if took { 1.0 } else { 0.35 };
    if blow.push > 0.0 || blow.lift > 0.0 {
        entity.push(cx.host, [dir[0] * blow.push * k, blow.lift * k, dir[1] * blow.push * k]);
    }
    took
}

/// Everyone the boss may hit within a box around `center` (`reach` flat, `below`..`above` in
/// height), with where they stand.
fn near(cx: &Ctx<'_>, center: P, reach: f64, below: f64, above: f64) -> Vec<(EntityRef, P)> {
    let min = [center[0] - reach, center[1] - below, center[2] - reach];
    let max = [center[0] + reach, center[1] + above, center[2] + reach];
    cx.level
        .entities_in(&*cx.host, min, max)
        .unwrap_or_default()
        .into_iter()
        .filter(|e| cx.hits(*e))
        .filter_map(|e| Some((e, e.position(&*cx.host)?)))
        .collect()
}

/// Hits everyone standing within `radius` of `center` (flat), from `center[1] - 1` to
/// `height` above it: `blow`, scaled from full at the centre to `edge` share at the rim.
/// Returns who was struck.
pub fn disc(cx: &mut Ctx<'_>, center: P, radius: f64, height: f64, blow: Blow, edge: f32, direct: Option<EntityRef>) -> Vec<EntityRef> {
    let mut struck = Vec::new();
    for (entity, at) in near(cx, center, radius + 1.0, 1.0, height) {
        let d = shape::flat_distance(at, center);
        if d > radius || at[1] < center[1] - 1.0 || at[1] > center[1] + height {
            continue;
        }
        let k = 1.0 - (1.0 - edge) * (d / radius.max(0.01)) as f32;
        let b = Blow {
            damage: blow.damage * k,
            ..blow
        };
        land(cx, entity, center, b, direct);
        struck.push(entity);
    }
    struck
}

/// Hits everyone in the flat ring between `inner` and `outer` around `center`.
#[allow(dead_code)] // toolkit: for kits to come
pub fn band(cx: &mut Ctx<'_>, center: P, inner: f64, outer: f64, height: f64, blow: Blow, direct: Option<EntityRef>) -> Vec<EntityRef> {
    let mut struck = Vec::new();
    for (entity, at) in near(cx, center, outer + 1.0, 1.0, height) {
        let d = shape::flat_distance(at, center);
        if d < inner || d > outer || at[1] < center[1] - 1.0 || at[1] > center[1] + height {
            continue;
        }
        land(cx, entity, center, blow, direct);
        struck.push(entity);
    }
    struck
}

/// Whether flat point `at` lies on the strip from `from` along `dir`, `length` long and `half`
/// wide each side.
pub fn on_lane(from: P, dir: [f64; 2], length: f64, half: f64, at: P) -> bool {
    let (dx, dz) = (at[0] - from[0], at[2] - from[2]);
    let along = dx * dir[0] + dz * dir[1];
    let across = (dz * dir[0] - dx * dir[1]).abs();
    (0.0..=length).contains(&along) && across <= half
}

/// Hits everyone on the strip from `from` along `dir` (see [`on_lane`]), up to `height` above
/// it; thrown sideways off it. The blow comes from the strip's start.
pub fn lane(cx: &mut Ctx<'_>, from: P, dir: [f64; 2], length: f64, half: f64, height: f64, blow: Blow, direct: Option<EntityRef>) -> Vec<EntityRef> {
    let mid = shape::ahead(from, dir, length / 2.0);
    let mut struck = Vec::new();
    for (entity, at) in near(cx, mid, length / 2.0 + half + 1.0, 1.0, height) {
        if !on_lane(from, dir, length, half, at) || at[1] < from[1] - 1.0 || at[1] > from[1] + height {
            continue;
        }
        // Thrown off to the side it stands on.
        let across = (at[2] - from[2]) * dir[0] - (at[0] - from[0]) * dir[1];
        let side = if across >= 0.0 { 1.0 } else { -1.0 };
        let source = [at[0] + dir[1] * side, at[1], at[2] - dir[0] * side];
        let source = if blow.kind.blockable() { from } else { source };
        land(cx, entity, source, blow, direct);
        struck.push(entity);
    }
    struck
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lane_holds_exactly_its_strip() {
        let from = [0.0, 64.0, 0.0];
        let dir = [1.0, 0.0];
        assert!(on_lane(from, dir, 10.0, 1.0, [5.0, 64.0, 0.9]));
        assert!(!on_lane(from, dir, 10.0, 1.0, [5.0, 64.0, 1.1]));
        assert!(!on_lane(from, dir, 10.0, 1.0, [-0.1, 64.0, 0.0]));
        assert!(!on_lane(from, dir, 10.0, 1.0, [10.1, 64.0, 0.0]));
    }
}

/// Everyone the boss may hit standing within `radius` (flat) of `at`, from 1 below it to
/// `height` above, with where they stand. For blows an attack deals itself (once each, in a
/// moving shape).
pub fn within(cx: &Ctx<'_>, at: P, radius: f64, height: f64) -> Vec<(EntityRef, P)> {
    near(cx, at, radius + 0.5, 1.0, height)
        .into_iter()
        .filter(|(_, p)| shape::flat_distance(*p, at) <= radius && p[1] >= at[1] - 1.0 && p[1] <= at[1] + height)
        .collect()
}
