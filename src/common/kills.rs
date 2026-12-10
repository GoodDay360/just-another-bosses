//! Players a boss's blow has killed since its last tick.
//!
//! `living_death` notes a kill here rather than reaching into the boss itself: the hook can run
//! in the middle of a boss's own attack tick, while `src/lib.rs` has the bosses taken out of its
//! tracker. The boss's next tick takes the count and reacts (the Wither drinks health back).
use std::collections::HashMap;
use std::sync::Mutex;

/// Kills per boss since its last tick. A short-lived note, never saved.
static KILLS: Mutex<Option<HashMap<u32, u32>>> = Mutex::new(None);

fn kills() -> std::sync::MutexGuard<'static, Option<HashMap<u32, u32>>> {
    KILLS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Boss `boss`'s blow just killed a player. Hook-safe.
pub fn note(boss: u32) {
    *kills()
        .get_or_insert_with(HashMap::new)
        .entry(boss)
        .or_insert(0) += 1;
}

/// How many players `boss` has killed since the last call; clears them.
pub fn take(boss: u32) -> u32 {
    kills()
        .as_mut()
        .and_then(|kills| kills.remove(&boss))
        .unwrap_or(0)
}

/// Forgets the kills noted for boss `boss`: for its `clean_up`.
pub fn forget(boss: u32) {
    if let Some(kills) = kills().as_mut() {
        kills.remove(&boss);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kills_are_counted_per_boss_and_cleared_when_taken() {
        note(1);
        note(1);
        note(2);
        assert_eq!(take(1), 2);
        assert_eq!(take(1), 0);
        assert_eq!(take(2), 1);
    }

    #[test]
    fn forgetting_drops_what_was_noted() {
        note(3);
        forget(3);
        assert_eq!(take(3), 0);
    }
}
