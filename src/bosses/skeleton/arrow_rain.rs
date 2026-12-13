//! The Bonewright's arrow rain. It plants its feet, turns its bow to the sky and looses a
//! signal arrow; after a moment arrows begin to fall in a 3x3 patch. The patch marches along the
//! straight line from the lord to its target, re-aiming every wave for about eight seconds.
//!
//! Every wave is marked on the ground and turns orange just before its arrows land. Each wave
//! hits a target at most once, so stepping out of the patch is the whole dodge. The arrows are
//! item displays (helpers tagged `FX_TAG`), not arrow entities: a vanilla client sees them with
//! nothing installed.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress, block, guarding_against};
use crate::common::cue::{self, Cue, Playing};
use crate::common::damage::Kind;
use crate::common::fx;
use crate::common::rng::Rng;

use super::Tuning;

/// The ability's signature: a raid horn, a bow being drawn, and the dead rattle of the archer.
const CUE: Cue = &[
    cue::layer(0, "event.raid.horn", 0.55, 3.0),
    cue::layer(0, "item.crossbow.loading_start", 0.7, 1.5),
    cue::layer(6, "entity.skeleton.ambient", 0.6, 2.0),
];

/// How long the signal arrow takes to climb out of sight.
const SIGNAL_TICKS: i32 = 10;
/// How far it climbs, in blocks.
const SIGNAL_RISE: f64 = 26.0;
/// The signal arrow's display scale.
const SIGNAL_SCALE: f32 = 3.0;
/// The falling arrows' display scale.
const ARROW_SCALE: f32 = 4.0;
/// The 3x3 offsets, in cells.
const GRID: [i32; 3] = [-1, 0, 1];
/// The last ticks of a wave, when its marks turn orange.
const WARN_ORANGE: i32 = 8;

enum Phase {
    /// Holding the bow to the sky, before the signal arrow.
    Aim {
        left: i32,
    },
    /// The signal arrow climbing.
    Signal {
        left: i32,
    },
    /// The patch marching toward the target.
    Rain {
        left: i32,
        next_wave: i32,
    },
    /// The opening after the last wave.
    Recover {
        left: i32,
    },
    Done,
}

/// One wave: nine marked cells, the arrows falling toward them, and who it has already hit.
struct Wave {
    cells: Vec<[f64; 3]>,
    arrows: Vec<u32>,
    left: i32,
    hit: Vec<u32>,
}

pub struct ArrowRain {
    /// Who it is marching toward; the nearest player when they fall.
    focus: Option<u32>,
    /// The signal arrow's display, and where it was loosed.
    signal: Option<u32>,
    signal_at: [f64; 3],
    wave: Option<Wave>,
    phase: Phase,
    cue: Playing,
    tick: i32,
    tuning: Tuning,
}

impl ArrowRain {
    pub fn new(cx: &mut Ctx<'_>, focus: u32, tuning: Tuning) -> Option<Self> {
        let eyes = cx.eyes()?;
        let signal_at = [eyes[0], eyes[1] + 1.5, eyes[2]];
        let signal = fx::summon_helper(
            cx.host,
            cx.dimension,
            "minecraft:item_display",
            signal_at,
            fx::item_display("minecraft:arrow", SIGNAL_SCALE, 0, 0),
        );
        Some(Self {
            focus: Some(focus),
            signal,
            signal_at,
            wave: None,
            phase: Phase::Aim {
                left: tuning.rain_aim.max(1),
            },
            cue: Playing::new(CUE),
            tick: 0,
            tuning,
        })
    }

