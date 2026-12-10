//! The mod's advancement tab: a root every player has from the start, and one advancement per
//! boss, granted to the players near it when it's beaten for good. Plain data-pack JSON pushed
//! from the `data_pack_files` hook, so a vanilla client shows the tab with nothing installed.
//!
//! A boss lists itself in `bosses::ADVANCEMENTS` and calls [`grant`] at its true end (its last
//! phase dying a fair death: not `/kill`, not the void). Titles are flavour only: never a
//! moveset (see "Keep it a mystery" in `CLAUDE.md`).
use mod_api::{EntityRef, PermissionLevel, ServerHost};

use crate::MOD_ID;

/// What a unique boss is worth in Souls Power: the share of melee damage it adds, once, the
/// first time it falls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    /// Every hostile mob's boss version.
    #[allow(dead_code)] // Planned: no mob boss exists yet.
    MobBoss,
    /// The Elder Guardian, the Ravager.
    MiniBoss,
    /// The Warden, the Wither.
    MajorBoss,
    /// The Ender Dragon.
    FinalBoss,
}

impl Tier {
    /// The permanent damage bonus, as a share of the player's total attack damage.
    pub const fn bonus(self) -> f64 {
        match self {
            Tier::MobBoss => 0.015,
            Tier::MiniBoss => 0.03,
            Tier::MajorBoss | Tier::FinalBoss => 0.05,
        }
    }

    /// The permanent armor toughness it adds. Only helps while the player wears armor. The
    /// final boss gives the same as a major boss: both give +5% Souls Power.
    pub const fn toughness(self) -> f64 {
        match self {
            Tier::MobBoss => 1.0,
            Tier::MiniBoss => 2.0,
            Tier::MajorBoss | Tier::FinalBoss => 3.0,
        }
    }
}

/// One boss's entry in the tab.
pub struct BossAdvancement {
    /// Its id: `just_another_bosses:<key>`.
    pub key: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    /// The item shown in its frame.
    pub icon: &'static str,
    /// What it adds to the player's Souls Power.
    pub tier: Tier,
}

const ROOT: &str = "root";
const ROOT_TITLE: &str = "Just Another Bosses";
const ROOT_DESCRIPTION: &str = "Old terrors, awakened. Every one of them must fall.";
const ROOT_ICON: &str = "minecraft:wither_skeleton_skull";
/// The tab's background: any vanilla texture under `textures/` (a block's tiles well).
const BACKGROUND: &str = "minecraft:block/soul_soil";

/// The tab's Souls Power entry: a second icon explaining the melee bonus. It is auto-earned
/// (a tick), so it always shows; vanilla advancement tooltips are the same for every player,
/// so its description explains the tiers while the current total is shown in the action bar.
const SOULS_POWER: &str = "souls_power";
const SOULS_POWER_TITLE: &str = "Souls Power";
const SOULS_POWER_DESCRIPTION: &str = "Every unique boss you defeat feeds you Souls Power.";
const SOULS_POWER_ICON: &str = "minecraft:experience_bottle";

/// The pack files for the tab, the Souls Power icon and every boss in `bosses`: `(path, json)`
/// as the hook wants.
pub fn files(bosses: &[BossAdvancement]) -> Vec<(String, Vec<u8>)> {
    let mut files = vec![
        (path(ROOT), root().into_bytes()),
        (path(SOULS_POWER), souls_power().into_bytes()),
    ];
    for boss in bosses {
        files.push((path(boss.key), defeat(boss).into_bytes()));
    }
    files
}

/// Whether advancement `just_another_bosses:<key>` is done in a player's advancements JSON.
pub fn done(json: &str, key: &str) -> bool {
    let needle = format!("\"{MOD_ID}:{key}\"");
    let Some(at) = json.find(&needle) else {
        return false;
    };
    let rest = &json[at + needle.len()..];
    let Some(open) = rest.find('{') else {
        return false;
    };
    let mut depth = 0;
    for (i, c) in rest[open..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    let body: String = rest[open..open + i]
                        .chars()
                        .filter(|c| !c.is_whitespace())
                        .collect();
                    return body.contains("\"done\":true");
                }
            }
            _ => {}
        }
    }
    false
}

/// Grants boss advancement `key` to every player (not spectating) within `reach` of `source`:
/// those who fought it. Silent (run as the boss); vanilla shows the toast and the chat line.
pub fn grant(host: &mut dyn ServerHost, source: EntityRef, reach: f64, key: &str) {
    let command =
        format!("advancement grant @a[distance=..{reach},gamemode=!spectator] only {MOD_ID}:{key}");
    let _ = source.run_command(host, &command, PermissionLevel::Gamemasters);
}

fn path(key: &str) -> String {
    format!("advancement/{MOD_ID}:{key}")
}

