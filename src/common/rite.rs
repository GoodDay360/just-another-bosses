//! The summoned variants' rite: a boss's altar (`common::altar`), woken by an offering dropped
//! in its middle or a keystone placed there last, and a short cinematic that assembles the boss
//! out of display entities and calls it forth.
//!
//! Each boss declares a [`RiteSpec`] beside its code. The mod's registry hands the whole list
//! to [`on_item`] when an item enters a level and to [`tick`] once per server tick. The altar is
//! read exactly as the `/boss` page draws it: the eight side cells are blocks at one level and
//! the middle cell holds the dropped offering. The offering count is read from the boss's
//! `[rite]` section, so it is tunable like the rest of the fight.
//!
//! Displays go through `fx::summon_helper`, so a crash or a quit cannot leave them in the world;
//! [`forget`] removes them when the server stops.
use std::sync::Mutex;

use mod_api::{Compound, EntityRef, ServerHost, Tag};

use crate::common::altar::{self, Altar, Keystone};
use crate::common::config;
use crate::common::fx;
use crate::common::kit::RiteShow;
use crate::common::rng::Rng;

/// One boss's rite.
pub struct RiteSpec {
    /// Its config file name (`piglin_brute`), for the `[rite]` offering count.
    pub name: &'static str,
    /// The entity kind summoned.
    pub kind: &'static str,
    /// The marker tag that makes the summoned entity a boss.
    pub marker: &'static str,
    /// Its altar and what wakes it (an offering's count can be retuned in `[rite]`).
    pub altar: &'static Altar,
    /// The vanilla item the ritual's display entities show.
    pub icon: &'static str,
    /// Their glow colour (0xRRGGBB).
    pub glow: i32,
    /// The sound the ritual opens with.
    pub sound: &'static str,
    /// The boss's own rite cinematic (centre of the altar). None keeps the shared one.
    pub show: Option<fn([f64; 3]) -> Box<dyn RiteShow>>,
}

/// A dropped offering being watched while it falls or rests.
struct Drop {
    entity: u32,
    dimension: String,
    ticks: i32,
}

static DROPS: Mutex<Vec<Drop>> = Mutex::new(Vec::new());

/// How long a dropped offering is watched (30 s).
const WATCH_TICKS: i32 = 600;
/// How many dropped offerings are watched at once, so a stream of matching items (a farm, a
/// dropped stack after a death) cannot turn the per-tick scan into thousands of host calls.
const MAX_DROPS: usize = 48;
/// How many rites may be running at once.
const MAX_RITUALS: usize = 12;

/// The ritual's length, and its display pieces.
const RITUAL_TICKS: i32 = 110;
const PIECES: usize = 16;

struct Ritual {
    dimension: String,
    at: [i32; 3],
    rite: usize,
    tick: i32,
    pieces: Vec<u32>,
    /// The boss's own rite show, when its spec has one.
    show: Option<Box<dyn RiteShow>>,
}

static RITUALS: Mutex<Vec<Ritual>> = Mutex::new(Vec::new());

fn drops() -> std::sync::MutexGuard<'static, Vec<Drop>> {
    DROPS.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// An item joined a level: watch it if it is some rite's offering.
pub fn on_item(host: &mut dyn ServerHost, id: u32, dimension: &str, rites: &'static [RiteSpec]) {
    let Some(entity) = host.entity(id) else {
        return;
    };
    let Some(item) = host.item_entity(entity) else {
        return;
    };
    let Some(stack) = item.stack(&*host) else {
        return;
    };
    let offering = stack.item().id(&*host).as_str().to_owned();
    if !rites.iter().any(|rite| rite.altar.offering().is_some_and(|(item, _)| item == offering)) {
        return;
    }
    let mut drops = drops();
    if drops.len() >= MAX_DROPS || drops.iter().any(|drop| drop.entity == id) {
        return;
    }
    drops.push(Drop {
        entity: id,
        dimension: dimension.to_owned(),
        ticks: WATCH_TICKS,
    });
}

