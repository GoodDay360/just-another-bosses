//! The Ender Dragon's seal: it can't be hurt until the bosses are beaten. A player who holds
//! every boss advancement of the mod's tab (`bosses::ADVANCEMENTS`, the dragon's own left out)
//! can hurt it; anyone else's blows do nothing. Damage no player causes (a bed's blast) counts
//! when a worthy player is online. `/kill` and the void always work.
//!
//! Cheap, even under spam: the hook looks the attacker up in a list. The whole list is read
//! from the players' advancements only when [`request`]ed (a player joins, the mod grants a
//! boss), at most once a second. A refused player is looked at again alone, at most every
//! `RECHECK` (an advancement granted by command counts then); an attacker who turns out not to
//! be a player is remembered and never looked at again. All from the server tick; no polling.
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
/// Attackers remembered as not players.
const MAX_STRANGERS: usize = 64;
const NOTICE_EVERY: i32 = 200;
/// What a blocked player is told in chat (flavour only).
const NOTICE: &str =
    "You are not strong enough to wound this beast. Harvest the power of its kin first.";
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
    /// Attackers to look at alone, and those that aren't players.
    check: Vec<u32>,
    strangers: Vec<u32>,
    /// Players whose blow was refused since the last tick.
    refused: Vec<u32>,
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
        let any = state.players.iter().any(|(_, worthy)| *worthy);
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
                // Not a player we know: a mob, nobody, or a player who just respawned.
                if let Ok(id) = u32::try_from(causing)
                    && id > 0
                    && !state.strangers.contains(&id)
                    && !state.check.contains(&id)
                {
                    state.check.push(id);
                }
                !any
            }
        }
    })
}

/// From the server tick: reads the list when asked (at most every `READ_EVERY`), looks at
/// attackers it doesn't know, and tells the refused why, now and then. Its state is taken out
/// of its lock for the tick (no lock held across a host call).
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
        let (stale, refused, check) = with(|state| {
            (
                state.stale,
                std::mem::take(&mut state.refused),
                std::mem::take(&mut state.check),
            )
        });
        for id in refused {
            if self.noticed.iter().any(|(p, _)| *p == id) {
                continue;
            }
            self.noticed.push((id, NOTICE_EVERY));
            notice(host, id);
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
            with(|state| match worthy {
                Some(worthy) => {
                    state.players.retain(|(p, _)| *p != id);
                    state.players.push((id, worthy));
                }
                None => {
                    if state.strangers.len() >= MAX_STRANGERS {
                        state.strangers.remove(0);
                    }
                    state.strangers.push(id);
                }
            });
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

/// The refused player is told, in chat, with a dull toll.
fn notice(host: &mut dyn ServerHost, id: u32) {
    let Some(player) = host.entity(id) else {
        return;
    };
    let line =
        format!("tellraw @s {{\"text\":\"{NOTICE}\",\"color\":\"dark_purple\",\"italic\":true}}");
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
}
