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
    /// Dragons whose next phase is still to come: their death is held.
    held: HashSet<u32>,
    /// The health last seen, or last left by a hit, by dragon id.
    health: HashMap<u32, f32>,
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
    with(|state| state.held.contains(&id))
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

/// A hit of `damage` on dragon `id`, cut short of the bar's last sliver: the phase ends by the
/// tick's transition, never by a real death. None when it is not a dragon that guards its
/// phases (the map has no id), so the hit is left as it was.
pub fn clamp_damage(id: u32, damage: f32) -> Option<f32> {
    with(|state| {
        state
            .health
            .get(&id)
            .map(|health| damage.min((health - KEEP_ALIVE).max(0.0)))
    })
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
        state.health.remove(&id);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hit_cannot_empty_the_bar_but_kill_and_void_are_exempt() {
        observe(7_001, 4.0);
        assert_eq!(clamp_damage(7_001, 100.0), Some(3.5));
        note_damage(7_001, 3.5);
        assert_eq!(clamp_damage(7_001, 100.0), Some(0.0));
        hold(7_001, true);
        assert!(holds_death(7_001, "minecraft:player_attack"));
        assert!(!holds_death(7_001, "minecraft:generic_kill"));
        assert!(!holds_death(7_002, "minecraft:player_attack"));
        forget(7_001);
        assert!(!holds_death(7_001, "minecraft:player_attack"));
        assert_eq!(clamp_damage(7_001, 100.0), None);
    }
}
