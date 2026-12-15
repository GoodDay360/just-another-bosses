//! the common::passive brain's summon rites: a flat 3x3 altar of vanilla blocks, an offering dropped into the
//! middle, and a short ritual that raises the boss. The pattern is the one the Hollow's rite
//! established, made generic so every one of the passive bosses can share it.
//!
//! The offering is watched from `entity_join_level` ([`on_item`]); [`tick`] checks the altar,
//! consumes it, gathers the rite's display pieces and summons the boss with its marker tag.
//! Everything the ritual summons is a tracked `fx` helper, so a crash or a quit sweeps it.
use std::sync::Mutex;

use mod_api::{EntityRef, Host, LevelRef, ServerHost, Tag};

use crate::common::fx;

use super::profile::{Profile, RiteDef};
use crate::bosses::passives::PROFILES;

/// How long a dropped offering is watched for its altar (ticks).
const WATCH_TICKS: i32 = 1200;
/// The ritual's length, and the number of display pieces it gathers.
const RITUAL_TICKS: i32 = 90;
const RITUAL_PIECES: usize = 14;
/// Offerings checked per server tick, and at most one altar consumed in a tick.
const OFFERINGS_PER_TICK: usize = 4;
/// Rituals advanced per server tick.
const RITUALS_PER_TICK: usize = 1;

struct Offering {
    dimension: String,
    entity: u32,
    ticks: i32,
    profile: &'static Profile,
}

static OFFERINGS: Mutex<Vec<Offering>> = Mutex::new(Vec::new());

struct Ritual {
    dimension: String,
    at: [i32; 3],
    profile: &'static Profile,
    tick: i32,
    pieces: Vec<u32>,
}

static RITUALS: Mutex<Vec<Ritual>> = Mutex::new(Vec::new());

fn offerings() -> std::sync::MutexGuard<'static, Vec<Offering>> {
    OFFERINGS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn rituals() -> std::sync::MutexGuard<'static, Vec<Ritual>> {
    RITUALS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// A dropped item joined a level: watch it if it is a rite's offering. Called from
/// `entity_join_level`, for every entity (only item entities pass).
pub fn on_item(host: &dyn ServerHost, entity: EntityRef, dimension: &str) {
    let Some(item) = host.item_entity(entity) else {
        return;
    };
    let Some(stack) = item.stack(host) else {
        return;
    };
    let id = stack.item().id(host);
    let Some(profile) = PROFILES
        .iter()
        .copied()
        .find(|profile| profile.rite.offering == id)
    else {
        return;
    };
    offerings().push(Offering {
        dimension: dimension.to_owned(),
        entity: entity.id(),
        ticks: WATCH_TICKS,
        profile,
    });
}

/// The server tick: offerings find their altars, and rituals run to the summon.
pub fn tick(host: &mut dyn ServerHost) {
    check_offerings(host);
    run_rituals(host);
}

/// The server is stopping: a rite not yet summoned goes with the world it was built in.
pub fn forget(host: &mut dyn ServerHost) {
    offerings().clear();
    let rituals = std::mem::take(&mut *rituals());
    for mut ritual in rituals {
        // Summon now, before the last save, so a rite interrupted by the server stopping still
        // brings its boss back on the next load.
        if let Some(level) = host.level(&ritual.dimension) {
            summon(host, level, &mut ritual);
        } else {
            for id in ritual.pieces.drain(..) {
                fx::discard_helper(host, id);
            }
        }
    }
}

