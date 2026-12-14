//! The dragon's phases are in place: one entity wears every phase, and the fight's real end
//! (vanilla's `setDragonKilled`: the exit portal, the egg, the experience) must not happen
//! half-way through. Two guards keep it that way, both fed from the dragon's tick and read by
//! `src/lib.rs`'s damage and death hooks, which can run inside another boss's tick: no entry
//! here is ever held across a host call.
//!
//! - **A phase's last sliver is invulnerable.** A hit is cut short of emptying the bar
//!   ([`clamp_damage`]); the tick sees [`KEEP_ALIVE`] and begins the phase change instead. The
//!   estimate is kept honest by [`observe`] (once a tick) and [`note_damage`] (after each hit).
//! - **A phase's death is not a death.** If anything still takes it to zero, `living_death`
//!   is cancelled ([`holds_death`]), so the vanilla fight is never told. `/kill` and the void
//!   are exempt: they end the fight for real, as they do for every boss.
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

/// The health a phase ends at: below this, the tick starts the next phase.
pub const KEEP_ALIVE: f32 = 0.5;

/// Damage types that end the fight outright, whatever phase it is in.
const FINAL: &[&str] = &["minecraft:generic_kill", "minecraft:out_of_world"];

#[derive(Default)]
struct State {
    /// Dragons whose next phase is still to come: their death is held, and their bar cannot
    /// be emptied.
    held: HashSet<u32>,
    /// Dragons whose death was held since the last tick: emptied by a hit the guard missed,
    /// they are revived into the phase change instead of dying.
    held_deaths: HashSet<u32>,
    /// The health last seen, or last left by a hit, by dragon id.
    health: HashMap<u32, f32>,
    /// Dragons whose blows land harder for a while (the Yielding multiplies them).
    weakness: HashMap<u32, f32>,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

fn with<T>(f: impl FnOnce(&mut State) -> T) -> T {
    let mut state = STATE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    f(state.get_or_insert_with(State::default))
}

/// Whether entity `id`'s death from `damage_type` is held back: a dragon with a next phase,
/// and not `/kill` or the void.
pub fn holds_death(id: u32, damage_type: &str) -> bool {
    if FINAL.contains(&damage_type) {
        return false;
    }
    with(|state| {
        let held = state.held.contains(&id);
        if held {
            state.held_deaths.insert(id);
        }
        held
    })
}

/// Whether a death of dragon `id` was held since the last call (once): its body must be
/// revived into the phase change rather than the fight ending.
pub fn take_held_death(id: u32) -> bool {
    with(|state| state.held_deaths.remove(&id))
}

/// Dragon `id` has (or has not) a next phase: its death is held while it has one.
pub fn hold(id: u32, on: bool) {
    with(|state| {
        if on {
            state.held.insert(id);
        } else {
            state.held.remove(&id);
        }
    });
}

/// The dragon's health, as its tick just read it.
pub fn observe(id: u32, health: f32) {
    with(|state| {
        state.health.insert(id, health.max(0.0));
    });
}

/// A hit of `damage` on dragon `id`, adjusted for its fight: while a phase is left, it is cut
/// short of the bar's last sliver (the phase ends by the tick's transition, never by a real
/// death), and it is multiplied while the dragon is yielding (its own mercy). None when the
/// dragon does not guard its phases right now, so the hit is left as it was.
pub fn adjust_damage(id: u32, damage: f32) -> Option<f32> {
    with(|state| {
        let weakness = state.weakness.get(&id).copied().unwrap_or(1.0);
        let adjusted = damage * weakness;
        if !state.held.contains(&id) {
            // The last phase: no cap, but a yielding dragon still takes the harder blow.
            return (weakness != 1.0).then_some(adjusted);
        }
        let health = state.health.get(&id).copied()?;
        Some(adjusted.min((health - KEEP_ALIVE).max(0.0)))
    })
}

/// Blows on dragon `id` land `multiplier` times as hard until [`unweaken`] (the Yielding).
pub fn weaken(id: u32, multiplier: f32) {
    with(|state| {
        state.weakness.insert(id, multiplier.max(0.0));
    });
}

/// The yielding is over: blows land as they should again.
pub fn unweaken(id: u32) {
    with(|state| {
        state.weakness.remove(&id);
    });
}

/// A hit on dragon `id` landed for `applied`: the health estimate follows it, so a second hit
/// in the same tick cannot overshoot the bar either.
pub fn note_damage(id: u32, applied: f32) {
    if !applied.is_finite() || applied <= 0.0 {
        return;
    }
    with(|state| {
        if let Some(health) = state.health.get_mut(&id) {
            *health = (*health - applied).max(0.0);
        }
    });
}

/// Forgets dragon `id` (its `clean_up`, or its real death).
pub fn forget(id: u32) {
    with(|state| {
        state.held.remove(&id);
        state.held_deaths.remove(&id);
        state.health.remove(&id);
        state.weakness.remove(&id);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hit_cannot_empty_the_bar_but_kill_and_void_are_exempt() {
        observe(7_001, 4.0);
        // Nothing is guarded until the dragon says a phase is left.
        assert_eq!(adjust_damage(7_001, 100.0), None);
        hold(7_001, true);
        assert_eq!(adjust_damage(7_001, 100.0), Some(3.5));
        note_damage(7_001, 3.5);
        assert_eq!(adjust_damage(7_001, 100.0), Some(0.0));
        assert!(holds_death(7_001, "minecraft:player_attack"));
        assert!(take_held_death(7_001));
        assert!(!take_held_death(7_001));
        assert!(!holds_death(7_001, "minecraft:generic_kill"));
        assert!(!holds_death(7_002, "minecraft:player_attack"));
        // Yielding: blows land harder, still never emptying the bar.
        weaken(7_001, 2.0);
        observe(7_001, 4.0);
        assert_eq!(adjust_damage(7_001, 1.0), Some(2.0));
        unweaken(7_001);
        assert_eq!(adjust_damage(7_001, 1.0), Some(1.0));
        // The last phase: no cap, but the yielding still multiplies the blow.
        hold(7_001, false);
        assert_eq!(adjust_damage(7_001, 100.0), None);
        weaken(7_001, 2.0);
        assert_eq!(adjust_damage(7_001, 10.0), Some(20.0));
        unweaken(7_001);
        forget(7_001);
        assert!(!holds_death(7_001, "minecraft:player_attack"));
        assert_eq!(adjust_damage(7_001, 100.0), None);
    }
}
