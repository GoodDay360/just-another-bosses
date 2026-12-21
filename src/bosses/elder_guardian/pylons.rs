//! Curse Pylons: the prismarine pylons the Ancient Guardian plants with **Hall Curse**.
//!
//! Each pylon is a glowing prismarine column (`block_display`) with an `interaction` hitbox
//! players can strike (`common::strikes`). One blow shatters it. While any pylon stands the curse
//! holds; when the last one falls the curse lifts. The Presence ticks the pylons (rise, shimmer,
//! break) and clears every one its Elder planted when the fight ends — a pylon saved in a crash
//! is swept as a helper (`FX_TAG`).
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

/// Purple curse-light that outlines every pylon.
pub const CURSE_GLOW: i32 = 0xB060FF;
/// How tall the prismarine column stands.
pub const PYLON_HEIGHT: f64 = 3.0;
/// How wide it is.
pub const PYLON_WIDTH: f64 = 1.1;

struct Pylon {
    owner: u32,
    at: P,
    prop: Prop,
    hit: u32,
    tick: i32,
    raised: bool,
}

static PYLONS: Mutex<Vec<Pylon>> = Mutex::new(Vec::new());

fn lock() -> std::sync::MutexGuard<'static, Vec<Pylon>> {
    PYLONS.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Plants a pylon on the ground spot `at`.
pub fn plant(cx: &mut Ctx<'_>, at: P) {
    let Some(prop) = Prop::spawn(
        cx.host,
        cx.dimension,
        Body::Block("minecraft:prismarine_bricks"),
        at,
        [0.0, 0.0],
        Pose::block([PYLON_WIDTH as f32, 0.05, PYLON_WIDTH as f32]),
        Style::glowing(CURSE_GLOW).glide(2),
    ) else {
        return;
    };
    let Tag::Compound(hitbox) = fx::compound(vec![
        ("width", fx::float(1.3)),
        ("height", fx::float(2.2)),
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
        shape::up(at, 1.25),
        hitbox,
    ) else {
        prop.remove(cx.host);
        return;
    };
    strikes::watch(hit);
    lock().push(Pylon {
        owner: cx.entity.id(),
        at,
        prop,
        hit,
        tick: 0,
        raised: false,
    });
    look::draw(
        cx.host,
        cx.level,
        &Look::of(Pt::ReversePortal).spread(0.25, 0.3, 0.25).count(2),
        &shape::ring(shape::up(at, 0.15), 0.7, 10, 0.0),
        Tier::Show,
    );
    sound::play(cx.host, cx.level, "block.conduit.activate", shape::up(at, 1.0), 1.8, 1.3, Tier::Show);
}

/// Removes a pylon's column and hitbox with a curse-light burst.
fn destroy(cx: &mut Ctx<'_>, pylon: Pylon) {
    strikes::forget(pylon.hit);
    fx::discard_helper(cx.host, pylon.hit);
    pylon.prop.remove(cx.host);
    let at = shape::up(pylon.at, 1.4);
    look::puff(
        cx.host,
        cx.level,
        &Look::of(Pt::ReversePortal).spread(0.5, 0.6, 0.5).speed(0.06).count(16),
        at,
        Tier::Show,
    );
    look::puff(
        cx.host,
        cx.level,
        &Look::dust(0xB060FF, 1.6).spread(0.45, 0.5, 0.45).count(10),
        at,
        Tier::Show,
    );
    look::puff(
        cx.host,
        cx.level,
        &Look::of(Pt::LargeSmoke).spread(0.4, 0.5, 0.4).count(10),
        at,
        Tier::Show,
    );
    sound::play(cx.host, cx.level, "block.glass.break", at, 1.6, 1.4, Tier::Show);
    sound::play(cx.host, cx.level, "block.beacon.deactivate", at, 1.5, 1.4, Tier::Show);
}

/// One tick of every pylon: rise into place, shimmer, and shatter when struck.
pub fn tick(cx: &mut Ctx<'_>) {
    let entries = {
        let mut guard = lock();
        std::mem::take(&mut *guard)
    };
    let mut broken = Vec::new();
    let mut keep = Vec::with_capacity(entries.len());
    for mut pylon in entries {
        if strikes::take(pylon.hit) {
            broken.push(pylon);
            continue;
        }
        pylon.tick += 1;
        if !pylon.raised {
            pylon.raised = true;
            let full = Pose::block([PYLON_WIDTH as f32, PYLON_HEIGHT as f32, PYLON_WIDTH as f32]);
            pylon.prop.pose(cx.host, full, 6, Tier::Show);
        }
        if pylon.tick % 10 == 0 {
            look::puff(
                cx.host,
                cx.level,
                &Look::dust(0xB060FF, 1.2).spread(0.2, 0.5, 0.2).count(1),
                shape::up(pylon.at, 2.6 + ((pylon.tick as f64) * 0.1).sin() * 0.15),
                Tier::Ambient,
            );
        }
        if pylon.tick % 14 == 0 {
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::ReversePortal).spread(0.2, 0.3, 0.2).count(1),
                shape::up(pylon.at, 3.0),
                Tier::Ambient,
            );
        }
        keep.push(pylon);
    }
    lock().extend(keep);
    for pylon in broken {
        destroy(cx, pylon);
    }
}

/// How many pylons `owner` has standing right now.
pub fn count(owner: u32) -> usize {
    lock().iter().filter(|pylon| pylon.owner == owner).count()
}

/// Where `owner`'s pylons stand right now.
pub fn positions(owner: u32) -> Vec<P> {
    lock()
        .iter()
        .filter(|pylon| pylon.owner == owner)
        .map(|pylon| pylon.at)
        .collect()
}

/// Shatters every pylon `owner` has standing (the curse burns out); returns how many fell.
pub fn shatter_all(cx: &mut Ctx<'_>, owner: u32) -> usize {
    let taken = {
        let mut guard = lock();
        let mut kept = Vec::with_capacity(guard.len());
        let mut gone = Vec::new();
        for pylon in guard.drain(..) {
            if pylon.owner == owner {
                gone.push(pylon);
            } else {
                kept.push(pylon);
            }
        }
        *guard = kept;
        gone
    };
    let n = taken.len();
    for pylon in taken {
        destroy(cx, pylon);
    }
    n
}

/// Every pylon `owner` planted goes at once without a burst (its boss died, left or stopped).
pub fn clear_boss(host: &mut dyn ServerHost, owner: u32) {
    let taken = {
        let mut guard = lock();
        let mut kept = Vec::with_capacity(guard.len());
        let mut gone = Vec::new();
        for pylon in guard.drain(..) {
            if pylon.owner == owner {
                gone.push(pylon);
            } else {
                kept.push(pylon);
            }
        }
        *guard = kept;
        gone
    };
    for pylon in taken {
        strikes::forget(pylon.hit);
        fx::discard_helper(host, pylon.hit);
        pylon.prop.remove(host);
    }
}
