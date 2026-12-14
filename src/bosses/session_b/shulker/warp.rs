//! Shell Warp: the shell closes, the shulker is gone, and it opens again beside its mark. A
//! utility move: it resets the range without a hit.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::config;
use crate::common::cue::{self, Cue, Playing};
use crate::common::fx;
use crate::common::rng::Rng;

use super::NAME;

const CUE: Cue = &[
    cue::layer(0, "entity.shulker.close", 0.6, 2.0),
    cue::layer(0, "entity.shulker.teleport", 0.9, 2.0),
    cue::layer(5, "entity.shulker.open", 0.6, 2.0),
];

pub struct Warp {
    to: [f64; 3],
    left: i32,
    stepped: bool,
    cue: Playing,
}

impl Warp {
    pub fn start(cx: &mut Ctx<'_>, _rng: &mut Rng, target: u32) -> Option<Self> {
        let values = config::current(NAME);
        let distance = values.ranged("shell_warp.distance", 7.0, 2.0, 24.0);
        let left = ((values.ranged("shell_warp.seconds", 0.4, 0.05, 5.0) * 20.0).round() as i32)
            .max(1);
        let from = cx.position()?;
        let aim = cx.aim_at(Some(target), 44.0)?;
        let dx = from[0] - aim[0];
        let dz = from[2] - aim[2];
        let len = (dx * dx + dz * dz).sqrt();
        if len < 0.5 {
            return None;
        }
        let to = [
            aim[0] + dx / len * distance,
            aim[1] + 2.0,
            aim[2] + dz / len * distance,
        ];
        if let Some(eyes) = cx.eyes() {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.shulker.close",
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

impl Attack for Warp {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        if !self.stepped {
            self.stepped = true;
            if let (Some(from), Some(particles)) = (cx.position(), fx::particles()) {
                fx::burst(
                    cx.host,
                    cx.level,
                    particles.reverse_portal,
                    from,
                    [1.0; 3],
                    0.1,
                    40,
                );
            }
            cx.entity.teleport_to(cx.host, self.to, None);
            if let (Some(at), Some(particles)) = (cx.position(), fx::particles()) {
                fx::burst(
                    cx.host,
                    cx.level,
                    particles.reverse_portal,
                    at,
                    [1.0; 3],
                    0.1,
                    40,
                );
                fx::sound(
                    cx.host,
                    cx.level,
                    "minecraft:entity.shulker.teleport",
                    at,
                    2.5,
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
