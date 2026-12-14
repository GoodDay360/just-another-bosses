//! Burrow: the silverfish sinks out of sight, and a ring on the ground shows where it will come
//! up. When the ring closes it tears out of the stone and bites everything inside.
use mod_api::{ActiveEffect, ServerHost};

use crate::common::boss::{Attack, Ctx, Progress, block, guarding_against};
use crate::common::config;
use crate::common::cue::{self, Cue, Playing};
use crate::common::damage::Kind;
use crate::common::fx;
use crate::common::rng::Rng;

use super::NAME;

const CUE: Cue = &[
    cue::layer(0, "block.stone.break", 0.5, 2.0),
    cue::layer(0, "entity.silverfish.ambient", 0.8, 1.5),
    cue::layer(6, "block.gravel.break", 0.6, 1.5),
];

struct Settings {
    dig: i32,
    jitter: i32,
    warn: i32,
    radius: f64,
    damage: f32,
    ground: f64,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(NAME);
        let ticks = |key: &str, default: f64, lo: f64, hi: f64| {
            (values.ranged(&format!("burrow.{key}"), default, lo, hi) * 20.0).round() as i32
        };
        Self {
            dig: ticks("dig_seconds", 1.3, 0.1, 20.0).max(1),
            jitter: ticks("jitter_seconds", 0.4, 0.0, 10.0),
            warn: ticks("warn_seconds", 0.4, 0.0, 10.0),
            radius: values.ranged("burrow.radius", 3.0, 0.5, 20.0),
            damage: values.ranged("burrow.damage", 12.0, 0.0, 100.0) as f32,
            ground: values.ranged("burrow.ground_height", 1.5, 0.0, 10.0),
        }
    }
}

pub struct Burrow {
    id: u32,
    spot: [f64; 3],
    left: i32,
    total: i32,
    tick: i32,
    settings: Settings,
    cue: Playing,
}

impl Burrow {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, target: u32) -> Option<Self> {
        let settings = Settings::load();
        let aim = cx.aim_at(Some(target), 40.0)?;
        let spot = cx.ground_below(aim, 3.0, 12.0).unwrap_or(aim);
        let total = settings.dig + (rng.unit() * settings.jitter as f64).round() as i32;
        // It is out of sight while it digs: nothing cheap should find it.
        if let Some(key) = cx.host.effect_key("minecraft:invisibility") {
            let effect = ActiveEffect::new(key, total, 0, true, false, false);
            cx.living.add_effect(cx.host, &effect);
        }
        if let Some(eyes) = cx.eyes() {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:block.stone.break",
                eyes,
                2.5,
                0.6,
            );
            if let Some(particles) = fx::particles() {
                fx::burst(cx.host, cx.level, particles.large_smoke, eyes, [1.0; 3], 0.1, 40);
            }
        }
        Some(Self {
            id: cx.entity.id(),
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
            ((self.settings.radius * 4.0) as usize).clamp(12, 24),
            self.tick as f64 * 0.05,
        );
        super::super::moves::paint(
            cx.host,
            cx.level,
            if warning {
                particles.flame
            } else {
                particles.large_smoke
            },
            &ring,
            14,
            self.tick,
        );
        let left = (self.left as f64 / self.total as f64).max(0.0);
        let inner = fx::ring(
            center,
            self.settings.radius * (0.2 + left * 0.8),
            8,
            -self.tick as f64 * 0.1,
        );
        super::super::moves::paint(cx.host, cx.level, particles.smoke, &inner, 6, self.tick);
    }

    fn emerge(&mut self, cx: &mut Ctx<'_>) {
        cx.entity.teleport_to(cx.host, self.spot, None);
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
            if let Some(slot) = guarding_against(&*cx.host, entity, self.spot, Kind::Physical) {
                block(cx.host, cx.level, entity, slot, self.settings.damage);
                continue;
            }
            Kind::Physical.hurt(
                cx.host,
                entity,
                self.settings.damage,
                Some(cx.entity),
                Some(cx.entity),
            );
        }
        if let Some(particles) = fx::particles() {
            fx::burst(
                cx.host,
                cx.level,
                particles.large_smoke,
                self.spot,
                [1.4; 3],
                0.1,
                50,
            );
            fx::burst(cx.host, cx.level, particles.smoke, self.spot, [1.2; 3], 0.1, 40);
            fx::burst(cx.host, cx.level, particles.explosion, self.spot, [0.8; 3], 0.0, 2);
        }
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:block.stone.break",
            self.spot,
            3.5,
            0.5,
        );
    }
}

impl Attack for Burrow {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        if self.left <= 0 {
            self.emerge(cx);
            return Progress::Done;
        }
        self.draw(cx, self.left <= self.settings.warn);
        self.left -= 1;
        if self.left <= 0 {
            self.emerge(cx);
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(living) = host.entity(self.id).and_then(|entity| host.living(entity))
            && let Some(key) = host.effect_key("minecraft:invisibility")
        {
            living.remove_effect(host, key);
        }
    }
}
