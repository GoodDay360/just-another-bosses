//! Clockwork Storm: the Copper Timekeeper's signature. The fight runs on a bell's beat.
//!
//! Every beat the bell tolls and lightning strikes the ground at every mark: the Timekeeper
//! marks each fighter's spot half a beat ahead (a closing circle), so moving off the beat
//! dodges it. **Rods conduct**: its Rod Grid plants copper lightning rods in the arena, each
//! a strike hitbox a player can break; every standing rod carries its own lightning mark on
//! every beat, so the grid turns the floor against you — break the rods to pull its teeth.
//! **Bell Toll** hastens the next beats: three quick strokes and the storm answers at twice
//! the tempo for a few beats.
//!
//! The state is per boss entity id, one entry for the fight, taken out of the lock around
//! host calls, and removed in the presence's `clean_up`.
use std::sync::Mutex;

use mod_api::{ServerHost, Tag};

use crate::common::boss::Ctx;
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound;
use crate::common::cine::stage::{self, Shockwave};
use crate::common::damage::Kind;
use crate::common::fx;
use crate::common::strikes;

use super::aim::{self, LOCKED, PALETTE};

/// The strike hitbox on a rod (blocks).
const HITBOX: (f32, f32) = (1.1, 1.9);

struct Rod {
    at: P,
    prop: Option<crate::common::cine::prop::Prop>,
    hitbox: Option<u32>,
    left: i32,
}

struct Mark {
    at: P,
    radius: f64,
    left: i32,
    total: i32,
}

struct StormState {
    owner: u32,
    /// Ticks until the next toll.
    toll_in: i32,
    /// Whether this beat's marks have been placed.
    marked: bool,
    /// Beats that come at half interval (set by Bell Toll).
    quick: u8,
    rods: Vec<Rod>,
    marks: Vec<Mark>,
}

static STORMS: Mutex<Vec<StormState>> = Mutex::new(Vec::new());

fn storms() -> std::sync::MutexGuard<'static, Vec<StormState>> {
    STORMS.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn beat_ticks() -> i32 {
    (aim::value("storm.beat_seconds", 2.0, 0.5, 8.0) * 20.0).round().max(12.0) as i32
}

pub fn beat_radius() -> f64 {
    aim::value("storm.beat_radius", 2.2, 1.0, 5.0)
}

pub fn beat_damage() -> f32 {
    aim::value("storm.beat_damage", 5.0, 0.0, 1000.0) as f32
}

fn rod_ticks() -> i32 {
    (aim::value("storm.rod_seconds", 10.0, 2.0, 60.0) * 20.0).round() as i32
}

fn rod_radius() -> f64 {
    aim::value("storm.rod_radius", 2.4, 1.0, 5.0)
}

/// Registers the fight if it is not registered yet.
pub fn ensure(owner: u32) {
    let mut list = storms();
    if !list.iter().any(|s| s.owner == owner) {
        list.push(StormState {
            owner,
            toll_in: beat_ticks(),
            marked: false,
            quick: 0,
            rods: Vec::new(),
            marks: Vec::new(),
        });
    }
}

/// How many standing rods there are (for the kit's pack limit).
pub fn rod_count(owner: u32) -> usize {
    storms().iter().find(|s| s.owner == owner).map_or(0, |s| s.rods.iter().filter(|r| r.hitbox.is_some()).count())
}

/// Hastens the next `n` beats to half interval (Bell Toll).
pub fn hasten(owner: u32, n: u8) {
    if let Some(s) = storms().iter_mut().find(|s| s.owner == owner) {
        s.quick = s.quick.saturating_add(n);
    }
}

