//! Soul Rend: the Wither's melee, in phase 2 once it's armored (below half health, arrows no
//! longer hurt it) and a player is close. It rears back, lunges along a line, and crashes down; then
//! it lies open.
//!
//! Every hit is drawn before it lands (see "Design direction" in `CLAUDE.md`):
//! - **Wind-up**: it rears up and back, its heads flaring. A soul-fire path on the ground shows
//!   the lunge, a ring shows the crash. The aim follows its target until `LOCK` ticks before
//!   the release, when the path turns orange and stops moving. The wind-up's length varies, so
//!   an early dodge is punished.
//! - **Lunge**: it rips along the path; whatever stands on it is hit once, hard, and thrown.
//! - **One or two lunges** (`min_lunges`..`max_lunges`, at random): each later one has a quicker
//!   wind-up of its own, re-aimed back at the target it overshot: it dashes back and forth.
//! - **Crash**: down on the ring: damage within it, most at the centre, and a push.
//! - **No opening**: it goes straight back to the fight, no recovery (its pressure move).
use std::collections::HashSet;

use mod_api::{ExplosionCalculator, ExplosionInteraction, ExplosionSettings, ServerHost};

use crate::common::boss::{Attack, Ctx, Progress, block, distance, guarding_against, lift};
use crate::common::config;
use crate::common::damage;
use crate::common::fx;
use crate::common::rng::Rng;
use crate::common::souls;

/// The wind-up: its least length, the most added at random, and the second lunge's (shorter).
const WIND_UP: i32 = 30;
const WIND_UP_JITTER: i32 = 16;
const WIND_UP_SECOND: i32 = 18;
/// Ticks before the release that the aim locks (the path turns orange).
const LOCK: i32 = 10;
/// How high it rears and how far back, over the wind-up.
const REAR_UP: f64 = 2.0;
const REAR_BACK: f64 = 1.5;
/// Ticks the lunge takes, and how far past its target it carries.
/// Ticks the shortest lunge takes; a longer one takes longer (`LUNGE_SPEED` blocks a tick), up
/// to `LUNGE_MAX_TICKS`.
const LUNGE: i32 = 7;
const LUNGE_SPEED: f64 = 3.5;
const LUNGE_MAX_TICKS: i32 = 11;
const OVERSHOOT: f64 = 3.0;
/// The longest lunge.
const MAX_LUNGE: f64 = 22.0;
/// The lunge hits within this distance of its line (the path's drawn half-width).
const PATH_HALF_WIDTH: f64 = 1.6;
/// The crash ring's radius, and the push of the lunge and the crash.
const CRASH_RADIUS: f64 = 3.5;
const LUNGE_KNOCKBACK: f32 = 1.2;
const CRASH_KNOCKBACK: f32 = 1.4;
/// Steel: armor reduces it, a shield facing it blocks it.
const KIND: damage::Kind = damage::Kind::Physical;

pub const CONFIG: &str = "\
[soul_rend]
# The Wither's melee lunge and crash, in phase 2 once it's below this share of its health
# (0 to 1; when arrows stop hurting it). 0 turns it off.
below_health = 0.5
# Share of its health (percent) it spends on each Soul Rend: its own souls, burning in the
# lunge. Never its last health. 0 for free.
health_cost_percent = 0.5
# How likely it is picked against its other attacks (their weights add up; 0 turns it off),
# when a player is within `range` blocks.
weight = 1.2
range = 16.0
# Damage of the lunge, and of the crash at its centre and its edge. Armor and difficulty apply.
lunge_damage = 14.0
crash_damage = 8.0
crash_damage_edge = 4.0
# How many lunges before the crash (at random between the two): each later one turns back
# for whoever it overshot, so it dashes back and forth.
min_lunges = 1
max_lunges = 2
";

/// The values `CONFIG` holds.
pub struct Settings {
    pub below_health: f32,
    pub weight: f64,
    pub range: f64,
    lunge_damage: f32,
    crash_damage: f32,
    crash_damage_edge: f32,
    min_lunges: i32,
    max_lunges: i32,
}

