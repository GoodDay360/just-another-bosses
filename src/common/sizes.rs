//! One shared size table for every boss (`config/just_another_bosses/sizes.toml`).
//!
//! Scale is in times vanilla (`minecraft:scale`), derived from the target final height in
//! blocks: `scale = target_height / vanilla_base_height`. Flat or wide mobs (spiders, slimes,
//! phantoms, the dragon) are sized by visual bulk instead, noted in the comments.
//!
//! Every redesigned boss is in here; edit one file to retune any boss's size. The Wither and
//! the Warden are left out on purpose (their original sizes are kept). A phase can override its
//! boss's value with `[sizes.<boss>] phase_2 = <scale>`.
//!
//! The table is revised when the roster's sizes change: a saved file from an older revision
//! takes the current table from the mod (the config loader logs the missing `revision` key).
use crate::common::config::{self, Values};

/// The shared config's name (`sizes.toml`).
pub const NAME: &str = "sizes";

/// Revision of the table's defaults. A saved file from an older revision takes the current
/// sizes from the mod until it is refreshed.
pub const REVISION: i32 = 1;

/// One boss's row in the shared table.
pub struct Row {
    pub boss: &'static str,
    pub tier: &'static str,
    /// Target final height in blocks (player = 1.8).
    pub height: f64,
    /// Vanilla hitbox height the scale is computed from.
    pub base: f64,
    /// `height / base` (or a bulk-chosen scale for wide/flat bodies).
    pub scale: f64,
}

const fn row(boss: &'static str, tier: &'static str, height: f64, base: f64, scale: f64) -> Row {
    Row { boss, tier, height, base, scale }
}

/// The complete table. Keep in step with `docs/REDESIGN.md` and every boss's profile.
///
/// The Hollow Lord (zombie) is the yardstick for the large bosses: 4.5 blocks tall. The other
/// large knights/brutes stand at that height or 10-25% below it, and the humanoid duelists are
/// brought into the same 10-25% band (3.4-3.8 blocks) instead of the old 2.4-3.2. Giants stay
/// bigger; the Wither and Warden keep their original sizes.
pub const ROWS: &[Row] = &[
    // S1 — caster / spectral / tide / ranged
    row("witch", "humanoid duelist", 3.6, 1.95, 1.85),
    row("evoker", "humanoid duelist", 3.4, 1.95, 1.74),
    row("ghast", "giant", 7.0, 4.0, 1.75),
    row("phantom", "humanoid duelist (wide)", 3.4, 0.5, 6.8),
    row("enderman", "humanoid duelist", 3.5, 2.9, 1.21),
    row("endermite", "humanoid duelist (small)", 3.4, 0.3, 11.33),
    row("vex", "humanoid duelist (small)", 3.4, 0.8, 4.25),
    row("guardian", "humanoid duelist (wide)", 3.6, 0.85, 4.24),
    row("elder_guardian", "giant (wide)", 4.8, 0.85, 5.6),
    row("drowned", "humanoid duelist", 3.6, 1.95, 1.85),
    row("blaze", "humanoid duelist", 3.6, 1.8, 2.0),
    row("bogged", "humanoid duelist", 3.6, 1.99, 1.81),
    row("breeze", "humanoid duelist", 3.6, 1.77, 2.03),
    row("stray", "humanoid duelist", 3.6, 1.99, 1.81),
    row("parched", "humanoid duelist", 3.6, 1.99, 1.81),
    // S2 — melee / brute / undead (warden is a giant)
    row("vindicator", "humanoid duelist", 3.5, 1.95, 1.79),
    row("husk", "humanoid duelist", 3.6, 1.95, 1.85),
    row("zombie", "large knight", 4.5, 1.95, 2.31),
    row("zombie_villager", "humanoid duelist", 3.6, 1.95, 1.85),
    row("skeleton", "large knight", 4.5, 1.99, 2.26),
    row("wither_skeleton", "large knight", 4.5, 2.4, 1.88),
    row("hoglin", "large brute", 4.5, 1.4, 3.21),
    row("piglin", "humanoid duelist", 3.8, 1.95, 1.95),
    row("piglin_brute", "large brute", 4.5, 1.95, 2.31),
    row("zombified_piglin", "large knight", 4.0, 1.95, 2.05),
    row("zoglin", "large brute", 4.5, 1.4, 3.21),
    row("ravager", "large brute", 4.5, 2.2, 2.05),
    row("iron_golem", "giant", 7.5, 2.7, 2.78),
    row("creaking", "giant", 7.0, 2.7, 2.59),
    // S3 — swift / beasts / major bosses
    row("spider", "large beast (wide)", 3.6, 0.9, 4.0),
    row("cave_spider", "humanoid duelist (wide)", 3.4, 0.5, 6.8),
    row("silverfish", "humanoid duelist (small)", 3.4, 0.3, 11.33),
    row("slime", "humanoid duelist (wide)", 3.6, 0.51, 7.06),
    row("magma_cube", "humanoid duelist (wide)", 3.6, 0.51, 7.06),
    row("creeper", "humanoid duelist", 3.6, 1.7, 2.12),
    row("wolf", "humanoid duelist (quadruped)", 3.6, 0.85, 4.24),
    row("snow_golem", "humanoid duelist", 3.6, 1.9, 1.89),
    row("copper_golem", "humanoid duelist (small)", 3.6, 1.0, 3.6),
    row("sniffer", "giant beast", 6.5, 1.75, 3.71),
    row("polar_bear", "large beast", 4.5, 1.4, 3.21),
    row("pillager", "humanoid duelist", 3.8, 1.95, 1.95),
    row("ender_dragon", "colossal", 12.0, 8.0, 1.5),
];

