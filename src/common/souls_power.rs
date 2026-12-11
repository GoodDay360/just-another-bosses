//! Souls Power: a player's permanent damage and armor toughness bonus. Every unique boss
//! defeated adds its tier's share (`common::advancements::Tier`), once: the first kill is
//! recorded by the boss's advancement, and the totals are recomputed from the player's
//! advancements.
//!
//! Each boss's advancement shows its own share under its line; the tab's Souls Power icon
//! explains the system. It is cached per player entity id so the damage hook costs one lookup.
//! The cache is filled on login (and on entering a level), on the first attack after an unknown
//! id, and after a boss's true death; it is forgotten when the entity leaves its level.
use std::collections::HashMap;
use std::sync::Mutex;

use mod_api::{
    AttributeModifier, AttributeOperation, EntityRef, Identifier, LivingRef, ModifierLifetime,
    PlayerRef, ServerHost,
};

use crate::common::advancements::{self, BossAdvancement};
use crate::common::boss::distance;
use crate::common::speech;

/// The most armor toughness the bosses can add, whatever their number.
const TOUGHNESS_CAP: f64 = 15.0;

/// Each player's total bonus, by entity id.
static POWER: Mutex<Option<HashMap<u32, f32>>> = Mutex::new(None);

fn power_map() -> std::sync::MutexGuard<'static, Option<HashMap<u32, f32>>> {
    POWER
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The bonus cached for player entity `id` (0 when not known). Hook-safe: one lookup.
pub fn power(id: u32) -> f32 {
    power_map()
        .as_ref()
        .and_then(|map| map.get(&id))
        .copied()
        .unwrap_or(0.0)
}

/// The cached bonus, when there is one.
fn cached(id: u32) -> Option<f32> {
    power_map().as_ref().and_then(|map| map.get(&id)).copied()
}

fn set(id: u32, power: f32) {
    power_map()
        .get_or_insert_with(HashMap::new)
        .insert(id, power);
}

/// Forgets player entity `id`: it left the level, and its id may be reused.
pub fn forget(id: u32) {
    if let Some(map) = power_map().as_mut() {
        map.remove(&id);
    }
}

/// The damage total from a player's advancements JSON.
pub fn power_of(json: &str, bosses: &[BossAdvancement]) -> f32 {
    bosses
        .iter()
        .filter(|boss| advancements::done(json, boss.key))
        .map(|boss| boss.tier.bonus() as f32)
        .sum()
}

/// The armor toughness total from a player's advancements JSON, capped.
pub fn toughness_of(json: &str, bosses: &[BossAdvancement]) -> f64 {
    bosses
        .iter()
        .filter(|boss| advancements::done(json, boss.key))
        .map(|boss| boss.tier.toughness())
        .sum::<f64>()
        .min(TOUGHNESS_CAP)
}

/// Reads player entity `id`'s advancements, caches its damage total and applies its armor
/// toughness.
pub fn refresh(host: &mut dyn ServerHost, id: u32, bosses: &[BossAdvancement]) -> Option<f32> {
    let player = host
        .entity(id)
        .and_then(|entity| entity.uuid(host))
        .and_then(|uuid| host.player(uuid))?;
    let json = player.advancements(&*host).unwrap_or_default();
    let power = power_of(&json, bosses);
    set(id, power);
    if let Some(living) = host.living(player.entity()) {
        apply_toughness(host, living, toughness_of(&json, bosses));
    }
    Some(power)
}

/// Applies the toughness total as one transient modifier, replaced on every refresh; it is
/// never saved on the player, and it only matters while they wear armor.
fn apply_toughness(host: &mut dyn ServerHost, living: LivingRef, toughness: f64) {
    let Ok(id) = Identifier::parse("just_another_bosses:souls_toughness") else {
        return;
    };
    let modifier = AttributeModifier::new(id, toughness, AttributeOperation::AddValue);
    living.replace_attribute_modifier(
        host,
        "minecraft:armor_toughness",
        modifier,
        ModifierLifetime::Transient,
    );
}

/// Fills the cache for player entity `id` if it isn't there yet (a melee hit is about to land).
pub fn ensure(host: &mut dyn ServerHost, id: u32, bosses: &[BossAdvancement]) {
    if cached(id).is_none() {
        refresh(host, id, bosses);
    }
}

/// A boss died for good: the players within `reach` who just earned its advancement have their
/// cached total refreshed from it.
pub fn granted(
    host: &mut dyn ServerHost,
    source: EntityRef,
    reach: f64,
    bosses: &[BossAdvancement],
) {
    let Some(at) = source.position(&*host) else {
        return;
    };
    let Some(level) = source.level(&*host) else {
        return;
    };
    for player in level.online_players(&*host).unwrap_or_default() {
        if player.is_spectator(&*host) == Some(true) {
            continue;
        }
        let entity = player.entity();
        let Some(pos) = entity.position(&*host) else {
            continue;
        };
        if distance(at, pos) > reach {
            continue;
        }
        let id = entity.id();
        refresh(host, id, bosses);
    }
}

/// Tells each player who just earned `boss` how much Souls Power it gave them, in purple chat.
pub fn announce(host: &mut dyn ServerHost, players: &[PlayerRef], boss: &BossAdvancement) {
    if players.is_empty() {
        return;
    }
    let line = format!(
        "{} from {}",
        advancements::bonus_line(boss.tier),
        boss.title
    );
    for player in players {
        speech::tell(host, player.entity(), &line, "light_purple");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn power_sums_each_done_boss_once() {
        let json = r#"{
  "just_another_bosses:wither": { "criteria": {}, "done": true },
  "just_another_bosses:warden": { "criteria": {}, "done": true },
  "just_another_bosses:ender_dragon": { "criteria": {}, "done": false }
}"#;
        let power = power_of(json, crate::bosses::ADVANCEMENTS);
        // The Wither and the Warden are both major bosses: 5% + 5%.
        assert!((power - 0.10).abs() < 1e-6, "{power}");
        // …and 3 + 3 toughness.
        let toughness = toughness_of(json, crate::bosses::ADVANCEMENTS);
        assert!((toughness - 6.0).abs() < 1e-9, "{toughness}");
    }
}
