//! Shared pieces of the Last Vindicator's moves: its size-carried reach, its crimson palette,
//! and the exact hit shapes its danger zones draw. Everything a move needs to be readable is
//! here; the moves themselves live one per file.
use crate::common::boss::{Ctx, guarding_against};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::damage::Kind;
use crate::common::strike::{self, Blow};

/// A danger still being aimed: dried blood red.
pub const AIM: Look = Look::dust(0x8E1B1B, 1.3);
/// A danger locked in: pale gold, the edge of the blade.
pub const LOCKED: Look = Look::dust(0xFFE7C2, 1.6);
/// The phantom axe's glow.
pub const GLOW: i32 = 0xB01818;
/// Ticks a danger stays locked (pale gold) before it lands.
pub const LOCK: i32 = 7;

/// The boss's size against a vanilla humanoid (1.95 blocks tall): every reach and radius below
/// is a vanilla-sized number times this, so the shared size table retunes the whole moveset.
pub fn bulk(cx: &Ctx<'_>) -> f64 {
    let h = cx.entity.dimensions(&*cx.host).map(|d| d[1]).unwrap_or(1.95);
    (h / 1.95).clamp(0.6, 4.0)
}

/// Draws a danger: crimson while it can still follow, pale gold once it's locked.
pub fn danger(cx: &mut Ctx<'_>, points: &[P], locked: bool) {
    let look = if locked { &LOCKED } else { &AIM };
    look::draw(cx.host, cx.level, look, points, Tier::Danger);
}

/// The outline of a flat arc danger (a cone `half_angle` either side of `dir`, `radius` long).
pub fn arc_points(center: P, dir: [f64; 2], radius: f64, half_angle: f64) -> Vec<P> {
    let ground = shape::up(center, 0.12);
    let mut pts = shape::wedge(ground, dir, radius, half_angle * 2.0, 30);
    pts.extend(shape::arc(ground, radius * 0.58, dir, half_angle * 2.0, 12));
    pts
}

/// The outline of a flat lane danger from `center` along `dir`.
pub fn lane_points(center: P, dir: [f64; 2], length: f64, half: f64) -> Vec<P> {
    let from = shape::up(center, 0.12);
    let mut pts = shape::strip(from, dir, length, half, 10, 3);
    let mid = shape::ahead(from, dir, length * 0.5);
    let side = [-dir[1] * half, 0.0, dir[0] * half];
    pts.extend(shape::line(shape::add(mid, side), shape::sub(mid, side), 5));
    pts
}

/// The outline of a flat disc danger around `center`.
pub fn disc_points(center: P, radius: f64) -> Vec<P> {
    let ground = shape::up(center, 0.12);
    let mut pts = shape::ring(ground, radius, 30, 0.0);
    pts.extend(shape::ring(ground, radius * 0.55, 16, 0.0));
    pts
}

fn guarded(cx: &Ctx<'_>, entity: mod_api::EntityRef, from: P, kind: Kind) -> bool {
    guarding_against(&*cx.host, entity, from, kind).is_some()
}

/// Hits everyone inside the flat arc of `radius` and `half_angle` around `dir` from `center`.
/// Returns whether any blow landed and whether any was turned by a raised shield.
pub fn arc_hit(
    cx: &mut Ctx<'_>,
    center: P,
    dir: [f64; 2],
    radius: f64,
    half_angle: f64,
    height: f64,
    blow: Blow,
) -> (bool, bool) {
    let cos = half_angle.cos();
    let mut landed = false;
    let mut blocked = false;
    for (entity, at) in strike::within(cx, center, radius, height) {
        let to = shape::flat_dir(center, at);
        if to[0] * dir[0] + to[1] * dir[1] < cos {
            continue;
        }
        let guard = guarded(cx, entity, center, blow.kind);
        let took = strike::land(cx, entity, center, blow, None);
        if guard {
            blocked = true;
        }
        if took {
            landed = true;
            hit_sparks(cx, at);
        }
    }
    (landed, blocked)
}

/// Hits everyone on the flat disc of `radius` around `center`.
pub fn disc_hit(cx: &mut Ctx<'_>, center: P, radius: f64, height: f64, blow: Blow) -> (bool, bool) {
    let mut landed = false;
    let mut blocked = false;
    for (entity, at) in strike::within(cx, center, radius, height) {
        let guard = guarded(cx, entity, center, blow.kind);
        let took = strike::land(cx, entity, center, blow, None);
        if guard {
            blocked = true;
        }
        if took {
            landed = true;
            hit_sparks(cx, at);
        }
    }
    (landed, blocked)
}

/// Hits everyone on the strip from `from` along `dir` (`length` long, `half` wide each side),
/// up to `height` above `from`. The blow comes from the strip's start, as `strike::lane` does.
pub fn lane_hit(
    cx: &mut Ctx<'_>,
    from: P,
    dir: [f64; 2],
    length: f64,
    half: f64,
    height: f64,
    blow: Blow,
) -> (bool, bool) {
    let mid = shape::ahead(from, dir, length / 2.0);
    let mut landed = false;
    let mut blocked = false;
    for (entity, at) in strike::within(cx, mid, length / 2.0 + half, height) {
        if !strike::on_lane(from, dir, length, half, at)
            || at[1] < from[1] - 1.0
            || at[1] > from[1] + height
        {
            continue;
        }
        let guard = guarded(cx, entity, from, blow.kind);
        let took = strike::land(cx, entity, from, blow, None);
        if guard {
            blocked = true;
        }
        if took {
            landed = true;
            hit_sparks(cx, at);
        }
    }
    (landed, blocked)
}

/// Where a blow lands: a spray of red sparks and steel flecks.
pub fn hit_sparks(cx: &mut Ctx<'_>, at: P) {
    let mid = shape::up(at, 1.1);
    look::puff(
        cx.host,
        cx.level,
        &Look::of(Pt::Crit).spread(0.35, 0.45, 0.35).speed(0.25).count(8),
        mid,
        Tier::Show,
    );
    look::puff(
        cx.host,
        cx.level,
        &Look::of(Pt::SweepAttack).spread(0.3, 0.2, 0.3).speed(0.1).count(1),
        mid,
        Tier::Show,
    );
}
