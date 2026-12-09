//! Soul Blade (phase 2, below half health, like Soul Rend): the Wither calls up a giant sword of soul fire (an item display) and
//! cleaves with it, two or three times, then the blade shatters and the Wither is open.
//!
//! Every cleave is drawn before it falls (see "Design direction" in `CLAUDE.md`):
//! - The sword rises upright beside its target, hilt low, and a strip on the ground shows
//!   exactly where the blade will lie: blue while it follows the target, orange `LOCK` ticks
//!   before it falls (with a ring of steel). The wind-up's length varies; later cleaves are
//!   quicker.
//! - It falls flat along the strip: whatever stands on it is hit once, hard, and pushed. The
//!   A shield raised toward its hilt, or up at the falling blade, blocks it (`boss::guarding`).
//! - It stays buried a moment, then lifts for the next cleave; after the last it shatters.
//!
//! The sword is turned only by its entity's yaw and pitch (displays can't be changed by NBT
//! once summoned): `left_rotation` stands the diagonal sword model upright at summon; pitch
//! 0 is upright, 90 lies it along its yaw.
use mod_api::{ExplosionCalculator, ExplosionInteraction, ExplosionSettings, ServerHost};

use crate::common::boss::{Attack, Ctx, Progress, block, guarding_against, lift};
use crate::common::config;
use crate::common::damage;
use crate::common::fx;
use crate::common::rng::Rng;

pub(super) const SWORD: &str = "minecraft:netherite_sword";
pub(super) const SCALE: f32 = 5.0;
pub(super) const GLOW: i32 = 0x3FE0FF;
/// Turns the sword model (drawn on a diagonal) to stand straight up. If it leans in game,
/// this is the angle to change (degrees around its facing axis).
pub(super) const UPRIGHT_DEGREES: f32 = -45.0;
/// Turns the upright sword around its length so its edge, not its flat, leads the fall.
const EDGE_DEGREES: f32 = 90.0;
/// How far the hilt sits from the model's centre: the blade grows from the entity's spot.
pub(super) const HILT_OFFSET: f32 = 0.55 * SCALE;
/// The hit strip: from the hilt along the blade, this long and twice this wide.
const LENGTH: f64 = 6.5;
const HALF_WIDTH: f64 = 1.3;
/// The hilt's height above the ground while it falls and lies buried.
const HILT_HEIGHT: f64 = 0.6;
/// Where the target stands along the strip (share of its length from the hilt).
const TARGET_AT: f64 = 0.55;
/// Ticks: rising at the start; wind-up (least, random extra, later cleaves); aim locked
/// before the fall; the fall; buried; shattering.
const SUMMON: i32 = 12;
const WIND_UP: i32 = 18;
const WIND_UP_JITTER: i32 = 20;
/// Later cleaves: mostly quick (`WIND_UP_LATER` plus up to 5), sometimes held
/// (`HOLD_CHANCE`: `HOLD` plus up to 10) to catch an early dodge.
const WIND_UP_LATER: i32 = 12;
const HOLD: i32 = 24;
const HOLD_CHANCE: f64 = 0.3;
const LOCK: i32 = 8;
const FALL: i32 = 3;
/// Ticks it stays buried: the least, plus up to `BURIED_JITTER`.
const BURIED: i32 = 4;
const BURIED_JITTER: i32 = 12;
const SHATTER: i32 = 10;
/// How hard a cleave throws what it hits off its strip (sideways and up), and a shield's.
const PUSH: f64 = 1.6;
const PUSH_UP: f64 = 0.45;
const PUSH_BLOCKED: f64 = 0.6;
/// Steel: armor reduces it, a shield facing it blocks it.
const KIND: damage::Kind = damage::Kind::Physical;

pub const CONFIG: &str = "\
[soul_blade]
# Phase 2, once it's below this share of its health (0 to 1; above it again, healed, it
# stops): a giant sword cleaves along marked strips, when a player is within `range` blocks.
below_health = 0.5
# How likely it is picked against its other attacks (their weights add up; 0 turns it off).
weight = 1.0
range = 24.0
# Damage of each cleave (armor and difficulty apply), and how many cleaves (at random).
damage = 12.0
min_cleaves = 2
max_cleaves = 3
";

