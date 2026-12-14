//! Skyhammer: the dragon climbs out of reach and comes down on a marked spot like the sky itself.
//!
//! The ring is exactly the impact: hardest at its centre, a push at its edge, and the dragon is
//! drawn standing over it during the wind-up so the shape can be read. Physical: armor helps and
//! a raised shield facing the centre stops the blow. The dive is a scripted movement of the
//! ability, not its flight: outside its abilities the vanilla phase manager still flies it.
use std::collections::HashSet;

use mod_api::DragonPhase;

use crate::common::boss::{Attack, Ctx, Progress, lift};
use crate::common::config;
use crate::common::damage;
use crate::common::fx;
use crate::common::rng::Rng;

use super::art;
use super::effects;

const LOCK: i32 = 10;
const DIVE: i32 = 6;
const AFTER: i32 = 18;
const KIND: damage::Kind = damage::Kind::Physical;

pub const CONFIG: &str = "\
[skyhammer]
# How likely it is picked against its other attacks (their weights add up; 0 turns it off).
weight = 1.0
# Seconds it climbs and marks the spot before the dive.
charge_seconds = 1.9
# Hours high it hovers (blocks), the ring's radius, its damage at the centre and at the edge.
height = 26.0
radius = 6.0
damage = 15.0
damage_edge = 7.0
knockback = 1.6
";

struct Settings {
    charge: i32,
    height: f64,
    radius: f64,
    damage: f32,
    damage_edge: f32,
    knockback: f32,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(super::NAME);
        let key = |name: &str| format!("skyhammer.{name}");
        Self {
            charge: (values.ranged(&key("charge_seconds"), 1.9, 0.0, 30.0) * 20.0) as i32,
            height: values.ranged(&key("height"), 26.0, 6.0, 80.0),
            radius: values.ranged(&key("radius"), 6.0, 2.0, 30.0),
            damage: values.ranged(&key("damage"), 15.0, 0.0, 1000.0) as f32,
            damage_edge: values.ranged(&key("damage_edge"), 7.0, 0.0, 1000.0) as f32,
            knockback: values.ranged(&key("knockback"), 1.6, 0.0, 8.0) as f32,
        }
    }
}

/// The hammer of sky and crystal that hangs over the mark and falls with the dragon.
const MACE_ITEM: &str = "minecraft:mace";
const MACE_SCALE: f32 = 5.5;
const MACE_GLOW: i32 = 0xFFE9B0;

pub struct Skyhammer {
    tick: i32,
    settings: Settings,
    at: [f64; 3],
    high: [f64; 3],
    mace: Option<u32>,
    hit: HashSet<u32>,
    struck: bool,
}

impl Skyhammer {
    /// Marks the spot under `focus` (or the nearest fighter); None with no target or no ground.
    pub fn start(cx: &mut Ctx<'_>, _rng: &mut Rng, focus: Option<u32>) -> Option<Self> {
        let aim = cx.aim_at(focus, super::REACH)?;
        let at = art::ground(cx, aim);
        let settings = Settings::load();
        let high = lift(at, settings.height);
        cx.entity.teleport_to(cx.host, high, Some([(at[0] - high[0]).atan2(at[2] - high[2]).to_degrees() as f32, 60.0]));
        cx.entity.set_velocity(cx.host, [0.0, 0.0, 0.0]);
        if let Some(dragon) = cx.host.dragon(cx.entity) {
            dragon.set_phase(cx.host, DragonPhase::Hover);
        }
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.ender_dragon.flap",
            at,
            4.0,
            0.5,
        );
        let mace = art::display(
            cx,
            MACE_ITEM,
            MACE_SCALE,
            MACE_GLOW,
            lift(at, settings.height + 6.0),
            2,
        );
        Some(Self {
            tick: 0,
            settings,
            at,
            high,
            mace,
            hit: HashSet::new(),
            struck: false,
        })
    }
}

impl Attack for Skyhammer {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let t = self.tick;
        self.tick += 1;
        let charge = self.settings.charge;
        // Hold it high until the dive, so the mark is read from safety.
        if t < charge {
            if let Some(at) = cx.position()
                && (at[0] - self.high[0]).abs() + (at[1] - self.high[1]).abs()
                    + (at[2] - self.high[2]).abs()
                    > 3.0
            {
                cx.entity.teleport_to(cx.host, self.high, None);
            }
            cx.entity.set_velocity(cx.host, [0.0, 0.0, 0.0]);
            let armed = t >= charge - LOCK;
            if t % 2 == 0 {
                art::mark_disc(cx, self.at, self.settings.radius, armed, t);
            }
            // The hammer gathers above the mark, turning faster as it drops.
            if let Some(id) = self.mace {
                let p = t as f64 / charge.max(1) as f64;
                let height = self.settings.height + 6.0 - 4.0 * p
                    + 0.5 * (t as f64 * 0.25).sin();
                art::place(
                    cx,
                    id,
                    lift(self.at, height),
                    (t as f32) * (10.0 + 20.0 * p as f32),
                    0.0,
                );
            }
            if let Some(sparks) = super::effects::sparks() {
                effects::dust(
                    cx.host,
                    cx.level,
                    self.high,
                    [1.5; 3],
                    0.03,
                    4,
                    effects::LIGHT,
                    1.6,
                );
                let _ = sparks;
            }
        }
        // The dive: a scripted fall along the dragon's own line.
        if (charge..charge + DIVE).contains(&t) {
            let p = (t - charge + 1) as f64 / DIVE as f64;
            let from = self.high;
            let to = lift(self.at, 4.0);
            let at = [
                from[0] + (to[0] - from[0]) * p,
                from[1] + (to[1] - from[1]) * p * p,
                from[2] + (to[2] - from[2]) * p,
            ];
            cx.entity.teleport_to(cx.host, at, None);
            cx.entity.set_velocity(cx.host, [0.0, -1.0, 0.0]);
            if let Some(id) = self.mace {
                art::place(cx, id, lift(at, 4.5), (t as f32) * 55.0, 0.0);
            }
            if let Some(sparks) = super::effects::sparks() {
                effects::burst(
                    cx.host,
                    cx.level,
                    sparks.dragon_breath,
                    lift(at, 1.0),
                    [1.0; 3],
                    0.05,
                    10,
                );
            }
        }
        if !self.struck && t >= charge + DIVE {
            self.struck = true;
            if let Some(id) = self.mace.take() {
                fx::discard_helper(cx.host, id);
            }
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.ender_dragon.growl",
                self.at,
                6.0,
                0.5,
            );
            cx.level.strike_lightning(cx.host, lift(self.at, 0.0), true);
            art::impact(cx, self.at, true);
            art::push(
                cx,
                lift(self.at, 0.5),
                self.settings.radius as f32 + 1.0,
                self.settings.knockback,
            );
            art::disc(
                cx,
                self.at,
                self.settings.radius,
                6.0,
                KIND,
                self.settings.damage,
                self.settings.damage_edge,
                &mut self.hit,
            );
            if let Some(dragon) = cx.host.dragon(cx.entity) {
                dragon.set_phase(cx.host, DragonPhase::Takeoff);
            }
        }
        if t >= charge + DIVE + AFTER {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, host: &mut dyn mod_api::ServerHost) {
        if let Some(id) = self.mace.take() {
            fx::discard_helper(host, id);
        }
    }
}
