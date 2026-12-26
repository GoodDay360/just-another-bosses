//! Downwash: the dragon beats its wings and the End's air comes down in a ring around it.
//!
//! The band drawn under it (between `inner` and `radius`) is exactly the blast: the centre under
//! the dragon is a safe pocket, and the band turns pale when the beat is committed. A ring of
//! feathers rides the gathering wind and is thrown out with the beat, so the beat is visible as
//! well as heard. Physical: armor helps, a raised shield facing the dragon stops it. The push
//! throws players out of the band and then to the ground.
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
/// The feathers that ride the wind around the dragon.
const FEATHERS: usize = 10;
const FEATHER_ITEM: &str = "minecraft:feather";
const FEATHER_SCALE: f32 = 2.0;
const FEATHER_GLOW: i32 = 0xCFE4FF;
const KIND: damage::Kind = damage::Kind::Physical;

pub const CONFIG: &str = "\
[downwash]
# How likely it is picked against its other attacks (their weights add up; 0 turns it off).
weight = 1.0
# Seconds of wind-up: the ring under it and the gusts gathering.
charge_seconds = 1.2
# The band of the beat (inner..radius hurts; the centre under the dragon is safe), its damage,
# and its push.
inner = 4.0
radius = 12.0
damage = 14.0
knockback = 1.5
";

struct Settings {
    charge: i32,
    inner: f64,
    radius: f64,
    damage: f32,
    knockback: f32,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(super::NAME);
        let key = |name: &str| format!("downwash.{name}");
        Self {
            charge: (values.ranged(&key("charge_seconds"), 1.2, 0.0, 30.0) * 20.0) as i32,
            inner: values.ranged(&key("inner"), 4.0, 0.0, 20.0),
            radius: values.ranged(&key("radius"), 12.0, 2.0, 40.0),
            damage: values.ranged(&key("damage"), 14.0, 0.0, 1000.0) as f32,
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
    feathers: Vec<u32>,
}

impl WingGale {
    /// Starts under the dragon, wherever it is flying; None over the void (no ground).
    pub fn start(cx: &mut Ctx<'_>, _rng: &mut Rng) -> Option<Self> {
        let center = art::under(cx)?;
        let settings = Settings::load();
        let mut feathers = Vec::with_capacity(FEATHERS);
        for i in 0..FEATHERS {
            let a = i as f64 / FEATHERS as f64 * std::f64::consts::TAU;
            let at = [
                center[0] + settings.radius * 0.55 * a.cos(),
                center[1] + 0.8,
                center[2] + settings.radius * 0.55 * a.sin(),
            ];
            feathers.extend(art::display(cx, FEATHER_ITEM, FEATHER_SCALE, FEATHER_GLOW, at, 2));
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
            settings,
            center,
            hit: HashSet::new(),
            struck: false,
            feathers,
        })
    }

    /// Where feather `i` rides at tick `t`: circling inward while the wind gathers, thrown out
    /// past the ring on the beat.
    fn feather_at(&self, i: usize, t: i32) -> ([f64; 3], f32) {
        let charge = self.settings.charge.max(1);
        let n = self.feathers.len().max(1);
        let a = i as f64 / n as f64 * std::f64::consts::TAU + t as f64 * 0.12;
        let after = ((t - charge).max(0) as f64 / AFTER as f64).clamp(0.0, 1.0);
        let radius = if t < charge {
            let p = t as f64 / charge as f64;
            self.settings.radius * (1.0 - 0.45 * p)
        } else {
            self.settings.radius * (0.55 + 0.75 * after)
        };
        let height = 0.8 + 1.5 * after + 0.35 * (t as f64 * 0.25 + i as f64).sin();
        (
            [
                self.center[0] + radius * a.cos(),
                self.center[1] + height,
                self.center[2] + radius * a.sin(),
            ],
            (t * 15 + i as i32 * 37) as f32,
        )
    }
}

impl Attack for WingGale {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let t = self.tick;
        self.tick += 1;
        let charge = self.settings.charge;
        let armed = t >= charge - LOCK;
        if t % 2 == 0 {
            art::mark_band(
                cx,
                self.center,
                self.settings.inner,
                self.settings.radius,
                armed,
                t,
            );
        }
        for i in 0..self.feathers.len() {
            let (at, yaw) = self.feather_at(i, t);
            let id = self.feathers[i];
            art::place(cx, id, at, yaw, 0.0);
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
            art::band(
                cx,
                self.center,
                self.settings.inner,
                self.settings.radius,
                5.0,
                KIND,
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
                "minecraft:entity.breeze.wind_burst",
                self.center,
                2.4,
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
            for id in self.feathers.drain(..) {
                fx::discard_helper(cx.host, id);
            }
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, host: &mut dyn mod_api::ServerHost) {
        for id in self.feathers.drain(..) {
            fx::discard_helper(host, id);
        }
    }
}
