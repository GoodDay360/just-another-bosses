//! Smoke Step: the Raid Captain vanishes in powder and reappears behind its mark, crossbow
//! already coming up. A utility move, no damage: it resets the range and the rhythm.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::config;
use crate::common::cue::{self, Cue, Playing};
use crate::common::fx;
use crate::common::rng::Rng;

use super::NAME;

const CUE: Cue = &[
    cue::layer(0, "block.fire.extinguish", 0.7, 2.0),
    cue::layer(0, "entity.enderman.teleport", 0.6, 1.5),
    cue::layer(4, "item.crossbow.loading_end", 1.0, 2.0),
];

/// How far it steps back, and how long the puff lingers.
const DISTANCE_DEFAULT: f64 = 10.0;
const TICKS_DEFAULT: f64 = 0.5;

pub struct Smoke {
    to: [f64; 3],
    left: i32,
    stepped: bool,
    cue: Playing,
}

impl Smoke {
    pub fn start(cx: &mut Ctx<'_>, _rng: &mut Rng, target: u32) -> Option<Self> {
        let values = config::current(NAME);
        let distance = values.ranged("smoke_step.distance", DISTANCE_DEFAULT, 2.0, 30.0);
        let left = ((values.ranged("smoke_step.seconds", TICKS_DEFAULT, 0.05, 5.0) * 20.0).round()
            as i32)
            .max(1);
        let from = cx.position()?;
        let aim = cx.aim_at(Some(target), 40.0)?;
        let dx = from[0] - aim[0];
        let dz = from[2] - aim[2];
        let len = (dx * dx + dz * dz).sqrt();
        if len < 0.5 {
            return None;
        }
        let spot = [
            from[0] + dx / len * distance,
            from[1],
            from[2] + dz / len * distance,
        ];
        let to = cx.ground_below(spot, 4.0, 14.0).unwrap_or(spot);
        if let Some(eyes) = cx.eyes() {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:block.fire.extinguish",
                eyes,
                2.0,
                0.7,
            );
        }
        Some(Self {
            to,
            left,
            stepped: false,
            cue: Playing::new(CUE),
        })
    }
}

impl Attack for Smoke {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        if self.left <= 0 {
            return Progress::Done;
        }
        if !self.stepped {
            self.stepped = true;
            // First tick: the puff at the old spot and the step to the new one.
            if let (Some(from), Some(particles)) = (cx.position(), fx::particles()) {
                fx::burst(cx.host, cx.level, particles.large_smoke, from, [1.0; 3], 0.1, 40);
                fx::burst(cx.host, cx.level, particles.smoke, from, [1.2; 3], 0.05, 30);
            }
            cx.entity.teleport_to(cx.host, self.to, None);
            if let (Some(at), Some(particles)) = (cx.position(), fx::particles()) {
                fx::burst(cx.host, cx.level, particles.large_smoke, at, [1.0; 3], 0.1, 40);
                fx::sound(
                    cx.host,
                    cx.level,
                    "minecraft:entity.enderman.teleport",
                    at,
                    2.0,
                    0.8,
                );
            }
        }
        self.left -= 1;
        if self.left <= 0 {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
