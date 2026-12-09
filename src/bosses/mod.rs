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
//!    `common::advancements::grant` with its key when it's beaten for good.
use crate::common::advancements::BossAdvancement;
use crate::common::boss::Boss;

mod wither;

/// The boss logic for a newly joined entity of `kind` with id `id`, or None for a kind the mod
/// leaves alone.
pub fn create(kind: &str, id: u32) -> Option<Box<dyn Boss>> {
    let boss: Box<dyn Boss> = match kind {
        wither::KIND => Box::new(wither::Wither::new(id)),
        _ => return None,
    };
    Some(boss)
}

/// Every boss's entry in the mod's advancement tab, in the order they're shown. Planned bosses
/// are listed before they're built: they can't be earned yet, but they already seal the Ender
/// Dragon (`common::gate`). When one is built, move its entry into its own module.
pub const ADVANCEMENTS: &[BossAdvancement] =
    &[wither::ADVANCEMENT, ELDER_GUARDIAN, WARDEN, ENDER_DRAGON];

/// Planned: the Elder Guardian.
const ELDER_GUARDIAN: BossAdvancement = BossAdvancement {
    key: "elder_guardian",
    title: "Tyrant of the Deep",
    description: "Break the ancient sentinel beneath the waves",
    icon: "minecraft:heart_of_the_sea",
};

/// Planned: the Warden.
const WARDEN: BossAdvancement = BossAdvancement {
    key: "warden",
    title: "What the Silence Hid",
    description: "Slay what the Deep Dark kept buried",
    icon: "minecraft:echo_shard",
};

/// Planned: the Ender Dragon, last. Its own entry doesn't seal it (`common::gate`).
const ENDER_DRAGON: BossAdvancement = BossAdvancement {
    key: "ender_dragon",
    title: "The Last Flight",
    description: "Bring the last tyrant of the sky to the ground",
    icon: "minecraft:dragon_head",
};

/// Every boss's config file: its name (`wither`, for `config/just_another_bosses/wither.toml`)
/// and default text.
pub fn configs() -> Vec<(&'static str, String)> {
    vec![(wither::NAME, wither::config_text())]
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
