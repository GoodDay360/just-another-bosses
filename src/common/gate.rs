//! The Ender Dragon's seal: the End is closed until the bosses are beaten. A player who does not
//! hold every boss advancement of the mod's tab (`bosses::ADVANCEMENTS`, the dragon's own left
//! out) is turned back from `minecraft:the_end` by `entity_travel_to_dimension` in `src/lib.rs`,
//! with a line in chat. Their blows are refused too, as a backstop. Because they cannot get
//! there, a blow no player causes (a bed's blast, TNT, an End Crystal, a mob) is not checked:
//! only a known unworthy player's own blow is. Arrows and throwables carry their thrower as the
//! cause, so they are judged by that player. `/kill` and the void always work.
//!
//! Cheap, even under spam: the hook looks the attacker up in a list. The whole list is read
//! from the players' advancements only when [`request`]ed (a player joins, the mod grants a
//! boss), at most once a second. A refused player is looked at again alone, at most every
//! `RECHECK` (an advancement granted by command counts then). All from the server tick; no
//! polling.
use std::sync::Mutex;

use mod_api::{PermissionLevel, ServerHost};

use crate::MOD_ID;
use crate::common::fx;

/// The sealed mob.
pub const DRAGON: &str = "minecraft:ender_dragon";
/// Its own advancement's key, when it has one: not needed to break its seal.
/// (Matches its entry in `bosses::ADVANCEMENTS`.)
const DRAGON_KEY: &str = "ender_dragon";
/// Damage that always goes through.
const ALWAYS: &[&str] = &["minecraft:generic_kill", "minecraft:out_of_world"];
/// Ticks between reads of the list, at most, between looks at one refused player, and between
/// notices to one player.
const READ_EVERY: i32 = 20;
const RECHECK: i32 = 600;
const NOTICE_EVERY: i32 = 200;
/// What a blocked player is told in chat (flavour only).
const NOTICE: &str =
    "You are not strong enough to wound this beast. Harvest the power of its kin first.";
/// What a player turned back from the End is told (flavour only).
const ENTRY_NOTICE: &str = "The End will not open for you. Harvest the power of its kin first.";
const VANILLA_LEVELS: [&str; 3] = [
    "minecraft:overworld",
    "minecraft:the_nether",
    "minecraft:the_end",
];

