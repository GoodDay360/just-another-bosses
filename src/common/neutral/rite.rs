//! the common::neutral brain's rites: a 3x3 altar laid flat, an offering dropped in its middle, and the boss
//! rising out of the consumed altar. The pattern (and the `/boss` page showing it) is the
//! `Encounter::Rite` the boss's advancement already carries, so the page and the check never
//! disagree.
//!
//! Only a dropped offering wakes a rite; the altar is checked block for block, the offering is
//! counted in the middle. The ritual is displays, particles and sounds; the altar is spent, the
//! boss is summoned with its marker tag, and every display is removed at the end (or swept if
//! the server stops).
use std::sync::Mutex;

use crate::common::altar::{self, Keystone};
use mod_api::{Compound, EntityRef, Host, LevelRef, ServerHost, Tag};

use crate::common::fx;
use crate::common::kit::RiteShow;

use super::profile::Profile;

/// A dropped offering, still falling or resting, with ticks left to find its altar.
struct Offering {
    entity: u32,
    dimension: String,
    item: &'static str,
    ticks: i32,
}

static OFFERINGS: Mutex<Vec<Offering>> = Mutex::new(Vec::new());

/// An altar whose offering landed, waiting for its ritual.
static PENDING: Mutex<Vec<(String, [i32; 3], &'static Profile)>> = Mutex::new(Vec::new());

/// A ritual playing: pieces of the offering pulling the boss together.
struct Ritual {
    dimension: String,
    at: [i32; 3],
    profile: &'static Profile,
    tick: i32,
    pieces: Vec<u32>,
    /// The boss's own rite show, when its kit has one.
    show: Option<Box<dyn RiteShow>>,
}

static RITUALS: Mutex<Vec<Ritual>> = Mutex::new(Vec::new());

/// How long a rite's arrival plays.
const RITUAL_TICKS: i32 = 70;
/// How many pieces gather above the altar.
const RITUAL_PIECES: usize = 16;
/// The most dropped offerings watched at once. Only an offering that is over an altar is ever
/// watched (see `on_item`), so this is a ceiling on a pathological case, not a normal limit.
const MAX_WATCHED: usize = 16;
/// How many blocks below a dropped offering to look for its altar as it falls.
const WATCH_DEPTH: i32 = 6;

fn offerings() -> std::sync::MutexGuard<'static, Vec<Offering>> {
    OFFERINGS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn pending() -> std::sync::MutexGuard<'static, Vec<(String, [i32; 3], &'static Profile)>> {
    PENDING
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn rituals() -> std::sync::MutexGuard<'static, Vec<Ritual>> {
    RITUALS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// A dropped item joined a level: if it is a rite's offering, watch where it lands.
pub fn on_item(host: &mut dyn ServerHost, entity: EntityRef, dimension: &str) {
    let Some(item) = host.item_entity(entity) else {
        return;
    };
    let Some(stack) = item.stack(&*host) else {
        return;
    };
    let id = stack.item().id(&*host);
    let Some(profile) = crate::bosses::neutrals::PROFILES.iter().find(|profile| {
        profile
            .rite()
            .and_then(|altar| altar.offering())
            .is_some_and(|(offering, _)| id == offering)
    }) else {
        return;
    };
    let Some((offering, _)) = profile.rite().and_then(|altar| altar.offering()) else {
        return;
    };
    // The watch list is scanned every server tick, so it must never collect the ordinary drops
    // of a farm or a player's inventory: only watch an offering that is over (or falling
    // towards) a matching altar, checked here once at the join.
    if offerings().len() >= MAX_WATCHED {
        return;
    }
    let Some(level) = host.level(dimension) else {
        return;
    };
    let Some(at) = entity.position(&*host) else {
        return;
    };
    let base = [
        at[0].floor() as i32,
        at[1].floor() as i32,
        at[2].floor() as i32,
    ];
    let over_altar = (0..=WATCH_DEPTH)
        .any(|dy| altar_at(&*host, level, [base[0], base[1] - dy, base[2]], profile));
    if !over_altar {
        return;
    }
    offerings().push(Offering {
        entity: entity.id(),
        dimension: dimension.to_owned(),
        item: offering,
        ticks: 600,
    });
}

/// Lets each dropped offering look for its altar under it; a full one starts the ritual.
pub fn tick_offerings(host: &mut dyn ServerHost) {
    let all = std::mem::take(&mut *offerings());
    let mut keep = Vec::new();
    for mut offering in all {
        offering.ticks -= 1;
        if offering.ticks <= 0 {
            continue;
        }
        let Some(entity) = host.entity(offering.entity) else {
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
        let Some(level) = host.level(&offering.dimension) else {
            continue;
        };
        let Some(profile) = crate::bosses::neutrals::PROFILES.iter().copied().find(|profile| {
            profile
                .rite()
                .and_then(|altar| altar.offering())
                .is_some_and(|(item, _)| item == offering.item)
                && altar_at(&*host, level, pos, profile)
        }) else {
            keep.push(offering);
            continue;
        };
        let Some((item, needed)) = profile.rite().and_then(|altar| altar.offering()) else {
            continue;
        };
        let (total, offering_items) = altar::offering_at(host, level, pos, item, needed);
        if total < needed {
            keep.push(offering);
            continue;
        }
        for entity in offering_items {
            entity.discard(host);
        }
        pending().push((offering.dimension, pos, profile));
    }
    offerings().extend(keep);
}

/// Whether `profile`'s altar stands around `at`.
fn altar_at(host: &dyn Host, level: LevelRef, at: [i32; 3], profile: &Profile) -> bool {
    profile.rite().is_some_and(|altar| altar.found(host, level, at).is_some())
}

/// Whether `block` is the keystone of one of these altars.
pub fn is_keystone(block: &str) -> bool {
    crate::bosses::neutrals::PROFILES
        .iter()
        .any(|profile| profile.rite().and_then(|altar| altar.keystone()) == Some(block))
}

/// A keystone was placed: if it completes one of these altars, its arrival is queued. True
/// when it was taken.
pub fn on_keystone(host: &mut dyn ServerHost, keystone: &Keystone) -> bool {
    let Some(level) = host.level(&keystone.dimension) else {
        return false;
    };
    for profile in crate::bosses::neutrals::PROFILES.iter().copied() {
        let Some(altar) = profile.rite() else { continue };
        if altar.keystone() == Some(keystone.block.as_str()) && altar.found(&*host, level, keystone.at).is_some() {
            pending().push((keystone.dimension.clone(), keystone.at, profile));
            return true;
        }
    }
    false
}

/// Begins the arrival of every boss whose rite completed.
pub fn tick_pending(host: &mut dyn ServerHost) {
    let all = std::mem::take(&mut *pending());
    for (dimension, at, profile) in all {
        start(host, &dimension, at, profile);
    }
}

fn start(host: &mut dyn ServerHost, dimension: &str, at: [i32; 3], profile: &'static Profile) {
    consume_altar(host, dimension, at, profile);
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
        rituals().push(Ritual {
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
    let center = [
        f64::from(at[0]) + 0.5,
        f64::from(at[1]) + 0.5,
        f64::from(at[2]) + 0.5,
    ];
    let mut pieces = Vec::new();
    let piece = profile.death_item;
    for index in 0..RITUAL_PIECES {
        let angle = index as f64 / RITUAL_PIECES as f64 * std::f64::consts::TAU;
        let radius = 2.4 + (index % 3) as f64 * 0.6;
        let spot = [
            center[0] + angle.cos() * radius,
            center[1] - 1.5 + (index % 4) as f64 * 0.5,
            center[2] + angle.sin() * radius,
        ];
        let nbt = fx::item_display(piece, 1.1, glow(profile.death_color), 2);
        if let Some(id) =
            fx::summon_helper(host, dimension, "minecraft:item_display", spot, nbt)
        {
            pieces.push(id);
        }
    }
    if let Some(level) = host.level(dimension) {
        fx::sound(
            host,
            level,
            "minecraft:block.beacon.activate",
            center,
            3.0,
            0.5,
        );
        fx::sound(
            host,
            level,
            "minecraft:entity.warden.heartbeat",
            center,
            2.5,
            0.55,
        );
        if let Some(particles) = fx::particles() {
            fx::burst(
                host,
                level,
                particles.large_smoke,
                center,
                [1.4; 3],
                0.06,
                30,
            );
        }
        let ring = fx::ring([center[0], center[1] + 0.1, center[2]], 3.4, 40, 0.0);
        fx::dust_points(host, level, profile.death_color, 1.4, &ring);
    }
    rituals().push(Ritual {
        dimension: dimension.to_owned(),
        at,
        profile,
        tick: 0,
        pieces,
        show: None,
    });
}

fn consume_altar(host: &mut dyn ServerHost, dimension: &str, at: [i32; 3], profile: &Profile) {
    let (Some(altar), Some(level)) = (profile.rite(), host.level(dimension)) else {
        return;
    };
    if let Some(turn) = altar.found(&*host, level, at) {
        altar.consume(host, level, at, turn);
    }
}

fn glow(rgb: [f32; 3]) -> i32 {
    let channel = |c: f32| (c.clamp(0.0, 1.0) * 255.0).round() as i32;
    (channel(rgb[0]) << 16) | (channel(rgb[1]) << 8) | channel(rgb[2])
}

/// Plays the arrivals: the pieces gather into the boss and it tears out of the spent altar.
pub fn tick_rituals(host: &mut dyn ServerHost) {
    let all = std::mem::take(&mut *rituals());
    let mut keep = Vec::new();
    for mut ritual in all {
        if let Some(mut show) = ritual.show.take() {
            let mut tick = ritual.tick;
            let at = ritual.at;
            let profile = ritual.profile;
            let dimension = ritual.dimension.clone();
            let running = crate::common::rite::advance_show(
                &mut show,
                host,
                &dimension,
                at,
                &mut tick,
                |host| {
                    let feet = [
                        f64::from(at[0]) + 0.5,
                        f64::from(at[1]) + 1.0,
                        f64::from(at[2]) + 0.5,
                    ];
                    crate::common::magic::cast_sound(host, &dimension, feet);
                    host.summon(&dimension, profile.kind, feet, summon_nbt(profile))
                },
            );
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
        for (index, id) in ritual.pieces.iter().enumerate() {
            let angle = index as f64 / RITUAL_PIECES as f64 * std::f64::consts::TAU
                + ritual.tick as f64 * 0.16;
            let radius = (2.4 + (index % 3) as f64 * 0.6) * (1.0 - pull);
            let at = [
                center[0] + angle.cos() * radius,
                center[1] - 1.2 + pull * 3.4 + (index % 4) as f64 * 0.25 * (1.0 - pull),
                center[2] + angle.sin() * radius,
            ];
            if let Some(entity) = host.entity(*id) {
                entity.teleport_to(host, at, Some([8.0, 0.0]));
            }
        }
        if let Some(level) = host.level(&ritual.dimension) {
            if ritual.tick % 4 == 0 {
                let ring = fx::ring(
                    [center[0], center[1] + 0.1, center[2]],
                    (3.4 * (1.0 - pull)).max(0.5),
                    32,
                    ritual.tick as f64 * 0.1,
                );
                fx::dust_points(host, level, ritual.profile.death_color, 1.2, &ring);
            }
            if ritual.tick % 15 == 0 {
                fx::sound(
                    host,
                    level,
                    "minecraft:entity.warden.heartbeat",
                    center,
                    2.4,
                    0.6,
                );
            }
            if ritual.tick == RITUAL_TICKS / 2
                && let Some(particles) = fx::particles()
            {
                fx::burst(host, level, particles.large_smoke, center, [1.6; 3], 0.08, 40);
            }
        }
        if ritual.tick >= RITUAL_TICKS {
            for id in ritual.pieces.drain(..) {
                fx::discard_helper(host, id);
            }
            let feet = [center[0], f64::from(ritual.at[1]) + 1.0, center[2]];
            crate::common::magic::cast_sound(host, &ritual.dimension, feet);
            let _ = host.summon(
                &ritual.dimension,
                ritual.profile.kind,
                feet,
                summon_nbt(ritual.profile),
            );
            if let Some(level) = host.level(&ritual.dimension) {
                fx::sound(
                    host,
                    level,
                    "minecraft:entity.lightning_bolt.thunder",
                    center,
                    4.0,
                    0.7,
                );
                if let Some(particles) = fx::particles() {
                    fx::burst(
                        host,
                        level,
                        particles.explosion,
                        center,
                        [0.8; 3],
                        0.0,
                        3,
                    );
                    fx::burst(
                        host,
                        level,
                        particles.large_smoke,
                        center,
                        [2.0; 3],
                        0.12,
                        60,
                    );
                }
            }
            continue;
        }
        keep.push(ritual);
    }
    rituals().extend(keep);
}

fn summon_nbt(profile: &Profile) -> Compound {
    let Tag::Compound(nbt) = fx::compound(vec![
        ("PersistenceRequired", Tag::Byte(1)),
        ("Tags", Tag::List(vec![fx::string(profile.marker)])),
    ]) else {
        unreachable!()
    };
    nbt
}

/// The server is stopping: a rite not yet summoned goes with the world it was built in, and a
/// ritual still playing has its pieces removed.
pub fn forget(host: &mut dyn ServerHost) {
    let (mut rituals, mut pending, mut offerings) =
        (std::mem::take(&mut *rituals()), std::mem::take(&mut *pending()), std::mem::take(&mut *offerings()));
    for ritual in &mut rituals {
        for id in ritual.pieces.drain(..) {
            fx::discard_helper(host, id);
        }
        if let Some(mut show) = ritual.show.take() {
            show.clean_up(host);
        }
    }
    pending.clear();
    offerings.clear();
}
