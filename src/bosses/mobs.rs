//! The mob bosses' registry: every boss that runs on the shared mob brain
//! (`common::mob::boss::MobBoss`), its config file, and its entry in the advancement tab. Each
//! boss's own folder (`bosses/<boss>/`) describes it and holds its kit.
use mod_api::{Host, MobSpawnedEvent, ServerHost};
use std::sync::OnceLock;

use crate::common::advancements::BossAdvancement;
use crate::common::boss::Boss;



use crate::common::mob::{boss, effects, profile, promote, rite};
use profile::Profile;
use super::{blaze, bogged, breeze, creaking, creeper, elder_guardian, endermite, evoker, ghast, guardian, hoglin, husk, magma_cube, parched, phantom};

/// Every the `common::mob` brain boss, in the order the tab lists them.
pub static PROFILES: &[&Profile] = &[
    &blaze::PROFILE,
    &bogged::PROFILE,
    &breeze::PROFILE,
    &creaking::PROFILE,
    &creeper::PROFILE,
    &elder_guardian::PROFILE,
    &endermite::PROFILE,
    &evoker::PROFILE,
    &ghast::PROFILE,
    &guardian::PROFILE,
    &hoglin::PROFILE,
    &husk::PROFILE,
    &magma_cube::PROFILE,
    &parched::PROFILE,
    &phantom::PROFILE,
];

/// The the `common::mob` brain profile of `kind`, by a direct match: this runs on every entity join and every
/// damage event in the world, so it does not walk the profile list.
fn profile_for_kind(kind: &str) -> Option<&'static Profile> {
    Some(match kind {
        blaze::KIND => &blaze::PROFILE,
        bogged::KIND => &bogged::PROFILE,
        breeze::KIND => &breeze::PROFILE,
        creaking::KIND => &creaking::PROFILE,
        creeper::KIND => &creeper::PROFILE,
        elder_guardian::KIND => &elder_guardian::PROFILE,
        endermite::KIND => &endermite::PROFILE,
        evoker::KIND => &evoker::PROFILE,
        ghast::KIND => &ghast::PROFILE,
        guardian::KIND => &guardian::PROFILE,
        hoglin::KIND => &hoglin::PROFILE,
        husk::KIND => &husk::PROFILE,
        magma_cube::KIND => &magma_cube::PROFILE,
        parched::KIND => &parched::PROFILE,
        phantom::KIND => &phantom::PROFILE,
        _ => return None,
    })
}

/// The boss of a newly joined entity `kind` with id `id`, when it carries a the `common::mob` brain marker.
pub fn create(host: &dyn Host, kind: &str, id: u32) -> Option<Box<dyn Boss>> {
    let profile = profile_for_kind(kind)?;
    if !is_marked(host, id, profile.marker) {
        return None;
    }
    Some(Box::new(boss::MobBoss::new(profile, id)))
}

/// The advancement of the boss for entity `kind`, when the `common::mob` brain owns that kind.
pub fn advancement_for_kind(kind: &str) -> Option<&'static BossAdvancement> {
    profile_for_kind(kind).map(|profile| &profile.advancement)
}