impl Settings {
    pub fn load() -> Self {
        let values = config::current(super::NAME);
        let key = |name: &str| format!("soul_rend.{name}");
        let damage =
            |name: &str, default: f64| values.ranged(&key(name), default, 0.0, 1000.0) as f32;
        Self {
            below_health: values.ranged(&key("below_health"), 0.5, 0.0, 1.0) as f32,
            weight: values.ranged(&key("weight"), 1.2, 0.0, 100.0),
            range: values.ranged(&key("range"), 16.0, 1.0, 64.0),
            lunge_damage: damage("lunge_damage", 14.0),
            crash_damage: damage("crash_damage", 8.0),
            crash_damage_edge: damage("crash_damage_edge", 4.0),
            min_lunges: values.ranged(&key("min_lunges"), 1.0, 1.0, 6.0) as i32,
            max_lunges: values.ranged(&key("max_lunges"), 2.0, 1.0, 6.0) as i32,
        }
    }

    /// The crash's damage `d` blocks from its centre.
    fn crash_at(&self, d: f64) -> f32 {
        let p = (d / CRASH_RADIUS).clamp(0.0, 1.0) as f32;
        self.crash_damage + (self.crash_damage_edge - self.crash_damage) * p
    }
}

enum Step {
    /// Rearing up, aiming. `left` ticks to the release, `from` where it started.
    WindUp { left: i32, from: [f64; 3] },
    /// Lunging from `from` to `to`, at tick `t`.
    Lunge {
        t: i32,
        from: [f64; 3],
        to: [f64; 3],
    },
}

pub struct SoulRend {
    /// Who it goes after (`Ctx::aim_at`).
    focus: Option<u32>,
    settings: Settings,
    step: Step,
    /// Where the lunge goes (the crash ring's centre), and whether it's locked.
    aim: [f64; 3],
    /// Lunges still to come after this one.
    more: i32,
    /// Who the current lunge has hit (once each).
    hit: HashSet<u32>,
    tick: i32,
    /// Its soul cost, earned back by each target it hurts.
    refund: souls::Refund,
}

