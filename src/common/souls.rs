//! The soul drain, a look only (it never changes how a boss heals): every time a boss hurts
//! something, souls tear out of the victim and fly into the boss, absorbed; when it heals, the
//! same souls fly in from around it and into it (at most every few seconds: it regenerates
//! every second). Pure particles and sound: nothing summoned, nothing saved.
//!
//! The hooks only note what happened ([`on_hit`] from `living_damage_post`, [`on_heal`] from
//! `living_heal`; no host calls there); the boss plays it from its own tick with a [`Souls`].
use std::collections::HashMap;
use std::sync::Mutex;

use crate::common::boss::{Ctx, lift};
use crate::common::fx;

/// Ticks a stream takes to reach the boss, and how high it arcs on the way.
const FLIGHT: i32 = 14;
const ARC: f64 = 2.0;
/// Most streams at once (a crowd hit by one blast shouldn't flood the sky).
const MAX_STREAMS: usize = 8;
/// A heal this big (a kill, not its slow regeneration) brings three souls, not one.
const BIG_HEAL: f32 = 2.0;
/// Ticks between heals shown (it regenerates every second), and how far out their souls start.
const HEAL_EVERY: i32 = 60;
const HEAL_FROM: f64 = 5.0;

enum Event {
    Hit(u32),
    /// Healing by this much.
    Heal(f32),
}

/// What each boss's hits and heals were since its last tick, by boss id.
static PENDING: Mutex<Option<HashMap<u32, Vec<Event>>>> = Mutex::new(None);

fn note(boss: u32, event: Event) {
    let mut pending = PENDING
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let events = pending
        .get_or_insert_with(HashMap::new)
        .entry(boss)
        .or_default();
    if events.len() < 32 {
        events.push(event);
    }
}

/// Boss `boss` hurt `victim` (health taken). Hook-safe.
pub fn on_hit(boss: u32, victim: u32) {
    if boss != victim {
        note(boss, Event::Hit(victim));
    }
}

/// Boss `boss` is healing by `amount`. Hook-safe.
pub fn on_heal(boss: u32, amount: f32) {
    if amount > 0.0 {
        note(boss, Event::Heal(amount));
    }
}

/// Forgets what was noted for boss `boss`: for its `clean_up`.
pub fn forget(boss: u32) {
    let mut pending = PENDING
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(map) = pending.as_mut() {
        map.remove(&boss);
    }
}

fn take(boss: u32) -> Vec<Event> {
    let mut pending = PENDING
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    pending
        .as_mut()
        .and_then(|map| map.remove(&boss))
        .unwrap_or_default()
}

struct Stream {
    from: [f64; 3],
    t: i32,
    /// Where its knot was last tick, for the trail.
    last: [f64; 3],
}

/// A boss's soul drain: souls on their way into it.
#[derive(Default)]
pub struct Souls {
    streams: Vec<Stream>,
    /// Ticks until a heal is shown again, and where the next heal's souls come from (turns).
    heal_in: i32,
    /// Its health last tick.
    last_health: Option<f32>,
    turn: f64,
}

