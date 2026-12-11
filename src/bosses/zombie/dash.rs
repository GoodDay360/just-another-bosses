//! The Hollow's dash: it rears back, marks a path, then tears along it at a player — breaking
//! the breakable blocks in its way — and crashes at the end. Steel: armor helps, a raised shield
//! blocks it.
use std::collections::HashSet;

use mod_api::ServerHost;

use crate::common::boss::{
    Attack, Ctx, Progress, block, blocked_by_unbreakable, break_path, distance, guarding_against,
    lift,
};
use crate::common::damage;
use crate::common::fx;
use crate::common::rng::Rng;

use super::Tuning;

const REAR_UP: f64 = 1.6;
const REAR_BACK: f64 = 1.2;
const KIND: damage::Kind = damage::Kind::Physical;

enum Step {
    WindUp {
        left: i32,
        from: [f64; 3],
    },
    Lunge {
        t: i32,
        from: [f64; 3],
        to: [f64; 3],
    },
}

pub struct Dash {
    focus: Option<u32>,
    step: Step,
    aim: [f64; 3],
    hit: HashSet<u32>,
    tick: i32,
    tuning: Tuning,
}

impl Dash {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        tuning: Tuning,
    ) -> Option<Self> {
        let aim = cx.aim_at(focus, tuning.dash_range)?;
        let from = cx.position()?;
        let left = tuning.dash_wind_up + (rng.unit() * tuning.dash_wind_up_jitter as f64) as i32;
        if let Some(eyes) = cx.eyes() {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.zombie.ambient",
                eyes,
                3.0,
                0.5,
            );
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:item.trident.riptide_1",
                eyes,
                2.5,
                0.7,
            );
        }
        Some(Self {
            focus,
            step: Step::WindUp { left, from },
            aim,
            hit: HashSet::new(),
            tick: 0,
            tuning,
        })
    }

    fn lunge_end(&self, cx: &Ctx<'_>, from: [f64; 3]) -> [f64; 3] {
        let (dx, dz) = (self.aim[0] - from[0], self.aim[2] - from[2]);
        let len = (dx * dx + dz * dz).sqrt().max(0.01);
        let reach = (len + self.tuning.dash_overshoot).min(self.tuning.dash_max_lunge);
        let dir = [dx / len, dz / len];
        let [width, height] = cx.entity.dimensions(&*cx.host).unwrap_or([3.6, 11.7]);
        let half = width / 2.0;
        let mut end = from;
        let mut s = 0.5;
        while s <= reach {
            let y = from[1] + (self.aim[1] - from[1]) * (s / len).min(1.0);
            let at = [from[0] + dir[0] * s, y, from[2] + dir[1] * s];
            let body = [
                at[0] - half,
                at[1] + 0.05,
                at[2] - half,
                at[0] + half,
                at[1] + height,
                at[2] + half,
            ];
            if blocked_by_unbreakable(cx, body) {
                break;
            }
            end = at;
            s += 0.5;
        }
        end
    }

    fn telegraph(&self, cx: &mut Ctx<'_>, from: [f64; 3], locked: bool, t: i32) {
        let Some(particles) = fx::particles() else {
            return;
        };
        let flame = if locked {
            particles.flame
        } else {
            particles.soul_fire_flame
        };
        let to = self.lunge_end(cx, from);
        let ground = |p: [f64; 3]| [p[0], self.aim[1] + 0.1, p[2]];
        let (a, b) = (ground(from), ground(to));
        let n = (distance(a, b) * 1.2).clamp(4.0, 30.0) as usize;
        let (dx, dz) = (b[0] - a[0], b[2] - a[2]);
        let len = (dx * dx + dz * dz).sqrt().max(0.01);
        let side = [
            -dz / len * self.tuning.dash_path,
            0.0,
            dx / len * self.tuning.dash_path,
        ];
        let shift = |p: [f64; 3], k: f64| [p[0] + side[0] * k, p[1], p[2] + side[2] * k];
        if t % 2 == 0 {
            let mut points = fx::line(shift(a, 1.0), shift(b, 1.0), n);
            points.extend(fx::line(shift(a, -1.0), shift(b, -1.0), n));
            points.extend(fx::ring(
                ground(to),
                self.tuning.dash_crash_radius,
                20,
                t as f64 * 0.2,
            ));
            fx::points(cx.host, cx.level, flame, &points);
        }
    }

    fn strike(
        &mut self,
        cx: &mut Ctx<'_>,
        at: [f64; 3],
        radius: f64,
        crash: bool,
        source: [f64; 3],
    ) {
        let height = cx.entity.dimensions(&*cx.host).map_or(11.7, |[_, h]| h);
        let min = [at[0] - radius, at[1] - 1.0, at[2] - radius];
        let max = [at[0] + radius, at[1] + height, at[2] + radius];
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
            let d = ((pos[0] - at[0]).powi(2) + (pos[2] - at[2]).powi(2)).sqrt();
            if d > radius || (!crash && !self.hit.insert(entity.id())) {
                continue;
            }
            let damage = if crash {
                let p = (d / self.tuning.dash_crash_radius).clamp(0.0, 1.0) as f32;
                self.tuning.dash_crash + (self.tuning.dash_edge - self.tuning.dash_crash) * p
            } else {
                self.tuning.dash_damage
            };
            if let Some(slot) = guarding_against(&*cx.host, entity, source, KIND) {
                block(cx.host, cx.level, entity, slot, damage);
                continue;
            }
            KIND.hurt(cx.host, entity, damage, Some(cx.entity), Some(cx.entity));
        }
    }
}