fn root() -> String {
    format!(
        r#"{{
  "criteria": {{ "joined": {{ "trigger": "minecraft:tick" }} }},
  "display": {{
    "icon": {{ "id": "{ROOT_ICON}" }},
    "title": {title},
    "description": {description},
    "background": "{BACKGROUND}",
    "show_toast": false,
    "announce_to_chat": false
  }},
  "requirements": [["joined"]]
}}"#,
        title = text(ROOT_TITLE, "dark_purple"),
        description = text(ROOT_DESCRIPTION, "gray"),
    )
}

fn souls_power() -> String {
    format!(
        r#"{{
  "parent": "{MOD_ID}:{ROOT}",
  "criteria": {{ "joined": {{ "trigger": "minecraft:tick" }} }},
  "display": {{
    "icon": {{ "id": "{SOULS_POWER_ICON}" }},
    "title": {title},
    "description": {description},
    "frame": "goal",
    "show_toast": false,
    "announce_to_chat": false
  }},
  "requirements": [["joined"]]
}}"#,
        title = text(SOULS_POWER_TITLE, "light_purple"),
        description = text(SOULS_POWER_DESCRIPTION, "gray"),
    )
}

fn defeat(boss: &BossAdvancement) -> String {
    format!(
        r#"{{
  "parent": "{MOD_ID}:{ROOT}",
  "criteria": {{ "defeated": {{ "trigger": "minecraft:impossible" }} }},
  "display": {{
    "icon": {{ "id": "{icon}" }},
    "title": {title},
    "description": {{ "text": "{lore}", "color": "gray", "extra": [{{ "text": "\n{bonus}", "color": "light_purple" }}] }},
    "frame": "challenge",
    "show_toast": true,
    "announce_to_chat": true
  }},
  "requirements": [["defeated"]]
}}"#,
        icon = boss.icon,
        title = text(boss.title, "red"),
        lore = escaped(boss.description),
        bonus = escaped(&bonus_line(boss.tier)),
    )
}

/// What a tier's share of Souls Power reads as, under a boss's description.
fn bonus_line(tier: Tier) -> String {
    let percent = tier.bonus() * 100.0;
    let percent = if (percent - percent.round()).abs() < 0.05 {
        format!("{}", percent.round() as i32)
    } else {
        format!("{percent:.1}")
    };
    format!("+{percent}% Souls Power")
}

/// A text component, escaped for JSON.
fn text(words: &str, color: &str) -> String {
    format!(
        r#"{{ "text": "{}", "color": "{color}" }}"#,
        escaped(words)
    )
}

/// `words` escaped for a JSON string.
fn escaped(words: &str) -> String {
    words
        .chars()
        .flat_map(|c| match c {
            '"' => vec!['\\', '"'],
            '\\' => vec!['\\', '\\'],
            c => vec![c],
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_tier_has_its_share() {
        assert!((Tier::MobBoss.bonus() - 0.015).abs() < 1e-9);
        assert!((Tier::MiniBoss.bonus() - 0.03).abs() < 1e-9);
        assert!((Tier::MajorBoss.bonus() - 0.05).abs() < 1e-9);
        assert!((Tier::FinalBoss.bonus() - 0.05).abs() < 1e-9);
        assert!((Tier::MobBoss.toughness() - 1.0).abs() < 1e-9);
        assert!((Tier::MiniBoss.toughness() - 2.0).abs() < 1e-9);
        assert!((Tier::MajorBoss.toughness() - 3.0).abs() < 1e-9);
        assert!((Tier::FinalBoss.toughness() - 3.0).abs() < 1e-9);
    }

    #[test]
    fn every_file_is_a_json_object_under_the_mods_namespace() {
        let bosses = [BossAdvancement {
            key: "wither",
            title: "Say \"hi\"",
            description: "x",
            icon: "minecraft:nether_star",
            tier: Tier::MajorBoss,
        }];
        let files = files(&bosses);
        assert_eq!(files.len(), 3);
        assert_eq!(files[0].0, format!("advancement/{MOD_ID}:root"));
        assert_eq!(files[1].0, format!("advancement/{MOD_ID}:{SOULS_POWER}"));
        assert_eq!(files[2].0, format!("advancement/{MOD_ID}:wither"));
        for (_, bytes) in &files {
            let text = String::from_utf8(bytes.clone()).unwrap();
            assert!(text.trim_start().starts_with('{') && text.trim_end().ends_with('}'));
            assert_eq!(text.matches('{').count(), text.matches('}').count());
        }
        let defeat = String::from_utf8(files[2].1.clone()).unwrap();
        assert!(defeat.contains(r#"Say \"hi\""#));
        assert!(defeat.contains("+5% Souls Power"));
    }
}
