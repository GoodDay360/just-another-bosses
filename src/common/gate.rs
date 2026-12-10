//! The Ender Dragon's seal at the door: the End is closed until the bosses are beaten. A player
//! who does not hold every boss advancement of the mod's tab (`bosses::ADVANCEMENTS`, the
//! dragon's own left out) is turned back from `minecraft:the_end` by
//! `entity_travel_to_dimension` in `src/lib.rs`, with a line in chat.
//!
//! Nothing else is checked: no hit is judged and no advancement list is polled. The check runs
//! only when a player tries to travel there: one direct read of that player's advancements, then
//! the travel is cancelled. The only per-tick work is the chat notice's cooldown, so a portal
//! that retries cannot spam the player.
use std::sync::Mutex;

use mod_api::{PermissionLevel, ServerHost};

use crate::MOD_ID;
use crate::common::fx;

/// Its own advancement's key, when it has one: not needed to break its seal.
/// (Matches its entry in `bosses::ADVANCEMENTS`.)
const DRAGON_KEY: &str = "ender_dragon";
/// Ticks between notices to one player.
const NOTICE_EVERY: i32 = 200;
/// What a player turned back from the End is told (flavour only).
const ENTRY_NOTICE: &str = "The End will not open for you. Harvest the power of its kin first.";

static STATE: Mutex<Option<State>> = Mutex::new(None);

#[derive(Default)]
struct State {
    /// Players turned back since the last tick, waiting for their line.
    entry: Vec<u32>,
}

fn with<T>(f: impl FnOnce(&mut State) -> T) -> T {
    let mut state = STATE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    f(state.get_or_insert_with(State::default))
}

/// Whether player entity `id` holds every boss advancement in `keys` (the dragon's own left
/// out). One direct read, made only when the player tries to enter the End. Hook-safe.
pub fn player_worthy(host: &mut dyn ServerHost, id: u32, keys: &[&str]) -> bool {
    let player = host
        .entity(id)
        .and_then(|entity| entity.uuid(host))
        .and_then(|uuid| host.player(uuid));
    player.is_some_and(|player| {
        let json = player.advancements(&*host).unwrap_or_default();
        worthy(&json, keys)
    })
}

/// Unworthy player `id` just tried to enter the End: the tick tells them. Hook-safe.
pub fn refuse_entry(id: u32) {
    with(|state| {
        if !state.entry.contains(&id) {
            state.entry.push(id);
        }
    });
}

/// From the server tick: tells the players turned back since the last tick, each at most every
/// `NOTICE_EVERY`. The seal's only per-tick work.
pub fn tick(host: &mut dyn ServerHost) {
    let taken = GATE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .take();
    let mut gate = taken.unwrap_or_default();
    gate.tick(host);
    *GATE.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(gate);
}

static GATE: Mutex<Option<Gate>> = Mutex::new(None);

#[derive(Default)]
struct Gate {
    /// Ticks to each player's next notice.
    noticed: Vec<(u32, i32)>,
}

impl Gate {
    fn tick(&mut self, host: &mut dyn ServerHost) {
        for (_, left) in &mut self.noticed {
            *left -= 1;
        }
        self.noticed.retain(|(_, left)| *left > 0);
        let entry = with(|state| std::mem::take(&mut state.entry));
        for id in entry {
            if self.noticed.iter().any(|(p, _)| *p == id) {
                continue;
            }
            self.noticed.push((id, NOTICE_EVERY));
            notice(host, id);
        }
    }
}

/// The turned-back player is told the entry line, in chat, with a dull toll.
fn notice(host: &mut dyn ServerHost, id: u32) {
    let Some(player) = host.entity(id) else {
        return;
    };
    let line = format!(
        "tellraw @s {{\"text\":\"{ENTRY_NOTICE}\",\"color\":\"dark_purple\",\"italic\":true}}"
    );
    let _ = player.run_command(host, &line, PermissionLevel::Gamemasters);
    if let (Some(at), Some(level)) = (player.position(&*host), player.level(&*host)) {
        fx::sound(
            host,
            level,
            "minecraft:block.respawn_anchor.deplete",
            at,
            1.0,
            0.6,
        );
    }
}

/// Whether a player's advancements JSON holds every boss in `keys` (the dragon's left out).
fn worthy(json: &str, keys: &[&str]) -> bool {
    keys.iter()
        .filter(|key| **key != DRAGON_KEY)
        .all(|key| done(json, key))
}

/// Whether advancement `just_another_bosses:<key>` is done in a player's advancements JSON.
fn done(json: &str, key: &str) -> bool {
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

#[cfg(test)]
mod tests {
    use super::*;

    const JSON: &str = r#"{
  "just_another_bosses:root": { "criteria": { "joined": "2026-12-10 10:00:00 +0000" }, "done": true },
  "just_another_bosses:wither": {
    "criteria": { "defeated": "2026-12-10 11:00:00 +0000" },
    "done": true
  },
  "minecraft:story/root": { "criteria": {}, "done": false },
  "DataVersion": 4000
}"#;

    #[test]
    fn reads_done_advancements_only() {
        assert!(done(JSON, "wither"));
        assert!(done(JSON, "root"));
        assert!(!done(JSON, "warden"));
        assert!(!done(
            r#"{"just_another_bosses:wither":{"criteria":{},"done":false}}"#,
            "wither"
        ));
    }

    #[test]
    fn the_dragons_own_advancement_is_not_required() {
        let json = r#"{"just_another_bosses:wither":{"criteria":{},"done":true},"just_another_bosses:ender_dragon":{"criteria":{},"done":true}}"#;
        assert!(worthy(json, &["wither"]));
        assert!(worthy(json, &["wither", DRAGON_KEY]));
        assert!(!worthy(json, &["wither", "warden"]));
    }
}