impl Attack for Dash {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let t = self.tick;
        match self.step {
            Step::WindUp { left, from } => {
                let total = (left + t).max(1) as f64;
                let p = (t as f64 / total).min(1.0);
                let away = {
                    let (dx, dz) = (from[0] - self.aim[0], from[2] - self.aim[2]);
                    let len = (dx * dx + dz * dz).sqrt().max(0.01);
                    [dx / len, dz / len]
                };
                let at = [
                    from[0] + away[0] * REAR_BACK * p,
                    from[1] + REAR_UP * p,
                    from[2] + away[1] * REAR_BACK * p,
                ];
                let yaw = (-away[0]).atan2(away[1]).to_degrees() as f32 + 180.0;
                cx.entity.teleport_to(cx.host, at, Some([yaw, 0.0]));
                let locked = left <= self.tuning.dash_lock;
                if !locked && let Some(target) = cx.aim_at(self.focus, self.tuning.dash_range * 1.5)
                {
                    self.aim = target;
                }
                self.telegraph(cx, at, locked, t);
                if left <= 1 {
                    let to = self.lunge_end(cx, at);
                    fx::sound(
                        cx.host,
                        cx.level,
                        "minecraft:entity.wither.shoot",
                        at,
                        4.0,
                        0.5,
                    );
                    fx::sound(
                        cx.host,
                        cx.level,
                        "minecraft:item.trident.riptide_3",
                        at,
                        4.0,
                        0.8,
                    );
                    self.hit.clear();
                    self.step = Step::Lunge { t: 0, from: at, to };
                } else {
                    self.step = Step::WindUp {
                        left: left - 1,
                        from,
                    };
                }
            }
            Step::Lunge { t: step, from, to } => {
                let ticks = ((distance(from, to) / self.tuning.dash_speed).ceil() as i32)
                    .clamp(self.tuning.dash_ticks, self.tuning.dash_max_ticks);
                let p = ((step + 1) as f64 / ticks as f64).min(1.0);
                let at = [
                    from[0] + (to[0] - from[0]) * p,
                    from[1] + (to[1] - from[1]) * p,
                    from[2] + (to[2] - from[2]) * p,
                ];
                cx.entity.teleport_to(cx.host, at, None);
                break_path(cx, at);
                if let Some(particles) = fx::particles() {
                    fx::burst(
                        cx.host,
                        cx.level,
                        particles.soul_fire_flame,
                        lift(at, 1.0),
                        [1.0; 3],
                        0.05,
                        10,
                    );
                }
                self.strike(cx, at, self.tuning.dash_path, false, from);
                if step + 1 < ticks {
                    self.step = Step::Lunge {
                        t: step + 1,
                        from,
                        to,
                    };
                } else {
                    self.strike(cx, at, self.tuning.dash_crash_radius, true, at);
                    if let Some(particles) = fx::particles() {
                        fx::burst(
                            cx.host,
                            cx.level,
                            particles.large_smoke,
                            lift(at, 0.5),
                            [1.5; 3],
                            0.1,
                            40,
                        );
                        fx::burst(
                            cx.host,
                            cx.level,
                            particles.soul,
                            lift(at, 0.5),
                            [1.2; 3],
                            0.1,
                            30,
                        );
                        let ring = fx::ring(lift(at, 0.2), self.tuning.dash_crash_radius, 24, 0.0);
                        fx::points(cx.host, cx.level, particles.flame, &ring);
                    }
                    fx::sound(
                        cx.host,
                        cx.level,
                        "minecraft:entity.generic.explode",
                        at,
                        4.0,
                        0.6,
                    );
                    return Progress::Done;
                }
            }
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
