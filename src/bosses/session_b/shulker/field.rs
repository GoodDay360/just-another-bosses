//! Levitation Field: a purple ring on the ground; when it closes, everything inside is lifted
//! and its soul is torn at. Soul damage, so armor does not help; get out of the ring.
use mod_api::{ActiveEffect, ServerHost};

use crate::common::boss::{Attack, Ctx, Progress, lift};
use crate::common::config;
use crate::common::cue::{self, Cue, Playing};
use crate::common::damage::Kind;
use crate::common::fx;
use crate::common::rng::Rng;

use super::NAME;

const CUE: Cue = &[
    cue::layer(0, "entity.shulker.open", 0.5, 2.5),
    cue::layer(0, "block.end_portal.spawn", 0.6, 2.0),
    cue::layer(6, "entity.shulker_bullet.hit", 0.6, 1.5),
];

struct Settings {
    wind_up: i32,
    jitter: i32,
    warn: i32,
    radius: f64,
    damage: f32,
    levitation: i32,
    amplifier: i32,
    ground: f64,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(NAME);
        let ticks = |key: &str, default: f64, lo: f64, hi: f64| {
            (values.ranged(&format!("levitation_field.{key}"), default, lo, hi) * 20.0).round()
                as i32
        };
        Self {
            wind_up: ticks("wind_up_seconds", 1.6, 0.1, 20.0).max(1),
            jitter: ticks("jitter_seconds", 0.4, 0.0, 10.0),
            warn: ticks("warn_seconds", 0.5, 0.0, 10.0),
            radius: values.ranged("levitation_field.radius", 5.0, 0.5, 20.0),
            damage: values.ranged("levitation_field.damage", 6.0, 0.0, 100.0) as f32,
            levitation: ticks("levitation_seconds", 3.0, 0.0, 30.0),
            amplifier: values.ranged("levitation_field.amplifier", 1.0, 0.0, 5.0) as i32,
            ground: values.ranged("levitation_field.ground_height", 2.0, 0.0, 10.0),
        }
    }
}

pub struct Field {
    spot: [f64; 3],
    left: i32,
    total: i32,
    tick: i32,
    settings: Settings,
    cue: Playing,
}

impl Field {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, aim: [f64; 3]) -> Option<Self> {
        let settings = Settings::load();
        let spot = cx.ground_below(aim, 3.0, 12.0).unwrap_or(aim);
        let total = settings.wind_up + (rng.unit() * settings.jitter as f64).round() as i32;
        if let Some(eyes) = cx.eyes() {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.shulker.open",
                eyes,
                2.5,
                0.6,
            );
        }
        Some(Self {
            spot,
            left: total,
            total: total.max(1),
            tick: 0,
            settings,
            cue: Playing::new(CUE),
        })
    }

    fn draw(&mut self, cx: &mut Ctx<'_>, warning: bool) {
        let Some(particles) = fx::particles() else {
            return;
        };
        let center = [self.spot[0], self.spot[1] + 0.05, self.spot[2]];
        let ring = fx::ring(
            center,
            self.settings.radius,
            ((self.settings.radius * 4.0) as usize).clamp(12, 28),
            self.tick as f64 * 0.04,
        );
        super::super::moves::paint(
            cx.host,
            cx.level,
            if warning {
                particles.flame
            } else {
                particles.sculk_soul
            },
            &ring,
            14,
            self.tick,
        );
        let left = (self.left as f64 / self.total as f64).max(0.0);
        let inner = fx::ring(
            lift(center, 0.4),
            self.settings.radius * (0.2 + left * 0.8),
            12,
            -self.tick as f64 * 0.12,
        );
        super::super::moves::paint(cx.host, cx.level, particles.reverse_portal, &inner, 6, self.tick);
        // The field's rising column.
        let column = fx::line(lift(center, 0.3), lift(center, 5.0), 8);
        super::super::moves::paint(cx.host, cx.level, particles.soul, &column, 4, self.tick);
    }

    fn impact(&mut self, cx: &mut Ctx<'_>) {
        for entity in cx.victims(self.settings.radius + 2.0) {
            let Some(pos) = entity.position(&*cx.host) else {
                continue;
            };
            let horizontal =
                ((pos[0] - self.spot[0]).powi(2) + (pos[2] - self.spot[2]).powi(2)).sqrt();
            if horizontal > self.settings.radius
                || pos[1] > self.spot[1] + self.settings.ground
                || pos[1] < self.spot[1] - 1.0
            {
                continue;
            }
            Kind::Soul.hurt(
                cx.host,
                entity,
                self.settings.damage,
                None,
                Some(cx.entity),
            );
            if self.settings.levitation > 0
                && let Some(living) = cx.host.living(entity)
                && let Some(key) = cx.host.effect_key("minecraft:levitation")
            {
                let effect = ActiveEffect::new(
                    key,
                    self.settings.levitation,
                    self.settings.amplifier,
                    true,
                    true,
                    true,
                );
                living.add_effect(cx.host, &effect);
            }
            if let Some(particles) = fx::particles() {
                fx::burst(cx.host, cx.level, particles.soul, pos, [0.4; 3], 0.05, 10);
                fx::burst(
                    cx.host,
                    cx.level,
                    particles.reverse_portal,
                    pos,
                    [0.5; 3],
                    0.1,
                    12,
                );
            }
        }
        if let Some(particles) = fx::particles() {
            fx::burst(
                cx.host,
                cx.level,
                particles.reverse_portal,
                self.spot,
                [1.4; 3],
                0.1,
                50,
            );
            fx::burst(cx.host, cx.level, particles.soul, self.spot, [1.4; 3], 0.1, 40);
        }
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.shulker_bullet.hit",
            self.spot,
            3.0,
            0.6,
        );
    }
}

impl Attack for Field {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        if self.left <= 0 {
            self.impact(cx);
            return Progress::Done;
        }
        self.draw(cx, self.left <= self.settings.warn);
        self.left -= 1;
        if self.left <= 0 {
            self.impact(cx);
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
