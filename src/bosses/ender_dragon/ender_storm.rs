//! Ender Storm: the dragon calls the storm's ring down around each player.
//!
//! A band of lightning is drawn on the ground around where each player stood: its inner and
//! outer circles are exactly what hurts, and the eye inside the inner circle is safe (so is
//! ground beyond the outer circle). A lightning spire hangs over the eye while the rings gather;
//! when they turn pale the storm commits, and the band bursts with lightning. Soul damage:
//! armor does not help and a shield cannot stop it. Stand still in the eye, or run clear.
use std::collections::HashSet;

use crate::common::boss::{Attack, Ctx, Progress, lift};
use crate::common::config;
use crate::common::damage;
use crate::common::fx;
use crate::common::rng::Rng;

use super::art;
use super::effects::{self, sparks};

const LOCK: i32 = 9;
const AFTER: i32 = 14;
/// The most lightning bolts one tick may call (the rest of the rings get particle columns).
const MAX_BOLTS: i32 = 8;
/// The spire hanging over each ring.
const SPIRE_ITEM: &str = "minecraft:lightning_rod";
const SPIRE_SCALE: f32 = 3.2;
const SPIRE_GLOW: i32 = 0xCFE0FF;
const SPIRE_HEIGHT: f64 = 12.0;
const KIND: damage::Kind = damage::Kind::Soul;

pub const CONFIG: &str = "\
[ender_storm]
# How likely it is picked against its other attacks (their weights add up; 0 turns it off).
weight = 1.0
# Seconds the rings are drawn before the storm falls.
charge_seconds = 2.1
# The storm band around each player: inside inner_radius is the safe eye, past
# outer_radius is clear ground.
inner_radius = 2.6
outer_radius = 4.4
# Damage anywhere in the band.
damage = 10.0
# Chance (0 to 1) that one ring strikes a moment after the others (its edges flash first).
delayed_chance = 0.2
";

struct Settings {
    charge: i32,
    inner: f64,
    outer: f64,
    damage: f32,
    delayed: f64,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(super::NAME);
        let key = |name: &str| format!("ender_storm.{name}");
        let inner = values.ranged(&key("inner_radius"), 2.6, 0.5, 20.0);
        let outer = values.ranged(&key("outer_radius"), 4.4, 1.0, 30.0).max(inner + 0.5);
        Self {
            charge: (values.ranged(&key("charge_seconds"), 2.1, 0.0, 30.0) * 20.0) as i32,
            inner,
            outer,
            damage: values.ranged(&key("damage"), 10.0, 0.0, 1000.0) as f32,
            delayed: values.ranged(&key("delayed_chance"), 0.2, 0.0, 1.0),
        }
    }
}

struct Ring {
    center: [f64; 3],
    strike_at: i32,
    struck: bool,
    done: bool,
    spire: Option<u32>,
}

/// Draws a ring's two edges: violet while it gathers, pale once the storm is committed.
fn mark_band(cx: &mut Ctx<'_>, center: [f64; 3], inner: f64, outer: f64, armed: bool, t: i32) {
    let Some(sparks) = sparks() else {
        return;
    };
    let phase = t as f64 * 0.15;
    let inner_pts = fx::ring(lift(center, 0.1), inner, 10, phase);
    let outer_pts = fx::ring(lift(center, 0.1), outer, 10, phase);
    if armed {
        effects::dense(cx.host, cx.level, sparks.end_rod, &inner_pts, 2, 0.12);
        effects::dense(cx.host, cx.level, sparks.end_rod, &outer_pts, 2, 0.12);
    } else {
        effects::dust_dense(cx.host, cx.level, &inner_pts, 2, 0.16, effects::VOID, 1.2);
        effects::dust_dense(cx.host, cx.level, &outer_pts, 2, 0.16, effects::VOID, 1.2);
    }
}

pub struct EnderStorm {
    tick: i32,
    settings: Settings,
    rings: Vec<Ring>,
    hit: HashSet<u32>,
}