pub struct Settings {
    pub below_health: f32,
    pub weight: f64,
    pub range: f64,
    damage: f32,
    min_cleaves: i32,
    max_cleaves: i32,
}

impl Settings {
    pub fn load() -> Self {
        let values = config::current(super::NAME);
        let min_cleaves = values.ranged("soul_blade.min_cleaves", 2.0, 1.0, 10.0) as i32;
        Self {
            below_health: values.ranged("soul_blade.below_health", 0.5, 0.0, 1.0) as f32,
            weight: values.ranged("soul_blade.weight", 1.0, 0.0, 100.0),
            range: values.ranged("soul_blade.range", 24.0, 1.0, 64.0),
            damage: values.ranged("soul_blade.damage", 12.0, 0.0, 1000.0) as f32,
            min_cleaves,
            max_cleaves: (values.ranged("soul_blade.max_cleaves", 3.0, 1.0, 10.0) as i32)
                .max(min_cleaves),
        }
    }
}

#[derive(Clone, Copy)]
enum Step {
    /// Rising beside the Wither.
    Summon { left: i32 },
    /// Upright over its strip, aiming. `left` ticks to the fall.
    WindUp { left: i32 },
    /// Falling, at tick `t`.
    Fall { t: i32 },
    /// Lying in the ground.
    Buried { left: i32 },
    /// Breaking apart after the last cleave.
    Shatter { left: i32 },
}

pub struct SoulBlade {
    /// Who it goes after (`Ctx::aim_at`).
    focus: Option<u32>,
    settings: Settings,
    sword: Option<u32>,
    step: Step,
    /// The hilt's spot on the ground and the way the blade falls (a unit vector, flat).
    hilt: [f64; 3],
    dir: [f64; 2],
    cleaves_left: i32,
    tick: i32,
}

