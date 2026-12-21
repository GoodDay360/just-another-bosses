//! Pearl Gates: the ender pearls the Pearl Endermite plants in the arena.
//!
//! Each pearl is a glowing `ender_pearl` display with an `interaction` hitbox players can strike
//! (`common::strikes`): one blow shatters it (a puff of portal light) and it is gone. The pearls
//! are the Endermite's **blink anchors**: Blink Bite blinks from one; Gate Rush rushes through
//! them (and consumes them); Debt Mark can discharge into one. Destroy them to close its exits.
//!
//! The Presence ticks the pearls (bobbing, breaking) and clears every one its Endermite planted
//! when the fight ends — a pearl saved in a crash is swept as a helper (`FX_TAG`).
use std::sync::Mutex;

use mod_api::{ServerHost, Tag};

use crate::common::boss::Ctx;
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound;
use crate::common::fx;
use crate::common::strikes;
use crate::FX_TAG;

/// How high a pearl floats above its ground spot.
pub const PEARL_HEIGHT: f64 = 0.85;

struct Pearl {
    owner: u32,
    at: P,
    prop: Prop,
    hit: u32,
    tick: i32,
}

static PEARLS: Mutex<Vec<Pearl>> = Mutex::new(Vec::new());

fn lock() -> std::sync::MutexGuard<'static, Vec<Pearl>> {
    PEARLS.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Plants a pearl on the ground spot `at` (feet of the ground point).
pub fn plant(cx: &mut Ctx<'_>, at: P) {
    let Some(prop) = Prop::spawn(
        cx.host,
        cx.dimension,
        Body::Item("minecraft:ender_pearl"),
        shape::up(at, PEARL_HEIGHT),
        [0.0, 0.0],
        Pose::sized(0.9),
        Style::glowing(super::PEARL as i32).glide(2),
    ) else {
        return;
    };
    let Tag::Compound(hitbox) = fx::compound(vec![
        ("width", fx::float(0.95)),
        ("height", fx::float(0.95)),
        ("response", Tag::Byte(1)),
        ("Tags", Tag::List(vec![fx::string(FX_TAG)])),
    ]) else {
        prop.remove(cx.host);
        return;
    };
    let Some(hit) = fx::summon_helper(
        cx.host,
        cx.dimension,
        "minecraft:interaction",
        shape::up(at, PEARL_HEIGHT),
        hitbox,
    ) else {
        prop.remove(cx.host);
        return;
    };
    strikes::watch(hit);
    lock().push(Pearl {
        owner: cx.entity.id(),
        at,
        prop,
        hit,
        tick: 0,
    });
    look::draw(
        cx.host,
        cx.level,
        &Look::of(Pt::ReversePortal).spread(0.25, 0.3, 0.25).count(2),
        &shape::ring(shape::up(at, 0.15), 0.55, 10, 0.0),
        Tier::Show,
    );
    sound::play(cx.host, cx.level, "entity.ender_eye.launch", shape::up(at, 0.8), 1.6, 1.4, Tier::Show);
}

/// Removes a pearl's display and hitbox with all the portal-light of a broken gate.
fn destroy(cx: &mut Ctx<'_>, pearl: Pearl) {
    strikes::forget(pearl.hit);
    fx::discard_helper(cx.host, pearl.hit);
    pearl.prop.remove(cx.host);
    let at = shape::up(pearl.at, PEARL_HEIGHT);
    look::puff(
        cx.host,
        cx.level,
        &Look::of(Pt::ReversePortal).spread(0.4, 0.4, 0.4).speed(0.06).count(14),
        at,
        Tier::Show,
    );
    look::puff(
        cx.host,
        cx.level,
        &Look::dust(super::PEARL, 1.6).spread(0.35, 0.35, 0.35).count(8),
        at,
        Tier::Show,
    );
    sound::play(cx.host, cx.level, "entity.item.break", at, 1.8, 1.1, Tier::Show);
    sound::play(cx.host, cx.level, "block.glass.break", at, 1.2, 1.6, Tier::Show);
}

/// One tick of every pearl: a strike shatters it, otherwise it bobs in place.
pub fn tick(cx: &mut Ctx<'_>) {
    let entries = {
        let mut guard = lock();
        std::mem::take(&mut *guard)
    };
    let mut broken = Vec::new();
    let mut keep = Vec::with_capacity(entries.len());
    for mut pearl in entries {
        if strikes::take(pearl.hit) {
            broken.push(pearl);
            continue;
        }
        pearl.tick += 1;
        if pearl.tick % 2 == 0 {
            let bob = ((pearl.tick as f64) * 0.12).sin() * 0.07;
            pearl
                .prop
                .glide(cx.host, shape::up(pearl.at, PEARL_HEIGHT + bob), None);
        }
        if pearl.tick % 15 == 0 {
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::Portal).spread(0.2, 0.25, 0.2).count(1),
                shape::up(pearl.at, PEARL_HEIGHT),
                Tier::Ambient,
            );
        }
        keep.push(pearl);
    }
    lock().extend(keep);
    for pearl in broken {
        destroy(cx, pearl);
    }
}

/// Where the pearls stand right now.
pub fn positions() -> Vec<P> {
    lock().iter().map(|pearl| pearl.at).collect()
}

/// How many pearls stand right now.
pub fn count() -> usize {
    lock().len()
}

/// The pearl nearest to `at` (flat distance), if any.
pub fn nearest(at: P) -> Option<P> {
    lock()
        .iter()
        .min_by(|a, b| {
            shape::flat_distance(a.at, at).total_cmp(&shape::flat_distance(b.at, at))
        })
        .map(|pearl| pearl.at)
}

/// Whether a pearl stands within `radius` (flat) of `at`; if so it is shattered and its spot
/// returned.
pub fn shatter_near(cx: &mut Ctx<'_>, at: P, radius: f64) -> Option<P> {
    let found = {
        let mut guard = lock();
        let index = guard
            .iter()
            .position(|pearl| shape::flat_distance(pearl.at, at) <= radius)?;
        guard.remove(index)
    };
    let spot = found.at;
    destroy(cx, found);
    Some(spot)
}

/// Removes a specific pearl at `at` (when one stands there); true if one was shattered.
pub fn shatter_at(cx: &mut Ctx<'_>, at: P, tolerance: f64) -> bool {
    let found = {
        let mut guard = lock();
        let index = guard
            .iter()
            .position(|pearl| shape::flat_distance(pearl.at, at) <= tolerance);
        match index {
            Some(index) => Some(guard.remove(index)),
            None => None,
        }
    };
    match found {
        Some(pearl) => {
            destroy(cx, pearl);
            true
        }
        None => false,
    }
}

/// Every pearl `owner` planted goes at once (its boss died, left, or the server stopped).
pub fn clear_boss(host: &mut dyn ServerHost, owner: u32) {
    let removed = {
        let mut guard = lock();
        let mut kept = Vec::with_capacity(guard.len());
        let mut gone = Vec::new();
        for pearl in guard.drain(..) {
            if pearl.owner == owner {
                gone.push(pearl);
            } else {
                kept.push(pearl);
            }
        }
        *guard = kept;
        gone
    };
    for pearl in removed {
        strikes::forget(pearl.hit);
        fx::discard_helper(host, pearl.hit);
        pearl.prop.remove(host);
    }
}