impl EnderStorm {
    /// Puts a ring around every target; None when there is nobody.
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, targets: &[[f64; 3]]) -> Option<Self> {
        if targets.is_empty() {
            return None;
        }
        let settings = Settings::load();
        let mut rings = Vec::with_capacity(targets.len());
        for (index, &target) in targets.iter().enumerate() {
            let center = art::ground(cx, target);
            let strike_at = settings.charge
                + if rng.unit() < settings.delayed {
                    10 + index as i32
                } else {
                    0
                };
            let high = lift(center, SPIRE_HEIGHT);
            let spire = art::display(cx, SPIRE_ITEM, SPIRE_SCALE, SPIRE_GLOW, high, 2);
            rings.push(Ring {
                center,
                strike_at,
                struck: false,
                done: false,
                spire,
            });
        }
        if let Some(eyes) = cx.eyes() {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.ender_dragon.ambient",
                eyes,
                5.0,
                0.6,
            );
        }
        Some(Self {
            tick: 0,
            settings,
            rings,
            hit: HashSet::new(),
        })
    }
}

impl Attack for EnderStorm {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let t = self.tick;
        self.tick += 1;
        let inner = self.settings.inner;
        let outer = self.settings.outer;
        if t % 3 == 0 {
            for ring in &self.rings {
                if ring.struck {
                    continue;
                }
                let armed = t >= ring.strike_at - LOCK;
                mark_band(cx, ring.center, inner, outer, armed, t);
            }
        }
        // The spire over each eye turns and hangs, and the air under it darkens.
        for (index, ring) in self.rings.iter().enumerate() {
            if ring.struck && ring.done {
                continue;
            }
            if let Some(id) = ring.spire {
                if t % 2 == 0 {
                    let a = t as f64 * 0.09 + index as f64 * 1.3;
                    let at = [
                        ring.center[0] + 0.4 * a.cos(),
                        ring.center[1] + SPIRE_HEIGHT + 0.35 * (t as f64 * 0.16 + index as f64).sin(),
                        ring.center[2] + 0.4 * a.sin(),
                    ];
                    art::place(cx, id, at, (t * 17 % 360) as f32, 0.0);
                }
            }
            if !ring.struck && t % 4 == 0
                && let Some(sparks) = sparks()
            {
                effects::burst(
                    cx.host,
                    cx.level,
                    sparks.dragon_breath,
                    lift(ring.center, SPIRE_HEIGHT),
                    [0.6, 0.6, 0.6],
                    0.02,
                    4,
                );
            }
        }
        // The storm commits: every ring whose time has come bursts at once.
        let mut bolts = 0;
        for (index, ring) in self.rings.iter_mut().enumerate() {
            if ring.struck || t < ring.strike_at {
                continue;
            }
            ring.struck = true;
            let mid = (inner + outer) / 2.0;
            let start = index as f64 * 2.1 + t as f64 * 0.3;
            if let Some(sparks) = sparks() {
                let band = fx::ring(lift(ring.center, 0.15), mid, 12, 0.0);
                effects::dense(cx.host, cx.level, sparks.end_rod, &band, 2, 0.14);
                for k in 0..3 {
                    let a = start + k as f64 / 3.0 * std::f64::consts::TAU;
                    let at = [
                        ring.center[0] + mid * a.cos(),
                        ring.center[1],
                        ring.center[2] + mid * a.sin(),
                    ];
                    effects::burst(
                        cx.host,
                        cx.level,
                        sparks.dragon_breath,
                        lift(at, 1.0),
                        [0.5, 2.5, 0.5],
                        0.12,
                        20,
                    );
                    if bolts < MAX_BOLTS {
                        bolts += 1;
                        cx.level.strike_lightning(cx.host, lift(at, 0.0), true);
                    } else {
                        let column = fx::line(lift(at, 0.5), lift(at, 9.0), 6);
                        effects::dense(cx.host, cx.level, sparks.end_rod, &column, 2, 0.12);
                    }
                }
            }
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.lightning_bolt.thunder",
                ring.center,
                3.0,
                0.6,
            );
            art::annulus(
                cx,
                ring.center,
                inner,
                outer,
                5.0,
                KIND,
                self.settings.damage,
                &mut self.hit,
            );
        }
        for ring in &mut self.rings {
            if !ring.done && ring.struck && t >= ring.strike_at + AFTER {
                ring.done = true;
                if let Some(id) = ring.spire.take() {
                    fx::discard_helper(cx.host, id);
                }
            }
        }
        if self.rings.iter().all(|ring| ring.done) {
            for ring in &mut self.rings {
                if let Some(id) = ring.spire.take() {
                    fx::discard_helper(cx.host, id);
                }
            }
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, host: &mut dyn mod_api::ServerHost) {
        for ring in &mut self.rings {
            if let Some(id) = ring.spire.take() {
                fx::discard_helper(host, id);
            }
            ring.done = true;
        }
    }
}