impl SoulBlade {
    /// Starts on the nearest player within its range; None when there's nobody.
    /// `focus`: who it goes after (`Ctx::pick_target`); the nearest when it's gone.
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>) -> Option<Self> {
        let settings = Settings::load();
        let eyes = cx.eyes()?;
        cx.aim_at(focus, settings.range)?;
        let span = (settings.max_cleaves - settings.min_cleaves + 1) as f64;
        let cleaves_left = settings.min_cleaves + (rng.unit() * span) as i32;
        let mut nbt = fx::item_display(SWORD, SCALE, GLOW, 2);
        fx::set_transformation(&mut nbt, blade_rotation(), [0.0, HILT_OFFSET, 0.0], SCALE);
        let from = lift(eyes, 1.0);
        let sword = fx::summon_helper(cx.host, cx.dimension, "minecraft:item_display", from, nbt);
        if let Some(particles) = fx::particles() {
            fx::burst(
                cx.host,
                cx.level,
                particles.soul_fire_flame,
                lift(from, 2.0),
                [0.6, 2.0, 0.6],
                0.05,
                40,
            );
            fx::burst(
                cx.host,
                cx.level,
                particles.sculk_soul,
                lift(from, 2.0),
                [0.4, 2.0, 0.4],
                0.03,
                15,
            );
        }
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.wither.ambient",
            eyes,
            3.0,
            0.6,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:block.respawn_anchor.charge",
            eyes,
            3.0,
            0.6,
        );
        Some(Self {
            focus,
            settings,
            sword,
            step: Step::Summon { left: SUMMON },
            hilt: from,
            dir: [0.0, 1.0],
            cleaves_left,
            tick: 0,
        })
    }

    fn place(&self, cx: &mut Ctx<'_>, at: [f64; 3], pitch: f32) {
        if let Some(entity) = self.sword.and_then(|id| cx.host.entity(id)) {
            let yaw = (-self.dir[0]).atan2(self.dir[1]).to_degrees() as f32;
            entity.teleport_to(cx.host, at, Some([yaw, pitch]));
        }
    }

    /// Re-aims at the nearest player: the hilt short of them on the Wither's side, the blade
    /// falling across them. Keeps the old aim when nobody's in range.
    fn aim(&mut self, cx: &Ctx<'_>) {
        let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5) else {
            return;
        };
        let from = cx.position().unwrap_or(target);
        let (dx, dz) = (target[0] - from[0], target[2] - from[2]);
        let len = (dx * dx + dz * dz).sqrt();
        self.dir = if len > 0.1 {
            [dx / len, dz / len]
        } else {
            self.dir
        };
        let back = LENGTH * TARGET_AT;
        self.hilt = [
            target[0] - self.dir[0] * back,
            target[1],
            target[2] - self.dir[1] * back,
        ];
    }

    /// The strip on the ground, exactly the hit.
    fn telegraph(&self, cx: &mut Ctx<'_>, locked: bool) {
        let Some(particles) = fx::particles() else {
            return;
        };
        let flame = if locked {
            particles.flame
        } else {
            particles.soul_fire_flame
        };
        let ground = lift(self.hilt, 0.1);
        let tip = [
            ground[0] + self.dir[0] * LENGTH,
            ground[1],
            ground[2] + self.dir[1] * LENGTH,
        ];
        let side = [-self.dir[1] * HALF_WIDTH, self.dir[0] * HALF_WIDTH];
        let shift = |p: [f64; 3], k: f64| [p[0] + side[0] * k, p[1], p[2] + side[1] * k];
        let mut points = fx::line(shift(ground, 1.0), shift(tip, 1.0), 10);
        points.extend(fx::line(shift(ground, -1.0), shift(tip, -1.0), 10));
        points.extend(fx::line(shift(ground, 1.0), shift(ground, -1.0), 3));
        points.extend(fx::line(shift(tip, 1.0), shift(tip, -1.0), 3));
        fx::points(cx.host, cx.level, flame, &points);
    }

    /// The blade lands: everything on the strip is hit.
    fn land(&self, cx: &mut Ctx<'_>) {
        let h = self.hilt;
        let sword = self.sword.and_then(|id| cx.host.entity(id));
        let tip = [
            h[0] + self.dir[0] * LENGTH,
            h[1],
            h[2] + self.dir[1] * LENGTH,
        ];
        let min = [
            h[0].min(tip[0]) - HALF_WIDTH,
            h[1] - 1.0,
            h[2].min(tip[2]) - HALF_WIDTH,
        ];
        let max = [
            h[0].max(tip[0]) + HALF_WIDTH,
            h[1] + 3.0,
            h[2].max(tip[2]) + HALF_WIDTH,
        ];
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
            if on_strip(h, self.dir, [pos[0], pos[2]]) {
                // Dealt by the sword itself, so a shield raised toward its hilt blocks it, as
                // vanilla blocks any hit from the front; the Wither gets the credit.
                let direct = sword.or(Some(cx.entity));
                // A shield raised toward the hilt (or up at the falling blade) holds: checked
                // here, so it doesn't hang on how vanilla reads a display as the source.
                let guard = guarding_against(&*cx.host, entity, lift(h, HILT_HEIGHT), KIND);
                let took = match guard {
                    Some(slot) => {
                        block(cx.host, cx.level, entity, slot, self.settings.damage);
                        false
                    }
                    None => {
                        entity.hurt(
                            cx.host,
                            KIND.damage_type(true),
                            self.settings.damage,
                            direct,
                            Some(cx.entity),
                        ) == Some(true)
                    }
                };
                // Thrown off the strip, to the side it stood on (a guard holds better).
                let (dx, dz) = (pos[0] - h[0], pos[2] - h[2]);
                let across = dz * self.dir[0] - dx * self.dir[1];
                let side = if across >= 0.0 { 1.0 } else { -1.0 };
                let away = [-self.dir[1] * side, self.dir[0] * side];
                let (flat, up) = if took {
                    (PUSH, PUSH_UP)
                } else {
                    (PUSH_BLOCKED, 0.1)
                };
                entity.push(cx.host, [away[0] * flat, up, away[1] * flat]);
            }
        }
        let middle = [
            h[0] + self.dir[0] * LENGTH / 2.0,
            h[1] + 0.5,
            h[2] + self.dir[1] * LENGTH / 2.0,
        ];
        let calculator = ExplosionCalculator {
            explodes_blocks: false,
            damages_entities: false,
            knockback_multiplier: Some(0.0),
            immune_blocks: None,
        };
        let blast = ExplosionSettings {
            calculator: Some(calculator),
            ..ExplosionSettings::default()
        };
        let _ = cx.level.explode(
            cx.host,
            Some(cx.entity),
            middle,
            2.5,
            false,
            ExplosionInteraction::None,
            blast,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:block.anvil.land",
            middle,
            3.0,
            0.5,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.generic.explode",
            middle,
            2.0,
            0.8,
        );
        if let Some(particles) = fx::particles() {
            let line = fx::line(lift(h, 0.2), lift(tip, 0.2), 14);
            fx::points(cx.host, cx.level, particles.soul, &line);
            fx::burst(
                cx.host,
                cx.level,
                particles.soul_fire_flame,
                middle,
                [LENGTH / 3.0, 0.3, LENGTH / 3.0],
                0.05,
                30,
            );
        }
    }

    fn drop_sword(&mut self, host: &mut dyn ServerHost) {
        if let Some(id) = self.sword.take() {
            fx::discard_helper(host, id);
        }
    }
}

