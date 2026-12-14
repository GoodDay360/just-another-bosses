//! Wing Gale: the dragon beats its wings and the End's air comes down on everything beneath it.
//!
//! The ring drawn under it is exactly the blast (a disc: the wind fills it, not its edge), and
//! it turns pale when the beat is committed. Physical: armor helps, a raised shield facing the
//! dragon stops it. The push throws players out of the ring and then to the ground.
use std::collections::HashSet;

use crate::common::boss::{Attack, Ctx, Progress, lift};
use crate::common::config;
use crate::common::damage;
use crate::common::fx;
use crate::common::rng::Rng;

use super::art;
use super::effects;

const LOCK: i32 = 9;
/// Ticks of aftermath after the beat.
const AFTER: i32 = 14;
const KIND: damage::Kind = damage::Kind::Physical;

pub const CONFIG: &str = "\
[wing_gale]
# How likely it is picked against its other attacks (their weights add up; 0 turns it off).
weight = 1.0
# Seconds of wind-up: the ring under it and the gusts gathering.
charge_seconds = 1.4
# The radius of the beat (the whole disc hurts), its damage, and its push.
radius = 10.0
damage = 12.0
knockback = 1.5
";

struct Settings {
    charge: i32,
    radius: f64,
    damage: f32,
    knockback: f32,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(super::NAME);
        let key = |name: &str| format!("wing_gale.{name}");
        Self {
            charge: (values.ranged(&key("charge_seconds"), 1.4, 0.0, 30.0) * 20.0) as i32,
            radius: values.ranged(&key("radius"), 10.0, 2.0, 40.0),
            damage: values.ranged(&key("damage"), 12.0, 0.0, 1000.0) as f32,
            knockback: values.ranged(&key("knockback"), 1.5, 0.0, 8.0) as f32,
        }
    }
}

pub struct WingGale {
    tick: i32,
    settings: Settings,
    center: [f64; 3],
    hit: HashSet<u32>,
    struck: bool,
}

impl WingGale {
    /// Starts under the dragon, wherever it is flying; None over the void (no ground).
    pub fn start(cx: &mut Ctx<'_>, _rng: &mut Rng) -> Option<Self> {
        let center = art::under(cx)?;
        if let Some(sparks) = super::effects::sparks() {
            effects::dust(
                cx.host,
                cx.level,
                lift(center, 0.2),
                [0.4; 3],
                0.0,
                1,
                super::effects::VOID,
                1.0,
            );
            let _ = sparks;
        }
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.ender_dragon.flap",
            center,
            3.0,
            0.7,
        );
        Some(Self {
            tick: 0,
            settings: Settings::load(),
            center,
            hit: HashSet::new(),
            struck: false,
        })
    }
}

impl Attack for WingGale {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let t = self.tick;
        self.tick += 1;
        let charge = self.settings.charge;
        let armed = t >= charge - LOCK;
        if t % 2 == 0 {
            art::mark_disc(cx, self.center, self.settings.radius, armed, t);
        }
        // Wind gathering in the ring, drawn inward.
        if t < charge {
            let p = t as f64 / charge.max(1) as f64;
            let ring = fx::ring(
                lift(self.center, 0.2),
                self.settings.radius * (1.0 - 0.5 * p),
                14,
                -t as f64 * 0.15,
            );
            if let Some(sparks) = super::effects::sparks() {
                effects::dense(cx.host, cx.level, sparks.dragon_breath, &ring, 2, 0.15);
            }
        }
        if !self.struck && t >= charge {
            self.struck = true;
            art::push(
                cx,
                lift(self.center, 0.5),
                self.settings.radius as f32,
                self.settings.knockback,
            );
            art::disc(
                cx,
                self.center,
                self.settings.radius,
                5.0,
                KIND,
                self.settings.damage,
                self.settings.damage,
                &mut self.hit,
            );
            if let Some(sparks) = super::effects::sparks() {
                effects::burst(
                    cx.host,
                    cx.level,
                    sparks.dragon_breath,
                    lift(self.center, 1.0),
                    [self.settings.radius * 0.5, 1.0, self.settings.radius * 0.5],
                    0.2,
                    140,
                );
                effects::dense(
                    cx.host,
                    cx.level,
                    sparks.end_rod,
                    &fx::ring(
                        lift(self.center, 0.15),
                        self.settings.radius,
                        24,
                        0.0,
                    ),
                    2,
                    0.15,
                );
            }
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.ender_dragon.flap",
                self.center,
                6.0,
                0.6,
            );
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:item.goat_horn.sound.2",
                self.center,
                1.2,
                0.7,
            );
        }
        if t >= charge + AFTER {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, _host: &mut dyn mod_api::ServerHost) {
        // It summons nothing.
    }
}