impl SoulRend {
    /// Starts on whoever is nearest within its range; None when nobody is.
    /// `focus`: who it goes after (`Ctx::pick_target`); the nearest when it's gone.
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>) -> Option<Self> {
        let settings = Settings::load();
        let from = cx.position()?;
        let aim = cx.aim_at(focus, settings.range)?;
        // It pays for the lunge with its own souls; they flare around it as it rears back.
        let cost =
            config::current(super::NAME).ranged("soul_rend.health_cost_percent", 0.5, 0.0, 50.0);
        let mut refund = souls::Refund::default();
        if let Some((chest, paid)) = souls::spend(cx, cost)
            && let Some(particles) = fx::particles()
        {
            refund = paid;
            fx::burst(
                cx.host,
                cx.level,
                particles.soul_fire_flame,
                chest,
                [1.2, 0.8, 1.2],
                0.08,
                30,
            );
        }
        let (lo, hi) = (
            settings.min_lunges.min(settings.max_lunges),
            settings.max_lunges.max(settings.min_lunges),
        );
        let more = lo + (rng.unit() * (hi - lo + 1) as f64) as i32 - 1;
        let left = WIND_UP + (rng.unit() * WIND_UP_JITTER as f64) as i32;
        if let (Some(particles), Some(eyes)) = (fx::particles(), cx.eyes()) {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.wither.ambient",
                eyes,
                3.0,
                0.5,
            );
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.warden.sonic_charge",
                eyes,
                2.0,
                0.7,
            );
            fx::burst(
                cx.host,
                cx.level,
                particles.soul_fire_flame,
                eyes,
                [0.8; 3],
                0.05,
                20,
            );
        }
        Some(Self {
            focus,
            settings,
            step: Step::WindUp { left, from },
            aim,
            more,
            hit: HashSet::new(),
            tick: 0,
            refund,
        })
    }

    /// Where the lunge from `from` toward the aim ends: past the target by `OVERSHOOT`, short of
    /// any wall, no longer than `MAX_LUNGE`.
    /// It dives to the target's height over the way to it, then carries on level.
    fn lunge_end(&self, cx: &Ctx<'_>, from: [f64; 3]) -> [f64; 3] {
        let (dx, dz) = (self.aim[0] - from[0], self.aim[2] - from[2]);
        let len = (dx * dx + dz * dz).sqrt().max(0.01);
        let reach = (len + OVERSHOOT).min(MAX_LUNGE);
        let dir = [dx / len, dz / len];
        let [width, height] = cx.entity.dimensions(&*cx.host).unwrap_or([0.9, 3.5]);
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
            if cx.level.has_collisions(&*cx.host, body).unwrap_or(true) {
                break;
            }
            end = at;
            s += 0.5;
        }
        end
    }

    /// The tell on the ground: the lunge's path and the crash's ring. Blue while it aims,
    /// orange once locked.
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
        // The path's two edges, the exact width of its hit.
        let (dx, dz) = (b[0] - a[0], b[2] - a[2]);
        let len = (dx * dx + dz * dz).sqrt().max(0.01);
        let side = [-dz / len * PATH_HALF_WIDTH, 0.0, dx / len * PATH_HALF_WIDTH];
        let shift = |p: [f64; 3], k: f64| [p[0] + side[0] * k, p[1], p[2] + side[2] * k];
        if t % 2 == 0 {
            let mut points = fx::line(shift(a, 1.0), shift(b, 1.0), n);
            points.extend(fx::line(shift(a, -1.0), shift(b, -1.0), n));
            points.extend(fx::ring(ground(to), CRASH_RADIUS, 20, t as f64 * 0.2));
            fx::points(cx.host, cx.level, flame, &points);
        }
    }

    /// Hits whatever is within `radius` of `at` (horizontally, and within its height), once
    /// per lunge for the lunge; returns nothing.
    /// `source` is where the blow comes from, for a guard: the lunge's start (it may already
    /// be past whoever it hits), the crash's centre.
    fn strike(
        &mut self,
        cx: &mut Ctx<'_>,
        at: [f64; 3],
        radius: f64,
        crash: bool,
        source: [f64; 3],
    ) {
        let height = cx.entity.dimensions(&*cx.host).map_or(3.5, |[_, h]| h);
        let min = [at[0] - radius, at[1] - 1.0, at[2] - radius];
        let max = [at[0] + radius, at[1] + height, at[2] + radius];
        for entity in cx
            .level
            .entities_in(&*cx.host, min, max)
            .unwrap_or_default()
        {
            if entity == cx.entity || fx::is_helper(entity.id()) || cx.host.living(entity).is_none()
            {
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
                self.settings.crash_at(d)
            } else {
                self.settings.lunge_damage
            };
            // A shield raised toward the Wither holds (checked here, not left to vanilla).
            let from = source;
            if let Some(slot) = guarding_against(&*cx.host, entity, from, KIND) {
                block(cx.host, cx.level, entity, slot, damage);
                continue;
            }
            let hurt = entity.hurt(
                cx.host,
                KIND.damage_type(true),
                damage,
                Some(cx.entity),
                Some(cx.entity),
            );
            if hurt == Some(true) {
                self.refund.pay(cx, entity.id());
            }
        }
    }

    /// A push from `at` (no damage, no blocks): the blow's knockback.
    fn push(cx: &mut Ctx<'_>, at: [f64; 3], radius: f32, knockback: f32) {
        let calculator = ExplosionCalculator {
            explodes_blocks: false,
            damages_entities: false,
            knockback_multiplier: Some(knockback),
            immune_blocks: None,
        };
        let blast = ExplosionSettings {
            calculator: Some(calculator),
            ..ExplosionSettings::default()
        };
        let _ = cx.level.explode(
            cx.host,
            Some(cx.entity),
            at,
            radius,
            false,
            ExplosionInteraction::None,
            blast,
        );
    }
}