/// One server tick: offerings find their altars, and running rites advance.
pub fn tick(host: &mut dyn ServerHost, rites: &'static [RiteSpec]) {
    tick_rituals(host, rites);
    let watching = {
        let mut drops = drops();
        std::mem::take(&mut *drops)
    };
    let mut keep = Vec::new();
    for mut drop in watching {
        drop.ticks -= 1;
        if drop.ticks <= 0 {
            continue;
        }
        // Every other tick is plenty for a resting item and halves the scan's host calls.
        if drop.ticks % 2 == 0 {
            keep.push(drop);
            continue;
        }
        let Some(entity) = host.entity(drop.entity) else {
            continue;
        };
        let Some(at) = entity.position(&*host) else {
            continue;
        };
        let pos = [
            at[0].floor() as i32,
            at[1].floor() as i32,
            at[2].floor() as i32,
        ];
        let Some(level) = host.level(&drop.dimension) else {
            continue;
        };
        let Some(stack) = host
            .item_entity(entity)
            .and_then(|item| item.stack(&*host))
        else {
            continue;
        };
        let offering = stack.item().id(&*host).as_str().to_owned();
        let mut started = false;
        for (index, rite) in rites.iter().enumerate() {
            let Some((item, count)) = rite.altar.offering() else {
                continue;
            };
            if item != offering {
                continue;
            }
            let Some(turn) = rite.altar.found(&*host, level, pos) else {
                continue;
            };
            let need = config::current(rite.name).count("rite.offerings", count as usize, 1, 256) as u32;
            let (have, items) = altar::offering_at(host, level, pos, &offering, need);
            if have < need {
                continue;
            }
            if RITUALS
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .len()
                >= MAX_RITUALS
            {
                continue;
            }
            rite.altar.consume(host, level, pos, turn);
            start(host, &drop.dimension, pos, index, rites, items);
            started = true;
            break;
        }
        if !started {
            keep.push(drop);
        }
    }
    drops().extend(keep);
}

/// A keystone was placed: if it completes one of `rites`' altars, the rite begins. True when
/// it was taken.
pub fn on_keystone(host: &mut dyn ServerHost, keystone: &Keystone, rites: &'static [RiteSpec]) -> bool {
    if RITUALS.lock().unwrap_or_else(|p| p.into_inner()).len() >= MAX_RITUALS {
        return false;
    }
    let Some(level) = host.level(&keystone.dimension) else {
        return false;
    };
    for (index, rite) in rites.iter().enumerate() {
        if rite.altar.keystone() != Some(keystone.block.as_str()) {
            continue;
        }
        let Some(turn) = rite.altar.found(&*host, level, keystone.at) else { continue };
        rite.altar.consume(host, level, keystone.at, turn);
        start(host, &keystone.dimension, keystone.at, index, rites, Vec::new());
        return true;
    }
    false
}

/// Whether `block` is the keystone of one of `rites`' altars.
pub fn is_keystone(block: &str, rites: &[RiteSpec]) -> bool {
    rites.iter().any(|rite| rite.altar.keystone() == Some(block))
}

/// Takes the altar, the offering, and begins the ritual.
fn start(
    host: &mut dyn ServerHost,
    dimension: &str,
    at: [i32; 3],
    index: usize,
    rites: &'static [RiteSpec],
    items: Vec<EntityRef>,
) {
    let rite = &rites[index];
    for entity in items {
        entity.discard(host);
    }
    let center = [
        f64::from(at[0]) + 0.5,
        f64::from(at[1]) + 0.5,
        f64::from(at[2]) + 0.5,
    ];
    let ground = [center[0], f64::from(at[1]) + 0.05, center[2]];
    let circle_style = crate::common::magic::style(rite.name);
    if let Some(make) = rite.show {
        let show = make(center);
        let length = show.length().max(1);
        crate::common::cine::stage::play(
            host,
            dimension,
            crate::common::magic::MagicCircle::new(ground, circle_style, length).with_sound().sized(crate::common::magic::radius(rite.name)),
        );
        crate::common::cine::stage::play(
            host,
            dimension,
            crate::common::magic::Sigil::new(ground, circle_style, length, crate::common::magic::radius(rite.name)),
        );
        RITUALS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .push(Ritual {
                dimension: dimension.to_owned(),
                at,
                rite: index,
                tick: 0,
                pieces: Vec::new(),
                show: Some(show),
            });
        return;
    }
    crate::common::cine::stage::play(
        host,
        dimension,
        crate::common::magic::MagicCircle::new(ground, circle_style, RITUAL_TICKS).with_sound().sized(crate::common::magic::radius(rite.name)),
    );
    crate::common::cine::stage::play(
        host,
        dimension,
        crate::common::magic::Sigil::new(ground, circle_style, RITUAL_TICKS, crate::common::magic::radius(rite.name)),
    );
    let mut pieces = Vec::new();
    for piece in 0..PIECES {
        let here = start_at(center, piece);
        let nbt = fx::item_display(rite.icon, 1.1, rite.glow, 4);
        if let Some(id) =
            fx::summon_helper(host, dimension, "minecraft:item_display", here, nbt)
        {
            pieces.push(id);
        }
    }
    if let Some(level) = host.level(dimension) {
        fx::sound(host, level, rite.sound, center, 5.0, 0.6);
        if let Some(particles) = fx::particles() {
            fx::burst(host, level, particles.large_smoke, center, [1.6; 3], 0.08, 50);
            fx::burst(host, level, particles.soul, center, [1.2; 3], 0.06, 40);
        }
    }
    RITUALS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .push(Ritual {
            dimension: dimension.to_owned(),
            at,
            rite: index,
            tick: 0,
            pieces,
            show: None,
        });
}

