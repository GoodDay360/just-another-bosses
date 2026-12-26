//! **The Long Winter**: the Glacier Bear's cold meter.
//!
//! Every player near the bear (or inside an active blizzard field) builds Cold; away from it Cold
//! fades. Cold is shown as vanilla **Slowness** (I at 15, II at 40, III at 65, IV at 90) and at
//! full 100 the player is **frozen**: Slowness IV plus two points of vanilla freeze damage a
//! second. **Milk** clears Cold at once (drinking it strips the Slowness we track; we notice and
//! reset the meter). **Fire** warms: a burning player loses Cold quickly and gains none. Phase 2
//! widens and speeds the aura, Ice Armor tightens it further, and a Blizzard Aura field triples
//! the gain inside its ring.
//!
//! The meter lives in a folder-local table keyed by player id (never saved with the world) and is
//! cleared with its effects in `forget` when the fight ends.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use mod_api::{ActiveEffect, EntityRef, ServerHost};

use crate::common::boss::Ctx;
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound;
use crate::common::config;
use crate::common::sizes;

use super::{NAME, PHASES};

pub const CONFIG: &str = "\
[cold]
# The Long Winter: players near the bear (or in a blizzard field) build Cold; full Cold freezes
# (Slowness IV + vanilla freeze damage). Milk clears it; being on fire melts it.
aura_radius = 8.0
aura_rate = 0.65
phase2_multiplier = 1.5
field_multiplier = 3.0
decay_rate = 0.25
fire_decay_multiplier = 4.0
freeze_damage = 2.0
freeze_every_ticks = 20
";

struct Entry {
    cold: f32,
    applied: bool,
    freeze_in: i32,
}

static COLD: Mutex<Vec<(u32, Entry)>> = Mutex::new(Vec::new());
static BLIZZARD: Mutex<Option<(P, f64)>> = Mutex::new(None);
static ICE_ARMOR: AtomicBool = AtomicBool::new(false);

/// The bear's scale relative to the shared table's default (1.0 at the default size).
pub fn k() -> f64 {
    sizes::scale_for(NAME, PHASES[0].key, PHASES[0].size) / PHASES[0].size
}

/// Sets (or replaces) the active blizzard field: its ground centre and radius.
pub fn set_blizzard(center: P, radius: f64) {
    *BLIZZARD.lock().unwrap_or_else(|p| p.into_inner()) = Some((center, radius));
}

/// Ends the active blizzard field.
pub fn clear_blizzard() {
    *BLIZZARD.lock().unwrap_or_else(|p| p.into_inner()) = None;
}

/// Whether Ice Armor is up (it boosts the aura and speeds the cold).
pub fn set_ice_armor(on: bool) {
    ICE_ARMOR.store(on, Ordering::Relaxed);
}

pub fn ice_armor() -> bool {
    ICE_ARMOR.load(Ordering::Relaxed)
}

/// Adds `amount` of Cold to a player directly (a hit that chills).
pub fn add(cx: &Ctx<'_>, entity: EntityRef, amount: f32) {
    if !is_player(cx, entity) {
        return;
    }
    let mut guard = COLD.lock().unwrap_or_else(|p| p.into_inner());
    if let Some((_, entry)) = guard.iter_mut().find(|(id, _)| *id == entity.id()) {
        entry.cold = (entry.cold + amount).clamp(0.0, 100.0);
    } else {
        guard.push((
            entity.id(),
            Entry {
                cold: amount.clamp(0.0, 100.0),
                applied: false,
                freeze_in: 20,
            },
        ));
    }
}

fn is_player(cx: &Ctx<'_>, entity: EntityRef) -> bool {
    entity
        .kind(&*cx.host)
        .is_some_and(|kind| kind.id(&*cx.host).as_str() == "minecraft:player")
}