fn check_offerings(host: &mut dyn ServerHost) {
    let all = std::mem::take(&mut *offerings());
    if all.is_empty() {
        return;
    }
    let mut live = Vec::with_capacity(all.len());
    for mut offering in all {
        offering.ticks -= 1;
        if offering.ticks > 0 {
            live.push(offering);
        }
    }
    if live.is_empty() {
        return;
    }
    let checked = live.len().min(OFFERINGS_PER_TICK);
    let mut keep = Vec::new();
    let mut started = None;
    for mut offering in live.drain(..checked) {
        if started.is_some() {
            keep.push(offering);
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
            keep.push(offering);
            continue;
        };
        let profile = offering.profile;
        if !altar_at(&*host, level, pos, &profile.rite) {
            keep.push(offering);
            continue;
        }
        let (total, pieces) = offering_count(host, level, pos, &profile.rite);
        if total < profile.rite.count {
            keep.push(offering);
            continue;
        }
        for piece in pieces {
            piece.discard(host);
        }
        consume_altar(host, level, pos, &profile.rite);
        started = Some((offering.dimension, pos, profile));
    }
    {
        let mut queue = offerings();
        queue.extend(live);
        queue.extend(keep);
    }
    if let Some((dimension, at, profile)) = started {
        rituals().push(Ritual {
            dimension,
            at,
            profile,
            tick: 0,
            pieces: Vec::new(),
        });
    }
}

/// Whether the eight blocks of `rite`'s altar are around `at` (the middle holds the offering).
fn altar_at(host: &dyn Host, level: LevelRef, at: [i32; 3], rite: &RiteDef) -> bool {
    let grid = &rite.grid;
    let block_at = |dx: i32, dz: i32| {
        level
            .block(host, [at[0] + dx, at[1], at[2] + dz])
            .map(|block| block.id(host))
    };
    let sides = [
        (1, 0, grid[1][2]),
        (-1, 0, grid[1][0]),
        (0, 1, grid[2][1]),
        (0, -1, grid[0][1]),
        (1, 1, grid[2][2]),
        (1, -1, grid[0][2]),
        (-1, 1, grid[2][0]),
        (-1, -1, grid[0][0]),
    ];
    sides.iter().all(|&(dx, dz, expected)| {
        let Some(expected) = expected else {
            return false;
        };
        block_at(dx, dz).is_some_and(|id| id == expected)
    })
}

/// The offering items resting in the altar's middle, and how many they hold together.
fn offering_count(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [i32; 3],
    rite: &RiteDef,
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
    for entity in level.entities_in(&*host, min, max).unwrap_or_default() {
        let Some(item) = host.item_entity(entity) else {
            continue;
        };
        let Some(stack) = item.stack(&*host) else {
            continue;
        };
        if stack.item().id(&*host) == rite.offering {
            total += stack.count();
            items.push(entity);
            if total >= rite.count {
                break;
            }
        }
    }
    (total, items)
}

/// Takes every altar block that is still part of the rite.
fn consume_altar(host: &mut dyn ServerHost, level: LevelRef, at: [i32; 3], rite: &RiteDef) {
    for (row, cells) in rite.grid.iter().enumerate() {
        for (col, block) in cells.iter().enumerate() {
            if block.is_none() {
                continue;
            }
            let pos = [
                at[0] + col as i32 - 1,
                at[1],
                at[2] + row as i32 - 1,
            ];
            let _ = level.destroy_block(host, pos, false, None, false);
        }
    }
}

