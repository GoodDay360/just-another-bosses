//! Rime & Freeze: the Rimebound Archer's signature.
//!
//! Every frost blow lays a charge of rime on the player it lands on. The charges sit on the
//! player as a visible halo of snowflakes and as a Slowness effect in the HUD (a readable cold
//! meter). A chilled player who keeps still, or stands in a rime field, keeps climbing; one
//! who keeps moving, stays near fire, or drinks milk sheds the cold. At full rime the player
//! freezes solid for a moment: rooted in an ice cage, able to do nothing but wait it out.
//!
//! Frost attacks only ever *report* what they hit ([`Event`]); the archer drains the queue and
//! does all the tracking, effects and props here, so the cold cleans up with the fight.
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use mod_api::{ActiveEffect, EffectKey, LivingRef, ServerHost};

use crate::common::boss::Ctx;
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound;
use crate::common::config;
use crate::common::rng::Rng;

use super::aim;

/// What a frost attack does to the chill meter.
#[derive(Clone, Copy, Debug)]
pub enum Event {
    /// A frost blow landed on `entity`: add `stacks` of rime.
    Hit(u32, u8),
    /// `entity` is standing in a rime field this tick.
    Field(u32),
}

/// The queue frost attacks push events into; the archer drains it every tick.
pub type Queue = Arc<Mutex<Vec<Event>>>;

/// A fresh event queue shared by the archer and its attacks.
pub fn new_queue() -> Queue {
    Arc::new(Mutex::new(Vec::new()))
}

/// Push a rime charge onto `entity` through `queue`.
pub fn chill(queue: &Queue, entity: u32, stacks: u8) {
    if let Ok(mut q) = queue.lock() {
        q.push(Event::Hit(entity, stacks));
    }
}

/// Tell the meter `entity` is inside a rime field this tick.
pub fn in_field(queue: &Queue, entity: u32) {
    if let Ok(mut q) = queue.lock() {
        q.push(Event::Field(entity));
    }
}

/// The `[chill]` numbers, read from the config file.
struct Tuning {
    max: u8,
    decay: i32,
    moving_decay: i32,
    heat_decay: i32,
    freeze: i32,
    field_gain: i32,
}

impl Tuning {
    fn load() -> Self {
        let values = config::current(super::NAME);
        let secs = |key: &str, default: f64, lo: f64, hi: f64| {
            (values.ranged(&format!("chill.{key}"), default, lo, hi) * 20.0).round() as i32
        };
        Self {
            max: values.count("chill.max_charges", 4, 1, 8) as u8,
            decay: secs("decay_seconds", 1.7, 0.2, 10.0).max(1),
            moving_decay: secs("moving_decay_seconds", 0.7, 0.1, 10.0).max(1),
            heat_decay: secs("heat_decay_seconds", 0.3, 0.05, 10.0).max(1),
            freeze: secs("freeze_seconds", 1.4, 0.2, 5.0).max(1),
            field_gain: secs("field_gain_seconds", 0.9, 0.1, 10.0).max(1),
        }
    }
}

struct Chill {
    cold: u8,
    decay_in: i32,
    frozen: i32,
    field_ticks: i32,
    field_seen: i32,
    slow_in: i32,
    /// Whether the Slowness we applied is still expected on the player.
    shown: bool,
    sample_at: P,
    sample_in: i32,
    moving: bool,
    heat_in: i32,
    heat: bool,
    /// The ice cage's shards: each prop and its offset from the frozen player.
    cages: Vec<(Prop, P)>,
}

/// The archer's cold meter, one entry per chilled player.
pub struct Frost {
    clock: i32,
    entries: HashMap<u32, Chill>,
}

const SLOW_TICKS: i32 = 80;
const REFRESH: i32 = 20;

impl Frost {
    pub fn new() -> Self {
        Self {
            clock: 0,
            entries: HashMap::new(),
        }
    }

