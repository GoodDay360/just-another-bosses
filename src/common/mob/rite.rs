//! The `common::mob` brain's rites: a boss's altar (`common::altar`), woken by an offering
//! dropped in its middle or a keystone placed there last, calls the boss whatever its natural
//! promotion chance. The `/boss` page shows the same altar.
use std::sync::Mutex;

use mod_api::{EntityRef, ServerHost, Tag};

use crate::common::fx;
use crate::common::kit::RiteShow;
use crate::common::rng::Rng;

static SEED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0xA17A2);

fn rng() -> Rng {
    Rng::new(SEED.fetch_add(0x9E37_79B9, std::sync::atomic::Ordering::Relaxed))
}

use super::profile::Profile;

/// Tag a rite's summoned boss carries, so a kind whose natural spawn is retired keeps its
/// rite-summoned boss across a reload (a legacy boss saved by an older version has only the
/// profile marker).
pub const RITE_TAG: &str = "just_another_bosses.rite";
use crate::common::altar::{self, Keystone};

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
        .filter_map(|profile| profile.rite.and_then(|altar| altar.offering()))
        .find(|(item, _)| *item == id)
        .map(|(item, _)| item)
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
            let Some(altar) = profile.rite else {
                continue;
            };
            let Some((item, count)) = altar.offering() else {
                continue;
            };
            if item != offering.offering {
                continue;
            }
            let Some(turn) = altar.found(&*host, level, at) else {
                continue;
            };
            let (have, items) = altar::offering_at(host, level, at, item, count);
            if have < count {
                continue;
            }
            altar.consume(host, level, at, turn);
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

/// Whether `block` is the keystone of one of these altars.
pub fn is_keystone(block: &str) -> bool {
    crate::bosses::mobs::PROFILES
        .iter()
        .any(|profile| profile.rite.and_then(|altar| altar.keystone()) == Some(block))
}

/// A keystone was placed: if it completes one of these altars, the rite begins. True when it
/// was taken.
pub fn on_keystone(host: &mut dyn ServerHost, keystone: &Keystone) -> bool {
    if active_rituals() >= MAX_RITUALS {
        return false;
    }
    let Some(level) = host.level(&keystone.dimension) else {
        return false;
    };
    for profile in crate::bosses::mobs::PROFILES {
        let Some(altar) = profile.rite else { continue };
        if altar.keystone() != Some(keystone.block.as_str()) {
            continue;
        }
        let Some(turn) = altar.found(&*host, level, keystone.at) else { continue };
        altar.consume(host, level, keystone.at, turn);
        start(host, &keystone.dimension, keystone.at, profile);
        return true;
    }
    false
}

/// The altar is complete: the pieces gather, then the boss arrives.
fn start(host: &mut dyn ServerHost, dimension: &str, at: [i32; 3], profile: &'static Profile) {
    let center = [
        f64::from(at[0]) + 0.5,
        f64::from(at[1]) + 0.6,
        f64::from(at[2]) + 0.5,
    ];
    let ground = [center[0], f64::from(at[1]) + 0.05, center[2]];
    let circle_style = crate::common::magic::style(profile.name);
    if let Some(show) = profile.kit.and_then(|kit| kit.rite(center)) {
        let length = show.length().max(1);
        crate::common::cine::stage::play(
            host,
            dimension,
            crate::common::magic::MagicCircle::new(ground, circle_style, length).with_sound().sized(crate::common::magic::radius(profile.name)),
        );
        crate::common::cine::stage::play(
            host,
            dimension,
            crate::common::magic::Sigil::new(ground, circle_style, length, crate::common::magic::radius(profile.name)),
        );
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
    crate::common::cine::stage::play(
        host,
        dimension,
        crate::common::magic::MagicCircle::new(ground, circle_style, RITUAL_TICKS).with_sound().sized(crate::common::magic::radius(profile.name)),
    );
    crate::common::cine::stage::play(
        host,
        dimension,
        crate::common::magic::Sigil::new(ground, circle_style, RITUAL_TICKS, crate::common::magic::radius(profile.name)),
    );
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
    crate::common::magic::cast_sound(host, dimension, at);
    let Tag::Compound(nbt) = fx::compound(vec![
        ("PersistenceRequired", Tag::Byte(1)),
        (
            "Tags",
            Tag::List(vec![fx::string(profile.marker), fx::string(RITE_TAG)]),
        ),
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
