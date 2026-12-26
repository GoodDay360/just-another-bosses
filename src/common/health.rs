//! Boss health, for every boss: an effective-health multiplier, grown for each extra player in
//! the fight (as Elden Ring scales a boss for co-op).
//!
//! It works by dividing the damage a boss takes, not by raising its max health: vanilla caps max
//! health at 1024, a scaled boss passes that quickly, and a divided hit drains the boss bar just
//! as more health would. It also changes nothing saved on the entity, so there's nothing to clean
//! up, and the scale can follow players joining and leaving the fight.
//!
//! Each boss's config file has, in `[boss]` (`CONFIG` below, with these defaults):
//! - `health_scale`: the whole fight's health, in times vanilla's with one player (3 = three
//!   times as many hits). Its phases split it (`common::phases`, `health_percent`);
//! - `extra_player_health_scale`: added, as a share of `health_scale`, per extra player;
//! - `max_scaled_players`: the most players that count (bystanders near a fight count too).
//!
//! A boss calls `update` from its tick (`Scaling::tick` does it every second) and `clear` from
//! its `clean_up`; `src/lib.rs`'s `living_damage_pre` applies the scale.
use std::collections::HashMap;
use std::sync::Mutex;

use crate::common::boss::Ctx;
use crate::common::config;

/// Defaults for every boss; a boss's own file can set others.
pub const HEALTH_SCALE: f64 = 3.0;

/// The roster's global hide, tuned against a Sharpness V (11) and Smite V (~20.5) sword: every
/// boss except the Wither and the Warden fights with this much more health on top of its own
/// `health_scale`, and never below [`MIN_EFFECTIVE_HEALTH`] effective health for one player.
/// Undead bosses get a little more still so Smite V doesn't melt them.
pub const ROSTER_HEALTH_BOOST: f64 = 1.35;
pub const UNDEAD_HEALTH_BOOST: f64 = 1.25;
pub const MIN_EFFECTIVE_HEALTH: f64 = 700.0;

/// Kinds a damage enchantment specializes against (Bane of Arthropods V, Impaling V) get the
/// same extra hide as the undead do against Smite V: `#minecraft:arthropod` and the aquatic
/// bosses (drowned, guardians), so no enchanted sword melts a boss in a handful of hits.
const ARTHROPOD_KINDS: &[&str] = &[
    "minecraft:spider",
    "minecraft:cave_spider",
    "minecraft:silverfish",
    "minecraft:endermite",
];
const AQUATIC_KINDS: &[&str] = &[
    "minecraft:drowned",
    "minecraft:guardian",
    "minecraft:elder_guardian",
];

/// Whether a damage enchantment specializes against `kind` (Smite, Bane, Impaling).
pub fn specialized_against(kind: &str) -> bool {
    crate::common::undead::is_undead(kind)
        || ARTHROPOD_KINDS.contains(&kind)
        || AQUATIC_KINDS.contains(&kind)
}

/// Bosses left on their own numbers: the Wither and the Warden are never retuned.
pub fn exempt_from_roster_boost(name: &str) -> bool {
    matches!(name, "wither" | "warden")
}

/// The roster's extra armor and toughness: light hides get +7 armor and +3 toughness, already
/// heavy ones +4 armor and +2 toughness (capped at vanilla's attribute limits). The Wither's
/// and Warden's numbers pass through untouched.
pub fn boss_hide(name: &str, armor: f64, toughness: f64) -> (f64, f64) {
    if exempt_from_roster_boost(name) {
        return (armor, toughness);
    }
    let armor = armor + if armor < 8.0 { 7.0 } else { 4.0 };
    let toughness = toughness + if toughness < 4.0 { 3.0 } else { 2.0 };
    (armor.min(30.0), toughness.min(20.0))
}
pub const EXTRA_PLAYER_HEALTH_SCALE: f64 = 0.125;
pub const MAX_SCALED_PLAYERS: usize = 6;

/// The `[boss]` lines with `health_scale` set to `scale`: a boss whose armor already carries its
/// durability can start lower than the default. Otherwise the same as [`CONFIG`].
pub fn config(scale: f64) -> String {
    format!(
        "\
# The whole fight's health, in times vanilla's (every phase together): {scale} takes {scale}
# times as many hits as vanilla. Each phase's health_percent says how much of it that phase gets.
health_scale = {scale}
# Added per extra player in the fight, as a share of health_scale: 0.125 makes two players
# face 1.125 times the health, four players 1.375 times. 0 for no scaling.
extra_player_health_scale = 0.125
# The most players that count toward it (anyone in survival nearby counts, watching or not).
# 0 for no cap.
max_scaled_players = 6
"
    )
}