/// A fresh RNG for a rite show.
static SHOW_SEED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0x51E0_4A17);

fn show_rng() -> Rng {
    Rng::new(SHOW_SEED.fetch_add(0x9E37_79B9, std::sync::atomic::Ordering::Relaxed))
}

/// Advances a boss's own rite show ([`common::kit::RiteShow`]) by one tick. While it runs,
/// returns true. When it reaches its length, `summon` brings the boss, its finale plays and its
/// helpers are removed. If the level is gone, the show is cleaned up and it returns false.
pub fn advance_show(
    show: &mut Box<dyn RiteShow>,
    host: &mut dyn ServerHost,
    dimension: &str,
    _at: [i32; 3],
    tick: &mut i32,
    summon: impl FnOnce(&mut dyn ServerHost) -> Option<u32>,
) -> bool {
    let Some(level) = host.level(dimension) else {
        show.clean_up(host);
        return false;
    };
    let mut rng = show_rng();
    if *tick < show.length() {
        show.tick(host, level, dimension, *tick, &mut rng);
        *tick += 1;
        return true;
    }
    let boss = summon(host);
    show.finale(host, level, dimension, boss, &mut rng);
    show.clean_up(host);
    false
}

/// One source point of the ritual's display ring.
fn start_at(center: [f64; 3], piece: usize) -> [f64; 3] {
    let angle = piece as f64 / PIECES as f64 * std::f64::consts::TAU + 0.5;
    let radius = 3.2 + (piece % 4) as f64 * 0.35;
    [
        center[0] + angle.cos() * radius,
        center[1] - 1.0 + (piece % 5) as f64 * 0.5,
        center[2] + angle.sin() * radius,
    ]
}

/// Where a display piece belongs in the assembled body.
fn body_at(center: [f64; 3], piece: usize) -> [f64; 3] {
    const BODY: [[f64; 3]; 6] = [
        [0.0, 3.4, 0.0],
        [0.0, 2.2, 0.0],
        [-1.0, 2.2, 0.0],
        [1.0, 2.2, 0.0],
        [-0.5, 0.9, 0.0],
        [0.5, 0.9, 0.0],
    ];
    let at = BODY[piece % BODY.len()];
    [
        center[0] + at[0],
        center[1] + at[1],
        center[2] + at[2],
    ]
}

