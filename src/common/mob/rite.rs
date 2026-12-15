//! the common::mob brain's rites: eight themed blocks around a dropped offering call the boss, whatever
//! its natural promotion chance. The compendium's `/boss` page shows the same grid and offering.
use std::sync::Mutex;

use mod_api::{EntityRef, Host, LevelRef, ServerHost, Tag};

use crate::common::fx;
use crate::common::kit::RiteShow;
use crate::common::rng::Rng;

static SEED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0xA17A2);

fn rng() -> Rng {
    Rng::new(SEED.fetch_add(0x9E37_79B9, std::sync::atomic::Ordering::Relaxed))
}

use super::profile::{Profile, RiteDef};

/// How long a dropped offering keeps looking for its altar, in ticks.
const OFFERING_LIFETIME: i32 = 600;
/// How long the arrival plays before the boss tears in.
const RITUAL_TICKS: i32 = 80;
/// The ring of pieces the arrival builds from.
const PIECES: usize = 12;
/// The most dropped offerings watched at once: a player emptying a stack as loose items
/// cannot make every tick scan an unbounded list.
const MAX_OFFERINGS: usize = 32;
/// How often an offering's altar is checked, in ticks.
const CHECK_EVERY: i32 = 5;
/// The most arrivals playing at once; further completed altars keep their offering waiting.
const MAX_RITUALS: usize = 4;
/// The most item entities scanned in a matched altar's center.
const MAX_OFFERING_SCAN: usize = 32;

struct Offering {
    entity: u32,
    dimension: String,
    ticks: i32,
    /// The offering item, so only profiles that share it are checked.
    offering: &'static str,
}

static OFFERINGS: Mutex<Vec<Offering>> = Mutex::new(Vec::new());

struct Ritual {
    dimension: String,
    at: [i32; 3],
    profile: &'static Profile,
    tick: i32,
    pieces: Vec<u32>,
    /// The boss's own summoning show (`common::kit::RiteShow`), when its kit has one.
    show: Option<Box<dyn RiteShow>>,
}

static RITUALS: Mutex<Vec<Ritual>> = Mutex::new(Vec::new());

/// Watches a dropped item that could be a the `common::mob` brain offering.
pub fn on_item(host: &mut dyn ServerHost, entity: EntityRef, dimension: &str) {
    let Some(item) = host.item_entity(entity) else {
        return;
    };
    let Some(stack) = item.stack(&*host) else {
        return;
    };
    let id = stack.item().id(&*host);
    let Some(offering) = crate::bosses::mobs::PROFILES
        .iter()
        .filter_map(|profile| profile.rite.as_ref())
        .find(|rite| rite.offering == id)
        .map(|rite| rite.offering)
    else {
        return;
    };
    let mut offerings = OFFERINGS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if offerings.len() >= MAX_OFFERINGS
        || offerings.iter().any(|other| other.entity == entity.id())
    {
        return;
    }
    offerings.push(Offering {
        entity: entity.id(),
        dimension: dimension.to_owned(),
        ticks: OFFERING_LIFETIME,
        offering,
    });
}

fn active_rituals() -> usize {
    RITUALS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .len()
}

/// Ticks the offerings and the arrivals. Called once per server tick.
pub fn tick(host: &mut dyn ServerHost) {
    let offerings = {
        let mut offerings = OFFERINGS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        std::mem::take(&mut *offerings)
    };
    let mut keep = Vec::new();
    for mut offering in offerings {
        offering.ticks -= 1;
        if offering.ticks <= 0 {
            continue;
        }
        if offering.ticks % CHECK_EVERY != 0 {
            keep.push(offering);
            continue;
        }
        if active_rituals() >= MAX_RITUALS {
            keep.push(offering);
            continue;
        }
        let Some(entity) = host.entity(offering.entity) else {
            continue;
        };
        let Some(pos) = entity.position(&*host) else {
            continue;
        };
        let at = [
            pos[0].floor() as i32,
            pos[1].floor() as i32,
            pos[2].floor() as i32,
        ];
        let Some(level) = host.level(&offering.dimension) else {
            continue;
        };
        let mut began = false;
        for profile in crate::bosses::mobs::PROFILES {
            let Some(rite) = profile.rite else {
                continue;
            };
            if rite.offering != offering.offering {
                continue;
            }
            if !altar_at(&*host, level, at, rite) {
                continue;
            }
            let (count, items) = offerings_at(host, level, at, rite.offering, rite.count);
            if count < rite.count {
                continue;
            }
            consume_altar(host, &offering.dimension, at, rite.block);
            for item in items {
                item.discard(host);
            }
            start(host, &offering.dimension, at, profile);
            began = true;
            break;
        }
        if !began {
            keep.push(offering);
        }
    }
    OFFERINGS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .extend(keep);
    tick_rituals(host);
}

