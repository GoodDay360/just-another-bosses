//! Ender Storm: the sky splits along lanes drawn through the players, and the End comes down
//! along them.
//!
//! Each lane is marked by its two edges and is exactly what hurts; the edges turn pale when the
//! storm is committed. Soul damage: shields do not stop it, armor does not help. The lanes are
//! laid through where the players stand when the storm begins: move off the line.
use std::collections::HashSet;

use crate::common::boss::{Attack, Ctx, Progress, distance, lift};
use crate::common::config;
use crate::common::damage;
use crate::common::fx;
use crate::common::rng::Rng;

use super::art;
use super::effects;

const LOCK: i32 = 9;
const AFTER: i32 = 16;
/// The lane's half-width (the two drawn edges), and how far it runs either way.
const HALF_WIDTH: f64 = 1.8;
const LENGTH: f64 = 40.0;
/// How many columns of light fall along each lane as it strikes.
const COLUMNS: usize = 6;
const KIND: damage::Kind = damage::Kind::Soul;

pub const CONFIG: &str = "\
[ender_storm]
# How likely it is picked against its other attacks (their weights add up; 0 turns it off).
weight = 1.0
# Seconds the lanes are drawn before the storm falls.
charge_seconds = 2.1
# Lanes: one through each of this many players (up to the number fighting).
lanes = 3
# Damage along the whole lane.
damage = 10.0
# Chance (0 to 1) that one lane strikes a moment after the others (its edges flash first).
delayed_chance = 0.2
";

struct Settings {
    charge: i32,
    lanes: usize,
    damage: f32,
    delayed: f64,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(super::NAME);
        let key = |name: &str| format!("ender_storm.{name}");
        Self {
            charge: (values.ranged(&key("charge_seconds"), 2.1, 0.0, 30.0) * 20.0) as i32,
            lanes: values.count(&key("lanes"), 3, 1, 8),
            damage: values.ranged(&key("damage"), 10.0, 0.0, 1000.0) as f32,
            delayed: values.ranged(&key("delayed_chance"), 0.2, 0.0, 1.0),
        }
    }
}

struct Lane {
    from: [f64; 3],
    to: [f64; 3],
    strike_at: i32,
    hit: HashSet<u32>,
    struck: bool,
}

pub struct EnderStorm {
    tick: i32,
    settings: Settings,
    lanes: Vec<Lane>,
}

impl EnderStorm {
    /// Lays its lanes through the first `lanes` targets (or the dragon's own aim).
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, targets: &[[f64; 3]]) -> Option<Self> {
        let settings = Settings::load();
        let mut lanes = Vec::new();
        let dragon = cx.position();
        for (index, &target) in targets.iter().take(settings.lanes).enumerate() {
            // A lane through the player, turned along the dragon's line of sight to them.
            let dir = dragon
                .map(|from| {
                    let (dx, dz) = (target[0] - from[0], target[2] - from[2]);
                    let len = (dx * dx + dz * dz).sqrt();
                    if len > 0.5 {
                        [dx / len, dz / len]
                    } else {
                        let a = rng.range(0.0, std::f64::consts::TAU);
                        [a.cos(), a.sin()]
                    }
                })
                .unwrap_or_else(|| {
                    let a = rng.range(0.0, std::f64::consts::TAU);
                    [a.cos(), a.sin()]
                });
            let half = rng.range(LENGTH * 0.3, LENGTH);
            let from = art::ground(
                cx,
                [target[0] - dir[0] * half, target[1], target[2] - dir[1] * half],
            );
            let to = art::ground(
                cx,
                [target[0] + dir[0] * half, target[1], target[2] + dir[1] * half],
            );
            debug_assert!(distance(from, to) > 1.0);
            let strike_at = settings.charge
                + if rng.unit() < settings.delayed {
                    10 + index as i32
                } else {
                    0
                };
            lanes.push(Lane {
                from,
                to,
                strike_at,
                hit: HashSet::new(),
                struck: false,
            });
        }
        if lanes.is_empty() {
            return None;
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
            lanes,
        })
    }
}

impl Attack for EnderStorm {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let t = self.tick;
        self.tick += 1;
        if t % 2 == 0 {
            for lane in &self.lanes {
                let armed = t >= lane.strike_at - LOCK;
                art::mark_lane(cx, lane.from, lane.to, HALF_WIDTH, armed, t);
            }
        }
        // The sky gathers above the lanes while they are drawn.
        if t < self.settings.charge
            && let Some(sparks) = super::effects::sparks()
        {
            for lane in &self.lanes {
                let mid = [
                    (lane.from[0] + lane.to[0]) / 2.0,
                    (lane.from[1] + lane.to[1]) / 2.0,
                    (lane.from[2] + lane.to[2]) / 2.0,
                ];
                effects::burst(
                    cx.host,
                    cx.level,
                    sparks.dragon_breath,
                    lift(mid, 18.0),
                    [3.0, 1.0, 3.0],
                    0.03,
                    2,
                );
            }
        }
        for lane in self.lanes.iter_mut() {
            if lane.struck || t < lane.strike_at {
                continue;
            }
            lane.struck = true;
            // Columns of light fall along the lane, all at once.
            if let Some(sparks) = super::effects::sparks() {
                let points = fx::line(lane.from, lane.to, 20);
                effects::dense(cx.host, cx.level, sparks.end_rod, &points, 2, 0.12);
                for i in 0..COLUMNS {
                    let p = i as f64 / (COLUMNS - 1).max(1) as f64;
                    let at = [
                        lane.from[0] + (lane.to[0] - lane.from[0]) * p,
                        lane.from[1] + (lane.to[1] - lane.from[1]) * p,
                        lane.from[2] + (lane.to[2] - lane.from[2]) * p,
                    ];
                    effects::burst(
                        cx.host,
                        cx.level,
                        sparks.dragon_breath,
                        lift(at, 2.0),
                        [0.5, 2.0, 0.5],
                        0.15,
                        26,
                    );
                    cx.level.strike_lightning(cx.host, lift(at, 0.0), true);
                }
            }
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.lightning_bolt.thunder",
                lane.from,
                3.0,
                0.6,
            );
            art::line(
                cx,
                lane.from,
                lane.to,
                HALF_WIDTH,
                KIND,
                self.settings.damage,
                &mut lane.hit,
            );
        }
        if self
            .lanes
            .iter()
            .all(|lane| lane.struck && t >= lane.strike_at + AFTER)
        {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, _host: &mut dyn mod_api::ServerHost) {
        // It summons nothing.
    }
}