impl Attack for SoulBlade {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        if self.sword.is_none() {
            return Progress::Done;
        }
        self.tick += 1;
        self.step = match self.step {
            Step::Summon { left } => {
                if let Some(eyes) = cx.eyes() {
                    let rise = 1.0 + 2.0 * (1.0 - left as f64 / SUMMON as f64);
                    self.hilt = lift(eyes, rise);
                    self.place(cx, self.hilt, 0.0);
                }
                if left <= 1 {
                    self.aim(cx);
                    let left = WIND_UP + (rng.unit() * WIND_UP_JITTER as f64) as i32;
                    Step::WindUp { left }
                } else {
                    Step::Summon { left: left - 1 }
                }
            }
            Step::WindUp { left } => {
                let locked = left <= LOCK;
                if !locked {
                    self.aim(cx);
                }
                if left == LOCK {
                    fx::sound(
                        cx.host,
                        cx.level,
                        "minecraft:item.trident.return",
                        lift(self.hilt, 2.0),
                        3.0,
                        0.5,
                    );
                }
                // Upright over the hilt's spot, hovering a little higher as it draws back.
                let draw =
                    1.5 * (1.0 - left as f64 / (WIND_UP + WIND_UP_JITTER) as f64).clamp(0.0, 1.0);
                self.place(cx, lift(self.hilt, HILT_HEIGHT + draw), 0.0);
                if self.tick % 2 == 0 {
                    self.telegraph(cx, locked);
                }
                if left <= 1 {
                    fx::sound(
                        cx.host,
                        cx.level,
                        "minecraft:entity.player.attack.sweep",
                        lift(self.hilt, 2.0),
                        4.0,
                        0.5,
                    );
                    Step::Fall { t: 0 }
                } else {
                    Step::WindUp { left: left - 1 }
                }
            }
            Step::Fall { t } => {
                let pitch = 90.0 * (t + 1) as f32 / FALL as f32;
                self.place(cx, lift(self.hilt, HILT_HEIGHT), pitch.min(90.0));
                if t + 1 >= FALL {
                    self.land(cx);
                    self.cleaves_left -= 1;
                    let left = BURIED + (rng.unit() * BURIED_JITTER as f64) as i32;
                    Step::Buried { left }
                } else {
                    Step::Fall { t: t + 1 }
                }
            }
            Step::Buried { left } => {
                if left > 1 {
                    Step::Buried { left: left - 1 }
                } else if self.cleaves_left > 0 {
                    self.aim(cx);
                    let left = if rng.unit() < HOLD_CHANCE {
                        HOLD + (rng.unit() * 10.0) as i32
                    } else {
                        WIND_UP_LATER + (rng.unit() * 6.0) as i32
                    };
                    Step::WindUp { left }
                } else {
                    fx::sound(
                        cx.host,
                        cx.level,
                        "minecraft:block.glass.break",
                        self.hilt,
                        3.0,
                        0.5,
                    );
                    fx::sound(
                        cx.host,
                        cx.level,
                        "minecraft:entity.wither.hurt",
                        self.hilt,
                        2.0,
                        0.5,
                    );
                    Step::Shatter { left: SHATTER }
                }
            }
            Step::Shatter { left } => {
                if let Some(particles) = fx::particles() {
                    let h = self.hilt;
                    let tip = [
                        h[0] + self.dir[0] * LENGTH,
                        h[1] + 0.5,
                        h[2] + self.dir[1] * LENGTH,
                    ];
                    let line = fx::line(lift(h, 0.5), tip, 8);
                    fx::points(cx.host, cx.level, particles.large_smoke, &line);
                    if left == SHATTER {
                        fx::points(cx.host, cx.level, particles.soul_fire_flame, &line);
                    }
                }
                if left == SHATTER - 2 {
                    self.drop_sword(cx.host);
                }
                if left <= 1 {
                    self.drop_sword(cx.host);
                    return Progress::Done;
                }
                Step::Shatter { left: left - 1 }
            }
        };
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        self.drop_sword(host);
    }
}