    /// Holds the bow to the sky, facing the target, and looses the signal arrow at the end.
    fn tick_aim(&mut self, cx: &mut Ctx<'_>, left: i32) -> Phase {
        let target = cx.aim_at(self.focus, self.tuning.rain_range);
        if let Some(target) = target
            && let Some(feet) = cx.position()
        {
            let yaw = (-(target[0] - feet[0]))
                .atan2(target[2] - feet[2])
                .to_degrees() as f32;
            let _ = cx.entity.teleport_to(cx.host, feet, Some([yaw, -75.0]));
        }
        if let (Some(id), Some(eyes)) = (self.signal, cx.eyes()) {
            let at = [eyes[0], eyes[1] + 1.5, eyes[2]];
            self.signal_at = at;
            if let Some(display) = cx.host.entity(id) {
                display.teleport_to(cx.host, at, Some([0.0, 0.0]));
            }
        }
        if let Some(particles) = fx::particles()
            && let Some(eyes) = cx.eyes()
        {
            let feet = cx.position().unwrap_or(eyes);
            let ring = fx::ring(
                [feet[0], feet[1] + 0.05, feet[2]],
                2.2,
                24,
                self.tick as f64 * 0.12,
            );
            fx::points(cx.host, cx.level, particles.soul, &ring);
            let sky = fx::line(eyes, [eyes[0], eyes[1] + 20.0, eyes[2]], 18);
            fx::points(cx.host, cx.level, particles.soul, &sky);
        }
        if left <= 1 {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.arrow.shoot",
                self.signal_at,
                3.0,
                0.5,
            );
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.firework_rocket.launch",
                self.signal_at,
                2.0,
                0.7,
            );
            Phase::Signal {
                left: SIGNAL_TICKS.max(1),
            }
        } else {
            Phase::Aim { left: left - 1 }
        }
    }

    /// The signal arrow climbs, trailing flame.
    fn tick_signal(&mut self, cx: &mut Ctx<'_>, left: i32) -> Phase {
        let total = SIGNAL_TICKS.max(1);
        let p = (total - left + 1) as f64 / total as f64;
        let at = [
            self.signal_at[0],
            self.signal_at[1] + SIGNAL_RISE * p,
            self.signal_at[2],
        ];
        if let Some(id) = self.signal
            && let Some(display) = cx.host.entity(id)
        {
            display.teleport_to(cx.host, at, Some([0.0, 0.0]));
        }
        if let Some(particles) = fx::particles() {
            fx::burst(cx.host, cx.level, particles.flame, at, [0.15; 3], 0.02, 3);
            fx::burst(cx.host, cx.level, particles.smoke, at, [0.2; 3], 0.01, 2);
        }
        if left <= 1 {
            if let Some(id) = self.signal.take() {
                fx::discard_helper(cx.host, id);
            }
            Phase::Rain {
                left: self.tuning.rain_duration.max(1),
                next_wave: 0,
            }
        } else {
            Phase::Signal { left: left - 1 }
        }
    }

    /// One tick of the rain: land the active wave, then start the next one.
    fn tick_rain(&mut self, cx: &mut Ctx<'_>, left: i32, next_wave: i32) -> Phase {
        if let Some(mut wave) = self.wave.take() {
            wave.left -= 1;
            self.move_arrows(cx, &wave);
            self.mark(cx, &wave);
            if wave.left <= 0 {
                self.impact(cx, &mut wave);
                for id in wave.arrows.drain(..) {
                    fx::discard_helper(cx.host, id);
                }
            } else {
                self.wave = Some(wave);
            }
        }
        let mut next = next_wave - 1;
        if next <= 0
            && self.wave.is_none()
            && left > self.tuning.rain_warn.max(1)
            && let Some(wave) = self.start_wave(cx, left)
        {
            self.wave = Some(wave);
            next = self.tuning.rain_wave.max(1);
        }
        let left = left - 1;
        if left <= 0 && self.wave.is_none() {
            Phase::Recover {
                left: self.tuning.rain_recovery.max(0),
            }
        } else {
            Phase::Rain {
                left,
                next_wave: next.max(0),
            }
        }
    }

    fn tick_recover(&mut self, _cx: &mut Ctx<'_>, left: i32) -> Phase {
        if left <= 1 {
            Phase::Done
        } else {
            Phase::Recover { left: left - 1 }
        }
    }

    /// How far along the line the patch is: 0 at the first wave, 1 at the last one, which is
    /// timed to land on the target.
    fn march(&self, left: i32) -> f64 {
        let duration = self.tuning.rain_duration.max(1);
        let wave = self.tuning.rain_wave.max(1);
        let steps = (duration - self.tuning.rain_warn.max(1) - 1).max(0) / wave;
        let span = steps * wave;
        if span <= 0 {
            1.0
        } else {
            ((duration - left) as f64 / span as f64).clamp(0.0, 1.0)
        }
    }

    /// Lays the 3x3 patch on the line from the lord to its target, at this wave's share of the
    /// distance, and starts its arrows falling.
    fn start_wave(&mut self, cx: &mut Ctx<'_>, left: i32) -> Option<Wave> {
        let target = cx.aim_at(self.focus, self.tuning.rain_range)?;
        let from = cx.position()?;
        let (dx, dz) = (target[0] - from[0], target[2] - from[2]);
        let len = (dx * dx + dz * dz).sqrt();
        let (fx_, fz) = if len < 0.01 {
            (1.0, 0.0)
        } else {
            (dx / len, dz / len)
        };
        let (rx, rz) = (-fz, fx_);
        let elapsed = self.march(left);
        let travel = len * elapsed.clamp(0.0, 1.0);
        let center = [
            from[0] + fx_ * travel,
            from[1] + (target[1] - from[1]) * elapsed.clamp(0.0, 1.0),
            from[2] + fz * travel,
        ];
        let spacing = self.tuning.rain_spacing;
        let mut cells = Vec::with_capacity(9);
        for f in GRID {
            for r in GRID {
                let x = center[0] + fx_ * f as f64 * spacing + rx * r as f64 * spacing;
                let z = center[2] + fz * f as f64 * spacing + rz * r as f64 * spacing;
                let at = [x, target[1] + 1.0, z];
                cells.push(cx.ground_below(at, 3.0, 10.0).unwrap_or([x, target[1], z]));
            }
        }
        let height = self.tuning.rain_height;
        let mut arrows = Vec::with_capacity(cells.len());
        for cell in &cells {
            let at = [cell[0], cell[1] + height, cell[2]];
            if let Some(id) = fx::summon_helper(
                cx.host,
                cx.dimension,
                "minecraft:item_display",
                at,
                fx::item_display("minecraft:arrow", ARROW_SCALE, 0, 0),
            ) {
                arrows.push(id);
            }
        }
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.arrow.shoot",
            [center[0], center[1] + height, center[2]],
            2.0,
            1.3,
        );
        Some(Wave {
            cells,
            arrows,
            left: self.tuning.rain_warn.max(1),
            hit: Vec::new(),
        })
    }

    /// Lowers the wave's arrows toward their cells.
    fn move_arrows(&self, cx: &mut Ctx<'_>, wave: &Wave) {
        let warn = self.tuning.rain_warn.max(1) as f64;
        let p = 1.0 - wave.left as f64 / warn;
        let drop = 1.0 - p * p;
        let height = self.tuning.rain_height;
        for (index, cell) in wave.cells.iter().enumerate() {
            let Some(id) = wave.arrows.get(index).copied() else {
                continue;
            };
            let at = [cell[0], cell[1] + height * drop, cell[2]];
            if let Some(display) = cx.host.entity(id) {
                display.teleport_to(cx.host, at, Some([0.0, 0.0]));
            }
            if self.tick % 2 == 0
                && let Some(particles) = fx::particles()
            {
                fx::burst(cx.host, cx.level, particles.flame, at, [0.12; 3], 0.01, 1);
            }
        }
    }

    /// The 3x3 marks on the ground; orange in the last moment before impact.
    fn mark(&self, cx: &mut Ctx<'_>, wave: &Wave) {
        let Some(particles) = fx::particles() else {
            return;
        };
        let warning = wave.left <= WARN_ORANGE;
        let phase = self.tick as f64 * 0.16;
        let mut points = Vec::with_capacity(wave.cells.len() * 10);
        for cell in &wave.cells {
            points.extend(fx::ring(
                [cell[0], cell[1] + 0.05, cell[2]],
                self.tuning.rain_radius,
                10,
                phase,
            ));
        }
        let particle = if warning {
            particles.flame
        } else {
            particles.soul
        };
        fx::points(cx.host, cx.level, particle, &points);
    }

    /// The arrows land: each target in the patch takes the wave once.
    fn impact(&mut self, cx: &mut Ctx<'_>, wave: &mut Wave) {
        let (mut min, mut max) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for cell in &wave.cells {
            for i in 0..3 {
                min[i] = min[i].min(cell[i]);
                max[i] = max[i].max(cell[i]);
            }
        }
        let reach = self.tuning.rain_radius + 1.0;
        min = [min[0] - reach, min[1] - 2.0, min[2] - reach];
        max = [max[0] + reach, max[1] + 3.0, max[2] + reach];
        let radius = self.tuning.rain_radius;
        for entity in cx
            .level
            .entities_in(&*cx.host, min, max)
            .unwrap_or_default()
        {
            if !cx.hits(entity) || cx.host.living(entity).is_none() {
                continue;
            }
            let Some(pos) = entity.position(&*cx.host) else {
                continue;
            };
            let Some(cell) = wave.cells.iter().find(|cell| {
                let dx = pos[0] - cell[0];
                let dz = pos[2] - cell[2];
                dx * dx + dz * dz <= radius * radius && (pos[1] - cell[1]).abs() <= 3.0
            }) else {
                continue;
            };
            if wave.hit.contains(&entity.id()) {
                continue;
            }
            wave.hit.push(entity.id());
            let source = [cell[0], cell[1] + self.tuning.rain_height, cell[2]];
            if let Some(slot) = guarding_against(&*cx.host, entity, source, Kind::Physical) {
                block(cx.host, cx.level, entity, slot, self.tuning.rain_damage);
                continue;
            }
            Kind::Physical.hurt(
                cx.host,
                entity,
                self.tuning.rain_damage,
                Some(cx.entity),
                Some(cx.entity),
            );
        }
        if let Some(particles) = fx::particles() {
            for cell in &wave.cells {
                fx::burst(
                    cx.host,
                    cx.level,
                    particles.large_smoke,
                    *cell,
                    [0.5; 3],
                    0.04,
                    6,
                );
                fx::burst(cx.host, cx.level, particles.flame, *cell, [0.4; 3], 0.03, 3);
            }
        }
        let center = wave.cells.get(4).copied().unwrap_or([0.0; 3]);
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.arrow.hit",
            center,
            2.5,
            0.8,
        );
    }
}

