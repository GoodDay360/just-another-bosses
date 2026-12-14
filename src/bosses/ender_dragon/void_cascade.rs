//! Void Cascade: the sky opens over the players and drops shards of the End on them.
//!
//! The dragon calls a shard out of the dark for each target: it orbits the dragon while the sky
//! gathers, then flies out to hang above its ring before it falls. Every shard's ring is exactly
//! its blast, and the ring turns from violet to pale light when the shard is on its way (the last
//! `LOCK` ticks of its fall). A shard may hang and shudder before it drops fast, a rhythm breaker
//! with its own tell. Soul damage: armor does not help, a shield cannot stop it; move out of
//! the ring.
//!
//! It is the first ability the dragon shows (phase 1, sparingly) and stays through the fight.
use std::collections::HashSet;

use crate::common::boss::{Attack, Ctx, Progress, lift};
use crate::common::config;
use crate::common::damage;
use crate::common::fx;
use crate::common::rng::Rng;

use super::art;
use super::effects::{self, sparks};

const STAGGER: i32 = 8;
const JITTER: i32 = 3;
const FALL: i32 = 15;
const FALL_DELAYED: i32 = 6;
const HANG: i32 = 16;
const DROP_HEIGHT: f64 = 30.0;
/// Ticks a called shard takes to fly from the dragon's orbit to above its ring.
const LEAD: i32 = 12;
/// The ring a herald shard circles the dragon on.
const ORBIT_RADIUS: f64 = 2.4;
/// Ticks before the landing that the ring turns pale (its shard committing).
const ARMED: i32 = 10;
/// The danger zone: the ring, the damage and the drawn mark all use it.
const RADIUS: f64 = 3.0;
/// Extra spots around a player never land on where it stood.
const SPREAD_MIN: f64 = RADIUS + 2.0;
const SPREAD_MAX: f64 = 11.0;
/// Soul magic: armor doesn't help, a shield can't stop it. Dodge it.
const KIND: damage::Kind = damage::Kind::Soul;

pub const CONFIG: &str = "\
[void_cascade]
# How likely it is picked against its other attacks (their weights add up; 0 turns it off).
weight = 1.0
# Seconds it gathers the sky before the first shard falls.
charge_seconds = 1.9
# Shards per player: one on them (always last) and the rest around them.
spots_per_player = 3
# Fraction of a player's spots that extra players add (1.0: each gets a full set).
extra_player_rate = 0.6
# Damage at a shard's centre and at the edge of its ring.
damage = 9.0
damage_edge = 4.0
# Chance (0 to 1) that a shard hangs before it drops fast.
delayed_chance = 0.25
";

struct Settings {
    charge: i32,
    spots: usize,
    extra_rate: f64,
    damage: f32,
    damage_edge: f32,
    delayed: f64,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(super::NAME);
        let key = |name: &str| format!("void_cascade.{name}");
        Self {
            charge: (values.ranged(&key("charge_seconds"), 1.9, 0.0, 30.0) * 20.0) as i32,
            spots: values.count(&key("spots_per_player"), 3, 1, 16),
            extra_rate: values.ranged(&key("extra_player_rate"), 0.6, 0.0, 5.0),
            damage: values.ranged(&key("damage"), 9.0, 0.0, 1000.0) as f32,
            damage_edge: values.ranged(&key("damage_edge"), 4.0, 0.0, 1000.0) as f32,
            delayed: values.ranged(&key("delayed_chance"), 0.25, 0.0, 1.0),
        }
    }

    /// Spots per target for `targets` players, with the extra-player rate applied and shared.
    fn per_target(&self, targets: usize) -> usize {
        let n = targets.max(1) as f64;
        let total = self.spots as f64 * (1.0 + self.extra_rate * (n - 1.0));
        ((total.round() as usize).div_ceil(targets.max(1))).max(1)
    }
}

