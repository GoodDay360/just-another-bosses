//! The Resonant Wave: a sonic pulse out from the Warden in every direction. The charge draws
//! its reach on the ground (red for the last moment); then the edge bursts outward. The edge is
//! the danger: jump over it, get outside, or raise a shield toward the Warden. Soul damage, so
//! it ignores armor but Protection helps; a raised shield still blocks the hit. It pays for
//! the wave with its own health (`common::souls::spend`).
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress, block, guarding_against, lift};
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::fx;
use crate::common::rng::Rng;
use crate::common::souls;

use super::NAME;

/// The `[sonic_wave]` defaults.
pub const CONFIG: &str = "\
# The charge, in seconds: the reach ring is drawn, red for the last moment.
charge_seconds = 1.5
# The wave's reach, in blocks.
radius = 16.0
# How fast the edge travels, in blocks per tick.
speed = 0.9
# The edge's half-width: inside this band around the edge, a target is hit.
band = 0.7
# How high above the Warden's feet the edge still hits: a jump clears it.
height = 1.2
# Soul damage to each target the edge passes.
damage = 8.0
# Share of its maximum health it spends on each wave, in its own souls. This is a real cost:
# nothing heals it back.
health_cost_percent = 0.75
";

/// Ticks before the burst the charge ring turns from sculk to flame.
const LOCK: i32 = 10;
/// Heights above the ground the wave's wall is drawn at.
const WALL: [f64; 3] = [0.2, 0.7, 1.2];

#[derive(Clone, Copy)]
struct Settings {
    charge: i32,
    radius: f64,
    speed: f64,
    band: f64,
    height: f64,
    damage: f32,
    cost: f64,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(NAME);
        let seconds = |name: &str, default: f64| {
            (values.ranged(&format!("sonic_wave.{name}"), default, 0.0, 600.0) * 20.0).round()
                as i32
        };
        Self {
            charge: seconds("charge_seconds", 1.5).max(1),
            radius: values.ranged("sonic_wave.radius", 16.0, 1.0, 64.0),
            speed: values.ranged("sonic_wave.speed", 0.9, 0.05, 10.0),
            band: values.ranged("sonic_wave.band", 0.7, 0.0, 8.0),
            height: values.ranged("sonic_wave.height", 1.2, 0.0, 8.0),
            damage: values.ranged("sonic_wave.damage", 8.0, 0.0, 100.0) as f32,
            cost: values.ranged("sonic_wave.health_cost_percent", 0.75, 0.0, 50.0),
        }
    }
}

pub struct SonicWave {
    settings: Settings,
    /// Where the Warden stood when it began: the wave's centre.
    at: [f64; 3],
    tick: i32,
    /// Players the edge has already passed (each is hit once).
    hit: Vec<u32>,
}

impl SonicWave {
    /// Starts if it can pay for the wave; None when it is too low on health to.
    pub fn start(cx: &mut Ctx<'_>) -> Option<Self> {
        let settings = Settings::load();
        let at = cx.position()?;
        // A real cost, not a loan: nothing refunds it.
        let (chest, _) = souls::spend(cx, settings.cost)?;
        if let (Some(particles), Some(at)) = (fx::particles(), cx.eyes()) {
            fx::burst(
                cx.host,
                cx.level,
                particles.soul_fire_flame,
                chest,
                [1.2, 0.8, 1.2],
                0.08,
                30,
            );
            fx::burst(cx.host, cx.level, particles.soul, at, [0.8; 3], 0.05, 20);
        }
        Some(Self {
            settings,
            at,
            tick: 0,
            hit: Vec::new(),
        })
    }