/// Whether the flat point `p` lies on the strip from `hilt` along `dir`.
fn on_strip(hilt: [f64; 3], dir: [f64; 2], p: [f64; 2]) -> bool {
    let (dx, dz) = (p[0] - hilt[0], p[1] - hilt[2]);
    let along = dx * dir[0] + dz * dir[1];
    let across = (dz * dir[0] - dx * dir[1]).abs();
    (0.0..=LENGTH).contains(&along) && across <= HALF_WIDTH
}

/// The sword model stood upright (its flat facing forward and back): laid down by pitch 90,
/// its flat faces up and its edge leads a sideways sweep (`soul_whirl`).
pub(super) fn upright_rotation() -> [f32; 4] {
    let z = UPRIGHT_DEGREES.to_radians() / 2.0;
    [0.0, 0.0, z.sin(), z.cos()]
}

/// The sword model's turn: stood upright (`UPRIGHT_DEGREES` around its facing axis), then a
/// quarter turn around its length (`EDGE_DEGREES`), so its flat faces the sides and its edge
/// leads as it falls forward.
fn blade_rotation() -> [f32; 4] {
    let (z, y) = (
        UPRIGHT_DEGREES.to_radians() / 2.0,
        EDGE_DEGREES.to_radians() / 2.0,
    );
    let upright = [0.0, 0.0, z.sin(), z.cos()];
    let edge = [0.0, y.sin(), 0.0, y.cos()];
    multiply(edge, upright)
}

/// The quaternion turning by `b`, then by `a` (`[x, y, z, w]`).
pub(super) fn multiply(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    let [ax, ay, az, aw] = a;
    let [bx, by, bz, bw] = b;
    [
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
        aw * bw - ax * bx - ay * by - az * bz,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_strip_is_exactly_the_hit() {
        let hilt = [0.0, 64.0, 0.0];
        let east = [1.0, 0.0];
        assert!(on_strip(hilt, east, [3.0, 0.0]));
        assert!(on_strip(hilt, east, [LENGTH, HALF_WIDTH]));
        assert!(!on_strip(hilt, east, [-0.5, 0.0]));
        assert!(!on_strip(hilt, east, [LENGTH + 0.1, 0.0]));
        assert!(!on_strip(hilt, east, [3.0, HALF_WIDTH + 0.1]));
        assert!(LOCK < WIND_UP_LATER);
    }

    #[test]
    fn the_blade_stands_on_its_edge() {
        // Its flat (the model's +Z face) turns to face the side (+-X); the blade points up.
        let q = blade_rotation();
        let turn = |v: [f32; 3]| {
            let p = multiply(
                multiply(q, [v[0], v[1], v[2], 0.0]),
                [-q[0], -q[1], -q[2], q[3]],
            );
            [p[0], p[1], p[2]]
        };
        let normal = turn([0.0, 0.0, 1.0]);
        assert!(normal[0].abs() > 0.99, "{normal:?}");
        let up = turn([-1.0, 1.0, 0.0]);
        assert!(
            up[0].abs() < 0.01 && up[2].abs() < 0.01 && up[1] > 0.0,
            "{up:?}"
        );
    }
}