/// The default config file: the whole table in one place.
pub fn config_text() -> String {
    let mut text = format!(
        "# Boss sizes: the one shared size table for every boss (scale = target height /\n\
         # vanilla height; flat or wide mobs are sized by bulk). Edit here to retune any boss.\n\
         # A phase may override its boss: [sizes.<boss>] phase_2 = <scale>.\n\
         # Revision of the table's defaults: a file from an older version takes the current\n\
         # sizes from the mod until it is refreshed.\n\
         revision = {REVISION}\n\n[sizes]\n"
    );
    for r in ROWS {
        text.push_str(&format!(
            "{:<16} = {:<5} # {}: {} blocks tall (vanilla {})\n",
            r.boss, r.scale, r.tier, r.height, r.base
        ));
    }
    text
}

/// `boss`'s scale for `phase_key` from `values`, falling back to the table, then to the boss's
/// own default. A file from an older revision ignores its saved sizes and takes the table.
fn resolve(values: &Values, boss: &str, phase_key: &str, fallback: f64) -> f64 {
    let fresh = values.number("revision", 0.0) as i32 >= REVISION;
    let phase = if fresh {
        values.number(&format!("sizes.{boss}.{phase_key}"), -1.0)
    } else {
        -1.0
    };
    let boss_value = if fresh {
        values.number(&format!("sizes.{boss}"), -1.0)
    } else {
        -1.0
    };
    let value = if phase > 0.0 {
        phase
    } else if boss_value > 0.0 {
        boss_value
    } else {
        ROWS.iter()
            .find(|r| r.boss == boss)
            .map(|r| r.scale)
            .unwrap_or(fallback)
    };
    if value.is_finite() {
        value.clamp(0.1, 20.0)
    } else {
        fallback
    }
}

/// `boss`'s scale for `phase_key`, read from the shared config (falling back to the table, then
/// to the boss's own default).
pub fn scale_for(boss: &str, phase_key: &str, fallback: f64) -> f64 {
    resolve(&config::current(NAME), boss, phase_key, fallback)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_row_is_unique_and_in_range() {
        let mut bosses: Vec<&str> = ROWS.iter().map(|r| r.boss).collect();
        bosses.sort_unstable();
        bosses.dedup();
        assert_eq!(bosses.len(), ROWS.len(), "duplicate boss rows");
        for r in ROWS {
            assert!(r.scale >= 0.1 && r.scale <= 20.0, "{}: scale", r.boss);
            assert!(r.height > 0.0 && r.base > 0.0, "{}: height", r.boss);
        }
    }

    #[test]
    fn the_default_text_parses_cleanly() {
        let (values, warnings) = config::parse(&config_text());
        assert!(warnings.is_empty(), "{warnings:?}");
        for r in ROWS {
            assert!(
                (values.number(&format!("sizes.{}", r.boss), -1.0) - r.scale).abs() < 1e-6,
                "{}",
                r.boss
            );
        }
    }

    #[test]
    fn an_old_file_takes_the_current_sizes() {
        let (old, _) = config::parse("[sizes]\nwitch = 1.54\nzombie = 2.31\n");
        let witch = ROWS.iter().find(|r| r.boss == "witch").expect("witch").scale;
        assert_eq!(resolve(&old, "witch", "phase_1", 1.54), witch);
        let (new, _) = config::parse(&format!(
            "revision = {REVISION}\n[sizes]\nwitch = 1.54\n"
        ));
        assert_eq!(resolve(&new, "witch", "phase_1", 1.54), 1.54);
    }
}
