//! **Drought**: the Dune Husk's signature. Every player in the fight carries a moisture clock.
//!
//! - The open air under an open sky evaporates it slowly (`evaporate_per_second`).
//! - His blows drain it hard — each of his moves says how much (`drain` keys in their own
//!   sections) — and a drain shows as sand wicking off the victim.
//! - At zero moisture the player is **parched**: Slowness (the amplifier is configured) is
//!   applied and refreshed, and the action bar reads `Parched`. Milk clears the slow; it does
//!   not refill the clock.
//! - **Water and shade refill it** (`recover_per_second`): stand in water, or under any roof,
//!   cave or canopy the sky cannot see through. That is the fight's arena piece: the clock
//!   measures how long you can stay in the sun.
//!
//! Each player sees a small moisture bar on the action bar. The state is a static map keyed by
//! the boss entity; it lives only in memory and is cleared in the kit's `Presence::clean_up`
//! (which also lifts the Slowness it applied, if the player still carries it).
use std::collections::HashMap;
use std::sync::Mutex;

use mod_api::text::TextStyle;
use mod_api::{ActiveEffect, EntityRef, ServerHost, Text};

use crate::common::boss::Ctx;
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look};
use crate::common::cine::shape;
use crate::common::config;

use super::hit::SAND;
use super::NAME;

pub const CONFIG: &str = "\
[drought]
# The Drought: every player in the fight has a moisture clock (0 to max). Open air evaporates
# it slowly; the Husk's blows drain it hard; water and shade refill it.
max = 100.0
evaporate_per_second = 1.6
recover_per_second = 12.0
# Slowness amplifier while moisture is zero (0 = Slowness I, 1 = Slowness II).
zero_slowness_amplifier = 1
# How far from the Husk a player is still under the drought.
reach = 30.0
";

const SLOW_EFFECT: &str = "minecraft:slowness";

pub struct Settings {
    pub max: f32,
    evaporate: f32,
    recover: f32,
    slow_amp: i32,
    reach: f64,
}

impl Settings {
    pub fn load() -> Self {
        let v = config::current(NAME);
        Self {
            max: v.ranged("drought.max", 100.0, 10.0, 1000.0) as f32,
            evaporate: v.ranged("drought.evaporate_per_second", 1.6, 0.0, 50.0) as f32,
            recover: v.ranged("drought.recover_per_second", 12.0, 0.0, 200.0) as f32,
            slow_amp: v.ranged("drought.zero_slowness_amplifier", 1.0, 0.0, 4.0) as i32,
            reach: v.ranged("drought.reach", 30.0, 4.0, 64.0),
        }
    }
}

#[derive(Default)]
struct Thirst {
    moisture: f32,
    bar_in: i32,
    slow_in: i32,
}

#[derive(Default)]
struct Fight {
    players: HashMap<u32, Thirst>,
    tick: i32,
}

static FIGHTS: Mutex<Option<HashMap<u32, Fight>>> = Mutex::new(None);

fn with_fights<R>(f: impl FnOnce(&mut HashMap<u32, Fight>) -> R) -> R {
    let mut guard = FIGHTS.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    f(guard.get_or_insert_with(HashMap::new))
}

/// A fresh fight: every player's clock starts full (see [`tick`]).
pub fn begin(boss: u32) {
    with_fights(|fights| {
        fights.insert(boss, Fight::default());
    });
}

/// One tick of the Drought for boss `cx.entity`: evaporates, refills, applies the parched slow,
/// and keeps every player's action bar current.
pub fn tick(cx: &mut Ctx<'_>) {
    let boss = cx.entity.id();
    let settings = Settings::load();
    let Some(_me) = cx.position() else { return };
    let fighters = cx.fighter_entities(settings.reach);
    // Host reads first, outside any lock: wet or shaded (the sky cannot see the head).
    let sheltered: Vec<(EntityRef, bool)> = fighters
        .iter()
        .map(|entity| {
            let wet = entity.is_in_water(&*cx.host) == Some(true);
            let shade = in_shade(cx, *entity);
            (*entity, wet || shade)
        })
        .collect();
    let (levels, bars, apply_slow, tick) = {
        with_fights(|fights| {
            let fight = fights.entry(boss).or_default();
            fight.tick = fight.tick.wrapping_add(1);
            let tick = fight.tick;
            let mut present = Vec::with_capacity(sheltered.len());
            let mut apply_slow = Vec::new();
            let mut bars = Vec::new();
            let mut levels = Vec::new();
            for (entity, sheltered) in &sheltered {
                let id = entity.id();
                present.push(id);
                let entry = fight.players.entry(id).or_insert_with(|| Thirst {
                    moisture: settings.max,
                    bar_in: 0,
                    slow_in: 0,
                });
                entry.moisture = entry.moisture.min(settings.max);
                let dt = 1.0 / 20.0;
                if *sheltered {
                    entry.moisture = (entry.moisture + settings.recover * dt).min(settings.max);
                } else {
                    entry.moisture = (entry.moisture - settings.evaporate * dt).max(0.0);
                }
                entry.bar_in -= 1;
                if entry.bar_in <= 0 {
                    entry.bar_in = 10;
                    bars.push((id, entry.moisture));
                }
                levels.push((*entity, entry.moisture));
                if entry.moisture <= 0.0 {
                    entry.slow_in -= 1;
                    if entry.slow_in <= 0 {
                        entry.slow_in = 10;
                        apply_slow.push(*entity);
                    }
                } else {
                    entry.slow_in = 0;
                }
            }
            fight.players.retain(|id, _| present.contains(id));
            (levels, bars, apply_slow, tick)
        })
    };
    // Host calls after the lock is released.
    if !apply_slow.is_empty() {
        if let Some(key) = cx.host.effect_key(SLOW_EFFECT) {
            for entity in apply_slow {
                if let Some(living) = cx.host.living(entity) {
                    let effect = ActiveEffect::new(key, 30, settings.slow_amp, false, true, true);
                    living.add_effect(cx.host, &effect);
                }
            }
        }
    }
    if !bars.is_empty() {
        let players = cx.level.online_players(&*cx.host).unwrap_or_default();
        for (id, moisture) in bars {
            if let Some(player) = players.iter().find(|p| p.entity().id() == id) {
                let _ = player.action_bar(cx.host, bar_text(moisture, &settings));
            }
        }
    }
    // Parched players shed dry dust; a trickle for everyone running low.
    for (entity, moisture) in &levels {
        let frac = moisture / settings.max.max(1.0);
        if frac >= 0.35 {
            continue;
        }
        let Some(at) = entity.position(&*cx.host) else {
            continue;
        };
        let chest = shape::up(at, 1.0);
        if frac <= 0.0 {
            if tick % 4 == 0 {
                look::puff(cx.host, cx.level, &SAND, chest, Tier::Ambient);
            }
        } else if tick % 6 == 0 {
            look::puff(
                cx.host,
                cx.level,
                &Look::dust(0xD9A441, 0.7).spread(0.3, 0.5, 0.3).count(1),
                chest,
                Tier::Ambient,
            );
        }
    }
}

