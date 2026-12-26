//! Shared pieces of the Hoardkeeper's moves: its size-carried reach, its gold palette, and the
//! exact hit shapes its danger zones draw.
use crate::common::boss::{Ctx, guarding_against};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::damage::Kind;
use crate::common::strike::{self, Blow};
use mod_api::EntityRef;

/// A danger still being aimed: rich gold.
pub const AIM: Look = Look::dust(0xE0A92A, 1.3);
/// A danger locked in: pale gold-white.
pub const LOCKED: Look = Look::dust(0xFFF4C2, 1.6);
/// Gold dust and glints.
pub const GOLD: Look = Look::of(Pt::Glow).spread(0.25, 0.25, 0.25).speed(0.03).count(1);
/// The worn gold of the bastion's vault.
pub const GLOW: i32 = 0xF2C230;
/// Ticks a danger stays locked before it lands.
pub const LOCK: i32 = 7;

/// The boss's size against a vanilla humanoid (1.95 blocks tall): every reach below is a
/// vanilla-sized number times this, so the shared size table retunes the moveset.
pub fn bulk(cx: &Ctx<'_>) -> f64 {
    let h = cx.entity.dimensions(&*cx.host).map(|d| d[1]).unwrap_or(1.95);
    (h / 1.95).clamp(0.6, 4.0)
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
    let mut pts = shape::strip(from, dir, length, half.max(0.25), 10, 3);
    let mid = shape::ahead(from, dir, length * 0.5);
    let side = [-dir[1] * half.max(0.25), 0.0, dir[0] * half.max(0.25)];
    pts.extend(shape::line(shape::add(mid, side), shape::sub(mid, side), 5));
    pts
}

pub fn ring_points(center: P, radius: f64, half: f64) -> Vec<P> {
    let ground = shape::up(center, 0.12);
    let inner = (radius - half).max(0.2);
    let outer = radius + half;
    let mut pts = shape::ring(ground, outer, 30, 0.0);
    pts.extend(shape::ring(ground, inner, 26, 0.0));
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
    look::puff(
        cx.host,
        cx.level,
        &Look::of(Pt::EnchantedHit).spread(0.3, 0.4, 0.3).speed(0.06).count(6),
        mid,
        Tier::Show,
    );
    look::puff(
        cx.host,
        cx.level,
        &Look::of(Pt::Glow).spread(0.3, 0.3, 0.3).speed(0.04).count(4),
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
