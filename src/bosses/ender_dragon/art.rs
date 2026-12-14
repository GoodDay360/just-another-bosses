//! The shapes the dragon's abilities are built from: the ground under a target, the exact
//! danger zones they mark, the blows they land, and the falling shards they call down. Every
//! zone drawn is the zone that hurts (see "Design direction" in `CLAUDE.md`), and every blow is
//! ours, not a vanilla blast's.
use std::collections::HashSet;

use mod_api::{
    EntityRef, ExplosionCalculator, ExplosionInteraction, ExplosionSettings,
};

use crate::common::boss::{Ctx, block, guarding_against, lift};
use crate::common::damage;
use crate::common::fx;

use super::effects::{self, sparks};

/// The fallback height a spot is dropped to when there is no ground under it.
pub const GROUND_UP: f64 = 5.0;
pub const GROUND_DOWN: f64 = 40.0;

/// The ground under `at` (or `at` itself when there is none, e.g. over the void).
pub fn ground(cx: &Ctx<'_>, at: [f64; 3]) -> [f64; 3] {
    cx.ground_below(at, GROUND_UP, GROUND_DOWN).unwrap_or(at)
}

/// The ground under where the dragon's eyes look down (its own shadow).
pub fn under(cx: &Ctx<'_>) -> Option<[f64; 3]> {
    let at = cx.position()?;
    Some(ground(cx, at))
}

/// The horizontal distance from `p` to the segment `from`..`to`.
pub fn segment_distance(p: [f64; 3], from: [f64; 3], to: [f64; 3]) -> f64 {
    let (dx, dz) = (to[0] - from[0], to[2] - from[2]);
    let len2 = dx * dx + dz * dz;
    let t = if len2 <= 1e-6 {
        0.0
    } else {
        (((p[0] - from[0]) * dx + (p[2] - from[2]) * dz) / len2).clamp(0.0, 1.0)
    };
    let x = from[0] + dx * t;
    let z = from[2] + dz * t;
    ((p[0] - x).powi(2) + (p[2] - z).powi(2)).sqrt()
}

/// Hits what the dragon may hit (`Ctx::hits`) inside the disc `at`/`radius` (hung `height` tall
/// from `at`'s feet), up to `once` entities, with `kind` damage falling from `centre` at the
/// middle to `edge` at the rim. A raised shield stops a physical blow, as vanilla's would.
/// Returns who it hurt.
#[allow(clippy::too_many_arguments)]
pub fn disc(
    cx: &mut Ctx<'_>,
    at: [f64; 3],
    radius: f64,
    height: f64,
    kind: damage::Kind,
    centre: f32,
    edge: f32,
    once: &mut HashSet<u32>,
) -> Vec<u32> {
    let min = [at[0] - radius, at[1] - 1.0, at[2] - radius];
    let max = [at[0] + radius, at[1] + height, at[2] + radius];
    let entities = cx
        .level
        .entities_in(&*cx.host, min, max)
        .unwrap_or_default();
    let mut hurt = Vec::new();
    for entity in entities {
        if !cx.hits(entity) || !once.insert(entity.id()) {
            continue;
        }
        let Some(pos) = entity.position(&*cx.host) else {
            continue;
        };
        let d = ((pos[0] - at[0]).powi(2) + (pos[2] - at[2]).powi(2)).sqrt();
        if d > radius {
            once.remove(&entity.id());
            continue;
        }
        let t = (d / radius.max(0.01)) as f32;
        let damage = centre + (edge - centre) * t;
        if let Some(slot) = guarding_against(&*cx.host, entity, at, kind) {
            block(cx.host, cx.level, entity, slot, damage);
            continue;
        }
        if kind.hurt(cx.host, entity, damage, Some(cx.entity), Some(cx.entity)) {
            hurt.push(entity.id());
        }
    }
    hurt
}