/// Every the `common::mob` brain boss's config file and default text. The default texts are built once and
/// reused: `load_config` asks for them on every config file load.
pub fn configs() -> Vec<(&'static str, String)> {
    static CACHE: OnceLock<Vec<(&'static str, String)>> = OnceLock::new();
    CACHE
        .get_or_init(|| {
            PROFILES
                .iter()
                .map(|profile| (profile.name, config_text(profile)))
                .collect()
        })
        .clone()
}

/// A world-spawned mob may become its boss. Returns it for the tracker (the Creaking case is
/// summoned fresh, so `entity_join_level` makes that one).
pub fn on_spawned(
    host: &mut dyn ServerHost,
    event: &MobSpawnedEvent<'_>,
) -> Option<(String, u32, Box<dyn Boss>)> {
    let (_, id, boss) = promote::on_spawned(host, event, PROFILES)?;
    Some((event.dimension.to_owned(), id, boss))
}

/// Ticks the common::mob brain's fight effects (the death bursts and the rites). Called once per server tick.
pub fn tick(host: &mut dyn ServerHost) {
    effects::tick(host);
    rite::tick(host);
}

/// The server is stopping: remove what a fight or a rite still has out.
pub fn forget(host: &mut dyn ServerHost) {
    effects::forget(host);
    rite::forget(host);
}

/// Watches a dropped item that could be a the `common::mob` brain offering.
pub fn on_item(host: &mut dyn ServerHost, entity: mod_api::EntityRef, dimension: &str) {
    rite::on_item(host, entity, dimension);
}

/// Whether entity `id` carries `marker`.
pub fn is_marked(host: &dyn Host, id: u32, marker: &str) -> bool {
    host.entity(id)
        .and_then(|entity| entity.tags(host))
        .is_some_and(|tags| tags.iter().any(|tag| tag == marker))
}

/// One boss's whole config file, generated from its profile and ability defaults.
pub fn config_text(profile: &Profile) -> String {
    let mut text = format!(
        "# {}. Saved changes apply within a second.\n\n[boss]\n",
        profile.title
    );
    text.push_str(&crate::common::health::config(profile.health_scale));
    text.push_str(crate::common::cadence::CONFIG);
    text.push_str(
        "# Extra armor below a share of health (0 for none: the body's base_armor is the stat).\n\
         armor_below_health = 0\n\
         armor = 0\n\
         armor_toughness = 0\n",
    );
    text.push_str(
        "# The opening after a signature attack, in seconds.\n\
         recovery_seconds = 1.5\n\
         # The first mini-boss phase's cadence: 1.0 is as set, lower is slower.\n\
         phase1_rate = 0.75\n\
         # Below half health: faster (higher is faster).\n\
         enraged_rate = 1.25\n",
    );
    text.push_str(&format!(
        "\n[body]\n\
         # Its hide beneath any gear, and its own blow between signature attacks.\n\
         base_armor = {}\n\
         base_toughness = {}\n\
         knockback_resistance = {}\n\
         melee_damage = {}\n",
        profile.base_armor, profile.base_toughness, profile.knockback, profile.melee_damage
    ));
    text.push_str(&format!(
        "\n[spawn]\n\
         # Chance a world-spawned mob of this kind becomes the boss (0 to 1).\n\
         chance = {}\n\
         # true: only world spawning counts; false: pearls and the like too.\n\
         natural_only = {}\n",
        profile.spawn_chance, profile.natural_only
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
    for ability in profile.abilities {
        text.push('\n');
        text.push_str(&ability.pattern.config(ability.name));
    }
    if let Some(kit) = profile.kit {
        text.push('\n');
        text.push_str(&kit.config());
    }
    text
}

/// How many abilities `profile` has: its kit's, or its shared patterns'.
pub fn ability_count(profile: &Profile) -> usize {
    profile.kit.map_or(profile.abilities.len(), |kit| kit.count())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_profile_is_unique_and_has_four_to_six_abilities() {
        assert_eq!(PROFILES.len(), 15);
        for (index, profile) in PROFILES.iter().enumerate() {
            assert!(
                (4..=6).contains(&ability_count(profile)),
                "{}: {} abilities",
                profile.name,
                ability_count(profile)
            );
            assert!(profile.phases.len() <= 2, "{}", profile.name);
            assert!(profile.showpiece.count >= 1, "{}", profile.name);
            assert!(!profile.showpiece.display.is_empty(), "{}", profile.name);
            assert!(profile.showpiece.radius > 0.0, "{}", profile.name);
            match profile.rite {
                Some(rite) => {
                    assert!(rite.count > 0, "{}", profile.name);
                    assert!(!rite.block.is_empty(), "{}", profile.name);
                    assert!(!rite.offering.is_empty(), "{}", profile.name);
                    assert!(
                        matches!(
                            profile.advancement.encounter,
                            crate::common::advancements::Encounter::Rite { .. }
                        ),
                        "{}",
                        profile.name
                    );
                }
                None => assert!(
                    matches!(
                        profile.advancement.encounter,
                        crate::common::advancements::Encounter::Lingering(_)
                    ),
                    "{}",
                    profile.name
                ),
            }
            assert!(
                profile.half_pool.iter().all(|i| *i < ability_count(profile)),
                "{}",
                profile.name
            );
            assert!(
                profile
                    .phase1_pool
                    .iter()
                    .all(|i| *i < ability_count(profile)),
                "{}",
                profile.name
            );
            for other in PROFILES.iter().skip(index + 1) {
                assert_ne!(profile.kind, other.kind);
                assert_ne!(profile.name, other.name);
                assert_ne!(profile.advancement.key, other.advancement.key);
            }
        }
    }

    #[test]
    fn shields_stop_only_a_physical_minority() {
        let mut any = false;
        for profile in PROFILES.iter().filter(|p| p.kit.is_none()) {
            let mut blockable = 0;
            for ability in profile.abilities {
                let (can_block, kind) = match &ability.pattern {
                    profile::Pattern::Line(spec) => (spec.blockable, spec.kind),
                    profile::Pattern::Volley(spec) => (spec.blockable, spec.kind),
                    _ => (false, crate::common::damage::Kind::Physical),
                };
                if can_block {
                    assert_eq!(
                        kind,
                        crate::common::damage::Kind::Physical,
                        "{} {}",
                        profile.name,
                        ability.name
                    );
                    blockable += 1;
                    any = true;
                }
            }
            assert!(
                blockable * 2 <= profile.abilities.len(),
                "{}: {} of {} blockable",
                profile.name,
                blockable,
                profile.abilities.len()
            );
            assert!(
                blockable < profile.abilities.len(),
                "{} has no unblockable move",
                profile.name
            );
        }
        assert!(any);
    }

    #[test]
    fn every_kind_finds_its_profile_directly() {
        for profile in PROFILES {
            let found = profile_for_kind(profile.kind).expect(profile.name);
            assert_eq!(found.name, profile.name);
            assert_eq!(found.advancement.key, profile.advancement.key);
        }
        assert!(profile_for_kind("minecraft:not_a_mob").is_none());
    }

    #[test]
    fn every_ritual_is_the_same_ring_and_matches_its_advancement() {
        for profile in PROFILES {
            let Some(rite) = profile.rite else {
                assert!(
                    matches!(
                        profile.advancement.encounter,
                        crate::common::advancements::Encounter::Lingering(_)
                    ),
                    "{}",
                    profile.name
                );
                continue;
            };
            let grid = profile::rite_grid(rite.block);
            assert_eq!(
                grid.iter().flatten().filter(|cell| cell.is_some()).count(),
                8,
                "{}",
                profile.name
            );
            assert!(grid[1][1].is_none(), "{}", profile.name);
            if let crate::common::advancements::Encounter::Rite {
                grid: shown,
                offering,
                ..
            } = profile.advancement.encounter
            {
                assert_eq!(shown, grid, "{}", profile.name);
                assert_eq!(
                    offering,
                    Some((rite.offering, rite.count)),
                    "{}",
                    profile.name
                );
            }
        }
    }

    #[test]
    fn every_config_parses_and_reads_back_its_ability_sections() {
        for profile in PROFILES {
            let text = config_text(profile);
            let (values, warnings) = crate::common::config::parse(&text);
            assert!(warnings.is_empty(), "{}: {warnings:?}", profile.name);
            assert!(values.number("spawn.chance", -1.0) >= 0.0, "{}", profile.name);
            for ability in profile.abilities {
                let _ = ability.pattern.load(&values, ability.name);
            }
        }
    }
}
