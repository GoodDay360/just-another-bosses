//! The Widow's web bridges: three silk anchors around her fight, strands strung between their
//! tops, and the strands as a perch she can climb onto.
//!
//! Anchors are destructible: each has a visible webbed pillar (a block display) and an
//! `interaction` hitbox the players can strike (`common::strikes`). A cut anchor snaps its
//! strands, and if the Widow is perched on a bridge it supports, it drops her. Cut anchors are
//! re-spun by the web after a short while.
//!
//! The web is owned by the Widow's presence for one fight and keyed by her entity id; the
//! state is taken out of the static around every batch of host calls, never held across one.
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

use super::aim::{AIM, LOCKED};

/// Anchors around her.
pub const ANCHORS: usize = 3;
/// How far from her the web is spun when the fight starts.
pub const RING_RADIUS: f64 = 7.5;
/// Height of the anchor's web pillar, and of the strands' tops above its foot.
pub const STRAND_LIFT: f64 = 4.6;
/// Ticks a cut anchor takes to re-spin.
const RESPAWN: i32 = 110;
/// The strike hitbox on each anchor (blocks).
const HITBOX: (f32, f32) = (1.9, 2.6);

pub struct Anchor {
    pub at: P,
    id: Option<u32>,
    prop: Option<Prop>,
    pub alive: bool,
    respawn: i32,
}

/// The Widow perched on the bridge between two anchors.
#[derive(Clone, Copy, Debug)]
pub struct Perch {
    pub support: [usize; 2],
    pub at: P,
    /// One of the supporting anchors has been cut since.
    pub cut: bool,
}

struct Web {
    owner: u32,
    anchors: Vec<Anchor>,
    adds: Vec<(u32, i32)>,
    perch: Option<Perch>,
}

static WEBS: Mutex<Vec<Web>> = Mutex::new(Vec::new());

fn webs() -> std::sync::MutexGuard<'static, Vec<Web>> {
    WEBS.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn take(owner: u32) -> Option<Web> {
    let mut list = webs();
    let index = list.iter().position(|w| w.owner == owner)?;
    Some(list.remove(index))
}

fn put(web: Web) {
    let mut list = webs();
    if let Some(index) = list.iter().position(|w| w.owner == web.owner) {
        list[index] = web;
    } else {
        list.push(web);
    }
}

/// The top of an anchor's web pillar, where its strands meet.
pub fn strand_top(at: P) -> P {
    shape::up(at, STRAND_LIFT + 0.4)
}

/// Points along a strand from `a` to `b` with a little sag in the middle.
pub fn strand_points(a: P, b: P, n: usize) -> Vec<P> {
    (0..=n)
        .map(|i| {
            let t = i as f64 / n.max(1) as f64;
            let mut p = shape::lerp(a, b, t);
            p[1] -= (t * std::f64::consts::PI).sin() * 0.7;
            p
        })
        .collect()
}

fn spawn_anchor(cx: &mut Ctx<'_>, anchor: &mut Anchor) {
    anchor.prop = Prop::spawn(
        cx.host,
        cx.dimension,
        Body::Block("minecraft:cobweb"),
        shape::up(anchor.at, 2.2),
        [0.0, 0.0],
        Pose::block_centred([1.0, (STRAND_LIFT + 0.6) as f32, 1.0]),
        Style::glowing(AIM as i32).glide(2),
    );
    let Tag::Compound(hitbox) = fx::compound(vec![
        ("width", fx::float(HITBOX.0)),
        ("height", fx::float(HITBOX.1)),
        ("response", Tag::Byte(1)),
        ("Tags", Tag::List(vec![fx::string(crate::FX_TAG)])),
    ]) else {
        return;
    };
    anchor.id = fx::summon_helper(cx.host, cx.dimension, "minecraft:interaction", anchor.at, hitbox);
    if let Some(id) = anchor.id {
        strikes::watch(id);
    }
    anchor.alive = true;
    anchor.respawn = 0;
    let top = strand_top(anchor.at);
    look::puff(cx.host, cx.level, &Look::dust(AIM, 1.5).spread(0.3, 1.6, 0.3).count(12), shape::up(anchor.at, 1.6), Tier::Show);
    sound::play(cx.host, cx.level, "block.cobweb.place", top, 2.2, 0.8, Tier::Show);
}

fn break_anchor(cx: &mut Ctx<'_>, anchor: &mut Anchor) {
    if let Some(prop) = anchor.prop.take() {
        prop.remove(cx.host);
    }
    if let Some(id) = anchor.id.take() {
        strikes::forget(id);
        fx::discard_helper(cx.host, id);
    }
    anchor.alive = false;
    anchor.respawn = RESPAWN;
    let at = shape::up(anchor.at, 1.8);
    look::puff(cx.host, cx.level, &Look::dust(AIM, 1.8).spread(0.6, 1.6, 0.6).speed(0.18).count(22), at, Tier::Show);
    look::puff(cx.host, cx.level, &Look::of(Pt::Poof).spread(0.5, 1.4, 0.5).count(8), at, Tier::Show);
    sound::play(cx.host, cx.level, "block.cobweb.break", at, 2.6, 1.05, Tier::Show);
    sound::play(cx.host, cx.level, "item.trident.throw", at, 1.4, 0.6, Tier::Show);
}