    /// One tick: drain the attacks' events, then age, freeze and thaw every chilled player.
    pub fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, queue: &Queue) {
        let tuning = Tuning::load();
        self.clock += 1;
        let Some(key) = cx.host.effect_key("minecraft:slowness") else {
            return;
        };
        let events = match queue.lock() {
            Ok(mut q) => std::mem::take(&mut *q),
            Err(_) => Vec::new(),
        };
        // Newly chilled players need an entry first (with their position for the movement tell).
        let mut fresh: Vec<u32> = Vec::new();
        for event in &events {
            let id = match event {
                Event::Hit(id, _) | Event::Field(id) => *id,
            };
            if !self.entries.contains_key(&id) && !fresh.contains(&id) {
                fresh.push(id);
            }
        }
        for id in fresh {
            let Some(entity) = cx.host.entity(id) else { continue };
            let Some(living) = cx.host.living(entity) else { continue };
            if !living.health(&*cx.host).is_some_and(|h| h > 0.0) {
                continue;
            }
            let Some(at) = entity.position(&*cx.host) else { continue };
            self.entries.insert(
                id,
                Chill {
                    cold: 0,
                    decay_in: tuning.decay,
                    frozen: 0,
                    field_ticks: 0,
                    field_seen: i32::MIN / 2,
                    slow_in: 0,
                    shown: false,
                    sample_at: at,
                    sample_in: 0,
                    moving: false,
                    heat_in: 0,
                    heat: false,
                    cages: Vec::new(),
                },
            );
        }
        for event in events {
            match event {
                Event::Hit(id, stacks) => {
                    if let Some(e) = self.entries.get_mut(&id) {
                        if e.frozen == 0 {
                            e.cold = e.cold.saturating_add(stacks).min(tuning.max);
                        }
                        e.decay_in = tuning.decay;
                    }
                }
                Event::Field(id) => {
                    if let Some(e) = self.entries.get_mut(&id) {
                        e.field_seen = self.clock;
                        if e.frozen == 0 {
                            e.field_ticks += 1;
                            if e.field_ticks >= tuning.field_gain {
                                e.field_ticks = 0;
                                e.cold = e.cold.saturating_add(1).min(tuning.max);
                            }
                        }
                        e.decay_in = tuning.decay;
                    }
                }
            }
        }
        let ids: Vec<u32> = self.entries.keys().copied().collect();
        for id in ids {
            self.tick_one(cx, rng, &tuning, key, id);
        }
    }

    fn tick_one(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, tuning: &Tuning, key: EffectKey, id: u32) {
        let Some(entity) = cx.host.entity(id) else {
            self.clear(cx, id);
            return;
        };
        let Some(living) = cx.host.living(entity) else {
            self.clear(cx, id);
            return;
        };
        if !living.health(&*cx.host).is_some_and(|h| h > 0.0) {
            self.clear(cx, id);
            return;
        }
        let Some(at) = entity.position(&*cx.host) else { return };
        let (cold, frozen, shown) = {
            let e = &self.entries[&id];
            (e.cold, e.frozen, e.shown)
        };

        // Milk: we put Slowness on them, and it is gone before we took it off — they drank.
        if shown && cold > 0 && living.effect(&*cx.host, key).is_none() {
            self.clear(cx, id);
            return;
        }

        if frozen > 0 {
            let left = frozen - 1;
            if left == 0 {
                self.thaw(cx, id);
                return;
            }
            // Keep the cage on the player and the root in place.
            if let Some(e) = self.entries.get_mut(&id) {
                e.frozen = left;
                for (prop, offset) in &e.cages {
                    if left % 2 == 0 {
                        prop.glide(cx.host, shape::add(at, *offset), None);
                    }
                }
            }
            apply_slow(cx, living, key, 6, left + 12);
            if left % 4 == 0 {
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Snowflake).spread(0.5, 0.7, 0.5).count(3),
                    shape::up(at, 0.9),
                    Tier::Ambient,
                );
            }
            return;
        }

        // Moving, heat, and whether a rime field holds them.
        let (in_field, moving, heat, should_decay, decay_now) = {
            let e = self.entries.get_mut(&id).expect("chilled");
            e.sample_in -= 1;
            if e.sample_in <= 0 {
                e.sample_in = 10;
                e.moving = shape::flat_distance(at, e.sample_at) > 1.4;
                e.sample_at = at;
            }
            e.heat_in -= 1;
            if e.heat_in <= 0 {
                e.heat_in = 16;
                e.heat = aim::near_heat(cx, at);
            }
            let in_field = self.clock - e.field_seen <= 2;
            if !in_field {
                e.decay_in -= 1;
            } else {
                e.decay_in = tuning.decay;
            }
            let decay_now = !in_field && e.decay_in <= 0;
            if decay_now {
                e.cold = e.cold.saturating_sub(1);
                e.decay_in = if e.heat {
                    tuning.heat_decay
                } else if e.moving {
                    tuning.moving_decay
                } else {
                    tuning.decay
                };
            }
            (in_field, e.moving, e.heat, !in_field, decay_now)
        };
        let _ = (in_field, moving, heat, should_decay);
        let cold = if decay_now {
            self.entries.get(&id).map_or(0, |e| e.cold)
        } else {
            cold
        };
        if cold == 0 {
            self.clear(cx, id);
            return;
        }

        if cold >= tuning.max {
            self.freeze(cx, rng, tuning, key, living, id, at);
            return;
        }

        // Keep the Slowness tell in step with the charge count.
        let amp = (cold as i32 - 1).clamp(0, 2);
        let refresh = {
            let e = self.entries.get_mut(&id).expect("chilled");
            e.shown = true;
            e.slow_in -= 1;
            if e.slow_in <= 0 {
                e.slow_in = REFRESH;
                true
            } else {
                false
            }
        };
        let stale = living
            .effect(&*cx.host, key)
            .is_none_or(|active| active.amplifier != amp);
        if refresh || stale {
            apply_slow(cx, living, key, amp, SLOW_TICKS);
        }

        // The rime halo: one snowflake knot per charge orbiting the body.
        let n = cold as usize;
        let points = shape::ring(shape::up(at, 0.3 + 0.3 * cold as f64), 0.8, n * 2, self.clock as f64 * 0.16);
        look::draw(cx.host, cx.level, &Look::of(Pt::Snowflake), &points, Tier::Ambient);
        if cold + 1 >= tuning.max {
            let inner = shape::ring(shape::up(at, 0.2), 0.55, 6, -self.clock as f64 * 0.1);
            look::draw(cx.host, cx.level, &Look::dust(aim::LOCKED, 1.0), &inner, Tier::Ambient);
        }
    }

    fn freeze(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, tuning: &Tuning, key: EffectKey, living: LivingRef, id: u32, at: P) {
        apply_slow(cx, living, key, 6, tuning.freeze + 12);
        let mut cages = Vec::new();
        for i in 0..6 {
            let a = i as f64 / 6.0 * std::f64::consts::TAU + rng.unit() * 0.3;
            let offset = [0.82 * a.cos(), 0.2 + (i % 2) as f64 * 0.78, 0.82 * a.sin()];
            let pose = Pose::block_centred([0.16, 1.05, 0.16])
                .turned(shape::quat([0.0, 1.0, 0.0], a as f32));
            if let Some(prop) = Prop::spawn(
                cx.host,
                cx.dimension,
                Body::Block("minecraft:blue_ice"),
                shape::add(at, offset),
                [0.0, 0.0],
                pose,
                Style::glowing(0xC8E8FF as i32).glide(2),
            ) {
                cages.push((prop, offset));
            }
        }
        if let Some(e) = self.entries.get_mut(&id) {
            e.cold = tuning.max;
            e.frozen = tuning.freeze;
            e.shown = true;
            e.slow_in = REFRESH;
            e.cages = cages;
        }
        let up = shape::up(at, 1.0);
        sound::play(cx.host, cx.level, "block.glass.break", up, 3.0, 0.55, Tier::Danger);
        sound::play(cx.host, cx.level, "entity.player.hurt_freeze", up, 2.5, 0.7, Tier::Danger);
        look::puff(cx.host, cx.level, &Look::of(Pt::Snowflake).spread(0.7, 0.9, 0.7).speed(0.15).count(26), up, Tier::Show);
        look::puff(cx.host, cx.level, &Look::dust(aim::LOCKED, 1.6).spread(0.6, 0.9, 0.6).count(14), up, Tier::Show);
    }

    fn thaw(&mut self, cx: &mut Ctx<'_>, id: u32) {
        let Some(mut e) = self.entries.remove(&id) else { return };
        for (prop, _) in e.cages.drain(..) {
            prop.remove(cx.host);
        }
        if let Some(living) = cx.host.entity(id).and_then(|entity| cx.host.living(entity))
            && let Some(key) = cx.host.effect_key("minecraft:slowness")
        {
            living.remove_effect(cx.host, key);
        }
        if let Some(at) = cx.host.entity(id).and_then(|entity| entity.position(&*cx.host)) {
            sound::play(cx.host, cx.level, "block.glass.break", shape::up(at, 0.9), 1.8, 1.7, Tier::Show);
            look::puff(cx.host, cx.level, &Look::of(Pt::Snowflake).spread(0.6, 0.8, 0.6).speed(0.1).count(18), shape::up(at, 0.9), Tier::Show);
        }
    }

    /// Drops a player's chill entirely (milk, death, leaving), removing cage and Slowness.
    fn clear(&mut self, cx: &mut Ctx<'_>, id: u32) {
        let Some(mut e) = self.entries.remove(&id) else { return };
        for (prop, _) in e.cages.drain(..) {
            prop.remove(cx.host);
        }
        if let Some(living) = cx.host.entity(id).and_then(|entity| cx.host.living(entity))
            && let Some(key) = cx.host.effect_key("minecraft:slowness")
        {
            living.remove_effect(cx.host, key);
        }
    }

    /// The fight is over: every cage goes and every chilled player is left clean.
    pub fn clean(&mut self, host: &mut dyn ServerHost) {
        let entries: Vec<(u32, Chill)> = self.entries.drain().collect();
        let key = host.effect_key("minecraft:slowness");
        for (id, mut entry) in entries {
            for (prop, _) in entry.cages.drain(..) {
                prop.remove(host);
            }
            if let Some(living) = host.entity(id).and_then(|entity| host.living(entity))
                && let Some(key) = key
            {
                living.remove_effect(host, key);
            }
        }
    }
}

fn apply_slow(cx: &mut Ctx<'_>, living: LivingRef, key: EffectKey, amp: i32, ticks: i32) {
    let effect = ActiveEffect::new(key, ticks, amp, false, false, true);
    living.add_effect(cx.host, &effect);
}