/// Whether the sky cannot see `entity`'s head: under a roof, a cave ceiling or a canopy.
fn in_shade(cx: &Ctx<'_>, entity: EntityRef) -> bool {
    let Some(at) = entity.position(&*cx.host) else {
        return false;
    };
    let head = [
        at[0].floor() as i32,
        (at[1] + 1.0).floor() as i32,
        at[2].floor() as i32,
    ];
    cx.level.can_see_sky(&*cx.host, head) == Some(false)
}

/// A blow of the Drought lands on `entity`: its clock drops by `amount` (never below zero).
/// Sand wicks off the victim; an emptied clock shows a pale puff.
pub fn drain(cx: &mut Ctx<'_>, entity: EntityRef, amount: f32) {
    let boss = cx.entity.id();
    let Some(at) = entity.position(&*cx.host) else {
        return;
    };
    let mut emptied = false;
    with_fights(|fights| {
        if let Some(fight) = fights.get_mut(&boss)
            && let Some(thirst) = fight.players.get_mut(&entity.id())
        {
            let before = thirst.moisture;
            thirst.moisture = (thirst.moisture - amount.max(0.0)).max(0.0);
            thirst.bar_in = 0;
            emptied = before > 0.0 && thirst.moisture <= 0.0;
        }
    });
    let chest = shape::up(at, 1.0);
    look::puff(cx.host, cx.level, &SAND, chest, Tier::Show);
    if emptied {
        look::puff(
            cx.host,
            cx.level,
            &Look::dust(0xFFF3C4, 1.6).spread(0.4, 0.6, 0.4).count(8),
            chest,
            Tier::Show,
        );
    }
}

/// The fight ended (death, unload or server stop): drop the clocks and lift the Slowness this
/// fight applied to any player still carrying it.
pub fn clear(host: &mut dyn ServerHost, boss: Option<u32>) {
    let Some(boss) = boss else { return };
    let removed = with_fights(|fights| fights.remove(&boss));
    let Some(fight) = removed else { return };
    let settings = Settings::load();
    let Some(key) = host.effect_key(SLOW_EFFECT) else {
        return;
    };
    for id in fight.players.keys() {
        if let Some(living) = host.entity(*id).and_then(|entity| host.living(entity))
            && let Some(active) = living.effect(&*host, key)
            && active.amplifier == settings.slow_amp
        {
            living.remove_effect(host, key);
        }
    }
}

/// `moisture` out of the max as the action bar: `Moisture [#######---]`, coloured gold to
/// yellow to red, `Parched [----------]` at zero.
fn bar_text(moisture: f32, settings: &Settings) -> Text {
    let max = settings.max.max(1.0);
    let frac = (moisture / max).clamp(0.0, 1.0);
    let filled = (frac * 10.0).ceil() as usize;
    let filled = filled.min(10);
    let word = if moisture <= 0.0 {
        "Parched"
    } else if frac < 0.3 {
        "Dry"
    } else {
        "Moisture"
    };
    let bar = format!("{} [{}{}]", word, "#".repeat(filled), "-".repeat(10 - filled));
    let color = if moisture <= 0.0 {
        "dark_red"
    } else if frac < 0.3 {
        "red"
    } else if frac < 0.6 {
        "yellow"
    } else {
        "gold"
    };
    let mut style = TextStyle::default();
    style.color = Some(color.to_owned());
    style.bold = Some(false);
    style.italic = Some(false);
    Text::literal(bar).with_style(style)
}
