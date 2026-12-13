//! The Ender Dragon's seal at the door: the End is closed until the bosses are beaten. A player
//! who does not hold every boss advancement of the mod's tab (`bosses::ADVANCEMENTS`, the
//! dragon's own left out, and a boss with no encounter yet) is turned back from `minecraft:the_end` by
//! `entity_travel_to_dimension` in `src/lib.rs`, with a line in chat.
//!
//! Nothing else is checked: no hit is judged and no advancement list is polled. The check runs
//! only when a player tries to travel there: one direct read of that player's saved wins, then
//! the travel is cancelled. The only per-tick work is the chat notice's cooldown, so a portal
//! that retries cannot spam the player.
use std::sync::Mutex;

use mod_api::{Compound, PermissionLevel, ServerHost};

use crate::common::advancements;
use crate::common::fx;

/// Its own advancement's key, when it has one: not needed to break its seal.
/// (Matches its entry in `bosses::ADVANCEMENTS`.)
const DRAGON_KEY: &str = "ender_dragon";
/// Ticks between notices to one player.
const NOTICE_EVERY: i32 = 200;
/// What a player turned back from the End is told (flavour only).
const ENTRY_NOTICE: &str = "The End will not open for you. The Corrupted must fall first.";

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
        let data = player.persistent_data(&*host).unwrap_or_default();
        worthy(&data, keys)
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

/// Whether a player's saved wins hold every boss in `keys` (the dragon's left out).
fn worthy(data: &Compound, keys: &[&str]) -> bool {
    keys.iter()
        .filter(|key| **key != DRAGON_KEY)
        .all(|key| advancements::recorded(data, key))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_saved_wins_only() {
        let data = advancements::sample(&["wither", "root"]);
        assert!(advancements::recorded(&data, "wither"));
        assert!(advancements::recorded(&data, "root"));
        assert!(!advancements::recorded(&data, "warden"));
        assert!(!advancements::recorded(&Compound::new(), "wither"));
    }

    #[test]
    fn the_dragons_own_advancement_is_not_required() {
        let data = advancements::sample(&["wither", DRAGON_KEY]);
        assert!(worthy(&data, &["wither"]));
        assert!(worthy(&data, &["wither", DRAGON_KEY]));
        assert!(!worthy(&data, &["wither", "warden"]));
    }
}
