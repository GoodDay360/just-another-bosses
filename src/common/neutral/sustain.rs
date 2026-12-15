//! Adds a boss calls for a while: vanilla mobs with the mod's helper tag, removed when their
//! time runs out (or when the server stops). They are allies of their boss (`Ctx::is_ally`
//! knows helper ids) and never the boss of their own kind.
use std::sync::Mutex;

use mod_api::ServerHost;

use crate::common::fx;

struct Add {
    id: u32,
    ticks: i32,
}

static ADDS: Mutex<Vec<Add>> = Mutex::new(Vec::new());

/// The most adds alive at once across the whole world: pressure, never a flood, whatever
/// several bosses call at the same moment.
const MAX_ADDS: usize = 48;

fn adds() -> std::sync::MutexGuard<'static, Vec<Add>> {
    ADDS.lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Summons one `kind` of add at each spot, each lasting `ticks`, with a burst of `rgb`.
pub fn summon(
    host: &mut dyn ServerHost,
    dimension: &str,
    kind: &str,
    spots: &[[f64; 3]],
    ticks: i32,
    rgb: [f32; 3],
) {
    let room = MAX_ADDS.saturating_sub(adds().len());
    if room == 0 {
        return;
    }
    let mut born = Vec::new();
    for at in spots.iter().take(room) {
        let id = fx::summon_helper(host, dimension, kind, *at, fx::helper_mob());
        if let Some(id) = id {
            born.push(id);
        }
        if let Some(level) = host.level(dimension) {
            if let Some(particles) = fx::particles() {
                fx::burst(
                    host,
                    level,
                    particles.large_smoke,
                    *at,
                    [0.7; 3],
                    0.04,
                    16,
                );
                fx::burst(host, level, particles.crit, *at, [0.9; 3], 0.25, 14);
            }
            fx::dust(
                host,
                level,
                rgb,
                1.4,
                *at,
                [0.9; 3],
                0.15,
                20,
            );
            fx::sound(
                host,
                level,
                "minecraft:entity.zombie.infect",
                *at,
                1.4,
                0.7,
            );
        }
    }
    let mut adds = adds();
    for id in born {
        adds.push(Add { id, ticks });
    }
}

/// Counts the adds down; the ones whose time is up leave in a puff.
pub fn tick(host: &mut dyn ServerHost) {
    let all = std::mem::take(&mut *adds());
    let mut keep = Vec::new();
    for mut add in all {
        add.ticks -= 1;
        if add.ticks > 0 && host.entity(add.id).is_some() {
            keep.push(add);
            continue;
        }
        if let Some(entity) = host.entity(add.id)
            && let Some(at) = entity.position(&*host)
            && let Some(level) = entity.level(&*host)
            && let Some(particles) = fx::particles()
        {
            fx::burst(host, level, particles.large_smoke, at, [0.6; 3], 0.06, 10);
        }
        // Always unregister it, even when it died on its own: the id must not stay tracked.
        fx::discard_helper(host, add.id);
    }
    adds().extend(keep);
}

/// The server is stopping: every add goes before the world's last save.
pub fn forget(host: &mut dyn ServerHost) {
    let all = std::mem::take(&mut *adds());
    for add in all {
        fx::discard_helper(host, add.id);
    }
}
