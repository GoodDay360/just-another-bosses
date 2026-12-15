//! Vanish: the hex steps out of reach in a puff of brew-smoke, then the next throw comes from
//! somewhere else. A utility move, no damage: it resets the range and the rhythm.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::config;
use crate::common::cue::{self, Cue, Playing};
use crate::common::fx;
use crate::common::rng::Rng;

use super::NAME;

const CUE: Cue = &[
    cue::layer(0, "entity.witch.ambient", 0.9, 2.0),
    cue::layer(0, "entity.enderman.teleport", 0.7, 1.5),
    cue::layer(4, "entity.witch.throw", 0.6, 1.5),
];

const DISTANCE_DEFAULT: f64 = 8.0;
const TICKS_DEFAULT: f64 = 0.4;

pub struct Vanish {
    to: [f64; 3],
    left: i32,
    stepped: bool,
    cue: Playing,
}

impl Vanish {
    pub fn start(cx: &mut Ctx<'_>, _rng: &mut Rng, target: u32) -> Option<Self> {
        let values = config::current(NAME);
        let distance = values.ranged("vanish.distance", DISTANCE_DEFAULT, 2.0, 30.0);
        let left = ((values.ranged("vanish.seconds", TICKS_DEFAULT, 0.05, 5.0) * 20.0).round()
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
                "minecraft:entity.witch.ambient",
                eyes,
                2.0,
                0.8,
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

impl Attack for Vanish {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        if self.left <= 0 {
            return Progress::Done;
        }
        if !self.stepped {
            self.stepped = true;
            if let (Some(from), Some(particles)) = (cx.position(), fx::particles()) {
                fx::burst(cx.host, cx.level, particles.large_smoke, from, [1.0; 3], 0.1, 40);
                fx::burst(cx.host, cx.level, particles.reverse_portal, from, [0.8; 3], 0.05, 30);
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
