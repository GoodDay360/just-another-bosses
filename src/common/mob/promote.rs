//! Natural boss promotion: a world-spawned mob of one of the common::mob brain's kinds may be the boss,
//! by its own configurable chance. Spawners, summons, breeds and conversions do not roll
//! (except where a profile sets `natural_only = false`, as the Endermite does for pearls).
use mod_api::{EntityRef, MobSpawnedEvent, ServerHost, Tag};

use crate::common::boss::Boss;
use crate::common::config;
use crate::common::fx;
use crate::common::rng::Rng;

use super::boss::MobBoss;
use super::profile::Profile;

/// Promotes the mob `event` is about, returning the boss to track (none for a Creaking, which
/// is re-summoned and tracked by `entity_join_level` instead).
pub fn on_spawned(
    host: &mut dyn ServerHost,
    event: &MobSpawnedEvent<'_>,
    profiles: &'static [&'static Profile],
) -> Option<(&'static Profile, u32, Box<dyn Boss>)> {
    let profile = profiles.iter().copied().find(|p| p.kind == event.kind)?;
    let values = config::current(profile.name);
    let chance = values.ranged("spawn.chance", profile.spawn_chance, 0.0, 1.0);
    let natural_only = values.flag("spawn.natural_only", profile.natural_only);
    if chance <= 0.0 || (natural_only && !event.natural) {
        return None;
    }
    let entity = find(host, event, profile.marker)?;
    let mut rng = Rng::new(u64::from(entity.id()) ^ hash(profile.kind));
    if rng.unit() >= chance {
        return None;
    }
    // The Creaking keeps a heart link in its saved NBT, and while that heart protects it it
    // cannot be hurt. A fresh Creaking with no home position is an ordinary, damageable mob:
    // retire the natural body and summon the boss in its place.
    if profile.kind == "minecraft:creaking" {
        let Some(at) = entity.position(&*host) else {
            return None;
        };
        entity.discard(host);
        let Tag::Compound(nbt) = fx::compound(vec![
            ("PersistenceRequired", Tag::Byte(1)),
            (
                "Tags",
                Tag::List(vec![fx::string(profile.marker)]),
            ),
        ]) else {
            return None;
        };
        host.summon(event.dimension, profile.kind, at, nbt)?;
        return None;
    }
    entity.add_tag(host, profile.marker);
    Some((
        profile,
        entity.id(),
        Box::new(MobBoss::new(profile, entity.id())),
    ))
}

/// The most entities inspected per spawn; a pile of dropped items must not turn one promotion
/// roll into thousands of host calls.
const MAX_SCAN: usize = 64;

/// The nearest matching mob around the event's position, not a helper and not already marked.
fn find(
    host: &mut dyn ServerHost,
    event: &MobSpawnedEvent<'_>,
    marker: &str,
) -> Option<EntityRef> {
    let level = host.level(event.dimension)?;
    let r = 2.0;
    let at = event.pos;
    let min = [at[0] - r, at[1] - r, at[2] - r];
    let max = [at[0] + r, at[1] + r, at[2] + r];
    let mut best: Option<(f64, EntityRef)> = None;
    for (scanned, entity) in level
        .entities_in(&*host, min, max)
        .unwrap_or_default()
        .into_iter()
        .enumerate()
    {
        if scanned >= MAX_SCAN {
            break;
        }
        // Kind first: most entities in a busy spot are items or other mobs, and do not need
        // their tags or position read.
        let Some(kind) = entity.kind(&*host) else {
            continue;
        };
        if kind.id(&*host).as_str() != event.kind {
            continue;
        }
        if fx::is_helper(entity.id()) {
            continue;
        }
        // One tag read covers both the mod's helpers and an already-marked boss.
        if let Some(tags) = entity.tags(&*host)
            && tags
                .iter()
                .any(|tag| tag == crate::FX_TAG || tag == marker)
        {
            continue;
        }
        let Some(pos) = entity.position(&*host) else {
            continue;
        };
        let d = crate::common::boss::distance(pos, at);
        if best.as_ref().is_none_or(|(best, _)| d < *best) {
            best = Some((d, entity));
        }
    }
    best.map(|(_, entity)| entity)
}

fn hash(text: &str) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}
