//! Shared pieces of the Dune Husk's moves: its size-carried reach, its sun-bleached palette, the
//! exact hit shapes its danger zones draw, and the sand it throws.
use crate::common::boss::{Ctx, guarding_against};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::damage::Kind;
use crate::common::strike::{self, Blow};
use mod_api::EntityRef;

/// A danger still being aimed: sun-baked ochre.
pub const AIM: Look = Look::dust(0xC98A2B, 1.3);
/// A danger locked in: bleached white-sand.
pub const LOCKED: Look = Look::dust(0xFFF3C4, 1.6);
/// Sand bits kicked up by everything he does.
pub const SAND: Look = Look::block("minecraft:sand").spread(0.35, 0.25, 0.35).speed(0.06).count(5);
/// The sandstone orbit's glow.
pub const GLOW: i32 = 0xD9A441;
/// Ticks a danger stays locked (bleached) before it lands.
pub const LOCK: i32 = 8;

/// The boss's size against a vanilla humanoid (1.95 blocks tall): every reach below is a
/// vanilla-sized number times this, so the shared size table retunes the moveset.
pub fn bulk(cx: &Ctx<'_>) -> f64 {
    let h = cx.entity.dimensions(&*cx.host).map(|d| d[1]).unwrap_or(1.95);
    (h / 1.95).clamp(0.6, 4.0)
}

/// Draws a danger: ochre while it can still follow, bleached once locked.
pub fn danger(cx: &mut Ctx<'_>, points: &[P], locked: bool) {
    let look = if locked { &LOCKED } else { &AIM };
    look::draw(cx.host, cx.level, look, points, Tier::Danger);
}

pub fn arc_points(center: P, dir: [f64; 2], radius: f64, half_angle: f64) -> Vec<P> {
    let ground = shape::up(center, 0.12);
    let mut pts = shape::wedge(ground, dir, radius, half_angle * 2.0, 30);
    pts.extend(shape::arc(ground, radius * 0.58, dir, half_angle * 2.0, 12));
    pts
}

pub fn lane_points(center: P, dir: [f64; 2], length: f64, half: f64) -> Vec<P> {
    let from = shape::up(center, 0.12);
    let mut pts = shape::strip(from, dir, length, half, 10, 3);
    let mid = shape::ahead(from, dir, length * 0.5);
    let side = [-dir[1] * half, 0.0, dir[0] * half];
    pts.extend(shape::line(shape::add(mid, side), shape::sub(mid, side), 5));
    pts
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
    let mid = shape::up(at, 1.0);
    look::puff(cx.host, cx.level, &SAND, mid, Tier::Show);
    look::puff(
        cx.host,
        cx.level,
        &Look::of(Pt::Poof).spread(0.3, 0.3, 0.3).speed(0.05).count(4),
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

/// Hits everyone inside the flat arc of `radius` and `half_angle` around `dir` from `center`.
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

/// Hits everyone on the flat disc of `radius` around `center`.
pub fn disc_hit(cx: &mut Ctx<'_>, center: P, radius: f64, height: f64, blow: Blow) -> Hit {
    let mut hit = Hit::default();
    for (entity, _) in strike::within(cx, center, radius, height) {
        strike_one(cx, entity, center, blow, &mut hit);
    }
    hit
}

/// Hits everyone on the strip from `from` along `dir`.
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
