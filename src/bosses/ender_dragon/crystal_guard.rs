//! Crystal Guard: the dragon draws on its rekindled crystals — the light of the crystals hangs
//! over each fighter's mark as a shard of the End, then falls into it.
//!
//! Every mark's disc is exactly the impact (hardest at its centre, a push at its rim). Soul
//! damage: through armor, no shield stops it — read the discs and step out. The dragon only
//! offers this while at least one rekindled crystal stands to lend it its guard.
use std::collections::HashSet;

use crate::common::boss::{Attack, Ctx, Progress, lift};
use crate::common::config;
use crate::common::damage;
use crate::common::fx;
use crate::common::rng::Rng;

use super::art;
use super::effects;

const LOCK: i32 = 10;
const AFTER: i32 = 14;
const KIND: damage::Kind = damage::Kind::Soul;
/// The End crystal shard that hangs over each mark.
const SHARD_ITEM: &str = "minecraft:end_crystal";
const SHARD_SCALE: f32 = 2.2;
const SHARD_GLOW: i32 = 0xFFF1D0;
const SHARD_HEIGHT: f64 = 13.0;

pub const CONFIG: &str = "\
[crystal_guard]
# How likely it is picked against its other attacks (their weights add up; 0 turns it off).
weight = 1.0
# Seconds the crystal's light hangs over each mark before it falls.
charge_seconds = 1.8
# The disc's radius, its damage at the centre and at the edge, and its push.
radius = 4.5
damage = 10.0
damage_edge = 5.0
knockback = 0.8
# The most fighters it marks at once.
max_marks = 6
";

struct Settings {
    charge: i32,
    radius: f64,
    damage: f32,
    damage_edge: f32,
    knockback: f32,
    max_marks: usize,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(super::NAME);
        let key = |name: &str| format!("crystal_guard.{name}");
        Self {
            charge: (values.ranged(&key("charge_seconds"), 1.8, 0.2, 20.0) * 20.0) as i32,
            radius: values.ranged(&key("radius"), 4.5, 2.0, 16.0),
            damage: values.ranged(&key("damage"), 10.0, 0.0, 1000.0) as f32,
            damage_edge: values.ranged(&key("damage_edge"), 5.0, 0.0, 1000.0) as f32,
            knockback: values.ranged(&key("knockback"), 0.8, 0.0, 8.0) as f32,
            max_marks: values.count(&key("max_marks"), 6, 1, 12),
        }
    }
}

pub struct CrystalGuard {
    tick: i32,
    settings: Settings,
    marks: Vec<[f64; 3]>,
    shards: Vec<Option<u32>>,
    hit: HashSet<u32>,
}

impl CrystalGuard {
    /// Marks the spots under the fighters (at most `max_marks`), or None with nobody to mark.
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, targets: &[[f64; 3]]) -> Option<Self> {
        let settings = Settings::load();
        if targets.is_empty() {
            return None;
        }
        let mut marks = Vec::new();
        for at in targets.iter().take(settings.max_marks) {
            marks.push(art::ground(cx, *at));
        }
        // A lone player gets a second ring beside the first, so lateral movement is rewarded.
        if marks.len() == 1 {
            let dir = rng.range(0.0, std::f64::consts::TAU);
            let at = [
                marks[0][0] + 4.0 * dir.cos(),
                marks[0][1],
                marks[0][2] + 4.0 * dir.sin(),
            ];
            marks.push(art::ground(cx, at));
        }
        let mut shards = Vec::new();
        for at in &marks {
            shards.push(art::display(
                cx,
                SHARD_ITEM,
                SHARD_SCALE,
                SHARD_GLOW,
                lift(*at, SHARD_HEIGHT),
                2,
            ));
        }
        if let Some(sparks) = effects::sparks() {
            for at in &marks {
                effects::burst(
                    cx.host,
                    cx.level,
                    sparks.end_rod,
                    lift(*at, 0.5),
                    [0.8; 3],
                    0.1,
                    16,
                );
            }
        }
        let from = cx.eyes().unwrap_or(marks[0]);
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:block.beacon.activate",
            from,
            3.0,
            1.2,
        );
        Some(Self {
            tick: 0,
            settings,
            marks,
            shards,
            hit: HashSet::new(),
        })
    }
}

impl Attack for CrystalGuard {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let t = self.tick;
        self.tick += 1;
        let charge = self.settings.charge;
        if t < charge {
            let armed = t >= charge - LOCK;
            for (i, at) in self.marks.iter().enumerate() {
                if t % 2 == 0 {
                    art::mark_disc(cx, *at, self.settings.radius, armed, t + i as i32 * 2);
                }
                // The crystal's light hangs over the mark, shaking faster as it falls.
                if let Some(Some(id)) = self.shards.get(i) {
                    let p = t as f64 / charge.max(1) as f64;
                    let height = SHARD_HEIGHT - 3.0 * p + 0.4 * (t as f64 * (0.2 + 0.4 * p)).sin();
                    art::place(cx, *id, lift(*at, height), (t as f32) * (12.0 + 24.0 * p as f32), 0.0);
                }
                if armed
                    && let Some(sparks) = effects::sparks()
                {
                    effects::dust(
                        cx.host,
                        cx.level,
                        lift(*at, 0.4),
                        [self.settings.radius * 0.4, 0.1, self.settings.radius * 0.4],
                        0.05,
                        3,
                        effects::LIGHT,
                        1.5,
                    );
                    let _ = sparks;
                }
            }
            if t == charge - LOCK {
                let from = cx.eyes().unwrap_or(self.marks[0]);
                fx::sound(
                    cx.host,
                    cx.level,
                    "minecraft:entity.warden.sonic_charge",
                    from,
                    3.0,
                    1.1,
                );
            }
            return Progress::Running;
        }
        // The crystal's light falls.
        if t == charge {
            let from = cx.eyes().unwrap_or(self.marks[0]);
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.ender_dragon.growl",
                from,
                5.0,
                0.6,
            );
            for (i, at) in self.marks.iter().enumerate() {
                if let Some(slot) = self.shards.get_mut(i)
                    && let Some(id) = slot.take()
                {
                    fx::discard_helper(cx.host, id);
                }
                let top = lift(*at, SHARD_HEIGHT + 4.0);
                if let Some(sparks) = effects::sparks() {
                    let beam = fx::line(top, lift(*at, 0.5), 14);
                    effects::dense(cx.host, cx.level, sparks.end_rod, &beam, 2, 0.14);
                }
                fx::sound(
                    cx.host,
                    cx.level,
                    "minecraft:block.respawn_anchor.set_spawn",
                    *at,
                    2.4,
                    1.4,
                );
                fx::sound(
                    cx.host,
                    cx.level,
                    "minecraft:entity.lightning_bolt.impact",
                    *at,
                    2.0,
                    1.2,
                );
                cx.level.strike_lightning(cx.host, *at, true);
                art::impact(cx, *at, false);
                art::push(cx, lift(*at, 0.5), self.settings.radius as f32 + 1.0, self.settings.knockback);
                art::disc(
                    cx,
                    *at,
                    self.settings.radius,
                    6.0,
                    KIND,
                    self.settings.damage,
                    self.settings.damage_edge,
                    &mut self.hit,
                );
            }
        }
        if t >= charge + AFTER {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, host: &mut dyn mod_api::ServerHost) {
        for id in self.shards.drain(..).flatten() {
            fx::discard_helper(host, id);
        }
    }
}
