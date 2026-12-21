//! Shared pieces of the Unyoked Ravager's moves: its size-carried reach, its road-dust palette,
//! the exact hit shapes its danger zones draw, and the floor tiles it shatters.
use crate::common::boss::{Ctx, guarding_against};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::damage::Kind;
use crate::common::strike::{self, Blow};
use mod_api::EntityRef;

/// A danger still being aimed: road dust.
pub const AIM: Look = Look::dust(0xB07A3C, 1.4);
/// A danger locked in: pale road-bone.
pub const LOCKED: Look = Look::dust(0xF2E3C8, 1.7);
/// A shattered floor tile.
pub const PIT: u32 = 0x5A4232;
/// Ticks a danger stays locked before it lands.
pub const LOCK: i32 = 8;

/// The boss's size against a vanilla humanoid (1.95 blocks tall): every reach below is a
/// vanilla-sized number times this, so the shared size table retunes the moveset.
pub fn bulk(cx: &Ctx<'_>) -> f64 {
    let h = cx.entity.dimensions(&*cx.host).map(|d| d[1]).unwrap_or(1.95);
    (h / 1.95).clamp(0.6, 4.0)
}

pub fn body_height(cx: &Ctx<'_>) -> f64 {
    cx.entity.dimensions(&*cx.host).map(|d| d[1]).unwrap_or(1.95)
}

pub fn danger(cx: &mut Ctx<'_>, points: &[P], locked: bool) {
    let look = if locked { &LOCKED } else { &AIM };
    look::draw(cx.host, cx.level, look, points, Tier::Danger);
}

pub fn disc_points(center: P, radius: f64) -> Vec<P> {
    let ground = shape::up(center, 0.12);
    let mut pts = shape::ring(ground, radius, 26, 0.0);
    pts.extend(shape::ring(ground, radius * 0.55, 14, 0.0));
    pts
}

pub fn lane_points(center: P, dir: [f64; 2], length: f64, half: f64) -> Vec<P> {
    let from = shape::up(center, 0.12);
    let mut pts = shape::strip(from, dir, length, half.max(0.25), 12, 3);
    let mid = shape::ahead(from, dir, length * 0.5);
    let side = [-dir[1] * half.max(0.25), 0.0, dir[0] * half.max(0.25)];
    pts.extend(shape::line(shape::add(mid, side), shape::sub(mid, side), 5));
    pts
}

/// The outline of a flat square tile of `half` each way around `center`, axis-aligned, with
/// its two diagonals (the cracks).
pub fn square_points(center: P, half: f64) -> Vec<P> {
    let g = shape::up(center, 0.12);
    let c = |x: f64, z: f64| [g[0] + x * half, g[1], g[2] + z * half];
    let mut pts = shape::line(c(-1.0, -1.0), c(1.0, -1.0), 6);
    pts.extend(shape::line(c(1.0, -1.0), c(1.0, 1.0), 6));
    pts.extend(shape::line(c(1.0, 1.0), c(-1.0, 1.0), 6));
    pts.extend(shape::line(c(-1.0, 1.0), c(-1.0, -1.0), 6));
    pts.extend(shape::line(c(-1.0, -1.0), c(1.0, 1.0), 5));
    pts.extend(shape::line(c(-1.0, 1.0), c(1.0, -1.0), 5));
    pts
}

/// How far a body of half-width `half` and `height` can go from `from` along `dir` before a
/// solid block stops it.
pub fn trace_len(cx: &Ctx<'_>, from: P, dir: [f64; 2], max_len: f64, half: f64, height: f64) -> f64 {
    let step = 0.45;
    let mut travelled = 0.0;
    while travelled + step <= max_len {
        let x = from[0] + dir[0] * (travelled + step);
        let z = from[2] + dir[1] * (travelled + step);
        let solid = cx.level.has_collisions(
            &*cx.host,
            [
                x - half,
                from[1] + 0.15,
                z - half,
                x + half,
                from[1] + height,
                z + half,
            ],
        );
        if solid != Some(false) {
            break;
        }
        travelled += step;
    }
    travelled
}

/// What a hit did: whether any blow landed, whether a shield turned one, and who was struck.
#[derive(Default)]
pub struct Hit {
    pub landed: bool,
    pub blocked: bool,
    pub struck: Vec<EntityRef>,
}

fn guarded(cx: &Ctx<'_>, entity: EntityRef, from: P, kind: Kind) -> bool {
    guarding_against(&*cx.host, entity, from, kind).is_some()
}

pub fn hit_sparks(cx: &mut Ctx<'_>, at: P) {
    let mid = shape::up(at, 1.2);
    look::puff(
        cx.host,
        cx.level,
        &Look::of(Pt::Crit).spread(0.3, 0.4, 0.3).speed(0.08).count(6),
        mid,
        Tier::Show,
    );
    look::puff(
        cx.host,
        cx.level,
        &Look::block("minecraft:stone").spread(0.3, 0.2, 0.3).speed(0.1).count(6),
        mid,
        Tier::Show,
    );
}

fn strike_one(cx: &mut Ctx<'_>, entity: EntityRef, from: P, blow: Blow, hit: &mut Hit) {
    let guard = guarded(cx, entity, from, blow.kind);
    let took = strike::land(cx, entity, from, blow, None);
    if guard {
        hit.blocked = true;
    }
    if took {
        hit.landed = true;
        hit.struck.push(entity);
        if let Some(at) = entity.position(&*cx.host) {
            hit_sparks(cx, at);
        }
    }
}

pub fn disc_hit(cx: &mut Ctx<'_>, center: P, radius: f64, height: f64, blow: Blow) -> Hit {
    let mut hit = Hit::default();
    for (entity, _) in strike::within(cx, center, radius, height) {
        strike_one(cx, entity, center, blow, &mut hit);
    }
    hit
}

pub fn lane_hit(
    cx: &mut Ctx<'_>,
    from: P,
    dir: [f64; 2],
    length: f64,
    half: f64,
    height: f64,
    blow: Blow,
) -> Hit {
    let mid = shape::ahead(from, dir, length / 2.0);
    let mut hit = Hit::default();
    for (entity, at) in strike::within(cx, mid, length / 2.0 + half, height) {
        if !strike::on_lane(from, dir, length, half, at)
            || at[1] < from[1] - 1.0
            || at[1] > from[1] + height
        {
            continue;
        }
        strike_one(cx, entity, from, blow, &mut hit);
    }
    hit
}

/// Everyone the boss may hit within `radius` of `at`.
pub fn around(cx: &Ctx<'_>, at: P, radius: f64, height: f64) -> Vec<(EntityRef, P)> {
    strike::within(cx, at, radius, height)
}

/// Adds a centred cross of four tiles around `center` (the centre itself plus its four
/// neighbours, each `tile` wide) to `out`.
pub fn cross_tiles(center: P, tile: f64, out: &mut Vec<P>) {
    out.push(center);
    out.push([center[0] + tile, center[1], center[2]]);
    out.push([center[0] - tile, center[1], center[2]]);
    out.push([center[0], center[1], center[2] + tile]);
    out.push([center[0], center[1], center[2] - tile]);
}
