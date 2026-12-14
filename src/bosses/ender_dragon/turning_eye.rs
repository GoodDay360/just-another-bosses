//! Turning Eye: the dragon holds the island's centre and a beam of the End's light turns slowly
//! around it, sweeping everything at ground level.
//!
//! The beam's line is drawn along the ground and is exactly what hurts; its start is telegraphed
//! for two seconds, then it sweeps one full turn. Each player is hit at most once per sweep:
//! step out of the line's way and it passes. Soul damage. The pivot is the fountain.
use std::collections::HashSet;

use crate::common::boss::{Attack, Ctx, Progress, lift};
use crate::common::config;
use crate::common::damage;
use crate::common::fx;
use crate::common::rng::Rng;

use super::art;
use super::effects;

const HALF_WIDTH: f64 = 1.5;
const RADIUS: f64 = 55.0;
const AFTER: i32 = 12;
const KIND: damage::Kind = damage::Kind::Soul;
/// The fountain, at the island's centre.
const PIVOT: [f64; 3] = [0.0, 65.0, 0.0];
/// The great eye of the End that floats over the fountain and leads the beam.
const EYE_ITEM: &str = "minecraft:ender_eye";
const EYE_SCALE: f32 = 4.5;
const EYE_GLOW: i32 = 0xFFF1D0;
const EYE_HEIGHT: f64 = 8.0;

pub const CONFIG: &str = "\
[turning_eye]
# How likely it is picked against its other attacks (their weights add up; 0 turns it off).
weight = 1.0
# Seconds the beam's starting line is telegraphed.
charge_seconds = 2.0
# Seconds the beam takes to sweep (one full turn).
sweep_seconds = 3.0
# Damage to anything the beam passes through.
damage = 12.0
";

struct Settings {
    charge: i32,
    sweep: i32,
    damage: f32,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(super::NAME);
        let key = |name: &str| format!("turning_eye.{name}");
        Self {
            charge: (values.ranged(&key("charge_seconds"), 2.0, 0.0, 30.0) * 20.0) as i32,
            sweep: (values.ranged(&key("sweep_seconds"), 3.0, 0.5, 30.0) * 20.0) as i32,
            damage: values.ranged(&key("damage"), 12.0, 0.0, 1000.0) as f32,
        }
    }
}

pub struct TurningEye {
    tick: i32,
    settings: Settings,
    pivot: [f64; 3],
    start_angle: f64,
    eye: Option<u32>,
    hit: HashSet<u32>,
    fired: bool,
}

impl TurningEye {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>) -> Option<Self> {
        let pivot = art::ground(cx, PIVOT);
        let start_angle = cx
            .aim_at(focus, super::REACH)
            .map(|aim| (aim[2] - pivot[2]).atan2(aim[0] - pivot[0]))
            .unwrap_or_else(|| rng.range(0.0, std::f64::consts::TAU));
        if let Some(sparks) = super::effects::sparks() {
            effects::burst(
                cx.host,
                cx.level,
                sparks.end_rod,
                lift(pivot, 0.5),
                [0.8; 3],
                0.1,
                30,
            );
        }
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:block.beacon.activate",
            pivot,
            3.0,
            0.7,
        );
        let eye = art::display(
            cx,
            EYE_ITEM,
            EYE_SCALE,
            EYE_GLOW,
            [
                pivot[0] + 2.0 * start_angle.cos(),
                pivot[1] + EYE_HEIGHT,
                pivot[2] + 2.0 * start_angle.sin(),
            ],
            2,
        );
        Some(Self {
            tick: 0,
            settings: Settings::load(),
            pivot,
            start_angle,
            eye,
            hit: HashSet::new(),
            fired: false,
        })
    }

    fn at_angle(&self, angle: f64) -> [f64; 3] {
        [
            self.pivot[0] + RADIUS * angle.cos(),
            self.pivot[1],
            self.pivot[2] + RADIUS * angle.sin(),
        ]
    }
}

impl Attack for TurningEye {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let t = self.tick;
        self.tick += 1;
        let charge = self.settings.charge;
        let sweeping = t >= charge;
        let angle = if sweeping {
            let p = ((t - charge) as f64 / self.settings.sweep as f64).clamp(0.0, 1.0);
            self.start_angle + p * std::f64::consts::TAU
        } else {
            self.start_angle
        };
        let end = self.at_angle(angle);
        let start = [self.pivot[0], self.pivot[1], self.pivot[2]];
        // The great eye rides the beam's line above the fountain, turning as the sweep runs.
        if let Some(id) = self.eye {
            let radius = if sweeping { 3.0 } else { 2.0 };
            let at = [
                self.pivot[0] + radius * angle.cos(),
                self.pivot[1] + EYE_HEIGHT + 0.4 * (t as f64 * 0.18).sin(),
                self.pivot[2] + radius * angle.sin(),
            ];
            let yaw = angle.to_degrees() as f32 + (t * 5 % 360) as f32;
            art::place(cx, id, at, yaw, 0.0);
        }
        // The waiting line is violet; the live beam is pale light.
        if t % 2 == 0 || sweeping {
            if sweeping {
                if let Some(sparks) = super::effects::sparks() {
                    effects::dense(
                        cx.host,
                        cx.level,
                        sparks.end_rod,
                        &fx::line(lift(start, 1.0), lift(end, 1.0), 20),
                        2,
                        0.12,
                    );
                }
            } else {
                art::mark_lane(cx, lift(start, 0.1), lift(end, 0.1), HALF_WIDTH, false, t);
            }
        }
        if !sweeping {
            if let Some(sparks) = super::effects::sparks() {
                let ring = fx::ring(lift(self.pivot, 0.1), 3.0, 12, t as f64 * 0.2);
                effects::dense(cx.host, cx.level, sparks.dragon_breath, &ring, 2, 0.15);
            }
        }
        if sweeping {
            if !self.fired {
                self.fired = true;
                fx::sound(
                    cx.host,
                    cx.level,
                    "minecraft:entity.ender_dragon.growl",
                    self.pivot,
                    5.0,
                    0.6,
                );
            }
            art::line(
                cx,
                start,
                end,
                HALF_WIDTH,
                KIND,
                self.settings.damage,
                &mut self.hit,
            );
        }
        if t >= charge + self.settings.sweep + AFTER {
            if let Some(id) = self.eye.take() {
                fx::discard_helper(cx.host, id);
            }
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, host: &mut dyn mod_api::ServerHost) {
        if let Some(id) = self.eye.take() {
            fx::discard_helper(host, id);
        }
    }
}