fn tick_rituals(host: &mut dyn ServerHost, rites: &'static [RiteSpec]) {
    let running = {
        let mut rituals = RITUALS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        std::mem::take(&mut *rituals)
    };
    if running.is_empty() {
        return;
    }
    let mut keep = Vec::new();
    for mut ritual in running {
        let Some(rite) = rites.get(ritual.rite) else {
            for id in ritual.pieces.drain(..) {
                fx::discard_helper(host, id);
            }
            continue;
        };
        if let Some(mut show) = ritual.show.take() {
            let mut tick = ritual.tick;
            let at = ritual.at;
            let kind = rite.kind;
            let nbt = summon_nbt(rite);
            let dimension = ritual.dimension.clone();
            let running = advance_show(&mut show, host, &dimension, at, &mut tick, |host| {
                let feet = [f64::from(at[0]) + 0.5, f64::from(at[1]) + 1.0, f64::from(at[2]) + 0.5];
                crate::common::magic::cast_sound(host, &dimension, feet);
                host.summon(&dimension, kind, feet, nbt)
            });
            if running {
                ritual.tick = tick;
                ritual.show = Some(show);
                keep.push(ritual);
            }
            continue;
        }
        ritual.tick += 1;
        let center = [
            f64::from(ritual.at[0]) + 0.5,
            f64::from(ritual.at[1]) + 0.5,
            f64::from(ritual.at[2]) + 0.5,
        ];
        let p = (ritual.tick as f64 / RITUAL_TICKS as f64).min(1.0);
        let pull = p * p;
        for (piece, id) in ritual.pieces.iter().enumerate() {
            let start = start_at(center, piece);
            let target = body_at(center, piece);
            let wobble = (1.0 - pull) * 0.5;
            let angle = piece as f64 / PIECES as f64 * std::f64::consts::TAU
                + ritual.tick as f64 * 0.24;
            let at = [
                start[0] + (target[0] - start[0]) * pull + angle.cos() * wobble,
                start[1] + (target[1] - start[1]) * pull,
                start[2] + (target[2] - start[2]) * pull + angle.sin() * wobble,
            ];
            if let Some(display) = host.entity(*id) {
                display.teleport_to(
                    host,
                    at,
                    Some([ritual.tick as f32 * 22.0 + piece as f32 * 31.0, 0.0]),
                );
            }
        }
        if let Some(level) = host.level(&ritual.dimension) {
            if let Some(particles) = fx::particles() {
                if ritual.tick % 3 == 0 {
                    fx::burst(
                        host,
                        level,
                        particles.soul,
                        center,
                        [1.6, 1.2, 1.6],
                        0.03,
                        5,
                    );
                }
                if ritual.tick % 10 == 0 {
                    let ring = fx::ring(
                        [center[0], center[1] + 0.2, center[2]],
                        3.5 * (1.0 - pull * 0.7),
                        12,
                        ritual.tick as f64 * 0.2,
                    );
                    fx::points(host, level, particles.sculk_soul, &ring);
                }
                if ritual.tick % 20 == 0 && ritual.tick < RITUAL_TICKS - 10 {
                    let top = [center[0], center[1] + 16.0, center[2]];
                    let bottom = [center[0], center[1] + 0.3, center[2]];
                    let column = fx::line(top, bottom, 28);
                    fx::points(host, level, particles.electric_spark, &column);
                    fx::burst(
                        host,
                        level,
                        particles.large_smoke,
                        bottom,
                        [0.8; 3],
                        0.05,
                        20,
                    );
                    fx::sound(
                        host,
                        level,
                        "minecraft:entity.lightning_bolt.thunder",
                        center,
                        4.0,
                        0.7,
                    );
                }
            }
        }
        if ritual.tick >= RITUAL_TICKS {
            let feet = [center[0], f64::from(ritual.at[1]) + 1.0, center[2]];
            crate::common::magic::cast_sound(host, &ritual.dimension, feet);
            let _ = host.summon(&ritual.dimension, rite.kind, feet, summon_nbt(rite));
            for id in ritual.pieces.drain(..) {
                fx::discard_helper(host, id);
            }
            if let Some(level) = host.level(&ritual.dimension) {
                fx::sound(host, level, rite.sound, center, 5.0, 0.5);
                if let Some(particles) = fx::particles() {
                    fx::burst(
                        host,
                        level,
                        particles.large_smoke,
                        center,
                        [2.2; 3],
                        0.1,
                        80,
                    );
                    fx::burst(host, level, particles.soul, center, [1.8; 3], 0.1, 50);
                    fx::burst(
                        host,
                        level,
                        particles.explosion,
                        center,
                        [1.0; 3],
                        0.0,
                        3,
                    );
                }
            }
            continue;
        }
        keep.push(ritual);
    }
    RITUALS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .extend(keep);
}

/// The summoned boss: persistent, marked as its rite's, and its gear can never drop.
fn summon_nbt(rite: &RiteSpec) -> Compound {
    let Tag::Compound(nbt) = fx::compound(vec![
        ("PersistenceRequired", Tag::Byte(1)),
        ("Tags", Tag::List(vec![fx::string(rite.marker)])),
        ("ArmorDropChances", fx::floats(&[0.0; 4])),
        ("HandDropChances", fx::floats(&[0.0; 2])),
    ]) else {
        unreachable!()
    };
    nbt
}

/// The server is stopping: forget watched offerings and remove every ritual's displays.
pub fn forget(host: &mut dyn ServerHost) {
    drops().clear();
    let running = {
        let mut rituals = RITUALS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        std::mem::take(&mut *rituals)
    };
    for mut ritual in running {
        for id in ritual.pieces.drain(..) {
            fx::discard_helper(host, id);
        }
        if let Some(mut show) = ritual.show.take() {
            show.clean_up(host);
        }
    }
}
