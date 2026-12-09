//! The mod's advancement tab: a root every player has from the start, and one advancement per
//! boss, granted to the players near it when it's beaten for good. Plain data-pack JSON pushed
//! from the `data_pack_files` hook, so a vanilla client shows the tab with nothing installed.
//!
//! A boss lists itself in `bosses::ADVANCEMENTS` and calls [`grant`] at its true end (its last
//! phase dying a fair death: not `/kill`, not the void). Titles are flavour only: never a
//! moveset (see "Keep it a mystery" in `CLAUDE.md`).
use mod_api::{EntityRef, PermissionLevel, ServerHost};

use crate::MOD_ID;

/// One boss's entry in the tab.
pub struct BossAdvancement {
    /// Its id: `just_another_bosses:<key>`.
    pub key: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    /// The item shown in its frame.
    pub icon: &'static str,
}

const ROOT: &str = "root";
const ROOT_TITLE: &str = "Just Another Bosses";
const ROOT_DESCRIPTION: &str = "Old terrors, awakened. Every one of them must fall.";
const ROOT_ICON: &str = "minecraft:wither_skeleton_skull";
/// The tab's background: any vanilla texture under `textures/` (a block's tiles well).
const BACKGROUND: &str = "minecraft:block/soul_soil";

/// The pack files for the tab and every boss in `bosses`: `(path, json)` as the hook wants.
pub fn files(bosses: &[BossAdvancement]) -> Vec<(String, Vec<u8>)> {
    let mut files = vec![(path(ROOT), root().into_bytes())];
    for boss in bosses {
        files.push((path(boss.key), defeat(boss).into_bytes()));
    }
    files
}

/// Grants boss advancement `key` to every player (not spectating) within `reach` of `source`:
/// those who fought it. Silent (run as the boss); vanilla shows the toast and the chat line.
pub fn grant(host: &mut dyn ServerHost, source: EntityRef, reach: f64, key: &str) {
    let command =
        format!("advancement grant @a[distance=..{reach},gamemode=!spectator] only {MOD_ID}:{key}");
    let _ = source.run_command(host, &command, PermissionLevel::Gamemasters);
    // Who may hurt the Ender Dragon may have changed.
    crate::common::gate::request();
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

fn defeat(boss: &BossAdvancement) -> String {
    format!(
        r#"{{
  "parent": "{MOD_ID}:{ROOT}",
  "criteria": {{ "defeated": {{ "trigger": "minecraft:impossible" }} }},
  "display": {{
    "icon": {{ "id": "{icon}" }},
    "title": {title},
    "description": {description},
    "frame": "challenge",
    "show_toast": true,
    "announce_to_chat": true
  }},
  "requirements": [["defeated"]]
}}"#,
        icon = boss.icon,
        title = text(boss.title, "red"),
        description = text(boss.description, "gray"),
    )
}

/// A text component, escaped for JSON.
fn text(words: &str, color: &str) -> String {
    let escaped: String = words
        .chars()
        .flat_map(|c| match c {
            '"' => vec!['\\', '"'],
            '\\' => vec!['\\', '\\'],
            c => vec![c],
        })
        .collect();
    format!(r#"{{ "text": "{escaped}", "color": "{color}" }}"#)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_file_is_a_json_object_under_the_mods_namespace() {
        let bosses = [BossAdvancement {
            key: "wither",
            title: "Say \"hi\"",
            description: "x",
            icon: "minecraft:nether_star",
        }];
        let files = files(&bosses);
        assert_eq!(files.len(), 2);
        assert_eq!(files[0].0, format!("advancement/{MOD_ID}:root"));
        assert_eq!(files[1].0, format!("advancement/{MOD_ID}:wither"));
        for (_, bytes) in &files {
            let text = String::from_utf8(bytes.clone()).unwrap();
            assert!(text.trim_start().starts_with('{') && text.trim_end().ends_with('}'));
            assert_eq!(text.matches('{').count(), text.matches('}').count());
        }
        assert!(
            String::from_utf8(files[1].1.clone())
                .unwrap()
                .contains(r#"Say \"hi\""#)
        );
    }
}