/// Plants a rod at `at`, watched for strikes; returns nothing (the state owns it).
pub fn plant_rod(cx: &mut Ctx<'_>, owner: u32, at: P) -> bool {
    let mut list = storms();
    let Some(s) = list.iter_mut().find(|s| s.owner == owner) else {
        return false;
    };
    if s.rods.iter().filter(|r| r.hitbox.is_some()).count() >= 8 {
        return false;
    }
    let prop = crate::common::cine::prop::Prop::spawn(
        cx.host,
        cx.dimension,
        crate::common::cine::prop::Body::Block("minecraft:lightning_rod"),
        shape::up(at, 0.5),
        [0.0, 0.0],
        crate::common::cine::prop::Pose::block_centred([0.5, 1.6, 0.5]),
        crate::common::cine::prop::Style::glowing(LOCKED as i32).glide(2),
    );
    let Tag::Compound(nbt) = fx::compound(vec![
        ("width", fx::float(HITBOX.0)),
        ("height", fx::float(HITBOX.1)),
        ("response", Tag::Byte(1)),
        ("Tags", Tag::List(vec![fx::string(crate::FX_TAG)])),
    ]) else {
        return false;
    };
    let hitbox = fx::summon_helper(cx.host, cx.dimension, "minecraft:interaction", at, nbt);
    if let Some(id) = hitbox {
        strikes::watch(id);
    }
    s.rods.push(Rod {
        at,
        prop,
        hitbox,
        left: rod_ticks().max(20),
    });
    true
}

/// Breaks `n` rods at once? No: breaks one rod nearest `at` (unused helper kept simple).
pub fn rod_positions(owner: u32) -> Vec<P> {
    storms()
        .iter()
        .find(|s| s.owner == owner)
        .map(|s| s.rods.iter().filter(|r| r.hitbox.is_some()).map(|r| r.at).collect())
        .unwrap_or_default()
}

