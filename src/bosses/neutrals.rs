//! The registry of the neutral bosses: every mob boss this session adds, its config file, its advancement,
//! its rite and its per-tick upkeep.
//!
//! One line per mob in [`PROFILES`]; everything else is shared (`profile`, `boss`, `attacks`,
//! `rite`, `death`, `sustain`). `bosses::create` only makes a boss out of a *marked* entity: a
//! rite summons it with the marker tag, so natural mobs of the same kind are left alone.
use crate::common::neutral::{boss, death, profile, rite, sustain};
#[allow(unused_imports)]
use super::{cave_spider, drowned, enderman, iron_golem, spider, wolf};


use mod_api::Host;

use crate::common::advancements::BossAdvancement;
use crate::common::boss::Boss;

use profile::Profile;

/// The reach most of these bosses aim and count fighters within (a profile may set its own).
pub const REACH: f64 = 46.0;

/// Every the `common::neutral` brain boss, in the order its advancements are shown.
pub(crate) static PROFILES: &[&Profile] = &[
    &iron_golem::PROFILE,
    &enderman::PROFILE,
    &spider::PROFILE,
    &cave_spider::PROFILE,
    &drowned::PROFILE,
    &wolf::PROFILE,
];

/// The boss logic for entity `id` of `kind`, when it's a rite's (marked) boss.
pub fn create(host: &dyn Host, kind: &str, id: u32) -> Option<Box<dyn Boss>> {
    let profile = PROFILES.iter().copied().find(|profile| profile.kind == kind)?;
    if !is_marked(host, id, profile) {
        return None;
    }
    Some(Box::new(boss::MobBoss::new(profile, id)))
}

/// Whether `id` is this profile's boss: a rite put its marker on it, or it rose as a later phase
/// (the phase tag is its identity across a reload).
fn is_marked(host: &dyn Host, id: u32, profile: &Profile) -> bool {
    if let Some(entity) = host.entity(id) {
        // A later phase rose from `common::phases` with its phase tag (its identity), which a
        // plain host can read even though `phases::saved_phase` needs the server host.
        let tagged = entity
            .tags(host)
            .is_some_and(|tags| tags.iter().any(|tag| tag.starts_with("just_another_bosses.phase_")));
        if tagged {
            return true;
        }
        return entity
            .tags(host)
            .is_some_and(|tags| tags.iter().any(|tag| tag == profile.marker));
    }
    false
}

/// The advancement of the the `common::neutral` brain boss of entity `kind`, when there is one.
pub fn advancement_for_kind(kind: &str) -> Option<&'static BossAdvancement> {
    PROFILES
        .iter()
        .find(|profile| profile.kind == kind)
        .map(|profile| profile.advancement)
}

/// Every the `common::neutral` brain config file: its name and default text.
pub fn configs() -> Vec<(&'static str, String)> {
    PROFILES
        .iter()
        .map(|profile| (profile.name, profile.config_text()))
        .collect()
}

/// A dropped item joined a level: watch it if it may be a rite's offering.
pub fn on_item(host: &mut dyn mod_api::ServerHost, entity: mod_api::EntityRef, dimension: &str) {
    rite::on_item(host, entity, dimension);
}

/// Once per server tick: offerings looking for altars, rites playing, temporary adds, and death
/// bursts.
pub fn tick(host: &mut dyn mod_api::ServerHost) {
    rite::tick_offerings(host);
    rite::tick_pending(host);
    rite::tick_rituals(host);
    sustain::tick(host);
    death::tick(host);
}

