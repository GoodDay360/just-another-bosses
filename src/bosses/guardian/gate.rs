//! The Tide Guardian's shell: **The Watchful Eye**.
//!
//! While its eye is shut the Guardian's shell shrugs every blow off (`health::set_invulnerable`);
//! only while its eye is **open** does it have its real health scale and can be hurt. The open/closed
//! state is one flag per fight (by boss id); attacks raise it for their eye-open windows and the
//! watcher here re-applies it every tick after the brain's own health scaling has run, so the
//! shell never flickers open on a scaling recount.
//!
//! The effect lives on the cinematic stage (renewed every few ticks by the Presence and dropped
//! the moment the boss leaves or the fight is cleaned up).
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use mod_api::{LevelRef, ServerHost};

use crate::common::boss::Ctx;
use crate::common::cine::stage;
use crate::common::config;
use crate::common::health;
use crate::common::phases;

use super::{FIGHT_SCALE, NAME, PHASES, REACH};

struct Slot {
    boss: u32,
    open: Arc<AtomicBool>,
}

static EYES: Mutex<Vec<Slot>> = Mutex::new(Vec::new());

fn lock() -> std::sync::MutexGuard<'static, Vec<Slot>> {
    EYES.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The eye flag of boss `boss` (created shut on first use).
pub fn eye(boss: u32) -> Arc<AtomicBool> {
    let mut guard = lock();
    if let Some(slot) = guard.iter().find(|slot| slot.boss == boss) {
        return slot.open.clone();
    }
    let open = Arc::new(AtomicBool::new(false));
    guard.push(Slot {
        boss,
        open: open.clone(),
    });
    open
}

/// Whether the Guardian's eye is open right now.
pub fn is_open(boss: u32) -> bool {
    lock()
        .iter()
        .find(|slot| slot.boss == boss)
        .is_some_and(|slot| slot.open.load(Ordering::Relaxed))
}

/// Drops boss `boss`'s eye flag (the fight ended).
pub fn seal(boss: u32) {
    lock().retain(|slot| slot.boss != boss);
}

/// Keeps the shell watcher ticking for the calling boss (call every few ticks).
pub fn keep_alive(cx: &mut Ctx<'_>) {
    let boss = cx.entity.id();
    eye(boss);
    stage::play(
        cx.host,
        cx.dimension,
        ShellGate {
            boss,
            left: 8,
        },
    );
}

struct ShellGate {
    boss: u32,
    left: i32,
}

impl stage::Effect for ShellGate {
    fn tick(
        &mut self,
        host: &mut dyn ServerHost,
        level: LevelRef,
        _dimension: &str,
        _rng: &mut crate::common::rng::Rng,
    ) -> bool {
        let open = {
            let guard = lock();
            match guard.iter().find(|slot| slot.boss == self.boss) {
                Some(slot) => Some(slot.open.load(Ordering::Relaxed)),
                None => None,
            }
        };
        let Some(open) = open else {
            return false;
        };
        if host.entity(self.boss).is_none() {
            seal(self.boss);
            return false;
        }
        if open {
            refresh_scale(host, level, self.boss);
        } else {
            health::set_invulnerable(self.boss);
        }
        self.left -= 1;
        self.left > 0
    }
}

/// Writes the Guardian's real health scale for the fight (the same formula as
/// `common::health::Scaling::tick`, multiplied by the current phase's share of the fight).
fn refresh_scale(host: &mut dyn ServerHost, level: LevelRef, boss: u32) {
    let v = config::current(NAME);
    let health_scale = v.ranged("boss.health_scale", FIGHT_SCALE, 0.01, 1000.0);
    let extra = v.ranged(
        "boss.extra_player_health_scale",
        health::EXTRA_PLAYER_HEALTH_SCALE,
        0.0,
        100.0,
    );
    let max_players = v.count("boss.max_scaled_players", health::MAX_SCALED_PLAYERS, 0, 1000);
    let Some(entity) = host.entity(boss) else {
        return;
    };
    let Some(at) = entity.position(&*host) else {
        return;
    };
    let all = phases::load_all(&PHASES, NAME);
    let index = phases::saved_phase(&*host, entity).unwrap_or(0);
    let share = all
        .get(index)
        .map(|phase| phase.health_share as f32)
        .unwrap_or(1.0);
    let players = level
        .online_players(host)
        .unwrap_or_default()
        .into_iter()
        .filter(|player| {
            player.is_creative(host) == Some(false) && player.is_spectator(host) == Some(false)
        })
        .filter(|player| {
            let entity = player.entity();
            host.living(entity)
                .and_then(|living| living.health(&*host))
                .is_some_and(|health| health > 0.0)
        })
        .filter(|player| {
            player
                .entity()
                .position(&*host)
                .is_some_and(|pos| crate::common::boss::distance(pos, at) <= REACH)
        })
        .count();
    let fight = health::scale_for(health_scale, extra, players, max_players) * share;
    health::update(boss, fight);
}
