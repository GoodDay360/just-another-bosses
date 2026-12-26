//! **The Toll**: the gold coins that fall when the Hoardkeeper strikes.
//!
//! Moves scatter gold onto the ground through this board (`drop_coins`). The kit's presence
//! owns them from there: each coin lies glowing for `coin_seconds` while, after a short delay,
//! it drifts to the Hoardkeeper. **If he reabsorbs it**, he gains a stack of golden armor
//! (`armor_per_coin`, up to `max_stacks`, each lasting `armor_seconds`). **If a player steps on
//! it first** (`pickup_radius`), they deny it to him and take a burst of Speed for
//! `player_speed_seconds`: the fight's economy — grab the coins or pay for them in armor.
//!
//! Drops are plain data in a static map keyed by the boss's entity id; the presence does every
//! host call and clears the board in `clean_up`.
use std::collections::HashMap;
use std::sync::Mutex;

use crate::common::cine::shape::P;

pub const CONFIG: &str = "\
[the_toll]
# The Toll: scattered gold. He reabsorbs coins near him (or left too long) to stack armor;
# a player who steps on one first denies it and gains a burst of Speed.
coin_seconds = 6.0
magnet_delay_ticks = 20
# Blocks per tick a released coin drifts toward him.
magnet_speed = 0.15
absorb_radius = 1.8
pickup_radius = 1.25
armor_per_coin = 2.5
max_stacks = 6
armor_seconds = 10.0
player_speed_seconds = 5.0
";

pub struct Settings {
    pub coin_ticks: i32,
    pub magnet_delay: i32,
    pub magnet_speed: f64,
    pub absorb_radius: f64,
    pub pickup_radius: f64,
    pub armor_per_coin: f64,
    pub max_stacks: usize,
    pub armor_ticks: i32,
    pub speed_ticks: i32,
}

impl Settings {
    pub fn load() -> Self {
        let v = crate::common::config::current(super::NAME);
        let ticks = |key: &str, default: f64| {
            (v.ranged(key, default, 0.0, 600.0) * 20.0).round() as i32
        };
        Self {
            coin_ticks: ticks("the_toll.coin_seconds", 6.0).max(20),
            magnet_delay: ticks("the_toll.magnet_delay_ticks", 1.0),
            magnet_speed: v.ranged("the_toll.magnet_speed", 0.15, 0.0, 2.0),
            absorb_radius: v.ranged("the_toll.absorb_radius", 1.8, 0.2, 10.0),
            pickup_radius: v.ranged("the_toll.pickup_radius", 1.25, 0.2, 5.0),
            armor_per_coin: v.ranged("the_toll.armor_per_coin", 2.5, 0.0, 20.0),
            max_stacks: v.ranged("the_toll.max_stacks", 6.0, 1.0, 20.0) as usize,
            armor_ticks: ticks("the_toll.armor_seconds", 10.0),
            speed_ticks: ticks("the_toll.player_speed_seconds", 5.0),
        }
    }
}

static DROPS: Mutex<Option<HashMap<u32, Vec<P>>>> = Mutex::new(None);

fn lock() -> std::sync::MutexGuard<'static, Option<HashMap<u32, Vec<P>>>> {
    DROPS.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Queues coins to be laid out at `spots` for the boss `boss`.
pub fn drop_coins(boss: u32, spots: &[P]) {
    if spots.is_empty() {
        return;
    }
    let mut guard = lock();
    guard
        .get_or_insert_with(HashMap::new)
        .entry(boss)
        .or_default()
        .extend_from_slice(spots);
}

/// Takes every coin waiting to be laid out for `boss`.
pub fn take_drops(boss: u32) -> Vec<P> {
    lock()
        .as_mut()
        .and_then(|map| map.remove(&boss))
        .unwrap_or_default()
}

/// The fight ended: forget anything still waiting.
pub fn clear(boss: u32) {
    if let Some(map) = lock().as_mut() {
        map.remove(&boss);
    }
}