/// The server is stopping: a rite not yet summoned, its pieces, the adds and the death bursts go
/// with the world.
pub fn forget(host: &mut dyn mod_api::ServerHost) {
    rite::forget(host);
    sustain::forget(host);
    death::forget(host);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_profile_is_in_the_tab_and_has_a_rite() {
        for profile in PROFILES {
            assert!(
                crate::bosses::ADVANCEMENTS
                    .iter()
                    .any(|advancement| advancement.key == profile.advancement.key),
                "{} is missing from the tab",
                profile.name
            );
            assert!(profile.rite().is_some(), "{} has no rite", profile.name);
        }
        let mut names: Vec<&str> = PROFILES.iter().map(|p| p.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), PROFILES.len(), "duplicate config files");
    }

    #[test]
    fn no_rite_needs_the_end_it_helps_seal() {
        // The End is closed until every earnable boss advancement is held, so a rite built
        // from End-only materials could never be completed.
        const END_ONLY: &[&str] = &[
            "minecraft:end_stone",
            "minecraft:end_stone_bricks",
            "minecraft:purpur_block",
            "minecraft:purpur_pillar",
            "minecraft:chorus_flower",
            "minecraft:chorus_plant",
            "minecraft:dragon_egg",
            "minecraft:dragon_head",
            "minecraft:elytra",
            "minecraft:shulker_shell",
            "minecraft:end_crystal",
        ];
        for profile in PROFILES {
            let (grid, offering, _) = profile.rite().expect("every boss has a rite");
            for row in grid {
                for cell in row {
                    if let Some(id) = cell {
                        assert!(
                            !END_ONLY.contains(id),
                            "{}'s rite uses End-only {id}",
                            profile.name
                        );
                    }
                }
            }
            assert!(
                !END_ONLY.contains(&offering),
                "{}'s offering is End-only {offering}",
                profile.name
            );
        }
    }

    #[test]
    fn shields_stop_only_direct_physical_blows() {
        use crate::common::damage::Kind;
        use crate::common::neutral::profile::Shape;

        let mut total = 0;
        for profile in PROFILES {
            let mut blockable = 0;
            for ability in profile.abilities {
                if ability.blockable {
                    blockable += 1;
                    total += 1;
                    assert!(
                        matches!(ability.kind, Kind::Physical),
                        "{}/{}: a Soul blow can't be shielded",
                        profile.name,
                        ability.section
                    );
                    assert!(
                        matches!(
                            ability.shape,
                            Shape::Cleave | Shape::Dash | Shape::Volley | Shape::Cross | Shape::Blink
                        ),
                        "{}/{}: only direct blows take a shield facing",
                        profile.name,
                        ability.section
                    );
                }
            }
            assert!(
                blockable <= 2,
                "{}: {blockable} blockable abilities (most of the kit shouldn't block)",
                profile.name
            );
            assert!(
                profile.abilities.iter().any(|ability| !ability.blockable),
                "{}: every ability is blockable",
                profile.name
            );
        }
        assert!(total >= 4, "too few blockable blows across the roster");
    }

    #[test]
    fn every_boss_has_one_name_everywhere() {
        for profile in PROFILES {
            let name = profile.advancement.title;
            assert_eq!(
                profile.own_name, name,
                "{}: own name differs from its advancement title",
                profile.name
            );
            for phase in profile.phases {
                assert_eq!(
                    phase.name, name,
                    "{}: phase {} uses a name other than {:?}",
                    profile.name, phase.key, name
                );
            }
        }
    }

    #[test]
    fn every_boss_has_its_own_shapes_and_cues() {
        use std::collections::HashSet;

        let mut cues: HashSet<Vec<(i32, &'static str, u32, u32)>> = HashSet::new();
        let mut used_shapes: std::collections::HashMap<crate::common::neutral::profile::Shape, usize> =
            Default::default();
        for profile in PROFILES {
            let mut own: HashSet<crate::common::neutral::profile::Shape> = HashSet::new();
            for ability in profile.abilities {
                assert!(
                    own.insert(ability.shape),
                    "{}: {} repeats a shape inside one kit",
                    profile.name,
                    ability.section
                );
                *used_shapes.entry(ability.shape).or_default() += 1;
                let cue: Vec<(i32, &'static str, u32, u32)> = ability
                    .cue
                    .iter()
                    .map(|layer| (layer.at, layer.sound, layer.pitch.to_bits(), layer.volume.to_bits()))
                    .collect();
                assert!(!cue.is_empty(), "{}: {} has no cue", profile.name, ability.section);
                assert!(
                    cues.insert(cue),
                    "{}: {} shares its cue with another ability",
                    profile.name,
                    ability.section
                );
            }
        }
        for (shape, count) in used_shapes {
            assert!(
                count <= 3,
                "{shape:?} is reused by {count} bosses; each kit should be recognisable"
            );
        }
    }
}
