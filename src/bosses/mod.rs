//! The registry: which entity kinds get boss logic, and the boss each one gets.
//!
//! To overhaul another entity:
//! 1. Add a folder `bosses/<entity>/` with a `mod.rs` holding its `KIND` and a type implementing
//!    [`Boss`], and one file per attack implementing [`crate::common::boss::Attack`]
//!    (`bosses/wither/` is the example to copy).
//! 2. Add `mod <entity>;` below, one line to [`create`], and one to [`configs`] for its own
//!    config file. It starts `[boss]` with `common::health::CONFIG`, and the boss keeps a
//!    `common::health::Scaling` ticking (and clears it in `clean_up`): every boss's health
//!    scales the same way.
//! 3. Add its entry to [`ADVANCEMENTS`] (the mod's advancement tab) and call
//!    `common::advancements::grant` with its entry when it's beaten for good.
use mod_api::Host;

use crate::common::advancements::BossAdvancement;
use crate::common::boss::Boss;

pub(crate) mod ender_dragon;
pub(crate) mod skeleton;
pub(crate) mod mobs;
pub(crate) mod blaze;
pub(crate) mod bogged;
pub(crate) mod breeze;
pub(crate) mod creaking;
pub(crate) mod creeper;
pub(crate) mod elder_guardian;
pub(crate) mod endermite;
pub(crate) mod evoker;
pub(crate) mod ghast;
pub(crate) mod guardian;
pub(crate) mod hoglin;
pub(crate) mod husk;
pub(crate) mod magma_cube;
pub(crate) mod parched;
pub(crate) mod phantom;
pub(crate) mod neutrals;
pub(crate) mod cave_spider;
pub(crate) mod drowned;
pub(crate) mod enderman;
pub(crate) mod iron_golem;
pub(crate) mod spider;
pub(crate) mod wolf;
pub(crate) mod passives;
pub(crate) mod copper_golem;
pub(crate) mod piglin;
pub(crate) mod polar_bear;
pub(crate) mod sniffer;
pub(crate) mod snow_golem;
pub(crate) mod zombified_piglin;
mod warden;
mod wither;
pub(crate) mod zombie;
pub(crate) mod variants;
pub(crate) mod piglin_brute;
pub(crate) mod pillager;
pub(crate) mod ravager;
pub(crate) mod silverfish;
pub(crate) mod slime;
pub(crate) mod stray;
pub(crate) mod vex;
pub(crate) mod vindicator;
pub(crate) mod witch;
pub(crate) mod wither_skeleton;
pub(crate) mod zoglin;
pub(crate) mod zombie_villager;

/// The boss logic for a newly joined entity of `kind` with id `id`, or None for a kind the mod
/// leaves alone. A kind several creatures share (a zombie, a skeleton) is a boss only when its
/// marker tag says so.
pub fn create(host: &dyn Host, kind: &str, id: u32) -> Option<Box<dyn Boss>> {
    if let Some(boss) = mobs::create(host, kind, id) {
        return Some(boss);
    }
    // the common::neutral brain's mob bosses (marked by their rites).
    if let Some(boss) = neutrals::create(host, kind, id) {
        return Some(boss);
    }
    if let Some(boss) = passives::create(host, kind, id) {
        return Some(boss);
    }
    let boss: Box<dyn Boss> = match kind {
        ender_dragon::KIND => Box::new(ender_dragon::EnderDragon::new(id)),
        warden::KIND => Box::new(warden::Warden::new(id)),
        wither::KIND => Box::new(wither::Wither::new(id)),
        zombie::KIND if zombie::is_marked(host, id) => Box::new(zombie::Zombie::new(id)),
        skeleton::KIND if skeleton::is_marked(host, id) => Box::new(skeleton::Skeleton::new(id)),
        _ => return variants::create(host, kind, id),
    };
    Some(boss)
}