struct Spot {
    at: [f64; 3],
    drop_at: i32,
    delayed: bool,
    shard: Option<u32>,
    landed: bool,
    /// The last shard on each target is called from the dragon's orbit.
    herald: bool,
    phase: f64,
    hit: HashSet<u32>,
}

impl Spot {
    fn flight(&self) -> i32 {
        if self.delayed {
            HANG + FALL_DELAYED
        } else {
            FALL
        }
    }
}

/// A called shard's place in its orbit around the dragon.
fn orbit(center: [f64; 3], t: i32, phase: f64) -> [f64; 3] {
    let a = t as f64 * 0.28 + phase;
    [
        center[0] + ORBIT_RADIUS * a.cos(),
        center[1] - 0.8 + 0.5 * (t as f64 * 0.21 + phase).sin(),
        center[2] + ORBIT_RADIUS * a.sin(),
    ]
}

pub struct VoidCascade {
    tick: i32,
    settings: Settings,
    center: [f64; 3],
    spots: Vec<Spot>,
}

impl VoidCascade {
    /// Starts on `targets` (where each player stands); None when there is nobody.
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, targets: &[[f64; 3]]) -> Option<Self> {
        if targets.is_empty() {
            return None;
        }
        let settings = Settings::load();
        let per_target = settings.per_target(targets.len());
        let center = cx
            .eyes()
            .or_else(|| cx.position())
            .unwrap_or(targets[0]);
        let mut spots = Vec::with_capacity(per_target * targets.len());
        let mut drop_at = settings.charge;
        for (index, &target) in targets.iter().enumerate() {
            let start = rng.range(0.0, std::f64::consts::TAU);
            for k in 0..per_target {
                // The last shard of each target falls where it stood, and is called from the
                // dragon's orbit: a visible flight from its body to the ring.
                let last = k + 1 == per_target;
                let at = if last {
                    target
                } else {
                    let a = start + k as f64 / per_target as f64 * std::f64::consts::TAU
                        + rng.range(-0.3, 0.3);
                    let r = rng.range(SPREAD_MIN, SPREAD_MAX);
                    [target[0] + r * a.cos(), target[1], target[2] + r * a.sin()]
                };
                let at = art::ground(cx, at);
                let delayed = rng.unit() < settings.delayed;
                let phase = index as f64 * 1.9 + k as f64 * 0.7;
                let shard = if last {
                    art::display(
                        cx,
                        art::SHARD,
                        art::SHARD_SCALE,
                        art::SHARD_GLOW,
                        orbit(center, 0, phase),
                        2,
                    )
                } else {
                    None
                };
                spots.push(Spot {
                    at,
                    drop_at,
                    delayed,
                    shard,
                    landed: false,
                    herald: last,
                    phase,
                    hit: HashSet::new(),
                });
                drop_at += STAGGER / per_target.max(1) as i32
                    + (rng.range(-1.0, 1.0) * JITTER as f64).round() as i32;
                if delayed {
                    drop_at += HANG / 2;
                }
            }
            // Each player's shards start a little apart, so they read as separate falls.
            drop_at += 4 + index as i32;
        }
        if let Some(eyes) = cx.eyes() {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.ender_dragon.ambient",
                eyes,
                4.0,
                0.8,
            );
        }
        Some(Self {
            tick: 0,
            settings,
            center,
            spots,
        })
    }
}

