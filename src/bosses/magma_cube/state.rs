//! The Molten Cube's per-fight state: its hot/cold shell (**Crust & Core**), its split's
//! cooldown and its little magma cubes.
//!
//! On the first tick of a fight the Cube is **hot**: its shell carries Resistance V, so blows
//! glance off it. Land a Bounce (or splash it with water) and the shell **cools** for a few
//! seconds — crusted, greyer and crumbling, and wide open to blows — before it heats white
//! again. State is keyed by the boss's entity id and taken out of the lock around host calls.
use std::sync::Mutex;

use mod_api::ActiveEffect;

use crate::common::boss::Ctx;
use crate::common::fx;

/// A fight's state.
struct Fight {
    owner: u32,
    hot: bool,
    crust_left: i32,
    split_in: i32,
    adds: Vec<(u32, i32)>,
    /// Countdown to the next sizzle-heal while the shell is hot.
    heal_in: i32,
}

static FIGHTS: Mutex<Vec<Fight>> = Mutex::new(Vec::new());

fn fights() -> std::sync::MutexGuard<'static, Vec<Fight>> {
    FIGHTS.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Registers the fight if it is not registered yet (hot, ready).
pub fn ensure(owner: u32) {
    let mut list = fights();
    if !list.iter().any(|f| f.owner == owner) {
        list.push(Fight {
            owner,
            hot: true,
            crust_left: 0,
            split_in: 0,
            adds: Vec::new(),
            heal_in: 20,
        });
    }
}

/// Whether the shell is hot (immune) right now.
pub fn is_hot(owner: u32) -> bool {
    fights().iter().find(|f| f.owner == owner).is_none_or(|f| f.hot)
}

/// The ticks of crust left, 0 when hot.
pub fn crust_left(owner: u32) -> i32 {
    fights()
        .iter()
        .find(|f| f.owner == owner)
        .map_or(0, |f| if f.hot { 0 } else { f.crust_left })
}

/// Cools the shell for `ticks`: the Crust & Core opening. True when it was hot before.
pub fn cool(cx: &mut Ctx<'_>, ticks: i32) -> bool {
    let owner = cx.entity.id();
    let was_hot = {
        let mut list = fights();
        let Some(f) = list.iter_mut().find(|f| f.owner == owner) else {
            return false;
        };
        let was = f.hot;
        f.hot = false;
        f.crust_left = f.crust_left.max(ticks).max(1);
        f.heal_in = 20;
        was
    };
    if let Some(key) = cx.host.effect_key("minecraft:resistance") {
        cx.living.remove_effect(cx.host, key);
    }
    was_hot
}

/// Whether the split is off cooldown.
pub fn split_ready(owner: u32) -> bool {
    fights()
        .iter()
        .find(|f| f.owner == owner)
        .is_none_or(|f| f.split_in <= 0)
}

/// Starts the split's cooldown.
pub fn split_cooldown(owner: u32, ticks: i32) {
    if let Some(f) = fights().iter_mut().find(|f| f.owner == owner) {
        f.split_in = ticks;
    }
}

/// Tracks a summoned little cube for `ticks`.
pub fn push_add(owner: u32, id: u32, ticks: i32) {
    if let Some(f) = fights().iter_mut().find(|f| f.owner == owner) {
        f.adds.push((id, ticks));
    }
}

/// Keeps the hot shell's Resistance on (`amp` 4: full while hot) — call while hot. While the
/// shell stays hot it also knits itself: once a second it heals 2% of its health (the Crust &
/// Core gimmick: cool it, or it slowly mends).
pub fn keep_hot(cx: &mut Ctx<'_>, owner: u32) {
    if !is_hot(owner) {
        return;
    }
    if let Some(key) = cx.host.effect_key("minecraft:resistance") {
        let effect = ActiveEffect::new(key, 40, 4, true, false, false);
        cx.living.add_effect(cx.host, &effect);
    }
    let due = {
        let mut list = fights();
        match list.iter_mut().find(|f| f.owner == owner) {
            Some(f) if f.hot => {
                f.heal_in -= 1;
                if f.heal_in <= 0 {
                    f.heal_in = 20;
                    true
                } else {
                    false
                }
            }
            _ => false,
        }
    };
    if due {
        let max = cx.living.max_health(&*cx.host).unwrap_or(20.0);
        cx.living.heal(cx.host, max * 0.02);
        // The cooled shell resets its timer so it starts hot again at full vigour.
    }
}

/// Ages the crust, the split cooldown and the adds by one tick. Returns whether the shell has
/// just re-heated this tick, and where each expired or dead add was (its cinder burst).
pub fn age(cx: &mut Ctx<'_>, owner: u32) -> (bool, Vec<[f64; 3]>) {
    let (mut reheated, mut adds) = {
        let mut list = fights();
        let Some(f) = list.iter_mut().find(|f| f.owner == owner) else {
            return (false, Vec::new());
        };
        if f.split_in > 0 {
            f.split_in -= 1;
        }
        let mut reheated = false;
        if !f.hot {
            f.crust_left -= 1;
            if f.crust_left <= 0 {
                f.hot = true;
                f.crust_left = 0;
                reheated = true;
            }
        }
        (reheated, std::mem::take(&mut f.adds))
    };
    let mut keep = Vec::new();
    let mut bursts = Vec::new();
    for (id, left) in adds.drain(..) {
        let alive = cx
            .host
            .entity(id)
            .and_then(|e| cx.host.living(e))
            .and_then(|l| l.health(&*cx.host))
            .is_some_and(|h| h > 0.0);
        if alive && left > 1 {
            keep.push((id, left - 1));
        } else {
            if let Some(at) = cx.host.entity(id).and_then(|e| e.position(&*cx.host)) {
                bursts.push(at);
            }
            if cx.host.entity(id).is_some() {
                fx::discard_helper(cx.host, id);
            }
        }
    }
    if let Some(f) = fights().iter_mut().find(|f| f.owner == owner) {
        f.adds = keep;
    }
    reheated = reheated && is_hot(owner);
    (reheated, bursts)
}

/// Drops the fight: removes its adds and the hot shell's Resistance.
pub fn remove(owner: u32, host: &mut dyn mod_api::ServerHost) {
    let adds = {
        let mut list = fights();
        let Some(index) = list.iter().position(|f| f.owner == owner) else {
            return;
        };
        let f = list.remove(index);
        f.adds
    };
    for (id, _) in adds {
        fx::discard_helper(host, id);
    }
    if let Some(key) = host.effect_key("minecraft:resistance")
        && let Some(living) = host.entity(owner).and_then(|e| host.living(e))
    {
        living.remove_effect(host, key);
    }
}