/// One tick of the Long Winter, called by the Presence every tick with the boss's phase.
pub fn tick(cx: &mut Ctx<'_>, phase: usize) {
    let bear = cx.position();
    let field = *BLIZZARD.lock().unwrap_or_else(|p| p.into_inner());
    let v = config::current(NAME);
    let scale = k();
    let base_radius = v.ranged("cold.aura_radius", 8.0, 2.0, 20.0) * scale;
    let aura_radius = base_radius * if phase >= 1 { 1.25 } else { 1.0 } * if ice_armor() { 1.15 } else { 1.0 };
    let base_rate = v.ranged("cold.aura_rate", 0.65, 0.01, 10.0) as f32;
    let rate = base_rate
        * if phase >= 1 { v.ranged("cold.phase2_multiplier", 1.5, 1.0, 5.0) as f32 } else { 1.0 }
        * if ice_armor() { 1.5 } else { 1.0 };
    let field_mult = v.ranged("cold.field_multiplier", 3.0, 1.0, 10.0) as f32;
    let decay = v.ranged("cold.decay_rate", 0.25, 0.01, 5.0) as f32;
    let fire_mult = v.ranged("cold.fire_decay_multiplier", 4.0, 1.0, 20.0) as f32;
    let freeze_damage = v.ranged("cold.freeze_damage", 2.0, 0.0, 100.0) as f32;
    let freeze_every = v.ranged("cold.freeze_every_ticks", 20.0, 4.0, 200.0) as i32;
    let Some(players) = cx.level.online_players(&*cx.host) else {
        return;
    };
    let Some(slow) = cx.host.effect_key("minecraft:slowness") else {
        return;
    };
    let mut seen = Vec::new();
    for player in players {
        if player.is_creative(&*cx.host) == Some(true) || player.is_spectator(&*cx.host) == Some(true) {
            continue;
        }
        let entity = player.entity();
        let Some(pos) = entity.position(&*cx.host) else { continue };
        if let Some(b) = bear
            && crate::common::boss::distance(pos, b) > 64.0
        {
            continue;
        }
        let alive = cx
            .host
            .living(entity)
            .and_then(|l| l.health(&*cx.host))
            .is_some_and(|h| h > 0.0);
        if !alive {
            continue;
        }
        seen.push(entity.id());
        let Some(living) = cx.host.living(entity) else { continue };
        // Locate or create the entry.
        let index = {
            let mut guard = COLD.lock().unwrap_or_else(|p| p.into_inner());
            match guard.iter().position(|(id, _)| *id == entity.id()) {
                Some(i) => i,
                None => {
                    guard.push((
                        entity.id(),
                        Entry {
                            cold: 0.0,
                            applied: false,
                            freeze_in: freeze_every,
                        },
                    ));
                    guard.len() - 1
                }
            }
        };
        // Milk: if our Slowness was stripped while we were tracking cold, the meter resets.
        let (mut cold, applied, mut freeze_in) = {
            let mut guard = COLD.lock().unwrap_or_else(|p| p.into_inner());
            let entry = &mut guard[index].1;
            if entry.cold > 0.0 && entry.applied && living.effect(&*cx.host, slow).is_none() {
                entry.cold = 0.0;
                entry.freeze_in = freeze_every;
            }
            (entry.cold, entry.applied, entry.freeze_in)
        };
        let _ = applied;
        let in_aura = bear.is_some_and(|b| shape::flat_distance(pos, b) <= aura_radius);
        let in_field = field.is_some_and(|(c, r)| shape::flat_distance(pos, c) <= r);
        let on_fire = entity.fire_ticks(&*cx.host).unwrap_or(0) > 0;
        if (in_aura || in_field) && !on_fire {
            let gain = rate * if in_field { field_mult } else { 1.0 };
            if cold < 100.0 {
                cold = (cold + gain).min(100.0);
                if cold >= 100.0 {
                    freeze_in = freeze_every;
                }
            }
        } else if on_fire {
            cold = (cold - decay * fire_mult).max(0.0);
        } else {
            cold = (cold - decay).max(0.0);
        }
        // Slowness is the visible meter; at 100 it adds freeze damage.
        if cold >= 15.0 {
            let amp = if cold >= 90.0 {
                3
            } else if cold >= 65.0 {
                2
            } else if cold >= 40.0 {
                1
            } else {
                0
            };
            let active = ActiveEffect::new(slow, 30, amp, false, false, true);
            living.add_effect(cx.host, &active);
            if cold >= 100.0 {
                freeze_in -= 1;
                if freeze_in <= 0 {
                    freeze_in = freeze_every;
                    let _ = entity.hurt(cx.host, "minecraft:freeze", freeze_damage, Some(cx.entity), Some(cx.entity));
                    sound::play(cx.host, cx.level, "entity.player.hurt_freeze", shape::up(pos, 1.0), 1.6, 1.0, Tier::Show);
                }
            }
            if let Some(b) = bear {
                let _ = b;
            }
            // Frost creeping over the chilled player.
            let tier = (cold / 25.0).clamp(1.0, 4.0) as f64;
            let ring = shape::ring(shape::up(pos, 0.12), 0.45 + 0.18 * tier, 10, cold as f64 * 0.01);
            look::draw(cx.host, cx.level, &Look::dust(0xBFE9FF, 1.2), &ring, Tier::Ambient);
            if (cold as i32) % 12 < 2 {
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Snowflake).spread(0.3, 0.4, 0.3).count(1),
                    shape::up(pos, 1.2),
                    Tier::Ambient,
                );
            }
        } else if cold <= 0.0 || cold < 15.0 {
            living.remove_effect(cx.host, slow);
        }
        {
            let mut guard = COLD.lock().unwrap_or_else(|p| p.into_inner());
            if let Some((_, entry)) = guard.iter_mut().find(|(id, _)| *id == entity.id()) {
                entry.cold = cold;
                entry.applied = cold >= 15.0;
                entry.freeze_in = freeze_in;
            }
        }
    }
    // Drop entries for players no longer in the fight.
    COLD.lock()
        .unwrap_or_else(|p| p.into_inner())
        .retain(|(id, _)| seen.contains(id));
}

/// The fight ended: clear every player's Cold (and the Slowness we put on them) and the field.
pub fn forget(host: &mut dyn ServerHost) {
    clear_blizzard();
    set_ice_armor(false);
    let entries = {
        let mut guard = COLD.lock().unwrap_or_else(|p| p.into_inner());
        std::mem::take(&mut *guard)
    };
    if let Some(slow) = host.effect_key("minecraft:slowness") {
        for (id, entry) in entries {
            if !entry.applied {
                continue;
            }
            if let Some(entity) = host.entity(id)
                && let Some(living) = host.living(entity)
            {
                living.remove_effect(host, slow);
            }
        }
    }
}