/// One tick of the storm for `owner`: rod strikes/expiry, the bell's marks, and the toll.
pub fn tick(cx: &mut Ctx<'_>, owner: u32, tick: i32) {
    let Some(mut state) = take(owner) else { return };
    // Rods: broken by a player strike, or expired.
    for index in 0..state.rods.len() {
        let rod = &mut state.rods[index];
        let broken = rod.hitbox.is_some_and(|id| strikes::take(id));
        if broken {
            if let Some(prop) = rod.prop.take() {
                prop.remove(cx.host);
            }
            if let Some(id) = rod.hitbox.take() {
                strikes::forget(id);
                fx::discard_helper(cx.host, id);
            }
            let at = shape::up(rod.at, 0.8);
            look::puff(cx.host, cx.level, &Look::dust(AIM, 1.5).spread(0.4, 0.7, 0.4).count(12), at, Tier::Show);
            look::puff(cx.host, cx.level, &Look::of(Pt::Poof).spread(0.3, 0.5, 0.3).count(8), at, Tier::Show);
            sound::play(cx.host, cx.level, "block.copper_grate.break", at, 2.6, 0.9, Tier::Danger);
            sound::play(cx.host, cx.level, "block.copper_bulb.break", at, 2.2, 0.8, Tier::Show);
            rod.left = 0;
            rod.at = rod.at;
            continue;
        }
        if rod.hitbox.is_none() {
            continue;
        }
        rod.left -= 1;
        if rod.left <= 0 {
            if let Some(prop) = rod.prop.take() {
                prop.remove(cx.host);
            }
            if let Some(id) = rod.hitbox.take() {
                strikes::forget(id);
                fx::discard_helper(cx.host, id);
            }
            look::puff(cx.host, cx.level, &Look::of(Pt::Poof).spread(0.3, 0.6, 0.3).count(8), shape::up(rod.at, 0.8), Tier::Show);
        }
    }
    state.rods.retain(|r| r.hitbox.is_some());
    // The half-beat: mark each fighter's spot and each standing rod.
    if !state.marked && state.toll_in <= beat_ticks() / 2 {
        state.marked = true;
        if let Some(boss_at) = cx.position() {
            let mut marks = Vec::new();
            for (entity, at) in aim::near(cx, boss_at, 24.0) {
                if !cx.hits(entity) {
                    continue;
                }
                let left = state.toll_in.max(1);
                marks.push(Mark {
                    at: aim::ground(cx, at),
                    radius: beat_radius(),
                    left,
                    total: left,
                });
            }
            // Rods conduct: each standing rod carries its own mark on the same beat.
            for rod in &state.rods {
                if rod.hitbox.is_some() {
                    let left = state.toll_in.max(1);
                    marks.push(Mark {
                        at: aim::ground(cx, rod.at),
                        radius: rod_radius(),
                        left,
                        total: left,
                    });
                }
            }
            state.marks = marks;
            if !state.marks.is_empty() {
                sound::play(cx.host, cx.level, "block.bell.resonate", shape::up(aim::ground(cx, boss_at), 1.2), 2.0, 0.8, Tier::Danger);
            }
        }
    }
    // Draw the closing rings.
    for m in &state.marks {
        let pts = aim::circle_points(m.at, m.radius, m.left, m.total);
        PALETTE.draw(cx, &pts, m.left);
        if tick % 3 == 0 {
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::ElectricSpark).spread(0.3, 0.1, 0.3).count(1),
                shape::up(m.at, 0.2),
                Tier::Ambient,
            );
        }
    }
    state.toll_in -= 1;
    if state.toll_in <= 0 {
        // The bell tolls: every mark is struck.
        let marks = std::mem::take(&mut state.marks);
        if !marks.is_empty() {
            if let Some(boss_at) = cx.position() {
                sound::play(cx.host, cx.level, "block.bell.use", shape::up(aim::ground(cx, boss_at), 1.5), 4.0, 0.7, Tier::Danger);
                sound::play(cx.host, cx.level, "entity.lightning_bolt.thunder", shape::up(aim::ground(cx, boss_at), 1.5), 2.5, 0.6, Tier::Danger);
            }
            for m in &marks {
                let at = m.at;
                let radius = m.radius;
                let ground = aim::ground(cx, at);
                let strike_pos = shape::up(ground, 0.0);
                let _ = cx.level.strike_lightning(cx.host, strike_pos, true);
                let blow = Blow::new(beat_damage(), Kind::Soul).push(0.4, 0.2);
                for (entity, _) in aim::near(cx, ground, radius) {
                    crate::common::strike::land(cx, entity, ground, blow, None);
                }
                look::puff(cx.host, cx.level, &Look::of(Pt::ElectricSpark).spread(0.6, 0.4, 0.6).count(10), shape::up(ground, 0.4), Tier::Show);
                stage::play(cx.host, cx.dimension, Shockwave::new(ground, radius + 0.8, 5, Look::of(Pt::ElectricSpark).count(1)));
                sound::play(cx.host, cx.level, "entity.lightning_bolt.impact", shape::up(ground, 0.4), 2.6, 0.8, Tier::Danger);
            }
        }
        state.marked = false;
        let base = beat_ticks();
        state.toll_in = if state.quick > 0 {
            state.quick -= 1;
            (base / 2).max(10)
        } else {
            base
        };
    }
    put(state);
}

fn take(owner: u32) -> Option<StormState> {
    let mut list = storms();
    let index = list.iter().position(|s| s.owner == owner)?;
    Some(list.remove(index))
}

fn put(state: StormState) {
    let mut list = storms();
    if let Some(index) = list.iter().position(|s| s.owner == state.owner) {
        list[index] = state;
    } else {
        list.push(state);
    }
}

/// The fight ended: removes the rods and their strike watchers.
pub fn remove(owner: u32, host: &mut dyn ServerHost) {
    let Some(state) = take(owner) else { return };
    for mut rod in state.rods {
        if let Some(prop) = rod.prop.take() {
            prop.remove(host);
        }
        if let Some(id) = rod.hitbox.take() {
            strikes::forget(id);
            fx::discard_helper(host, id);
        }
    }
}

// Re-exported for the kit modules that hit the storm directly.
pub use crate::common::strike::{self, Blow};
