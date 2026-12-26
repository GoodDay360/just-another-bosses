//! Shared pieces of the Wrathful Dead's moves: its size-carried reach, its wrath palette, and
//! the exact hit shapes its danger zones draw.
use crate::common::boss::{Ctx, guarding_against};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::damage::Kind;
use crate::common::strike::{self, Blow};
use mod_api::EntityRef;

/// A danger still being aimed: wrath red.
pub const AIM: Look = Look::dust(0xB71C1C, 1.4);
/// A danger locked in: pale wrath-white.
pub const LOCKED: Look = Look::dust(0xFFD6C9, 1.7);
/// The wrath glow on its props.
pub const GLOW: i32 = 0xC62828;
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

pub fn arc_points(center: P, dir: [f64; 2], radius: f64, half_angle: f64) -> Vec<P> {
    let ground = shape::up(center, 0.12);
    let mut pts = shape::wedge(ground, dir, radius, half_angle * 2.0, 28);
    pts.extend(shape::arc(ground, radius * 0.58, dir, half_angle * 2.0, 10));
    pts
}

pub fn disc_points(center: P, radius: f64) -> Vec<P> {
    let ground = shape::up(center, 0.12);
    let mut pts = shape::ring(ground, radius, 26, 0.0);
    pts.extend(shape::ring(ground, radius * 0.55, 14, 0.0));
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
        &Look::of(Pt::Crit).spread(0.3, 0.4, 0.3).speed(0.08).count(6),
        mid,
        Tier::Show,
    );
    look::puff(
        cx.host,
        cx.level,
        &Look::of(Pt::SmallFlame).spread(0.3, 0.3, 0.3).speed(0.03).count(4),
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

pub fn disc_hit(cx: &mut Ctx<'_>, center: P, radius: f64, height: f64, blow: Blow) -> Hit {
    let mut hit = Hit::default();
    for (entity, _) in strike::within(cx, center, radius, height) {
        strike_one(cx, entity, center, blow, &mut hit);
    }
    hit
}
