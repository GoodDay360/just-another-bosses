//! Venom Brood: the Deep Stalker's signature.
//!
//! Its venom attacks bite venom into the player. The venom sits in the body as charges shown
//! by an orbiting green halo and a Weakness icon in the HUD (a readable meter, one level per
//! charge); it fades charge by charge on its own, and **milk** clears it at once (the icon
//! vanishing before we take it off). At the third charge a green ring tightens around the
//! player as a last warning; the fourth bursts: a small Soul hit and the venom is spent.
//!
//! Attacks only report which entity they bit; the Stalker's presence drains the queue and
//! runs the meters, so all venom state cleans up with the fight.
use std::sync::Mutex;

use mod_api::{ActiveEffect, EffectKey, ServerHost};

use crate::common::boss::Ctx;
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound;
use crate::common::damage::Kind;

/// Report one venom bite on `entity` by the Stalker `owner`.
pub fn bite(owner: u32, entity: u32) {
    if let Ok(mut q) = QUEUE.lock() {
        q.push((owner, entity, 1));
    }
}


static QUEUE: Mutex<Vec<(u32, u32, u8)>> = Mutex::new(Vec::new());

/// Charges that burst the venom.
pub const MAX_CHARGES: u8 = 4;
const DECAY_TICKS: i32 = 90;
const WEAK_TICKS: i32 = 120;
const BURST_DAMAGE: f32 = 4.0;

struct Venom {
    owner: u32,
    entity: u32,
    charges: u8,
    decay_in: i32,
    shown: bool,
    halo_phase: f64,
    warned: bool,
}

static VENOMS: Mutex<Vec<Venom>> = Mutex::new(Vec::new());

fn venoms() -> std::sync::MutexGuard<'static, Vec<Venom>> {
    VENOMS.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn take(owner: u32) -> Vec<Venom> {
    let mut list = venoms();
    let (mine, rest): (Vec<Venom>, Vec<Venom>) = list.drain(..).partition(|v| v.owner == owner);
    list.extend(rest);
    mine
}

fn give_back(mine: Vec<Venom>) {
    venoms().extend(mine);
}

