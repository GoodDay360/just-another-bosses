//! **Wrath Meter**: the Wrathful Dead's rage, fed by every blow that lands on it.
//!
//! Every hit a player lands on him adds `rage_per_hit` to a meter (shown in the world as a ring
//! around him and on the players' action bars). At `max_rage` — or at 75% of it in his second
//! wind — his next move is forced to be **Wrath Unbound** and the meter drops back to zero.
//! The lesson: stop hitting before the meter fills (let the openings pass), then burst when it
//! has just erupted. State is a static map keyed by the boss's entity id; the kit's presence
//! updates it every tick and clears it in `clean_up`.
use std::collections::HashMap;
use std::sync::Mutex;

pub const CONFIG: &str = "\
[wrath_meter]
# Every hit a player lands on him adds `rage_per_hit`; at `max_rage` (75% of it in his second
# wind) his next move is Wrath Unbound and the meter resets to zero.
max_rage = 10.0
rage_per_hit = 1.0
";

pub struct Settings {
    pub max: f32,
    pub per_hit: f32,
}

impl Settings {
    pub fn load() -> Self {
        let v = crate::common::config::current(super::NAME);
        Self {
            max: v.ranged("wrath_meter.max_rage", 10.0, 1.0, 100.0) as f32,
            per_hit: v.ranged("wrath_meter.rage_per_hit", 1.0, 0.1, 20.0) as f32,
        }
    }
}

#[derive(Default)]
struct Meter {
    rage: f32,
    last_health: f32,
    seen: bool,
}

static METERS: Mutex<Option<HashMap<u32, Meter>>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut HashMap<u32, Meter>) -> R) -> R {
    let mut guard = METERS.lock().unwrap_or_else(|p| p.into_inner());
    f(guard.get_or_insert_with(HashMap::new))
}

pub fn begin(boss: u32) {
    with(|map| {
        map.insert(boss, Meter::default());
    });
}

/// Notes the boss's health this tick. A drop adds a hit's worth of rage; returns the new rage
/// when a hit landed.
pub fn watch(boss: u32, health: f32) -> Option<f32> {
    let settings = Settings::load();
    with(|map| {
        let meter = map.entry(boss).or_default();
        if !meter.seen {
            meter.seen = true;
            meter.last_health = health;
            return None;
        }
        if health < meter.last_health - 1e-3 {
            meter.rage = (meter.rage + settings.per_hit).min(settings.max);
            meter.last_health = health;
            Some(meter.rage)
        } else {
            meter.last_health = health;
            None
        }
    })
}

pub fn rage(boss: u32) -> f32 {
    with(|map| map.get(&boss).map_or(0.0, |m| m.rage))
}

/// Whether the meter has filled enough to force Wrath Unbound.
pub fn is_full(boss: u32, enraged: bool) -> bool {
    let settings = Settings::load();
    let trigger = if enraged {
        settings.max * 0.75
    } else {
        settings.max
    };
    rage(boss) >= trigger
}

pub fn reset(boss: u32) {
    with(|map| {
        if let Some(meter) = map.get_mut(&boss) {
            meter.rage = 0.0;
        }
    });
}

pub fn clear(boss: u32) {
    with(|map| {
        map.remove(&boss);
    });
}