/// Spins the web around the Widow if it does not exist yet (new fight, or after a reload).
pub fn ensure(cx: &mut Ctx<'_>) {
    let owner = cx.entity.id();
    if exists(owner) {
        return;
    }
    let Some(center) = cx.position() else { return };
    let center = shape::up(center, 0.0);
    let phase = (owner as f64 * 0.7).sin() * 0.9;
    let mut anchors = Vec::new();
    for i in 0..ANCHORS {
        let a = phase + i as f64 / ANCHORS as f64 * std::f64::consts::TAU;
        let spot = [center[0] + RING_RADIUS * a.cos(), center[1], center[2] + RING_RADIUS * a.sin()];
        let at = cx
            .ground_below([spot[0], spot[1] + 2.0, spot[2]], 4.0, 9.0)
            .filter(|g| (g[1] - center[1]).abs() <= 4.0)
            .unwrap_or(center);
        let mut anchor = Anchor { at, id: None, prop: None, alive: false, respawn: 0 };
        spawn_anchor(cx, &mut anchor);
        anchors.push(anchor);
    }
    put(Web { owner, anchors, adds: Vec::new(), perch: None });
}

/// Whether the web for `owner` exists.
pub fn exists(owner: u32) -> bool {
    webs().iter().any(|w| w.owner == owner)
}

/// Ticks the web for `owner`: strikes break anchors, broken anchors re-spin, adds expire, and
/// the strands between standing anchors are drawn.
pub fn tick(cx: &mut Ctx<'_>, owner: u32, tick: i32) {
    let Some(mut web) = take(owner) else { return };
    let mut cut_now: Vec<usize> = Vec::new();
    for index in 0..web.anchors.len() {
        if web.anchors[index].alive {
            if let Some(id) = web.anchors[index].id
                && strikes::take(id)
            {
                break_anchor(cx, &mut web.anchors[index]);
                cut_now.push(index);
            }
        } else {
            web.anchors[index].respawn -= 1;
            if web.anchors[index].respawn <= 0 {
                spawn_anchor(cx, &mut web.anchors[index]);
            }
        }
    }
    for index in cut_now {
        if let Some(perch) = &mut web.perch
            && perch.support.contains(&index)
        {
            perch.cut = true;
        }
    }
    // Raised spiderlings: their time runs out, or their body does.
    web.adds.retain_mut(|(id, ticks)| {
        *ticks -= 1;
        let alive = *ticks > 0
            && cx
                .host
                .entity(*id)
                .and_then(|e| cx.host.living(e))
                .and_then(|l| l.health(&*cx.host))
                .is_some_and(|h| h > 0.0);
        if !alive {
            if let Some(entity) = cx.host.entity(*id)
                && let Some(at) = entity.position(&*cx.host)
            {
                look::puff(cx.host, cx.level, &Look::of(Pt::Poof).spread(0.3, 0.3, 0.3).count(6), shape::up(at, 0.4), Tier::Ambient);
            }
            fx::discard_helper(cx.host, *id);
        }
        alive
    });
    // The strands between standing anchors.
    let alive: Vec<(usize, P)> = web.anchors.iter().enumerate().filter(|(_, a)| a.alive).map(|(i, a)| (i, strand_top(a.at))).collect();
    if tick % 4 == 0 {
        for i in 0..alive.len() {
            for j in (i + 1)..alive.len() {
                let pts = strand_points(alive[i].1, alive[j].1, 10);
                look::draw(cx.host, cx.level, &Look::dust(AIM, 0.9), &pts, Tier::Ambient);
            }
        }
    }
    if let Some(perch) = web.perch {
        if tick % 2 == 0 {
            for index in perch.support {
                if let Some(top) = web.anchors.get(index).filter(|a| a.alive).map(|a| strand_top(a.at)) {
                    let pts = strand_points(perch.at, top, 8);
                    look::draw(cx.host, cx.level, &Look::dust(LOCKED, 1.4), &pts, Tier::Show);
                    let ring = shape::ring(shape::up(web.anchors[index].at, 0.2), 1.5, 12, tick as f64 * 0.2);
                    look::draw(cx.host, cx.level, &Look::dust(LOCKED, 1.6), &ring, Tier::Danger);
                }
            }
        }
    }
    put(web);
}

/// A snapshot of the web: each anchor's index, foot and whether it stands; the perch; how many
/// adds are tracked.
pub fn snapshot(owner: u32) -> Option<(Vec<(usize, P, bool)>, Option<Perch>, usize)> {
    let list = webs();
    let web = list.iter().find(|w| w.owner == owner)?;
    Some((
        web.anchors.iter().enumerate().map(|(i, a)| (i, a.at, a.alive)).collect(),
        web.perch,
        web.adds.len(),
    ))
}


pub fn set_perch(owner: u32, perch: Option<Perch>) {
    if let Some(web) = webs().iter_mut().find(|w| w.owner == owner) {
        web.perch = perch;
    }
}

pub fn perch_cut(owner: u32) -> bool {
    webs()
        .iter()
        .find(|w| w.owner == owner)
        .and_then(|w| w.perch)
        .is_some_and(|p| p.cut)
}

pub fn push_add(owner: u32, id: u32, ticks: i32) {
    if let Some(web) = webs().iter_mut().find(|w| w.owner == owner) {
        web.adds.push((id, ticks));
    }
}

/// Removes every anchor, hitbox and add of `owner`'s web (the fight ended).
pub fn remove(owner: u32, host: &mut dyn ServerHost) {
    let Some(mut web) = take(owner) else { return };
    for anchor in &mut web.anchors {
        if let Some(prop) = anchor.prop.take() {
            prop.remove(host);
        }
        if let Some(id) = anchor.id.take() {
            strikes::forget(id);
            fx::discard_helper(host, id);
        }
    }
    for (id, _) in web.adds.drain(..) {
        fx::discard_helper(host, id);
    }
}
