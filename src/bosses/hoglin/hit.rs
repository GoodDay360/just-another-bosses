//! Shared pieces of the Crimson Hoglin's moves: its size-carried reach, its blood-rose palette,
//! the exact hit shapes its danger zones draw, and wall tracing for its charges.
use crate::common::boss::{Ctx, guarding_against};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::damage::Kind;
use crate::common::strike::{self, Blow};
use mod_api::EntityRef;

/// A danger still being aimed: blood rose.
pub const AIM: Look = Look::dust(0xA61E4D, 1.4);
/// A danger locked in: pale rose-white.
pub const LOCKED: Look = Look::dust(0xFFE0E8, 1.7);
/// The herd's glow on its props.
pub const GLOW: i32 = 0xA61E4D;
/// The glow it burns with in its second wind.
pub const HOT_GLOW: i32 = 0xFF5A00;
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

pub fn arc_points(center: P, dir: [f64; 2], radius: f64, half_angle: f64) -> Vec<P> {
    let ground = shape::up(center, 0.12);
    let mut pts = shape::wedge(ground, dir, radius, half_angle * 2.0, 26);
    pts.extend(shape::arc(ground, radius * 0.58, dir, half_angle * 2.0, 10));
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

/// How far a body of half-width `half` and `height` can travel from `from` along `dir` before
/// a solid block stops it: the Hoglin does not break walls, it runs into them.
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
        &Look::of(Pt::LargeSmoke).spread(0.25, 0.25, 0.25).speed(0.04).count(3),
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

pub fn arc_hit(
    cx: &mut Ctx<'_>,
    center: P,
    dir: [f64; 2],
    radius: f64,
    half_angle: f64,
    height: f64,
    blow: Blow,
) -> Hit {
    let cos = half_angle.cos();
    let mut hit = Hit::default();
    for (entity, at) in strike::within(cx, center, radius, height) {
        let to = shape::flat_dir(center, at);
        if to[0] * dir[0] + to[1] * dir[1] < cos {
            continue;
        }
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
