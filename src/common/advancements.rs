//! The mod's advancement tab: a root every player has from the start, and one advancement per
//! boss, granted to everyone who hurt it (and the players near its fall) when it's beaten for
//! good. Plain data-pack JSON pushed from the `data_pack_files` hook, so a vanilla client shows
//! the tab with nothing installed.
//!
//! A boss lists itself in `bosses::ADVANCEMENTS` and calls [`grant`] at its true end (its last
//! phase dying a fair death: not `/kill`, not the void). Titles are flavour only: never a
//! moveset (see "Keep it a mystery" in `CLAUDE.md`).
//!
//! The mod also records the win in the player's persistent data, under `PlayerPersisted` (the
//! part that survives a death): the game has no way to read an advancement's progress, so that
//! record is what Souls Power and the End's seal read. The advancement itself is the vanilla
//! toast and tab entry.
use std::collections::HashMap;
use std::sync::Mutex;

use mod_api::{Compound, EntityRef, PermissionLevel, PlayerRef, ServerHost, Tag};

use crate::MOD_ID;
use crate::common::boss::distance;

/// What a unique boss is worth in Souls Power: the share of melee damage it adds, once, the
/// first time it falls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    /// Every hostile mob's boss version.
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

/// How the player meets a boss, as its entry in the `/boss` compendium says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Encounter {
    /// It spawns on its own. The line hints where it lingers; clicking its entry does nothing.
    Lingering(&'static str),
    /// Nothing in play summons it yet (a command does): listed in the tab and the compendium,
    /// but it cannot seal the End until it has an encounter.
    #[allow(dead_code)]
    Summoned(&'static str),
    /// A rite summons it. The grid is laid out top row first, left to right, with `None` for an
    /// empty space; clicking its entry opens the page that shows it.
    Rite {
        /// The blocks to place, as a 3x3 wall.
        grid: [[Option<&'static str>; 3]; 3],
        /// The rite page's note lines: how to stand the pattern up, or what to place last.
        note: &'static [&'static str],
        /// The offering shown in the middle of the rite page, and how many of it.
        offering: Option<(&'static str, u32)>,
    },
    /// An altar laid flat calls it (`common::altar`): any shape up to 5x5, woken by an offering
    /// or a keystone. Clicking its entry opens the page that shows it.
    Altar(&'static crate::common::altar::Altar),
}

impl Encounter {
    /// Whether a rite or an altar calls it (its `/boss` entry opens a page).
    pub const fn has_rite(&self) -> bool {
        matches!(self, Encounter::Rite { .. } | Encounter::Altar(_))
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
    /// The in-game head item the `/boss` list shows for it, where vanilla has one; otherwise
    /// the list falls back to `icon`.
    pub head: Option<&'static str>,
    /// What it adds to the player's Souls Power.
    pub tier: Tier,
    /// How the player meets it (`common::compendium`, the `/boss` menu).
    pub encounter: Encounter,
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

/// The line the tab's first node (the root) shows: how to open the `/boss` compendium. The boss
/// nodes below it keep only their lore and Souls Power share.
const COMPENDIUM_LINE: &str = "Use /boss to open the boss compendium";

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

/// The player-data key the death-surviving compound lives under, and the prefix of each win.
const PERSISTED: &str = "PlayerPersisted";
const WIN_PREFIX: &str = "just_another_bosses.";
/// Set once the one-time advancement-to-win reconciliation has run for this player.
const MIGRATED: &str = "just_another_bosses.migrated";

fn wins(data: &Compound) -> Option<&Compound> {
    match data.get(&PERSISTED.into())? {
        Tag::Compound(wins) => Some(wins),
        _ => None,
    }
}

/// Whether player data `data` records boss `key` as beaten.
pub fn recorded(data: &Compound, key: &str) -> bool {
    let Some(wins) = wins(data) else {
        return false;
    };
    matches!(
        wins.get(&format!("{WIN_PREFIX}{key}").as_str().into()),
        Some(Tag::Byte(1))
    )
}

/// The `PlayerPersisted` compound of `data`, creating it when missing.
fn wins_mut(data: &mut Compound) -> &mut Compound {
    let persisted = data
        .entry(PERSISTED.into())
        .or_insert_with(|| Tag::Compound(Compound::new()));
    if !matches!(persisted, Tag::Compound(_)) {
        *persisted = Tag::Compound(Compound::new());
    }
    let Tag::Compound(wins) = persisted else {
        unreachable!()
    };
    wins
}

/// Records boss `key` as beaten in player data `data`.
fn record(data: &mut Compound, key: &str) {
    wins_mut(data).insert(format!("{WIN_PREFIX}{key}").as_str().into(), Tag::Byte(1));
}

/// Whether the one-time reconciliation has already run for this player.
fn migrated(data: &Compound) -> bool {
    wins(data).is_some_and(|wins| matches!(wins.get(&MIGRATED.into()), Some(Tag::Byte(1))))
}

fn mark_migrated(data: &mut Compound) {
    wins_mut(data).insert(MIGRATED.into(), Tag::Byte(1));
}

/// Whether player `player` has already beaten boss `key`.
pub fn has_earned(host: &dyn ServerHost, player: PlayerRef, key: &str) -> bool {
    player
        .persistent_data(&*host)
        .is_some_and(|data| recorded(&data, key))
}

/// Records boss `key` as beaten by `player`; false when their data could not be written.
pub fn mark(host: &mut dyn ServerHost, player: PlayerRef, key: &str) -> bool {
    let mut data = player.persistent_data(&*host).unwrap_or_default();
    record(&mut data, key);
    player.set_persistent_data(host, data).is_ok()
}

/// Player data recording `keys` as beaten: for tests outside this module.
#[cfg(test)]
pub fn sample(keys: &[&str]) -> Compound {
    let mut data = Compound::new();
    for key in keys {
        record(&mut data, key);
    }
    data
}

/// Every boss's players who hurt it, by advancement key: its phases are separate entities,
/// so what a player earns is keyed by the boss, not by an id. Only ids: the key is looked up
/// again when the fight ends, and the player may have left.
static HURT: Mutex<Option<HashMap<&'static str, Vec<u32>>>> = Mutex::new(None);

/// A player hurt boss `key`: they earn its advancement when it falls, however far they are.
/// Called from `living_damage_post`, so it makes no host calls.
pub fn hurt(key: &'static str, player: u32) {
    let mut hurt = HURT.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let players = hurt
        .get_or_insert_with(HashMap::new)
        .entry(key)
        .or_default();
    // Bounded: a long, crowded fight must not grow this without end. A mob that hurt the
    // boss can be here too; only ids of players still online earn anything at the grant.
    if players.len() < 128 && !players.contains(&player) {
        players.push(player);
    }
}

/// Forgets who hurt boss `key`: a fight ended unfairly (`/kill`, the void) starts clean.
pub fn forget(key: &str) {
    let mut hurt = HURT.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(map) = hurt.as_mut() {
        map.remove(key);
    }
}

/// Takes who hurt boss `key`: a true death spends the list on its grant.
fn take_hurt(key: &str) -> Vec<u32> {
    let mut hurt = HURT.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    hurt.as_mut()
        .and_then(|map| map.remove(key))
        .unwrap_or_default()
}

/// Grants boss `boss`'s advancement to every player who hurt it, wherever they are, and to
/// those near the fall (not spectating) who may have fought it from a distance. Silent (run as
/// each player); vanilla shows the toast and the chat line. Returns the players who just earned
/// it, for the Souls Power announcement.
pub fn grant(
    host: &mut dyn ServerHost,
    source: EntityRef,
    reach: f64,
    boss: &BossAdvancement,
) -> Vec<PlayerRef> {
    let at = source.position(&*host);
    let hurt = take_hurt(boss.key);
    let mut earned = Vec::new();
    // Run it as each player, not as the boss: `@s` reaches a contributor in another dimension,
    // and works even when the boss's body is already gone. The win record is what `/boss` and
    // Souls Power read, so it is written even when the advancement was already earned (or the
    // command is refused): otherwise a player who beat the boss before their record was lost
    // could never be counted again.
    let command = format!("advancement grant @s only {MOD_ID}:{}", boss.key);
    for player in host.players().server_players() {
        if player.is_spectator(&*host) == Some(true) {
            continue;
        }
        let entity = player.entity();
        let near = at
            .zip(entity.position(&*host))
            .is_some_and(|(at, pos)| distance(at, pos) <= reach);
        if !near && !hurt.contains(&entity.id()) {
            continue;
        }
        let already = has_earned(&*host, player, boss.key);
        if !advancement_done(&*host, player, boss.key) {
            let _ = entity.run_command(host, &command, PermissionLevel::Gamemasters);
        }
        if !already && mark(host, player, boss.key) {
            earned.push(player);
        }
    }
    earned
}

/// Reconciles a player's two win records once on login: a boss beaten in an advancement but
/// missing from the saved record is recorded, and a saved win whose advancement is missing is
/// granted again. Fixes saves desynchronised by an older version or a partial world move, and
/// marks the player so later logins skip the check altogether.
pub fn sync(host: &mut dyn ServerHost, player: PlayerRef, bosses: &[BossAdvancement]) {
    let mut data = player.persistent_data(&*host).unwrap_or_default();
    if migrated(&data) {
        return;
    }
    let Some(json) = player.advancements(&*host) else {
        return;
    };
    let mut restore = Vec::new();
    for boss in bosses {
        let advancement = done(&json, boss.key);
        let recorded = recorded(&data, boss.key);
        if advancement && !recorded {
            record(&mut data, boss.key);
        } else if recorded && !advancement {
            restore.push(boss.key);
        }
    }
    mark_migrated(&mut data);
    let _ = player.set_persistent_data(host, data);
    for key in restore {
        let command = format!("advancement grant @s only {MOD_ID}:{key}");
        let _ = player
            .entity()
            .run_command(host, &command, PermissionLevel::Gamemasters);
    }
}

/// Whether advancement `just_another_bosses:<key>` is done in `json`, the text
/// `player_advancements` gives.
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

/// Whether `player`'s vanilla advancement for `key` is done.
fn advancement_done(host: &dyn ServerHost, player: PlayerRef, key: &str) -> bool {
    player
        .advancements(host)
        .is_some_and(|json| done(&json, key))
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
    "description": {{ "text": "{lore}", "color": "gray", "extra": [{{ "text": "\n{compendium}", "color": "gold" }}] }},
    "background": "{BACKGROUND}",
    "show_toast": false,
    "announce_to_chat": false
  }},
  "requirements": [["joined"]]
}}"#,
        title = text(ROOT_TITLE, "dark_purple"),
        lore = escaped(ROOT_DESCRIPTION),
        compendium = escaped(COMPENDIUM_LINE),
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

/// What a tier's share of Souls Power reads as, under a boss's description and in the death
/// announcement.
pub fn bonus_line(tier: Tier) -> String {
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
    format!(r#"{{ "text": "{}", "color": "{color}" }}"#, escaped(words))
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
    fn a_win_is_recorded_in_the_part_of_player_data_that_survives_death() {
        let mut data = Compound::new();
        assert!(!recorded(&data, "wither"));
        record(&mut data, "wither");
        assert!(recorded(&data, "wither"));
        assert!(!recorded(&data, "warden"));
        assert!(matches!(data.get(&PERSISTED.into()), Some(Tag::Compound(_))));
    }

    #[test]
    fn the_migration_flag_is_kept_with_the_wins() {
        let mut data = Compound::new();
        assert!(!migrated(&data));
        ensure_wins_compound(&mut data);
        assert!(!migrated(&data));
        mark_migrated(&mut data);
        assert!(migrated(&data));
        record(&mut data, "wither");
        assert!(migrated(&data));
        assert!(recorded(&data, "wither"));
    }

    fn ensure_wins_compound(data: &mut Compound) {
        let _ = wins_mut(data);
    }

    #[test]
    fn advancement_done_reads_only_the_matching_entry() {
        let json = r#"{
            "DataVersion": 5141,
            "just_another_bosses:root": {"criteria": {"joined": "2026-12-10 14:03:13 +0000"}, "done": true},
            "just_another_bosses:zombie": {"criteria": {"defeated": "2026-12-16 16:13:20 +0000"}, "done": true},
            "just_another_bosses:spider": {"criteria": {}, "done": false}
        }"#;
        assert!(done(json, "zombie"));
        assert!(!done(json, "spider"));
        assert!(!done(json, "wither"));
    }

    #[test]
    fn hurt_players_are_kept_per_boss_and_spent_once() {
        hurt("test-wither", 7);
        hurt("test-wither", 7);
        hurt("test-wither", 9);
        hurt("test-warden", 7);
        assert_eq!(take_hurt("test-wither"), vec![7, 9]);
        assert!(take_hurt("test-wither").is_empty());
        assert_eq!(take_hurt("test-warden"), vec![7]);
    }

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
            head: None,
            tier: Tier::MajorBoss,
            encounter: Encounter::Lingering("y"),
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
        let root = String::from_utf8(files[0].1.clone()).unwrap();
        assert!(
            root.contains(COMPENDIUM_LINE),
            "the root shows the /boss line"
        );
        let defeat = String::from_utf8(files[2].1.clone()).unwrap();
        assert!(defeat.contains(r#"Say \"hi\""#));
        assert!(
            !defeat.contains(COMPENDIUM_LINE),
            "a boss does not repeat the /boss line"
        );
        assert!(defeat.contains("+5% Souls Power"));
    }
}