/// Hits what the dragon may hit within `half_width` of the line `from`..`to` (horizontally, and
/// within `height` of the line's feet): `once` each, for `damage` of `kind`. Returns who it hurt.
#[allow(clippy::too_many_arguments)]
pub fn line(
    cx: &mut Ctx<'_>,
    from: [f64; 3],
    to: [f64; 3],
    half_width: f64,
    kind: damage::Kind,
    damage: f32,
    once: &mut HashSet<u32>,
) -> Vec<u32> {
    let y = from[1].min(to[1]);
    let min = [
        from[0].min(to[0]) - half_width,
        y - 1.0,
        from[2].min(to[2]) - half_width,
    ];
    let max = [
        from[0].max(to[0]) + half_width,
        from[1].max(to[1]) + 6.0,
        from[2].max(to[2]) + half_width,
    ];
    let entities = cx
        .level
        .entities_in(&*cx.host, min, max)
        .unwrap_or_default();
    let mut hurt = Vec::new();
    for entity in entities {
        if !cx.hits(entity) || !once.insert(entity.id()) {
            continue;
        }
        let Some(pos) = entity.position(&*cx.host) else {
            continue;
        };
        if segment_distance(pos, from, to) > half_width {
            once.remove(&entity.id());
            continue;
        }
        let source = [pos[0], y, pos[2]];
        if let Some(slot) = guarding_against(&*cx.host, entity, source, kind) {
            block(cx.host, cx.level, entity, slot, damage);
            continue;
        }
        if kind.hurt(cx.host, entity, damage, Some(cx.entity), Some(cx.entity)) {
            hurt.push(entity.id());
        }
    }
    hurt
}

/// Hits what the dragon may hit inside the band between `inner` and `outer` around `center`
/// (horizontally, hung `height` tall), `once` each, for `damage` of `kind`. The band is
/// exactly the ring drawn for it: the eye inside `inner` is safe, and so is out past `outer`.
pub fn annulus(
    cx: &mut Ctx<'_>,
    center: [f64; 3],
    inner: f64,
    outer: f64,
    height: f64,
    kind: damage::Kind,
    damage: f32,
    once: &mut HashSet<u32>,
) -> Vec<u32> {
    let min = [center[0] - outer, center[1] - 1.0, center[2] - outer];
    let max = [center[0] + outer, center[1] + height, center[2] + outer];
    let entities = cx
        .level
        .entities_in(&*cx.host, min, max)
        .unwrap_or_default();
    let mut hurt = Vec::new();
    for entity in entities {
        if !cx.hits(entity) || !once.insert(entity.id()) {
            continue;
        }
        let Some(pos) = entity.position(&*cx.host) else {
            continue;
        };
        let d = ((pos[0] - center[0]).powi(2) + (pos[2] - center[2]).powi(2)).sqrt();
        if d < inner || d > outer {
            once.remove(&entity.id());
            continue;
        }
        if let Some(slot) = guarding_against(&*cx.host, entity, center, kind) {
            block(cx.host, cx.level, entity, slot, damage);
            continue;
        }
        if kind.hurt(cx.host, entity, damage, Some(cx.entity), Some(cx.entity)) {
            hurt.push(entity.id());
        }
    }
    hurt
}

/// A push from `at` (no damage, no blocks torn).
pub fn push(cx: &mut Ctx<'_>, at: [f64; 3], radius: f32, knockback: f32) {
    let calculator = ExplosionCalculator {
        explodes_blocks: false,
        damages_entities: false,
        knockback_multiplier: Some(knockback),
        immune_blocks: None,
    };
    let settings = ExplosionSettings {
        calculator: Some(calculator),
        ..ExplosionSettings::default()
    };
    let source: Option<EntityRef> = Some(cx.entity);
    let _ = cx.level.explode(
        cx.host,
        source,
        at,
        radius,
        false,
        ExplosionInteraction::None,
        settings,
    );
}

/// A shard of the End falling: the item shown on its way down.
pub const SHARD: &str = "minecraft:amethyst_shard";
pub const SHARD_SCALE: f32 = 3.2;
pub const SHARD_GLOW: i32 = 0x9A6CFF;

/// Summons a falling shard display high over `at`.
pub fn shard(cx: &mut Ctx<'_>, at: [f64; 3], height: f64) -> Option<u32> {
    let nbt = fx::item_display(SHARD, SHARD_SCALE, SHARD_GLOW, 1);
    fx::summon_helper(
        cx.host,
        cx.dimension,
        "minecraft:item_display",
        lift(at, height),
        nbt,
    )
}

/// Moves a falling shard to `at` (turning as it falls).
pub fn move_shard(cx: &mut Ctx<'_>, id: u32, at: [f64; 3], tick: i32) {
    if let Some(shard) = cx.host.entity(id) {
        shard.teleport_to(cx.host, at, Some([(tick * 23 % 360) as f32, 0.0]));
    }
}