    /// The charge: a ring at the wave's reach, closing in; red for the last moment.
    fn charge(&mut self, cx: &mut Ctx<'_>) -> Progress {
        let (Some(particles), Some(eyes)) = (fx::particles(), cx.eyes()) else {
            return Progress::Done;
        };
        let at = self.at;
        let t = self.tick;
        if t == 0 {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.warden.sonic_charge",
                eyes,
                3.0,
                0.7,
            );
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.warden.heartbeat",
                eyes,
                2.0,
                0.6,
            );
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:block.sculk_shrieker.shriek",
                eyes,
                2.0,
                0.8,
            );
        }
        let locked = t + LOCK >= self.settings.charge;
        let ring = fx::ring(lift(at, 0.1), self.settings.radius, 64, t as f64 * 0.03);
        fx::points(
            cx.host,
            cx.level,
            if locked {
                particles.flame
            } else {
                particles.sculk_soul
            },
            &ring,
        );
        // The souls drawn inward, the ring closing on the Warden.
        let left = 1.0 - t as f64 / self.settings.charge as f64;
        let inner = self.settings.radius * left;
        if inner > 0.6 {
            let low = fx::ring(lift(at, 0.4), inner, 40, -t as f64 * 0.12);
            fx::points(cx.host, cx.level, particles.soul_fire_flame, &low);
        }
        if locked && t + LOCK == self.settings.charge {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.warden.roar",
                eyes,
                2.5,
                0.6,
            );
        }
        self.tick += 1;
        if self.tick >= self.settings.charge {
            self.release(cx, eyes);
        }
        Progress::Running
    }

    /// The burst: its cue, then the edge that follows.
    fn release(&mut self, cx: &mut Ctx<'_>, eyes: [f64; 3]) {
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.warden.sonic_boom",
            eyes,
            4.0,
            0.6,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.warden.roar",
            eyes,
            3.0,
            0.7,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:block.deepslate.break",
            eyes,
            2.0,
            0.5,
        );
        if let Some(particles) = fx::particles() {
            fx::burst(
                cx.host,
                cx.level,
                particles.sonic_boom,
                eyes,
                [0.8; 3],
                0.05,
                24,
            );
            fx::burst(
                cx.host,
                cx.level,
                particles.sculk_soul,
                eyes,
                [1.0; 3],
                0.05,
                24,
            );
        }
    }

    /// The edge at its current radius: its wall of sound, and who it passes.
    fn edge(&mut self, cx: &mut Ctx<'_>) -> Progress {
        let Some(particles) = fx::particles() else {
            return Progress::Done;
        };
        let at = self.at;
        let step = self.tick - self.settings.charge;
        let radius = step as f64 * self.settings.speed;
        if radius > self.settings.radius {
            return Progress::Done;
        }
        if step > 0 {
            let n = ((radius * 6.0) as usize).clamp(16, 160);
            for height in WALL {
                let ring = fx::ring(lift(at, height), radius, n, step as f64 * 0.15);
                fx::points(
                    cx.host,
                    cx.level,
                    if height < 0.5 {
                        particles.sculk_soul
                    } else {
                        particles.soul
                    },
                    &ring,
                );
            }
            let edge = fx::ring(
                lift(at, 0.6),
                radius,
                ((radius * 4.0) as usize).clamp(12, 96),
                0.0,
            );
            fx::points(cx.host, cx.level, particles.sonic_boom, &edge);
        }
        for entity in cx.victims(self.settings.radius + self.settings.band) {
            let id = entity.id();
            if self.hit.contains(&id) {
                continue;
            }
            let Some(pos) = entity.position(&*cx.host) else {
                continue;
            };
            if (horizontal(at, pos) - radius).abs() > self.settings.band
                || pos[1] > at[1] + self.settings.height
                || pos[1] < at[1] - 1.0
            {
                continue;
            }
            // A player in the edge's band on the ground. Jumping clears the height.
            // A shield raised toward the Warden holds: steel catches the wave.
            if let Some(slot) = guarding_against(&*cx.host, entity, at, Kind::Physical) {
                block(cx.host, cx.level, entity, slot, self.settings.damage);
                self.hit.push(id);
                continue;
            }
            if Kind::Soul.hurt(cx.host, entity, self.settings.damage, None, Some(cx.entity)) {
                self.hit.push(id);
                fx::burst(
                    cx.host,
                    cx.level,
                    particles.sonic_boom,
                    pos,
                    [0.4; 3],
                    0.05,
                    8,
                );
                fx::burst(
                    cx.host,
                    cx.level,
                    particles.sculk_soul,
                    pos,
                    [0.5; 3],
                    0.05,
                    10,
                );
                fx::sound(
                    cx.host,
                    cx.level,
                    "minecraft:entity.warden.sonic_boom",
                    pos,
                    1.2,
                    0.9,
                );
            }
        }
        self.tick += 1;
        Progress::Running
    }
}

impl Attack for SonicWave {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        if self.tick < self.settings.charge {
            self.charge(cx)
        } else {
            self.edge(cx)
        }
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}

/// Ground distance between two positions.
fn horizontal(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}
