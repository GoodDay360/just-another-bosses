//! The end of the fight: after the last blow the dragon comes apart in light, and the island
//! answers one last time.
//!
//! This is only what plays over vanilla's own death: the beams, the experience, the exit portal
//! and the egg are the game's and are never touched. Nothing here is summoned, so there is
//! nothing to clean up but particles: light rises from the fountain, a ring widens across the
//! island, and the last of the End's pale colour drains out of the sky.
use crate::common::boss::Ctx;
use crate::common::fx;

use super::art;
use super::effects;

/// The fountain, at the island's centre.
const PIVOT: [f64; 3] = [0.0, 65.0, 0.0];
const LENGTH: i32 = 170;
const LAST_MOMENT: i32 = 120;

pub struct Finale {
    tick: i32,
    pivot: [f64; 3],
    spoke: bool,
}

impl Finale {
    pub fn start(cx: &mut Ctx<'_>) -> Self {
        let pivot = art::ground(cx, PIVOT);
        if let Some(sparks) = effects::sparks() {
            effects::burst(
                cx.host,
                cx.level,
                sparks.end_rod,
                pivot,
                [3.0; 3],
                0.2,
                80,
            );
            effects::burst(
                cx.host,
                cx.level,
                sparks.portal,
                pivot,
                [2.0; 3],
                0.4,
                60,
            );
        }
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.ender_dragon.death",
            pivot,
            8.0,
            0.8,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:item.goat_horn.sound.7",
            pivot,
            8.0,
            0.5,
        );
        Self {
            tick: 0,
            pivot,
            spoke: false,
        }
    }

    /// Whether it still has something to play; false once the last light is gone.
    pub fn tick(&mut self, cx: &mut Ctx<'_>) -> bool {
        let t = self.tick;
        self.tick += 1;
        let Some(sparks) = effects::sparks() else {
            return t < LENGTH;
        };
        if t % 2 == 0 {
            // Light rising from the fountain: the door, briefly open.
            let rise = (t as f64 / LAST_MOMENT as f64).min(1.0);
            let height = 4.0 + 26.0 * rise;
            let a = t as f64 * 0.14;
            for k in 0..3 {
                let angle = a + k as f64 * std::f64::consts::TAU / 3.0;
                let at = [
                    self.pivot[0] + 2.4 * angle.cos(),
                    self.pivot[1] + height * (0.3 + 0.7 * rise),
                    self.pivot[2] + 2.4 * angle.sin(),
                ];
                effects::burst(cx.host, cx.level, sparks.end_rod, at, [0.1; 3], 0.02, 2);
            }
            // The island's ring, widening as the light goes.
            let radius = 2.0 + 34.0 * rise;
            let ring = fx::ring(
                [self.pivot[0], self.pivot[1] + 0.2, self.pivot[2]],
                radius,
                48,
                a * 0.3,
            );
            effects::dense(cx.host, cx.level, sparks.dragon_breath, &ring, 2, 0.2);
        }
        if t % 30 == 0 && t < LAST_MOMENT {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:block.beacon.deactivate",
                self.pivot,
                6.0,
                1.2,
            );
        }
        if t >= LAST_MOMENT && !self.spoke {
            self.spoke = true;
            let ring = fx::ring(
                [self.pivot[0], self.pivot[1] + 0.3, self.pivot[2]],
                42.0,
                80,
                0.0,
            );
            effects::dense(cx.host, cx.level, sparks.end_rod, &ring, 2, 0.2);
            effects::burst(
                cx.host,
                cx.level,
                sparks.explosion,
                [self.pivot[0], self.pivot[1] + 2.0, self.pivot[2]],
                [1.0; 3],
                0.0,
                30,
            );
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.lightning_bolt.thunder",
                self.pivot,
                8.0,
                0.6,
            );
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:block.respawn_anchor.deplete",
                self.pivot,
                6.0,
                0.8,
            );
        }
        t < LENGTH
    }
}