/// Summons a tracked item-display helper showing `item` at `scale`, glowing in `glow`, at `at`.
pub fn display(
    cx: &mut Ctx<'_>,
    item: &str,
    scale: f32,
    glow: i32,
    at: [f64; 3],
    teleport_ticks: i32,
) -> Option<u32> {
    let nbt = fx::item_display(item, scale, glow, teleport_ticks);
    fx::summon_helper(
        cx.host,
        cx.dimension,
        "minecraft:item_display",
        at,
        nbt,
    )
}

/// Moves a display helper to `at`, turned `yaw`/`pitch`.
pub fn place(cx: &mut Ctx<'_>, id: u32, at: [f64; 3], yaw: f32, pitch: f32) {
    if let Some(display) = cx.host.entity(id) {
        display.teleport_to(cx.host, at, Some([yaw, pitch]));
    }
}

/// The wake of a landing: dust and void light, and the sound of the sky breaking.
pub fn impact(cx: &mut Ctx<'_>, at: [f64; 3], big: bool) {
    if let Some(sparks) = sparks() {
        let count = if big { 50 } else { 24 };
        effects::burst(
            cx.host,
            cx.level,
            sparks.dragon_breath,
            lift(at, 0.5),
            [1.2, 0.4, 1.2],
            0.08,
            count,
        );
        effects::burst(
            cx.host,
            cx.level,
            sparks.explosion,
            lift(at, 0.4),
            [0.6, 0.2, 0.6],
            0.0,
            2,
        );
        let points = fx::ring(lift(at, 0.15), if big { 5.0 } else { 3.0 }, 12, 0.0);
        effects::dense(cx.host, cx.level, sparks.end_rod, &points, 2, 0.12);
        effects::dust(
            cx.host,
            cx.level,
            lift(at, 1.0),
            [1.5, 0.4, 1.5],
            0.05,
            20,
            effects::VOID,
            1.8,
        );
    }
    fx::sound(
        cx.host,
        cx.level,
        "minecraft:entity.ender_dragon.growl",
        at,
        if big { 4.0 } else { 2.0 },
        0.6,
    );
    fx::sound(
        cx.host,
        cx.level,
        "minecraft:entity.generic.explode",
        at,
        if big { 3.0 } else { 1.5 },
        0.7,
    );
}

/// A marked disc on the ground: violet while it gathers, pale white once it is armed.
pub fn mark_disc(cx: &mut Ctx<'_>, at: [f64; 3], radius: f64, armed: bool, t: i32) {
    let Some(sparks) = sparks() else {
        return;
    };
    let n = ((radius * 5.0).round() as usize).clamp(12, 18);
    let points = fx::ring(lift(at, 0.1), radius, n, t as f64 * 0.18);
    if armed {
        effects::dense(cx.host, cx.level, sparks.end_rod, &points, 2, 0.12);
    } else {
        effects::dust_dense(cx.host, cx.level, &points, 2, 0.18, effects::VOID, 1.3);
    }
}

/// A marked lane on the ground: its two edges, violet while it gathers, pale once armed.
pub fn mark_lane(cx: &mut Ctx<'_>, from: [f64; 3], to: [f64; 3], half_width: f64, armed: bool, t: i32) {
    let Some(sparks) = sparks() else {
        return;
    };
    let (dx, dz) = (to[0] - from[0], to[2] - from[2]);
    let len = (dx * dx + dz * dz).sqrt().max(0.01);
    let side = [-dz / len * half_width, 0.0, dx / len * half_width];
    let n = (len * 0.25).clamp(4.0, 12.0) as usize;
    let mut points = fx::line(
        [from[0] + side[0], from[1], from[2] + side[2]],
        [to[0] + side[0], to[1], to[2] + side[2]],
        n,
    );
    points.extend(fx::line(
        [from[0] - side[0], from[1], from[2] - side[2]],
        [to[0] - side[0], to[1], to[2] - side[2]],
        n,
    ));
    if armed {
        effects::dense(cx.host, cx.level, sparks.end_rod, &points, 2, 0.12);
        return;
    }
    let _ = t;
    effects::dust_dense(cx.host, cx.level, &points, 2, 0.15, effects::VOID, 1.2);
}