/// The `[boss]` lines every boss's config file starts with.
pub const CONFIG: &str = "\
# The whole fight's health, in times vanilla's (every phase together): 3 takes three times as
# many hits as vanilla. Each phase's health_percent says how much of it that phase gets.
health_scale = 3.0
# Added per extra player in the fight, as a share of health_scale: 0.125 makes two players
# face 1.125 times the health, four players 1.375 times. 0 for no scaling.
extra_player_health_scale = 0.125
# The most players that count toward it (anyone in survival nearby counts, watching or not).
# 0 for no cap.
max_scaled_players = 6
";

/// Damage types the scale never touches, so `/kill` and the void still work.
const UNSCALED: &[&str] = &["minecraft:generic_kill", "minecraft:out_of_world"];

/// How often (ticks) a boss recounts the players in its fight.
const RECOUNT: i32 = 20;

/// Each scaled boss's scale, by entity id (vanilla's ids are unique across dimensions). Read by
/// the damage hook, which can run inside a boss's tick: never hold it across a host call.
static SCALES: Mutex<Option<HashMap<u32, f32>>> = Mutex::new(None);

fn scales() -> std::sync::MutexGuard<'static, Option<HashMap<u32, f32>>> {
    SCALES
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The scale for `players` players in the fight (none counts as one), counting at most
/// `max_players` of them (0: no cap).
pub fn scale_for(health_scale: f64, extra_player: f64, players: usize, max_players: usize) -> f32 {
    let players = if max_players > 0 {
        players.min(max_players)
    } else {
        players
    };
    let extra = players.saturating_sub(1) as f64;
    (health_scale * (1.0 + extra_player * extra)).max(0.01) as f32
}

/// Sets boss `id`'s scale.
pub fn update(id: u32, scale: f32) {
    scales().get_or_insert_with(HashMap::new).insert(id, scale);
}

/// Boss `id` takes no damage until its next `update` (a phase transition).
/// Whether entity `id` is a boss in a fight (its health is being scaled). Hook-safe.
pub fn is_boss(id: u32) -> bool {
    scales().as_ref().is_some_and(|map| map.contains_key(&id))
}

pub fn set_invulnerable(id: u32) {
    update(id, f32::INFINITY);
}

/// Boss `id` is no longer scaled: call from its `clean_up`.
pub fn clear(id: u32) {
    if let Some(map) = scales().as_mut() {
        map.remove(&id);
    }
}

/// The damage entity `id` should take of `damage` (already past armor) of `damage_type`.
/// Whether boss `id` can't be hurt right now (shielded or rising): `src/lib.rs` refuses the
/// hit outright, so it neither flinches nor is pushed. `/kill` and the void still go through.
pub fn shrugs_off(id: u32, damage_type: &str) -> bool {
    !UNSCALED.contains(&damage_type)
        && scales()
            .as_ref()
            .and_then(|scales| scales.get(&id).copied())
            .is_some_and(f32::is_infinite)
}

pub fn scaled_damage(id: u32, damage_type: &str, damage: f32) -> Option<f32> {
    if UNSCALED.contains(&damage_type) {
        return None;
    }
    let scale = scales().as_ref()?.get(&id).copied()?;
    Some(damage / scale)
}

/// Keeps one boss's scale current: give it the boss's config name and fight reach.
pub struct Scaling {
    name: &'static str,
    reach: f64,
    /// `boss.health_scale`'s default when the file lacks it (the boss's own, not the global).
    default_scale: f64,
    countdown: i32,
}

impl Scaling {
    pub fn new(name: &'static str, reach: f64) -> Self {
        Self::with_scale(name, reach, HEALTH_SCALE)
    }

    /// Its scale defaults to `default_scale` when the config file has no `boss.health_scale`.
    pub fn with_scale(name: &'static str, reach: f64, default_scale: f64) -> Self {
        Self {
            name,
            reach,
            default_scale,
            countdown: 0,
        }
    }

