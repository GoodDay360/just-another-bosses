//! Shared pieces of the Rotting Villager's moves: its size-carried reach, its rot-green palette,
//! the exact hit shapes its danger zones draw, and the trade colours.
use crate::common::boss::{Ctx, guarding_against};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::damage::Kind;
use crate::common::strike::{self, Blow};
use mod_api::EntityRef;

/// A danger still being aimed: rot green.
pub const AIM: Look = Look::dust(0x4E9A3D, 1.3);
/// A danger locked in: pale sick-white.
pub const LOCKED: Look = Look::dust(0xE6FFD0, 1.6);
/// A good trade's emerald: bright living green.
pub const GOOD: u32 = 0x35E06A;
/// A bad trade's emerald: dull, rotting moss-green.
pub const BAD: u32 = 0x3A5F1F;
/// Ticks a danger stays locked before it lands.
pub const LOCK: i32 = 8;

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
    let mid = shape::up(at, 0.9);
    look::puff(
        cx.host,
        cx.level,
        &Look::of(Pt::Witch).spread(0.3, 0.4, 0.3).speed(0.04).count(5),
        mid,
        Tier::Show,
    );
    look::puff(
        cx.host,
        cx.level,
        &Look::of(Pt::Soul).spread(0.25, 0.35, 0.25).speed(0.04).count(4),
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

/// Everyone the boss may hit within `radius` of `at`.
pub fn around(cx: &Ctx<'_>, at: P, radius: f64, height: f64) -> Vec<(EntityRef, P)> {
    strike::within(cx, at, radius, height)
}
