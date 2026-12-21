//! The registry of the passive bosses: boss versions of the Wither and of neutral or passive mobs. The one
//! generic brain is [`boss::MobBoss`]; each mob module only describes itself, and [`rite`]
//! raises it from a vanilla-block altar.
//!
//! Every boss here is called by a rite unless the vanilla world already summons it (the Wither,
//! which keeps its soul-sand-and-skulls structure). The rite's altar and offering are shown in
//! `/boss`; its numbers live in the boss's config file under `config/just_another_bosses/`.
use crate::common::passive::{boss, effects, fx, profile, rite};
#[allow(unused_imports)]
use super::{copper_golem, piglin, polar_bear, sniffer, snow_golem, zombified_piglin};
use mod_api::{Host, Registrar, ServerHost};

use crate::common::advancements::BossAdvancement;
use crate::common::boss::Boss;



use profile::Profile;

/// Every the `common::passive` brain boss, in the order the tab lists them.
pub static PROFILES: &[&Profile] = &[
    &piglin::PROFILE,
    &zombified_piglin::PROFILE,
    &polar_bear::PROFILE,
    &snow_golem::PROFILE,
    &copper_golem::PROFILE,
    &sniffer::PROFILE,
];

/// The boss of a newly joined entity `kind` with id `id`, when it carries a the `common::passive` brain marker
/// (or is a later phase that [`common::phases`] raised for a the `common::passive` brain mini-boss).
pub fn create(host: &dyn Host, kind: &str, id: u32) -> Option<Box<dyn Boss>> {
    let profile = PROFILES.iter().copied().find(|profile| profile.kind == kind)?;
    let tags = host.entity(id)?.tags(host)?;
    let marked = tags.iter().any(|tag| tag == profile.marker);
    // A later phase raised by `common::phases` carries the phase tag but not the marker.
    let raised = tags
        .iter()
        .any(|tag| tag.starts_with("just_another_bosses.phase_"));
    if !marked && !raised {
        return None;
    }
    Some(Box::new(boss::MobBoss::new(profile, id)))
}

/// The advancement of the boss for entity `kind`, when the `common::passive` brain owns that kind.
pub fn advancement_for_kind(kind: &str) -> Option<&'static BossAdvancement> {
    PROFILES
        .iter()
        .find(|profile| profile.kind == kind)
        .map(|profile| &profile.advancement)
}

/// Every the `common::passive` brain boss's config file and default text.
pub fn configs() -> Vec<(&'static str, String)> {
    PROFILES
        .iter()
        .map(|profile| (profile.name, config_text(profile)))
        .collect()
}

/// Registers the particles this session's bosses need.
pub fn register(r: &mut dyn Registrar) {
    fx::register(r);
}

/// A dropped item joined a level: it may be a rite's offering.
pub fn on_item(host: &mut dyn ServerHost, entity: mod_api::EntityRef, dimension: &str) {
    rite::on_item(host, entity, dimension);
}

/// Ticks the session's fight effects and rites. Called once per server tick.
pub fn tick(host: &mut dyn ServerHost) {
    fx::reset_points();
    effects::tick(host);
    rite::tick(host);
}

/// The server is stopping: remove what a fight or rite still has out.
pub fn forget(host: &mut dyn ServerHost) {
    effects::forget(host);
    rite::forget(host);
}

/// One boss's whole config file, generated from its profile and ability defaults.
pub fn config_text(profile: &Profile) -> String {
    let mut text = format!(
        "# {}. Saved changes apply within a second.\n\n[boss]\n",
        profile.title
    );
    text.push_str(&crate::common::health::config(profile.health_scale));
    text.push_str(crate::common::cadence::CONFIG);
    text.push_str(&format!(
        "# Extra armor below this share of its health (0 to 1; 0 for none), and its toughness.\n\
         armor_below_health = {}\n\
         armor = {}\n\
         armor_toughness = {}\n\
         # Above half health it attacks slower; below, at full rate; at the enraged turn, faster.\n\
         calm_rate = 0.85\n\
         enraged_rate = 1.25\n\
         phase1_rate = 0.75\n\
         # The opening after a signature attack, in seconds.\n\
         recovery_seconds = 1.5\n",
        profile.armor_below, profile.armor_bonus, profile.toughness_bonus
    ));
    text.push_str(&format!(
        "\n[body]\n\
         # Its hide beneath any gear, its own blow between signature attacks, and knockback resistance.\n\
         base_armor = {}\n\
         base_toughness = {}\n\
         melee_damage = {}\n\
         knockback_resistance = {}\n",
        profile.base_armor, profile.base_toughness, profile.melee_damage, profile.knockback
    ));
    text.push_str(
        "\n[transition]\n\
         # Extra random ticks added to a mini-boss phase's delay_seconds.\n\
         jitter_seconds = 2\n",
    );
    for phase in profile.phases {
        text.push('\n');
        text.push_str(&phase.config());
    }
    if let Some(kit) = profile.kit {
        text.push('\n');
        text.push_str(&kit.config());
        return text;
    }
    for ability in profile.abilities {
        text.push('\n');
        text.push_str(&ability.pattern.config(ability.name));
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_profile_is_distinct_and_fully_described() {
        let mut kinds = Vec::new();
        let mut names = Vec::new();
        let mut keys = Vec::new();
        for profile in PROFILES {
            assert!(!kinds.contains(&profile.kind), "{}", profile.kind);
            assert!(!names.contains(&profile.name), "{}", profile.name);
            assert!(!keys.contains(&profile.advancement.key), "{}", profile.advancement.key);
            kinds.push(profile.kind);
            names.push(profile.name);
            keys.push(profile.advancement.key);
            let count = profile
                .kit
                .map_or(profile.abilities.len(), |kit| kit.count());
            assert!(
                (4..=6).contains(&count),
                "{} has {} abilities",
                profile.name,
                count
            );
            assert_eq!(
                profile.advancement.encounter,
                crate::common::advancements::Encounter::Altar(profile.rite.altar),
                "{} rite",
                profile.name
            );
            assert!(profile.health_scale > 0.0);
            for index in profile.half_pool.iter().chain(profile.phase1_pool) {
                assert!(*index < count, "{} pool", profile.name);
            }
            let shares: f64 = profile
                .phases
                .iter()
                .map(|phase| phase.health_percent)
                .sum();
            assert!((shares - 100.0).abs() < 1e-9, "{} phase shares", profile.name);
        }
    }
}