    /// Call every tick with the current phase's share of the fight's health (0 to 1; the one
    /// phase of a boss without phases: 1). Once a second it recounts the players in the fight
    /// and sets the scale. Each phase is a fresh entity at full vanilla health, so the phase's
    /// hits are divided by `health_scale × share`.
    pub fn tick(&mut self, cx: &Ctx<'_>, share: f64) {
        self.countdown -= 1;
        if self.countdown > 0 {
            return;
        }
        self.countdown = RECOUNT;
        let values = config::current(self.name);
        let health_scale = values.ranged("boss.health_scale", self.default_scale, 0.01, 1000.0);
        let extra = values.ranged(
            "boss.extra_player_health_scale",
            EXTRA_PLAYER_HEALTH_SCALE,
            0.0,
            100.0,
        );
        let max_players = values.count("boss.max_scaled_players", MAX_SCALED_PLAYERS, 0, 1000);
        let players = cx.fighters(self.reach).len();
        // First the whole fight's health for these players, then this phase's share of it.
        let mut fight = f64::from(scale_for(health_scale, extra, players, max_players));
        if !exempt_from_roster_boost(self.name) {
            let capped = if max_players > 0 {
                players.min(max_players)
            } else {
                players
            };
            let factor = 1.0 + extra * capped.saturating_sub(1) as f64;
            fight *= ROSTER_HEALTH_BOOST;
            // A floor in effective health so small vanilla bodies (a Creaking's 1 HP, a Ghast's
            // 10) aren't melted by one Sharpness V sword; scales with the same player count.
            let vanilla = f64::from(cx.living.max_health(&*cx.host).unwrap_or(20.0)).max(1.0);
            let floor = MIN_EFFECTIVE_HEALTH * factor / vanilla;
            if fight < floor {
                fight = floor;
            }
            // Kinds a specialized damage enchantment (Smite V, Bane V, Impaling V) targets
            // take a few more hits still.
            let kind = cx
                .entity
                .kind(&*cx.host)
                .map(|kind| kind.id(&*cx.host).as_str().to_owned());
            if kind.as_deref().is_some_and(specialized_against) {
                fight *= UNDEAD_HEALTH_BOOST;
            }
        }
        update(cx.entity.id(), (fight * share) as f32);
    }

    /// Recount at the next tick (the phase changed).
    pub fn refresh(&mut self) {
        self.countdown = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_scale_grows_a_quarter_per_extra_player() {
        assert_eq!(scale_for(3.0, 0.25, 0, 6), 3.0);
        assert_eq!(scale_for(3.0, 0.25, 1, 6), 3.0);
        assert_eq!(scale_for(3.0, 0.25, 2, 6), 3.75);
        assert_eq!(scale_for(3.0, 0.25, 5, 6), 6.0);
    }

    #[test]
    fn only_the_capped_number_of_players_count() {
        assert_eq!(scale_for(3.0, 0.25, 6, 6), 6.75);
        assert_eq!(scale_for(3.0, 0.25, 30, 6), 6.75);
        // 0: no cap.
        assert_eq!(scale_for(3.0, 0.25, 9, 0), 9.0);
    }

    #[test]
    fn the_roster_boost_spares_the_wither_and_warden() {
        assert!(exempt_from_roster_boost("wither"));
        assert!(exempt_from_roster_boost("warden"));
        assert!(!exempt_from_roster_boost("vindicator"));
        assert_eq!(boss_hide("wither", 2.0, 1.0), (2.0, 1.0));
        assert_eq!(boss_hide("warden", 3.0, 2.0), (3.0, 2.0));
        // Light hides get the larger boost; heavy hides a smaller one, capped at vanilla's max.
        assert_eq!(boss_hide("blaze", 3.0, 1.0), (10.0, 4.0));
        assert_eq!(boss_hide("vindicator", 16.0, 5.0), (20.0, 7.0));
        assert_eq!(boss_hide("piglin_brute", 29.0, 19.0), (30.0, 20.0));
    }

    #[test]
    fn enchanted_sword_targets_get_the_extra_hide() {
        assert!(specialized_against("minecraft:zombie"));
        assert!(specialized_against("minecraft:wither_skeleton"));
        assert!(specialized_against("minecraft:spider"));
        assert!(specialized_against("minecraft:cave_spider"));
        assert!(specialized_against("minecraft:silverfish"));
        assert!(specialized_against("minecraft:endermite"));
        assert!(specialized_against("minecraft:drowned"));
        assert!(specialized_against("minecraft:guardian"));
        assert!(specialized_against("minecraft:elder_guardian"));
        assert!(!specialized_against("minecraft:vindicator"));
        assert!(!specialized_against("minecraft:blaze"));
    }

    #[test]
    fn an_invulnerable_boss_refuses_every_hit_but_kill_and_void() {
        update(91, 3.0);
        assert!(!shrugs_off(91, "minecraft:player_attack"));
        set_invulnerable(91);
        assert!(shrugs_off(91, "minecraft:player_attack"));
        assert!(!shrugs_off(91, "minecraft:generic_kill"));
        assert!(!shrugs_off(91, "minecraft:out_of_world"));
        clear(91);
        assert!(!shrugs_off(91, "minecraft:player_attack"));
    }

    #[test]
    fn hits_are_divided_except_kill_and_void() {
        update(9_001, 4.0);
        assert_eq!(
            scaled_damage(9_001, "minecraft:player_attack", 8.0),
            Some(2.0)
        );
        assert_eq!(scaled_damage(9_001, "minecraft:generic_kill", 8.0), None);
        assert_eq!(scaled_damage(9_002, "minecraft:player_attack", 8.0), None);
        clear(9_001);
        assert_eq!(scaled_damage(9_001, "minecraft:player_attack", 8.0), None);
    }
}