/// The eight blocks of the rite are around `at`; the center is left for the offering.
fn altar_at(host: &dyn Host, level: LevelRef, at: [i32; 3], rite: RiteDef) -> bool {
    for dz in -1..=1 {
        for dx in -1..=1 {
            if dx == 0 && dz == 0 {
                continue;
            }
            let Some(block) = level.block(host, [at[0] + dx, at[1], at[2] + dz]) else {
                return false;
            };
            if block.id(host) != rite.block {
                return false;
            }
        }
    }
    true
}

/// The offering items resting in the center, and how many they hold together.
fn offerings_at(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [i32; 3],
    offering: &str,
    needed: u32,
) -> (u32, Vec<EntityRef>) {
    let min = [
        f64::from(at[0]) - 0.5,
        f64::from(at[1]) - 0.5,
        f64::from(at[2]) - 0.5,
    ];
    let max = [
        f64::from(at[0]) + 1.5,
        f64::from(at[1]) + 1.5,
        f64::from(at[2]) + 1.5,
    ];
    let mut total = 0;
    let mut items = Vec::new();
    for (scanned, entity) in level
        .entities_in(&*host, min, max)
        .unwrap_or_default()
        .into_iter()
        .enumerate()
    {
        if scanned >= MAX_OFFERING_SCAN {
            break;
        }
        let Some(item) = host.item_entity(entity) else {
            continue;
        };
        let Some(stack) = item.stack(&*host) else {
            continue;
        };
        if stack.item().id(&*host) == offering {
            total += stack.count();
            items.push(entity);
            if total >= needed {
                break;
            }
        }
    }
    (total, items)
}

/// Take the eight altar blocks that are still part of the rite.
fn consume_altar(host: &mut dyn ServerHost, dimension: &str, at: [i32; 3], block: &str) {
    let Some(level) = host.level(dimension) else {
        return;
    };
    for dz in -1..=1 {
        for dx in -1..=1 {
            if dx == 0 && dz == 0 {
                continue;
            }
            let pos = [at[0] + dx, at[1], at[2] + dz];
            let current = level.block(&*host, pos).map(|current| current.id(&*host));
            if current.as_deref() == Some(block) {
                level.remove_block(host, pos, false);
            }
        }
    }
}

/// The altar is complete: the pieces gather, then the boss arrives.
fn start(host: &mut dyn ServerHost, dimension: &str, at: [i32; 3], profile: &'static Profile) {
    let center = [
        f64::from(at[0]) + 0.5,
        f64::from(at[1]) + 0.6,
        f64::from(at[2]) + 0.5,
    ];
    if let Some(show) = profile.kit.and_then(|kit| kit.rite(center)) {
        RITUALS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .push(Ritual {
                dimension: dimension.to_owned(),
                at,
                profile,
                tick: 0,
                pieces: Vec::new(),
                show: Some(show),
            });
        return;
    }
    let display = profile.death.display.unwrap_or(profile.advancement.icon);
    let mut pieces = Vec::new();
    for index in 0..PIECES {
        let angle = index as f64 / PIECES as f64 * std::f64::consts::TAU;
        let here = [
            center[0] + angle.cos() * 3.2,
            center[1] + 0.8 + (index % 4) as f64 * 0.5,
            center[2] + angle.sin() * 3.2,
        ];
        let mut nbt = fx::item_display(display, 0.7, profile.death.glow, 2);
        nbt.insert("Glowing".into(), Tag::Byte(1));
        if let Some(id) = fx::summon_helper(host, dimension, "minecraft:item_display", here, nbt) {
            pieces.push(id);
        }
    }
    if let Some(particles) = profile.enrage_particle.key()
        && let Some(level) = host.level(dimension)
    {
        fx::burst(host, level, particles, center, [1.6; 3], 0.05, 24);
    }
    if let Some(level) = host.level(dimension) {
        fx::sound(host, level, profile.spawn_sound, center, 3.0, 0.6);
        fx::sound(host, level, "minecraft:block.beacon.activate", center, 2.0, 0.7);
    }
    RITUALS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .push(Ritual {
            dimension: dimension.to_owned(),
            at,
            profile,
            tick: 0,
            pieces,
            show: None,
        });
}