/// The advancement of the boss of entity `kind`, when the mod awards one for that kind.
pub fn advancement_for_kind(kind: &str) -> Option<&'static BossAdvancement> {
    if let Some(advancement) = mobs::advancement_for_kind(kind) {
        return Some(advancement);
    }
    if let Some(advancement) = neutrals::advancement_for_kind(kind) {
        return Some(advancement);
    }
    if let Some(advancement) = passives::advancement_for_kind(kind) {
        return Some(advancement);
    }
    match kind {
        ender_dragon::KIND => Some(&ender_dragon::ADVANCEMENT),
        wither::KIND => Some(&wither::ADVANCEMENT),
        zombie::KIND => Some(&zombie::ADVANCEMENT),
        skeleton::KIND => Some(&skeleton::ADVANCEMENT),
        warden::KIND => Some(&warden::ADVANCEMENT),
        _ => variants::advancement_for_kind(kind),
    }
}

/// Every boss's entry in the mod's advancement tab, in the order they're shown. Planned bosses
/// are listed before they're built: they can't be earned yet, but they already seal the Ender
/// Dragon (`common::gate`). When one is built, move its entry into its own module.
pub const ADVANCEMENTS: &[BossAdvancement] = &[
    blaze::ADVANCEMENT,
    bogged::ADVANCEMENT,
    breeze::ADVANCEMENT,
    creaking::ADVANCEMENT,
    creeper::ADVANCEMENT,
    elder_guardian::ADVANCEMENT,
    endermite::ADVANCEMENT,
    evoker::ADVANCEMENT,
    ghast::ADVANCEMENT,
    guardian::ADVANCEMENT,
    hoglin::ADVANCEMENT,
    husk::ADVANCEMENT,
    magma_cube::ADVANCEMENT,
    parched::ADVANCEMENT,
    phantom::ADVANCEMENT,
    wither::ADVANCEMENT,
    zombie::ADVANCEMENT,
    skeleton::ADVANCEMENT,
    warden::ADVANCEMENT,
    piglin_brute::ADVANCEMENT,
    pillager::ADVANCEMENT,
    ravager::ADVANCEMENT,
    silverfish::ADVANCEMENT,
    slime::ADVANCEMENT,
    stray::ADVANCEMENT,
    vex::ADVANCEMENT,
    vindicator::ADVANCEMENT,
    witch::ADVANCEMENT,
    wither_skeleton::ADVANCEMENT,
    zoglin::ADVANCEMENT,
    zombie_villager::ADVANCEMENT,
    // the `common::neutral` brain (appended: mob bosses, each with its own rite).
    iron_golem::ADVANCEMENT,
    enderman::ADVANCEMENT,
    spider::ADVANCEMENT,
    cave_spider::ADVANCEMENT,
    drowned::ADVANCEMENT,
    wolf::ADVANCEMENT,
    // the `common::passive` brain (appended: mob bosses, each with its own rite).
    piglin::ADVANCEMENT,
    zombified_piglin::ADVANCEMENT,
    polar_bear::ADVANCEMENT,
    snow_golem::ADVANCEMENT,
    copper_golem::ADVANCEMENT,
    sniffer::ADVANCEMENT,
    ender_dragon::ADVANCEMENT,
];


/// Every boss's config file: its name (`wither`, for `config/just_another_bosses/wither.toml`)
/// and default text.
pub fn configs() -> Vec<(&'static str, String)> {
    let mut configs = mobs::configs();
    configs.extend(vec![
        (wither::NAME, wither::config_text()),
        (warden::NAME, warden::config_text()),
        (zombie::NAME, zombie::config_text()),
        (skeleton::NAME, skeleton::config_text()),
        (ender_dragon::NAME, ender_dragon::config_text()),
    ]);
    configs.extend(variants::configs());
    configs.extend(neutrals::configs());
    configs.extend(passives::configs());
    configs.push((crate::common::sizes::NAME, crate::common::sizes::config_text()));
    configs
}

#[cfg(test)]
mod tests {
    use crate::common::config;

    #[test]
    fn every_default_config_parses_cleanly() {
        for (name, text) in super::configs() {
            let (values, warnings) = config::parse(&text);
            assert!(warnings.is_empty(), "{name}: {warnings:?}");
            if name == crate::common::sizes::NAME {
                continue;
            }
            let scale = values.number("boss.extra_player_health_scale", -1.0);
            assert_eq!(
                scale,
                crate::common::health::EXTRA_PLAYER_HEALTH_SCALE,
                "{name}"
            );
        }
    }
}