#[derive(Default)]
struct State {
    /// Online players' entity ids, and whether each has beaten every boss.
    players: Vec<(u32, bool)>,
    /// The list should be read again.
    stale: bool,
    /// Attackers to look at alone.
    check: Vec<u32>,
    /// Players whose blow was refused since the last tick.
    refused: Vec<u32>,
    /// Unworthy players turned back from the End since the last tick.
    entry: Vec<u32>,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

fn with<T>(f: impl FnOnce(&mut State) -> T) -> T {
    let mut state = STATE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    f(state.get_or_insert_with(|| State {
        stale: true,
        ..State::default()
    }))
}

/// Something may have changed who's worthy: read the list again soon. Hook-safe.
pub fn request() {
    with(|state| state.stale = true);
}

/// Whether a blow of `damage_type` by entity `causing` on a `kind` mob is refused. Hook-safe.
pub fn refuses(kind: &str, damage_type: &str, causing: i32) -> bool {
    if kind != DRAGON || ALWAYS.contains(&damage_type) {
        return false;
    }
    with(|state| {
        match u32::try_from(causing)
            .ok()
            .and_then(|id| state.players.iter().find(|(p, _)| *p == id))
        {
            Some(&(_, true)) => false,
            Some(&(id, false)) => {
                // They may have earned it since: look again (the tick keeps it rare).
                if !state.refused.contains(&id) {
                    state.refused.push(id);
                }
                if !state.check.contains(&id) {
                    state.check.push(id);
                }
                true
            }
            None => {
                // No known player caused it: a bed's blast, TNT, an End Crystal, a mob, or a
                // player who just respawned. Not checked: the End entry gate keeps unworthy
                // players out, so looking up every attacker would only cost time.
                false
            }
        }
    })
}

/// Whether player entity `id` holds every boss advancement in `keys` (the dragon's own left
/// out): a direct read, for the End entry gate before the cached list has them. Hook-safe.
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

/// From the server tick: reads the list when asked (at most every `READ_EVERY`), looks at
/// refused attackers again, and tells them why, now and then. Its state is taken out of its
/// lock for the tick (no lock held across a host call).
pub fn tick(host: &mut dyn ServerHost, keys: &[&str]) {
    let taken = GATE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .take();
    let mut gate = taken.unwrap_or_default();
    gate.tick(host, keys);
    *GATE.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(gate);
}

static GATE: Mutex<Option<Gate>> = Mutex::new(None);

#[derive(Default)]
struct Gate {
    read_in: i32,
    /// Ticks to looking at each recently looked-at attacker again.
    rechecked: Vec<(u32, i32)>,
    /// Ticks to each refused player's next notice.
    noticed: Vec<(u32, i32)>,
}

impl Gate {
    fn tick(&mut self, host: &mut dyn ServerHost, keys: &[&str]) {
        self.read_in -= 1;
        for (_, left) in &mut self.noticed {
            *left -= 1;
        }
        self.noticed.retain(|(_, left)| *left > 0);
        for (_, left) in &mut self.rechecked {
            *left -= 1;
        }
        self.rechecked.retain(|(_, left)| *left > 0);
        let (stale, refused, entry, check) = with(|state| {
            (
                state.stale,
                std::mem::take(&mut state.refused),
                std::mem::take(&mut state.entry),
                std::mem::take(&mut state.check),
            )
        });
        for id in refused {
            if self.noticed.iter().any(|(p, _)| *p == id) {
                continue;
            }
            self.noticed.push((id, NOTICE_EVERY));
            notice(host, id, NOTICE);
        }
        for id in entry {
            if self.noticed.iter().any(|(p, _)| *p == id) {
                continue;
            }
            self.noticed.push((id, NOTICE_EVERY));
            notice(host, id, ENTRY_NOTICE);
        }
        for id in check {
            if self.rechecked.iter().any(|(p, _)| *p == id) {
                continue;
            }
            self.rechecked.push((id, RECHECK));
            let player = host
                .entity(id)
                .and_then(|entity| entity.uuid(host))
                .and_then(|uuid| host.player(uuid));
            let worthy = player.map(|player| {
                let json = player.advancements(&*host).unwrap_or_default();
                worthy(&json, keys)
            });
            if let Some(worthy) = worthy {
                with(|state| {
                    state.players.retain(|(p, _)| *p != id);
                    state.players.push((id, worthy));
                });
            }
        }
        if stale && self.read_in <= 0 {
            self.read_in = READ_EVERY;
            let players = read(host, keys);
            with(|state| {
                state.players = players;
                state.stale = false;
            });
        }
    }
}

/// Every online player and whether they hold every boss advancement in `keys`.
fn read(host: &mut dyn ServerHost, keys: &[&str]) -> Vec<(u32, bool)> {
    let mut players = Vec::new();
    for dimension in VANILLA_LEVELS {
        let Some(level) = host.level(dimension) else {
            continue;
        };
        for player in level.online_players(&*host).unwrap_or_default() {
            let json = player.advancements(&*host).unwrap_or_default();
            players.push((player.entity().id(), worthy(&json, keys)));
        }
    }
    players
}

/// Whether a player's advancements JSON holds every boss in `keys` (the dragon's left out).
fn worthy(json: &str, keys: &[&str]) -> bool {
    keys.iter()
        .filter(|key| **key != DRAGON_KEY)
        .all(|key| done(json, key))
}

/// The refused player is told `text`, in chat, with a dull toll.
fn notice(host: &mut dyn ServerHost, id: u32, text: &str) {
    let Some(player) = host.entity(id) else {
        return;
    };
    let line =
        format!("tellraw @s {{\"text\":\"{text}\",\"color\":\"dark_purple\",\"italic\":true}}");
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
    fn only_the_dragon_is_sealed_and_kill_always_works() {
        assert!(!refuses("minecraft:zombie", "minecraft:player_attack", 5));
        assert!(!refuses(DRAGON, "minecraft:generic_kill", 5));
    }

    #[test]
    fn only_a_worthy_players_own_blow_gets_through() {
        with(|state| state.players = vec![(7, true), (8, false)]);
        // A worthy player's blow, arrow or throwable lands.
        assert!(!refuses(DRAGON, "minecraft:player_attack", 7));
        assert!(!refuses(DRAGON, "minecraft:arrow", 7));
        assert!(!refuses(DRAGON, "minecraft:thrown", 7));
        // An unworthy player's does not, whatever it is.
        assert!(refuses(DRAGON, "minecraft:player_attack", 8));
        assert!(refuses(DRAGON, "minecraft:arrow", 8));
        assert!(refuses(DRAGON, "minecraft:thrown", 8));
        // A blow no known player caused is not checked: the End entry gate keeps the unworthy
        // out, so beds, TNT, crystals and mobs cost no per-attacker lookup.
        assert!(!refuses(DRAGON, "minecraft:bad_respawn_point", 0));
        assert!(!refuses(DRAGON, "minecraft:explosion", 9001));
        assert!(!refuses(DRAGON, "minecraft:mob_attack", 9002));
        // The void still works.
        assert!(!refuses(DRAGON, "minecraft:out_of_world", 0));
    }
}