impl Souls {
    /// Starts what the hooks noted and plays what's under way. Call every tick.
    pub fn tick(&mut self, cx: &mut Ctx<'_>) {
        self.heal_in -= 1;
        // Whether it really gained health since last tick (a heal at full health shows nothing,
        // a heal up to full does).
        let health = cx.living.health(&*cx.host).unwrap_or(0.0);
        let gained = self.last_health.is_some_and(|last| health > last + 0.001);
        self.last_health = Some(health);
        for event in take(cx.entity.id()) {
            match event {
                // Every hit: the victim's souls tear out and fly into it.
                Event::Hit(victim) => {
                    if let Some(at) = cx.host.entity(victim).and_then(|e| e.position(&*cx.host)) {
                        self.tear(cx, lift(at, 1.0));
                    }
                }
                // It heals: souls fly in from around it and into it, absorbed (the same
                // streams as a hit's). At most every `HEAL_EVERY` ticks; more for a big heal.
                Event::Heal(amount) => {
                    if self.heal_in <= 0
                        && gained
                        && let Some(to) = chest(cx)
                    {
                        self.heal_in = HEAL_EVERY;
                        let n = if amount >= BIG_HEAL { 3 } else { 1 };
                        for k in 0..n {
                            self.turn += 2.399;
                            let angle = self.turn + k as f64 * std::f64::consts::TAU / n as f64;
                            let rise = (self.turn * 1.7).sin() * 1.5;
                            let from = [
                                to[0] + angle.cos() * HEAL_FROM,
                                to[1] - 1.0 + rise,
                                to[2] + angle.sin() * HEAL_FROM,
                            ];
                            self.tear(cx, from);
                        }
                    }
                }
            }
        }
        let (Some(particles), Some(to)) = (fx::particles(), chest(cx)) else {
            return;
        };

        // Each stream: a knot of souls arcing from where the blow landed into the boss.
        let mut arrived = 0;
        self.streams.retain_mut(|stream| {
            stream.t += 1;
            let p = (stream.t as f64 / FLIGHT as f64).min(1.0);
            let ease = p * p;
            let lift_by = ARC * (std::f64::consts::PI * p).sin();
            let at = [
                stream.from[0] + (to[0] - stream.from[0]) * ease,
                stream.from[1] + (to[1] - stream.from[1]) * ease + lift_by,
                stream.from[2] + (to[2] - stream.from[2]) * ease,
            ];
            // A bright knot of souls, and a trail of soul fire back along its path.
            fx::burst(
                cx.host,
                cx.level,
                particles.sculk_soul,
                at,
                [0.2; 3],
                0.0,
                4,
            );
            fx::burst(cx.host, cx.level, particles.soul, at, [0.15; 3], 0.0, 2);
            fx::burst(
                cx.host,
                cx.level,
                particles.soul_fire_flame,
                at,
                [0.1; 3],
                0.0,
                3,
            );
            let trail = fx::line(stream.last, at, 4);
            fx::points(cx.host, cx.level, particles.soul_fire_flame, &trail);
            stream.last = at;
            if p >= 1.0 {
                arrived += 1;
                return false;
            }
            true
        });
        if arrived > 0 {
            fx::burst(
                cx.host,
                cx.level,
                particles.soul,
                to,
                [0.5, 0.7, 0.5],
                0.02,
                6 * arrived,
            );
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:block.sculk.charge",
                to,
                1.5,
                0.6,
            );
        }
    }

    /// Souls torn out at `from`, streaming into the boss.
    fn tear(&mut self, cx: &mut Ctx<'_>, from: [f64; 3]) {
        if self.streams.len() >= MAX_STREAMS {
            return;
        }
        if let Some(particles) = fx::particles() {
            fx::burst(
                cx.host,
                cx.level,
                particles.soul,
                from,
                [0.3, 0.5, 0.3],
                0.03,
                10,
            );
            fx::burst(
                cx.host,
                cx.level,
                particles.sculk_soul,
                from,
                [0.3, 0.6, 0.3],
                0.02,
                8,
            );
        }
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:particle.soul_escape",
            from,
            2.0,
            0.6,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:block.respawn_anchor.charge",
            from,
            1.5,
            0.5,
        );
        self.streams.push(Stream {
            from,
            t: 0,
            last: from,
        });
    }

    /// Drops what's under way: for `clean_up` (nothing to remove, only to forget).
    pub fn clear(&mut self, boss: u32) {
        self.streams.clear();
        self.heal_in = 0;
        self.last_health = None;
        forget(boss);
    }
}

/// Where souls go: the boss's upper body.
fn chest(cx: &Ctx<'_>) -> Option<[f64; 3]> {
    let at = cx.position()?;
    let height = cx.entity.dimensions(&*cx.host).map_or(3.5, |[_, h]| h);
    Some(lift(at, height * 0.7))
}

/// A boss pays for an ability with its own souls: `percent` of its max health, never its last,
/// torn out of it in a burst (with a cry). When it paid: where they burst from (its chest), for
/// an ability's own touch (the barrage flings them into the sky), and the [`Refund`] its hits
/// earn back. Power over souls has its price.
pub fn spend(cx: &mut Ctx<'_>, percent: f64) -> Option<([f64; 3], Refund)> {
    let cost = (percent / 100.0) as f32;
    let health = cx.living.health(&*cx.host)?;
    let max = cx.living.max_health(&*cx.host)?;
    if cost <= 0.0 || health <= 1.0 {
        return None;
    }
    let left = (health - max * cost).max(1.0);
    cx.living.set_health(cx.host, left);
    let refund = Refund {
        amount: health - left,
        paid: Vec::new(),
    };
    let at = chest(cx)?;
    if let Some(particles) = fx::particles() {
        fx::burst(cx.host, cx.level, particles.soul, at, [0.6; 3], 0.06, 25);
        fx::burst(
            cx.host,
            cx.level,
            particles.sculk_soul,
            at,
            [0.5; 3],
            0.04,
            15,
        );
    }
    fx::sound(
        cx.host,
        cx.level,
        "minecraft:particle.soul_escape",
        at,
        3.0,
        0.5,
    );
    fx::sound(
        cx.host,
        cx.level,
        "minecraft:entity.wither.hurt",
        at,
        2.0,
        0.6,
    );
    Some((at, refund))
}

/// What an ability's soul cost earns back: each target it hurts returns the cost (once per
/// target per cast), souls taken for souls spent.
#[derive(Default)]
pub struct Refund {
    amount: f32,
    paid: Vec<u32>,
}

impl Refund {
    /// The ability hurt `victim`: the boss heals the cost back, once for each victim.
    pub fn pay(&mut self, cx: &mut Ctx<'_>, victim: u32) {
        if self.amount <= 0.0 || self.paid.contains(&victim) {
            return;
        }
        self.paid.push(victim);
        cx.living.heal(cx.host, self.amount);
    }
}