/// Keystones placed since the last tick: each wakes the altar it completes (`common::altar`).
pub fn tick_keystones(host: &mut dyn mod_api::ServerHost) {
    use crate::common::{altar, mob, neutral, passive};
    let found = altar::take_keystones(host, |block| {
        mob::rite::is_keystone(block)
            || variants::is_keystone(block)
            || neutral::rite::is_keystone(block)
            || passive::rite::is_keystone(block)
    });
    for keystone in &found {
        let _ = mob::rite::on_keystone(host, keystone)
            || variants::on_keystone(host, keystone)
            || neutral::rite::on_keystone(host, keystone)
            || passive::rite::on_keystone(host, keystone);
    }
}

#[cfg(test)]
mod bespoke_tests {
    /// No boss rides the shared rite or the shared rift rise: every one brings its own show.
    #[test]
    fn every_boss_has_its_own_rite_and_rise() {
        for profile in super::mobs::PROFILES {
            let kit = profile.kit.unwrap_or_else(|| panic!("{} has no kit", profile.name));
            assert!(kit.rite([0.0; 3]).is_some(), "{}: shared rite", profile.name);
            assert!(kit.prelude().is_some(), "{}: shared rise", profile.name);
        }
        for profile in super::neutrals::PROFILES {
            let kit = profile.kit.unwrap_or_else(|| panic!("{} has no kit", profile.name));
            assert!(kit.rite([0.0; 3]).is_some(), "{}: shared rite", profile.name);
            assert!(kit.prelude().is_some(), "{}: shared rise", profile.name);
        }
        for profile in super::passives::PROFILES {
            let kit = profile.kit.unwrap_or_else(|| panic!("{} has no kit", profile.name));
            assert!(kit.rite([0.0; 3]).is_some(), "{}: shared rite", profile.name);
            assert!(kit.prelude().is_some(), "{}: shared rise", profile.name);
        }
        for rite in &super::variants::RITES {
            assert!(rite.show.is_some(), "{}: shared rite", rite.name);
        }
        assert!(super::skeleton::RITE.show.is_some(), "skeleton: shared rite");
    }
}

#[cfg(test)]
mod altar_tests {
    use crate::common::advancements::Encounter;
    use crate::common::altar::{self, Trigger};

    /// The End is closed until every boss has fallen, so no rite may need what only the End has.
    const END_ONLY: &[&str] = &[
        "minecraft:end_stone",
        "minecraft:end_stone_bricks",
        "minecraft:purpur_block",
        "minecraft:purpur_pillar",
        "minecraft:chorus_flower",
        "minecraft:chorus_plant",
        "minecraft:chorus_fruit",
        "minecraft:dragon_egg",
        "minecraft:dragon_head",
        "minecraft:elytra",
        "minecraft:shulker_shell",
        "minecraft:shulker_box",
        "minecraft:end_crystal",
        "minecraft:end_rod",
    ];

    #[test]
    fn every_altar_is_valid_its_own_and_reachable_before_the_end() {
        let mut triggers = Vec::new();
        let mut layouts = Vec::new();
        for boss in super::ADVANCEMENTS {
            let Encounter::Altar(altar) = boss.encounter else { continue };
            altar::check(boss.key, altar);
            for (_, block) in altar.key {
                assert!(!END_ONLY.contains(block), "{}: End-only {block}", boss.key);
            }
            let wakes = match altar.trigger {
                Trigger::Offering(item, _) => item,
                Trigger::Keystone(block) => block,
            };
            assert!(!END_ONLY.contains(&wakes), "{}: End-only {wakes}", boss.key);
            assert!(!triggers.contains(&wakes), "{}: {wakes} wakes another altar too", boss.key);
            triggers.push(wakes);
            let layout = (altar.rows, altar.key);
            assert!(!layouts.contains(&layout), "{}: the same altar as another boss", boss.key);
            layouts.push(layout);
        }
        assert!(triggers.len() >= 30, "only {} altars", triggers.len());
    }
}