/// Ticks every arrival; at the end the boss tears in.
fn tick_rituals(host: &mut dyn ServerHost) {
    let rituals = {
        let mut rituals = RITUALS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        std::mem::take(&mut *rituals)
    };
    let mut keep = Vec::new();
    for mut ritual in rituals {
        if let Some(mut show) = ritual.show.take() {
            let center = [
                f64::from(ritual.at[0]) + 0.5,
                f64::from(ritual.at[1]) + 0.6,
                f64::from(ritual.at[2]) + 0.5,
            ];
            let Some(level) = host.level(&ritual.dimension) else {
                show.clean_up(host);
                continue;
            };
            let mut rng = rng();
            if ritual.tick < show.length() {
                show.tick(host, level, &ritual.dimension, ritual.tick, &mut rng);
                ritual.tick += 1;
                ritual.show = Some(show);
                keep.push(ritual);
                continue;
            }
            let boss = summon(host, &ritual.dimension, ritual.profile, [center[0], center[1] - 0.6, center[2]]);
            show.finale(host, level, &ritual.dimension, boss, &mut rng);
            show.clean_up(host);
            continue;
        }
        ritual.tick += 1;
        let total = RITUAL_TICKS;
        let center = [
            f64::from(ritual.at[0]) + 0.5,
            f64::from(ritual.at[1]) + 0.6,
            f64::from(ritual.at[2]) + 0.5,
        ];
        let p = (ritual.tick as f64 / total as f64).min(1.0);
        let pull = p * p;
        for (index, id) in ritual.pieces.iter().enumerate() {
            let angle = index as f64 / PIECES as f64 * std::f64::consts::TAU
                + ritual.tick as f64 * 0.06;
            let here = [
                center[0] + angle.cos() * 3.2 * (1.0 - pull),
                center[1] + 0.8 + (index % 4) as f64 * 0.5 * (1.0 - pull),
                center[2] + angle.sin() * 3.2 * (1.0 - pull),
            ];
            if let Some(entity) = host.entity(*id) {
                entity.teleport_to(
                    host,
                    here,
                    Some([ritual.tick as f32 * 20.0 + index as f32 * 30.0, 0.0]),
                );
            }
        }
        if let Some(level) = host.level(&ritual.dimension) {
            if ritual.tick % 4 == 0
                && let Some(particles) = ritual.profile.enrage_particle.key()
            {
                fx::burst(host, level, particles, center, [1.4; 3], 0.04, 8);
            }
            if ritual.tick % 20 == 0 {
                fx::sound(
                    host,
                    level,
                    "minecraft:entity.warden.heartbeat",
                    center,
                    2.0,
                    0.5,
                );
            }
        }
        if ritual.tick < total {
            keep.push(ritual);
            continue;
        }
        for id in ritual.pieces.drain(..) {
            fx::discard_helper(host, id);
        }
        let Some(level) = host.level(&ritual.dimension) else {
            continue;
        };
        if let Some(particles) = ritual.profile.enrage_particle.key() {
            fx::burst(host, level, particles, center, [2.0; 3], 0.1, 50);
        }
        fx::sound(
            host,
            level,
            ritual.profile.spawn_sound,
            center,
            4.0,
            0.5,
        );
        summon(host, &ritual.dimension, ritual.profile, center);
    }
    RITUALS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .extend(keep);
}

/// Summons `profile`'s boss at `at`, marked: its id, when the game allowed it.
fn summon(host: &mut dyn ServerHost, dimension: &str, profile: &'static Profile, at: [f64; 3]) -> Option<u32> {
    let Tag::Compound(nbt) = fx::compound(vec![
        ("PersistenceRequired", Tag::Byte(1)),
        ("Tags", Tag::List(vec![fx::string(profile.marker)])),
    ]) else {
        return None;
    };
    host.summon(dimension, profile.kind, at, nbt)
}

/// The server is stopping: forget what was waiting and remove the pieces still playing.
pub fn forget(host: &mut dyn ServerHost) {
    OFFERINGS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clear();
    let rituals = {
        let mut rituals = RITUALS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        std::mem::take(&mut *rituals)
    };
    for mut ritual in rituals {
        for id in ritual.pieces.drain(..) {
            fx::discard_helper(host, id);
        }
        if let Some(mut show) = ritual.show.take() {
            show.clean_up(host);
        }
    }
}