fn run_rituals(host: &mut dyn ServerHost) {
    let all = std::mem::take(&mut *rituals());
    if all.is_empty() {
        return;
    }
    let mut rest = all.into_iter();
    let mut keep = Vec::new();
    let mut ran = 0usize;
    while ran < RITUALS_PER_TICK {
        let Some(mut ritual) = rest.next() else {
            break;
        };
        let Some(level) = host.level(&ritual.dimension) else {
            keep.push(ritual);
            continue;
        };
        ran += 1;
        let center = [
            f64::from(ritual.at[0]) + 0.5,
            f64::from(ritual.at[1]) + 1.0,
            f64::from(ritual.at[2]) + 0.5,
        ];
        if ritual.tick == 0 {
            for index in 0..RITUAL_PIECES {
                let angle = index as f64 / RITUAL_PIECES as f64 * std::f64::consts::TAU;
                let here = [
                    center[0] + angle.cos() * 4.0,
                    center[1] + 0.6 + (index % 5) as f64 * 0.5,
                    center[2] + angle.sin() * 4.0,
                ];
                let mut nbt = fx::item_display(
                    ritual.profile.rite.display,
                    0.9,
                    ritual.profile.death.glow,
                    2,
                );
                nbt.insert("Glowing".into(), Tag::Byte(1));
                if let Some(id) = fx::summon_helper(
                    host,
                    &ritual.dimension,
                    "minecraft:item_display",
                    here,
                    nbt,
                ) {
                    ritual.pieces.push(id);
                }
            }
            fx::sound(
                host,
                level,
                ritual.profile.rite.sound,
                center,
                4.0,
                0.6,
            );
            if let Some(key) = ritual.profile.rite.particle.key() {
                fx::burst(host, level, key, center, [2.0; 3], 0.08, 40);
            }
        }
        let p = (ritual.tick as f64 / RITUAL_TICKS as f64).clamp(0.0, 1.0);
        let pull = p * p;
        for (index, id) in ritual.pieces.iter().enumerate() {
            let angle = index as f64 / RITUAL_PIECES.max(1) as f64
                * std::f64::consts::TAU
                + ritual.tick as f64 * 0.04;
            let radius = 4.0 * (1.0 - pull);
            let at = [
                center[0] + angle.cos() * radius,
                center[1] + 0.6 + (index % 5) as f64 * 0.5 * (1.0 - pull) + pull * 1.2,
                center[2] + angle.sin() * radius,
            ];
            if let Some(entity) = host.entity(*id) {
                entity.teleport_to(
                    host,
                    at,
                    Some([ritual.tick as f32 * 18.0 + index as f32 * 27.0, 0.0]),
                );
            }
        }
        if ritual.tick % 3 == 0
            && let Some(key) = ritual.profile.rite.particle.key()
        {
            fx::burst(
                host,
                level,
                key,
                [center[0], center[1] + 1.2, center[2]],
                [1.6; 3],
                0.05,
                8,
            );
        }
        if ritual.tick % 20 == 0 && ritual.tick < RITUAL_TICKS {
            fx::sound(
                host,
                level,
                "minecraft:entity.warden.heartbeat",
                center,
                2.5,
                0.5,
            );
        }
        if ritual.tick < RITUAL_TICKS {
            ritual.tick += 1;
            keep.push(ritual);
            continue;
        }
        // The last tick: the boss tears in.
        summon(host, level, &mut ritual);
    }
    keep.extend(rest);
    rituals().extend(keep);
}

/// Ends a ritual: its pieces go, its sound and colours break out, and the boss arrives.
fn summon(host: &mut dyn ServerHost, level: LevelRef, ritual: &mut Ritual) {
    let center = [
        f64::from(ritual.at[0]) + 0.5,
        f64::from(ritual.at[1]) + 1.0,
        f64::from(ritual.at[2]) + 0.5,
    ];
    for id in ritual.pieces.drain(..) {
        fx::discard_helper(host, id);
    }
    let tags = vec![Tag::String(ritual.profile.marker.into())];
    let Tag::Compound(nbt) = fx::compound(vec![
        ("Tags", Tag::List(tags)),
        ("PersistenceRequired", Tag::Byte(1)),
    ]) else {
        unreachable!()
    };
    let feet = [center[0], f64::from(ritual.at[1]) + 1.0, center[2]];
    let _ = host.summon(&ritual.dimension, ritual.profile.kind, feet, nbt);
    fx::sound(host, level, ritual.profile.spawn_sound, center, 4.5, 0.6);
    if let Some(key) = ritual.profile.rite.particle.key() {
        fx::burst(host, level, key, center, [2.4; 3], 0.1, 70);
    }
    if let Some(key) = ritual.profile.enrage_particle.key() {
        fx::burst(host, level, key, center, [1.8; 3], 0.1, 50);
    }
    if let Some(particles) = fx::particles() {
        fx::burst(host, level, particles.explosion, center, [1.0; 3], 0.0, 3);
    }
}