impl Attack for VoidCascade {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let t = self.tick;
        self.tick += 1;
        // The marks, every other tick: the exact rings that hurt.
        if t % 2 == 0 {
            for spot in &self.spots {
                if spot.landed {
                    continue;
                }
                let armed = t >= spot.drop_at + spot.flight() - ARMED;
                art::mark_disc(cx, spot.at, RADIUS, armed, t);
            }
        }
        if let (Some(eyes), Some(sparks)) = (cx.eyes(), sparks())
            && t < self.settings.charge
        {
            // It gathers the sky above itself.
            effects::burst(
                cx.host,
                cx.level,
                sparks.dragon_breath,
                eyes,
                [1.5; 3],
                0.05,
                6,
            );
            effects::dust(
                cx.host,
                cx.level,
                eyes,
                [1.2; 3],
                0.04,
                4,
                effects::LIGHT,
                1.4,
            );
        }
        let center = self.center;
        let settings = &self.settings;
        for spot in self.spots.iter_mut() {
            let elapsed = t - spot.drop_at;
            // The called shard circles the dragon, then flies out to its ring.
            if spot.herald && !spot.landed && elapsed < 0
                && let Some(id) = spot.shard
            {
                let launch = spot.drop_at - LEAD;
                if t < launch {
                    let at = orbit(center, t, spot.phase);
                    art::place(cx, id, at, (t * 13 % 360) as f32, 0.0);
                } else {
                    let p = (t - launch) as f64 / LEAD as f64;
                    let from = orbit(center, launch, spot.phase);
                    let to = lift(spot.at, DROP_HEIGHT);
                    let at = [
                        from[0] + (to[0] - from[0]) * p,
                        from[1] + (to[1] - from[1]) * p + 3.0 * p * (1.0 - p),
                        from[2] + (to[2] - from[2]) * p,
                    ];
                    art::place(cx, id, at, (t * 29 % 360) as f32, 0.0);
                }
            }
            if spot.landed || elapsed < 0 {
                continue;
            }
            if elapsed == 0 {
                if spot.shard.is_none() {
                    spot.shard = art::shard(cx, spot.at, DROP_HEIGHT);
                }
                if let Some(sparks) = sparks() {
                    effects::burst(
                        cx.host,
                        cx.level,
                        sparks.end_rod,
                        lift(spot.at, DROP_HEIGHT),
                        [0.5; 3],
                        0.05,
                        12,
                    );
                }
                fx::sound(
                    cx.host,
                    cx.level,
                    "minecraft:block.amethyst_block.chime",
                    lift(spot.at, 2.0),
                    2.0,
                    0.8,
                );
                if spot.delayed {
                    fx::sound(
                        cx.host,
                        cx.level,
                        "minecraft:entity.warden.heartbeat",
                        spot.at,
                        2.0,
                        0.7,
                    );
                }
            }
            if elapsed < spot.flight() {
                let (height, spin) = height(spot, elapsed);
                if let Some(id) = spot.shard {
                    art::move_shard(cx, id, lift(spot.at, height), elapsed + spin);
                }
                if let Some(sparks) = sparks() {
                    effects::burst(
                        cx.host,
                        cx.level,
                        sparks.dragon_breath,
                        lift(spot.at, height + 0.5),
                        [0.35; 3],
                        0.0,
                        3,
                    );
                }
            } else {
                spot.landed = true;
                if let Some(id) = spot.shard.take() {
                    fx::discard_helper(cx.host, id);
                }
                art::impact(cx, spot.at, false);
                art::disc(
                    cx,
                    spot.at,
                    RADIUS,
                    4.0,
                    KIND,
                    settings.damage,
                    settings.damage_edge,
                    &mut spot.hit,
                );
            }
        }
        if self.spots.iter().all(|spot| spot.landed) {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, host: &mut dyn mod_api::ServerHost) {
        for id in self.spots.iter_mut().filter_map(|spot| spot.shard.take()) {
            fx::discard_helper(host, id);
        }
    }
}

/// A shard's height over its spot `elapsed` ticks after it appeared.
fn height(spot: &Spot, elapsed: i32) -> (f64, i32) {
    if spot.delayed && elapsed < HANG {
        let shudder = if elapsed % 2 == 0 { 0.2 } else { -0.2 };
        (DROP_HEIGHT + shudder, 12)
    } else {
        let (since, fall) = if spot.delayed {
            (elapsed - HANG, FALL_DELAYED)
        } else {
            (elapsed, FALL)
        };
        let p = ((since + 1) as f64 / fall as f64).max(0.0);
        (DROP_HEIGHT * (1.0 - p * p), 40)
    }
}