/// Runs one tick of `owner`'s venom meters: drains the bites, ages and bursts the venom.
pub fn tick(cx: &mut Ctx<'_>, owner: u32) {
    let Some(key) = cx.host.effect_key("minecraft:weakness") else { return };
    let mut mine = take(owner);
    let bites: Vec<(u32, u8)> = match QUEUE.lock() {
        Ok(mut q) => {
            let (ours, rest): (Vec<_>, Vec<_>) = q.drain(..).partition(|(o, _, _)| *o == owner);
            *q = rest;
            ours.into_iter().map(|(_, e, n)| (e, n)).collect()
        }
        Err(_) => Vec::new(),
    };
    for (entity, stacks) in bites {
        if let Some(m) = mine.iter_mut().find(|v| v.entity == entity) {
            if m.charges < MAX_CHARGES {
                m.charges = (m.charges + stacks).min(MAX_CHARGES);
                m.decay_in = DECAY_TICKS;
            }
        } else {
            mine.push(Venom {
                owner,
                entity,
                charges: stacks.min(MAX_CHARGES),
                decay_in: DECAY_TICKS,
                shown: false,
                halo_phase: (entity as f64 * 0.37).sin(),
                warned: false,
            });
        }
    }
    let mut burst: Vec<u32> = Vec::new();
    let mut keep: Vec<Venom> = Vec::new();
    for mut v in mine {
        let Some(entity) = cx.host.entity(v.entity) else {
            remove_effect(cx, v.entity, key);
            continue;
        };
        let Some(living) = cx.host.living(entity) else {
            remove_effect(cx, v.entity, key);
            continue;
        };
        if !living.health(&*cx.host).is_some_and(|h| h > 0.0) {
            remove_effect(cx, v.entity, key);
            continue;
        }
        let Some(at) = entity.position(&*cx.host) else {
            keep.push(v);
            continue;
        };
        // Milk: the Weakness we laid is gone before we took it off — cleansed.
        if v.shown && v.charges > 0 && living.effect(&*cx.host, key).is_none() {
            v.charges = 0;
            v.warned = false;
        }
        if v.charges == 0 {
            remove_effect(cx, v.entity, key);
            continue;
        }
        v.decay_in -= 1;
        if v.decay_in <= 0 {
            v.decay_in = DECAY_TICKS;
            v.charges -= 1;
            v.warned = v.charges + 1 >= MAX_CHARGES;
            if v.charges == 0 {
                remove_effect(cx, v.entity, key);
                continue;
            }
        }
        if v.charges >= MAX_CHARGES {
            burst.push(v.entity);
            keep.push(v);
            continue;
        }
        // The HUD meter: Weakness I to III by charge.
        let amp = (v.charges as i32 - 1).clamp(0, 2);
        if !v.shown || living.effect(&*cx.host, key).is_none_or(|e| e.amplifier != amp) {
            v.shown = true;
            lay_weak(cx, v.entity, key, amp);
        }
        v.halo_phase += 0.16;
        let n = v.charges as usize;
        let halo = shape::ring(shape::up(at, 0.9), 0.75, n * 2, v.halo_phase);
        look::draw(cx.host, cx.level, &Look::dust(super::aim::LOCKED, 1.3), &halo, Tier::Ambient);
        if v.charges + 1 >= MAX_CHARGES {
            // One bite away from bursting: the last warning ring.
            if !v.warned {
                v.warned = true;
                sound::play(cx.host, cx.level, "entity.spider.hiss", shape::up(at, 1.0), 2.0, 1.3, Tier::Danger);
            }
            let ring = shape::ring(shape::up(at, 0.15), 0.9, 12, -v.halo_phase);
            look::draw(cx.host, cx.level, &Look::dust(super::aim::AIM, 1.4), &ring, Tier::Danger);
        }
        keep.push(v);
    }
    for entity in burst {
        if let Some(e) = cx.host.entity(entity)
            && let Some(at) = e.position(&*cx.host)
        {
            Kind::Soul.hurt(cx.host, e, BURST_DAMAGE, Some(cx.entity), Some(cx.entity));
            look::puff(cx.host, cx.level, &Look::dust(super::aim::LOCKED, 1.8).spread(0.6, 0.9, 0.6).speed(0.15).count(22), shape::up(at, 1.0), Tier::Show);
            look::puff(cx.host, cx.level, &Look::of(Pt::SporeAir).spread(0.6, 1.0, 0.6).speed(0.1).count(14), shape::up(at, 1.0), Tier::Show);
            sound::play(cx.host, cx.level, "entity.spider.hiss", shape::up(at, 1.0), 2.8, 0.8, Tier::Danger);
            sound::play(cx.host, cx.level, "entity.player.hurt", shape::up(at, 1.0), 2.0, 1.2, Tier::Danger);
            remove_effect(cx, entity, key);
        }
        keep.retain(|v| v.entity != entity);
    }
    give_back(keep);
}

fn lay_weak(cx: &mut Ctx<'_>, entity: u32, key: EffectKey, amp: i32) {
    if let Some(living) = cx.host.entity(entity).and_then(|e| cx.host.living(e)) {
        let effect = ActiveEffect::new(key, WEAK_TICKS, amp, false, false, true);
        living.add_effect(cx.host, &effect);
    }
}

fn remove_effect(cx: &mut Ctx<'_>, entity: u32, key: EffectKey) {
    if let Some(living) = cx.host.entity(entity).and_then(|e| cx.host.living(e)) {
        living.remove_effect(cx.host, key);
    }
}

/// The fight is over: clears every meter of `owner` and its Weakness.
pub fn clean(owner: u32, host: &mut dyn ServerHost) {
    let mine = take(owner);
    let key = host.effect_key("minecraft:weakness");
    if let Ok(mut q) = QUEUE.lock() {
        q.retain(|(o, _, _)| *o != owner);
    }
    for v in mine {
        if let Some(key) = key
            && let Some(living) = host.entity(v.entity).and_then(|e| host.living(e))
        {
            living.remove_effect(host, key);
        }
    }
}

/// A point on the venom halo, for tests and callers.
#[allow(dead_code)]
pub fn halo_point(at: P, phase: f64, radius: f64) -> P {
    [at[0] + radius * phase.cos(), at[1], at[2] + radius * phase.sin()]
}