impl Attack for SoulRend {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        let Some(particles) = fx::particles() else {
            return Progress::Done;
        };
        self.tick += 1;
        let t = self.tick;
        match self.step {
            Step::WindUp { left, from } => {
                // Rear up and back from the target, slowly, heads flaring.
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
                if let Some(eyes) = cx.eyes() {
                    fx::burst(
                        cx.host,
                        cx.level,
                        particles.soul_fire_flame,
                        eyes,
                        [0.6; 3],
                        0.02,
                        3,
                    );
                }
                let locked = left <= LOCK;
                if !locked && let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5) {
                    self.aim = target;
                }
                if left == LOCK {
                    fx::sound(
                        cx.host,
                        cx.level,
                        "minecraft:item.trident.riptide_1",
                        at,
                        3.0,
                        0.6,
                    );
                }
                self.telegraph(cx, at, locked, t);
                self.step = if left <= 1 {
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
                    Step::Lunge { t: 0, from: at, to }
                } else {
                    Step::WindUp {
                        left: left - 1,
                        from,
                    }
                };
            }
            Step::Lunge { t: step, from, to } => {
                let ticks = lunge_ticks(distance(from, to));
                let p = ((step + 1) as f64 / ticks as f64).min(1.0);
                let at = [
                    from[0] + (to[0] - from[0]) * p,
                    from[1] + (to[1] - from[1]) * p,
                    from[2] + (to[2] - from[2]) * p,
                ];
                cx.entity.teleport_to(cx.host, at, None);
                fx::burst(
                    cx.host,
                    cx.level,
                    particles.soul_fire_flame,
                    lift(at, 1.5),
                    [0.8, 1.0, 0.8],
                    0.05,
                    10,
                );
                self.strike(cx, at, PATH_HALF_WIDTH, false, from);
                if step + 1 < ticks {
                    self.step = Step::Lunge {
                        t: step + 1,
                        from,
                        to,
                    };
                } else {
                    Self::push(cx, at, PATH_HALF_WIDTH as f32 + 1.0, LUNGE_KNOCKBACK);
                    if self.more > 0 {
                        // Another lunge, turned back at its target, with a shorter wind-up.
                        self.more -= 1;
                        if let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5) {
                            self.aim = target;
                        }
                        fx::sound(
                            cx.host,
                            cx.level,
                            "minecraft:entity.wither.ambient",
                            at,
                            3.0,
                            0.7,
                        );
                        let left = WIND_UP_SECOND + (rng.unit() * 6.0) as i32;
                        self.step = Step::WindUp { left, from: at };
                        self.tick = 0;
                    } else {
                        // The crash, where the lunge ended.
                        let ground = at;
                        Self::push(cx, lift(ground, 0.5), CRASH_RADIUS as f32, CRASH_KNOCKBACK);
                        self.strike(cx, ground, CRASH_RADIUS, true, ground);
                        fx::sound(
                            cx.host,
                            cx.level,
                            "minecraft:entity.generic.explode",
                            ground,
                            4.0,
                            0.6,
                        );
                        fx::sound(
                            cx.host,
                            cx.level,
                            "minecraft:entity.wither.break_block",
                            ground,
                            3.0,
                            0.5,
                        );
                        fx::burst(
                            cx.host,
                            cx.level,
                            particles.soul,
                            lift(ground, 0.5),
                            [1.5, 0.3, 1.5],
                            0.1,
                            40,
                        );
                        fx::burst(
                            cx.host,
                            cx.level,
                            particles.explosion,
                            lift(ground, 0.5),
                            [1.0, 0.2, 1.0],
                            0.0,
                            3,
                        );
                        let ring = fx::ring(lift(ground, 0.2), CRASH_RADIUS, 24, 0.0);
                        fx::points(cx.host, cx.level, particles.soul_fire_flame, &ring);
                        // No opening: it rises straight back into the fight.
                        return Progress::Done;
                    }
                }
            }
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {
        // It summons nothing, and changes nothing saved on the Wither.
    }
}

/// Ticks a lunge of `length` blocks takes: a long dash a little longer, never a crawl.
fn lunge_ticks(length: f64) -> i32 {
    ((length / LUNGE_SPEED).ceil() as i32).clamp(LUNGE, LUNGE_MAX_TICKS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_crash_is_hardest_at_its_centre() {
        let s = Settings {
            below_health: 0.5,
            weight: 1.2,
            range: 16.0,
            lunge_damage: 14.0,
            crash_damage: 8.0,
            crash_damage_edge: 4.0,
            min_lunges: 1,
            max_lunges: 2,
        };
        assert_eq!(s.crash_at(0.0), 8.0);
        assert_eq!(s.crash_at(CRASH_RADIUS), 4.0);
        assert_eq!(s.crash_at(CRASH_RADIUS * 2.0), 4.0);
        assert!(LOCK < WIND_UP_SECOND && WIND_UP_SECOND < WIND_UP);
    }
}
