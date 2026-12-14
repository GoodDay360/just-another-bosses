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
mod skeleton;
pub(crate) mod session_a;
pub(crate) mod session_c;
pub(crate) mod session_d;
mod warden;
mod wither;
pub(crate) mod zombie;
pub(crate) mod session_b;

/// The boss logic for a newly joined entity of `kind` with id `id`, or None for a kind the mod
/// leaves alone. A kind several creatures share (a zombie, a skeleton) is a boss only when its
/// marker tag says so.
pub fn create(host: &dyn Host, kind: &str, id: u32) -> Option<Box<dyn Boss>> {
    if let Some(boss) = session_a::create(host, kind, id) {
        return Some(boss);
    }
    // Session C's mob bosses (marked by their rites).
    if let Some(boss) = session_c::create(host, kind, id) {
        return Some(boss);
    }
    if let Some(boss) = session_d::create(host, kind, id) {
        return Some(boss);
    }
    let boss: Box<dyn Boss> = match kind {
        ender_dragon::KIND => Box::new(ender_dragon::EnderDragon::new(id)),
        warden::KIND => Box::new(warden::Warden::new(id)),
        wither::KIND => Box::new(wither::Wither::new(id)),
        zombie::KIND if zombie::is_marked(host, id) => Box::new(zombie::Zombie::new(id)),
        skeleton::KIND if skeleton::is_marked(host, id) => Box::new(skeleton::Skeleton::new(id)),
        _ => return session_b::create(host, kind, id),
    };
    Some(boss)
}

/// The advancement of the boss of entity `kind`, when the mod awards one for that kind.
pub fn advancement_for_kind(kind: &str) -> Option<&'static BossAdvancement> {
    if let Some(advancement) = session_a::advancement_for_kind(kind) {
        return Some(advancement);
    }
    if let Some(advancement) = session_c::advancement_for_kind(kind) {
        return Some(advancement);
    }
    if let Some(advancement) = session_d::advancement_for_kind(kind) {
        return Some(advancement);
    }
    match kind {
        ender_dragon::KIND => Some(&ender_dragon::ADVANCEMENT),
        wither::KIND => Some(&wither::ADVANCEMENT),
        zombie::KIND => Some(&zombie::ADVANCEMENT),
        skeleton::KIND => Some(&skeleton::ADVANCEMENT),
        warden::KIND => Some(&warden::ADVANCEMENT),
        _ => session_b::advancement_for_kind(kind),
    }
}

/// Every boss's entry in the mod's advancement tab, in the order they're shown. Planned bosses
/// are listed before they're built: they can't be earned yet, but they already seal the Ender
/// Dragon (`common::gate`). When one is built, move its entry into its own module.
pub const ADVANCEMENTS: &[BossAdvancement] = &[
    // Session A (Session B appends below).
    session_a::blaze::ADVANCEMENT,
    session_a::bogged::ADVANCEMENT,
    session_a::breeze::ADVANCEMENT,
    session_a::creaking::ADVANCEMENT,
    session_a::creeper::ADVANCEMENT,
    session_a::elder_guardian::ADVANCEMENT,
    session_a::endermite::ADVANCEMENT,
    session_a::evoker::ADVANCEMENT,
    session_a::ghast::ADVANCEMENT,
    session_a::guardian::ADVANCEMENT,
    session_a::hoglin::ADVANCEMENT,
    session_a::husk::ADVANCEMENT,
    session_a::magma_cube::ADVANCEMENT,
    session_a::parched::ADVANCEMENT,
    session_a::phantom::ADVANCEMENT,
    wither::ADVANCEMENT,
    zombie::ADVANCEMENT,
    skeleton::ADVANCEMENT,
    warden::ADVANCEMENT,
    session_b::piglin_brute::ADVANCEMENT,
    session_b::pillager::ADVANCEMENT,
    session_b::ravager::ADVANCEMENT,
    session_b::shulker::ADVANCEMENT,
    session_b::silverfish::ADVANCEMENT,
    session_b::slime::ADVANCEMENT,
    session_b::stray::ADVANCEMENT,
    session_b::vex::ADVANCEMENT,
    session_b::vindicator::ADVANCEMENT,
    session_b::witch::ADVANCEMENT,
    session_b::wither_skeleton::ADVANCEMENT,
    session_b::zoglin::ADVANCEMENT,
    session_b::zombie_villager::ADVANCEMENT,
    // Session C (appended: mob bosses, each with its own rite).
    session_c::iron_golem::ADVANCEMENT,
    session_c::enderman::ADVANCEMENT,
    session_c::spider::ADVANCEMENT,
    session_c::cave_spider::ADVANCEMENT,
    session_c::drowned::ADVANCEMENT,
    session_c::wolf::ADVANCEMENT,
    // Session D (appended: mob bosses, each with its own rite).
    session_d::piglin::ADVANCEMENT,
    session_d::zombified_piglin::ADVANCEMENT,
    session_d::polar_bear::ADVANCEMENT,
    session_d::snow_golem::ADVANCEMENT,
    session_d::copper_golem::ADVANCEMENT,
    session_d::sniffer::ADVANCEMENT,
    ender_dragon::ADVANCEMENT,
];


/// Every boss's config file: its name (`wither`, for `config/just_another_bosses/wither.toml`)
/// and default text.
pub fn configs() -> Vec<(&'static str, String)> {
    let mut configs = session_a::configs();
    configs.extend(vec![
        (wither::NAME, wither::config_text()),
        (warden::NAME, warden::config_text()),
        (zombie::NAME, zombie::config_text()),
        (skeleton::NAME, skeleton::config_text()),
        (ender_dragon::NAME, ender_dragon::config_text()),
    ]);
    configs.extend(session_b::configs());
    configs.extend(session_c::configs());
    configs.extend(session_d::configs());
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
            let scale = values.number("boss.extra_player_health_scale", -1.0);
            assert_eq!(
                scale,
                crate::common::health::EXTRA_PLAYER_HEALTH_SCALE,
                "{name}"
            );
        }
    }
}
