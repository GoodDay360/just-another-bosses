//! **Ironhide**: the Iron Warden's plates and shield state, shared between its presence and its
//! moves.
//!
//! - **Plates**: `plates` iron plates sit on his body (drawn by the presence). One falls off each
//!   time his phase's health crosses a gate (75%, 50%, 25%), taking `armor_per_plate` armor with
//!   it (a transient armor modifier the presence keeps current). With every plate gone he is
//!   **exposed**: Plate Break and Fist Slam come faster and heavier.
//! - **Shield Wall**: while it holds, the presence refunds any hit that lands while no player is
//!   behind him — hits from the front are swallowed, flank hits stand. The wall's facing yaw is
//!   recorded here by the Shield Wall move; the presence reads it each tick.
//!
//! State is a static map keyed by the boss's entity id; the presence clears it in `clean_up`.
use std::collections::HashMap;
use std::sync::Mutex;

pub const CONFIG: &str = "\
[ironhide]
# Ironhide: `plates` iron plates on his body; one falls off each time his phase health crosses a
# gate (75%, 50%, 25%), taking `armor_per_plate` armor with it. With every plate gone he is
# exposed and strikes faster. Shield Wall swallows hits from the front; flank hits stand.
plates = 4
armor_per_plate = 3.0
";

pub struct Settings {
    pub plates: usize,
    pub armor_per_plate: f64,
}

impl Settings {
    pub fn load() -> Self {
        let v = crate::common::config::current(super::NAME);
        Self {
            plates: v.ranged("ironhide.plates", 4.0, 1.0, 8.0) as usize,
            armor_per_plate: v.ranged("ironhide.armor_per_plate", 3.0, 0.0, 20.0),
        }
    }
}

#[derive(Default)]
struct State {
    plates: HashMap<u32, usize>,
    shields: HashMap<u32, f64>,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    let mut guard = STATE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    f(guard.get_or_insert_with(State::default))
}

/// The presence reports how many plates are still on `boss`.
pub fn set_plates(boss: u32, count: usize) {
    with(|state| {
        state.plates.insert(boss, count);
    });
}

/// Plates left on `boss` (None before its presence has reported).
pub fn plates(boss: u32) -> Option<usize> {
    with(|state| state.plates.get(&boss).copied())
}

/// True once every plate is gone.
pub fn exposed(boss: u32) -> bool {
    plates(boss) == Some(0)
}

/// Shield Wall up at `yaw` (Minecraft yaw, degrees).
pub fn raise_shield(boss: u32, yaw: f64) {
    with(|state| {
        state.shields.insert(boss, yaw);
    });
}

pub fn shield_yaw(boss: u32) -> Option<f64> {
    with(|state| state.shields.get(&boss).copied())
}

pub fn lower_shield(boss: u32) {
    with(|state| {
        state.shields.remove(&boss);
    });
}

/// The fight ended (or the phase changed): forget both.
pub fn clear(boss: u32) {
    with(|state| {
        state.plates.remove(&boss);
        state.shields.remove(&boss);
    });
}
