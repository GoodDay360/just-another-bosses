//! Helpers a player can strike (a puzzle's targets): the `attack_entity` hook notes a blow on
//! a watched entity and cancels it; the boss takes it from its own tick. Hook-safe: no host
//! calls while the lock is held.
use std::sync::Mutex;

/// Watched entities, and whether each was struck since it was last checked.
static WATCHED: Mutex<Vec<(u32, bool)>> = Mutex::new(Vec::new());

fn watched() -> std::sync::MutexGuard<'static, Vec<(u32, bool)>> {
    WATCHED
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Starts noting blows on `id`.
pub fn watch(id: u32) {
    watched().push((id, false));
}

/// Stops noting blows on `id`.
pub fn forget(id: u32) {
    watched().retain(|(watched, _)| *watched != id);
}

/// A player struck `id` (from the hook): true when it's watched (the blow is taken).
pub fn on_attack(id: u32) -> bool {
    let mut watched = watched();
    match watched.iter_mut().find(|(watched, _)| *watched == id) {
        Some((_, struck)) => {
            *struck = true;
            true
        }
        None => false,
    }
}

/// Whether `id` was struck since the last call.
pub fn take(id: u32) -> bool {
    let mut watched = watched();
    match watched.iter_mut().find(|(watched, _)| *watched == id) {
        Some((_, struck)) => std::mem::take(struck),
        None => false,
    }
}