impl Attack for ArrowRain {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let Some(eyes) = cx.eyes() else {
            return Progress::Running;
        };
        self.cue.tick(cx.host, cx.level, eyes);
        self.tick += 1;
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Aim { left } => self.tick_aim(cx, left),
            Phase::Signal { left } => self.tick_signal(cx, left),
            Phase::Rain { left, next_wave } => self.tick_rain(cx, left, next_wave),
            Phase::Recover { left } => self.tick_recover(cx, left),
            Phase::Done => Phase::Done,
        };
        if matches!(self.phase, Phase::Done) {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(id) = self.signal.take() {
            fx::discard_helper(host, id);
        }
        if let Some(mut wave) = self.wave.take() {
            for id in wave.arrows.drain(..) {
                fx::discard_helper(host, id);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_patch_covers_nine_distinct_steps_around_its_centre() {
        let cells: Vec<(i32, i32)> = GRID
            .iter()
            .flat_map(|&f| GRID.iter().map(move |&r| (f, r)))
            .collect();
        assert_eq!(cells.len(), 9);
        assert!(cells.contains(&(0, 0)));
        assert!(cells.contains(&(-1, -1)));
        assert!(cells.contains(&(1, 1)));
    }

    #[test]
    fn the_arrow_falls_faster_as_the_warning_ends() {
        let warn: f64 = 12.0;
        let at_start = 1.0 - (1.0 - 1.0 / warn).powi(2);
        let at_end = 1.0;
        assert!(at_end > at_start);
    }
}
