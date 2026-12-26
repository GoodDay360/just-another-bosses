//! the common::passive brain's summon rites: a flat 3x3 altar of vanilla blocks, an offering dropped into the
//! middle, and a short ritual that raises the boss. The pattern is the one the Hollow's rite
//! established, made generic so every one of the passive bosses can share it.
//!
//! The offering is watched from `entity_join_level` ([`on_item`]); [`tick`] checks the altar,
//! consumes it, gathers the rite's display pieces and summons the boss with its marker tag.
//! Everything the ritual summons is a tracked `fx` helper, so a crash or a quit sweeps it.
use std::sync::Mutex;

use mod_api::{EntityRef, LevelRef, ServerHost, Tag};

use crate::common::fx;
use crate::common::kit::RiteShow;

use super::profile::Profile;
use crate::common::altar::{self, Keystone};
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
    /// The boss's own rite show, when its kit has one.
    show: Option<Box<dyn RiteShow>>,
}

/// Opens a ritual at `at`, with the boss's own rite show when its kit has one.
fn begin_ritual(
    host: &mut dyn ServerHost,
    dimension: &str,
    at: [i32; 3],
    profile: &'static Profile,
) -> Ritual {
    let center = [
        f64::from(at[0]) + 0.5,
        f64::from(at[1]) + 1.0,
        f64::from(at[2]) + 0.5,
    ];
    let show = profile.kit.and_then(|kit| kit.rite(center));
    let ground = [center[0], f64::from(at[1]) + 0.05, center[2]];
    let circle_style = crate::common::magic::style(profile.name);
    let length = show.as_ref().map(|s| s.length()).unwrap_or(RITUAL_TICKS).max(1);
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
    Ritual {
        dimension: dimension.to_owned(),
        at,
        profile,
        tick: 0,
        pieces: Vec::new(),
        show,
    }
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
        .find(|profile| profile.rite.altar.offering().is_some_and(|(item, _)| item == id))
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
        if let Some(mut show) = ritual.show.take() {
            show.clean_up(host);
        }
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
    for offering in live.drain(..checked) {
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
        let altar = profile.rite.altar;
        let (Some(turn), Some((item, count))) = (altar.found(&*host, level, pos), altar.offering()) else {
            keep.push(offering);
            continue;
        };
        let (total, pieces) = altar::offering_at(host, level, pos, item, count);
        if total < count {
            keep.push(offering);
            continue;
        }
        for piece in pieces {
            piece.discard(host);
        }
        altar.consume(host, level, pos, turn);
        started = Some((offering.dimension, pos, profile));
    }
    {
        let mut queue = offerings();
        queue.extend(live);
        queue.extend(keep);
    }
    if let Some((dimension, at, profile)) = started {
        let ritual = begin_ritual(host, &dimension, at, profile);
        rituals().push(ritual);
    }
}

/// Whether `block` is the keystone of one of these altars.
pub fn is_keystone(block: &str) -> bool {
    PROFILES.iter().any(|profile| profile.rite.altar.keystone() == Some(block))
}

/// A keystone was placed: if it completes one of these altars, its ritual begins. True when it
/// was taken.
pub fn on_keystone(host: &mut dyn ServerHost, keystone: &Keystone) -> bool {
    let Some(level) = host.level(&keystone.dimension) else {
        return false;
    };
    for profile in PROFILES.iter().copied() {
        let altar = profile.rite.altar;
        if altar.keystone() != Some(keystone.block.as_str()) {
            continue;
        }
        let Some(turn) = altar.found(&*host, level, keystone.at) else { continue };
        altar.consume(host, level, keystone.at, turn);
        let ritual = begin_ritual(host, &keystone.dimension, keystone.at, profile);
        rituals().push(ritual);
        return true;
    }
    false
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
                    summon_boss(host, &dimension, profile, feet)
                },
            );
            if running {
                ritual.tick = tick;
                ritual.show = Some(show);
                keep.push(ritual);
            }
            continue;
        }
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

/// Summons `profile`'s boss at `feet`, marked as its rite's.
fn summon_boss(
    host: &mut dyn ServerHost,
    dimension: &str,
    profile: &'static Profile,
    feet: [f64; 3],
) -> Option<u32> {
    crate::common::magic::cast_sound(host, dimension, feet);
    let Tag::Compound(nbt) = fx::compound(vec![
        ("Tags", Tag::List(vec![Tag::String(profile.marker.into())])),
        ("PersistenceRequired", Tag::Byte(1)),
    ]) else {
        unreachable!()
    };
    host.summon(dimension, profile.kind, feet, nbt)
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
    let feet = [center[0], f64::from(ritual.at[1]) + 1.0, center[2]];
    let _ = summon_boss(host, &ritual.dimension, ritual.profile, feet);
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
