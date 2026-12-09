//! Soul Whirl (phase 2, below half health, like Soul Rend and Soul Blade): its giant sword,
//! held by nothing, spins flat around the Wither's body two or three times, while the Wither
//! drifts after its target.
//!
//! Every spin is drawn before it comes (see "Design direction" in `CLAUDE.md`):
//! - A ring of soul fire at the blade's height marks its reach: inside it (and level with it),
//!   the blade hits; outside, or well under it, never. The ring moves with the Wither. Blue while it winds up, orange `LOCK` ticks before the spin.
//! - The blade sweeps one full circle and hits each thing once, as it passes it. A shield
//!   raised toward the Wither blocks it (`boss::guarding`).
//! - Between spins it pauses a varying while, sometimes long (to catch whoever walks back in
//!   early). After the last, the sword shatters.
use std::collections::HashSet;
use std::f64::consts::TAU;

use mod_api::ServerHost;

use super::soul_blade::{GLOW, HILT_OFFSET, SCALE, SWORD, upright_rotation};
use crate::common::boss::{Attack, Ctx, Progress, block, guarding_against, lift};
use crate::common::config;
use crate::common::damage;
use crate::common::fx;
use crate::common::rng::Rng;

/// The blade's reach from the Wither's centre: the ring, and exactly the hit.
const REACH: f64 = 7.0;
/// What it hits: anything with its feet this far below the blade, up to this far above it (a
/// player's whole height overlapping it). The ring is drawn at the blade's height.
const HIT_BELOW: f64 = 2.4;
const HIT_ABOVE: f64 = 0.6;
/// The blade's height on the Wither, as a share of its height (low, at its waist), and where
/// it carries it: this far above its target's feet (it glides to that height as it draws the
/// sword, still in the air).
const BLADE_AT: f64 = 0.15;
const BLADE_OVER_TARGET: f64 = 1.0;
/// Blocks a tick it drifts toward its target while it spins, and how near it stops.
const DRIFT: f64 = 0.2;
const DRIFT_STOP: f64 = 1.5;
/// Ticks: drawing the sword and settling to the ground; the first wind-up (least, random
/// extra); later ones (quick, or held: `HOLD_CHANCE`); the aim lock; one spin.
const DRAW: i32 = 14;
const WIND_UP: i32 = 20;
const WIND_UP_JITTER: i32 = 16;
const WIND_UP_LATER: i32 = 10;
const HOLD: i32 = 24;
const HOLD_CHANCE: f64 = 0.3;
const LOCK: i32 = 8;
const SPIN: i32 = 10;
const SHATTER: i32 = 10;
/// How hard a spin throws what it hits outward (and up), and a guard.
const PUSH: f64 = 1.4;
const PUSH_UP: f64 = 0.4;
const PUSH_BLOCKED: f64 = 0.5;
/// Steel: armor reduces it, a shield facing it blocks it.
const KIND: damage::Kind = damage::Kind::Physical;

pub const CONFIG: &str = "\
[soul_whirl]
# Phase 2, once it's below this share of its health (0 to 1; above it again, healed, it
# stops): it spins its sword around itself, when a player is within `range` blocks.
below_health = 0.5
# How likely it is picked against its other attacks (their weights add up; 0 turns it off).
weight = 1.0
range = 12.0
# Damage of each spin (armor and difficulty apply), and how many spins (at random).
damage = 10.0
min_spins = 2
max_spins = 3
";

pub struct Settings {
    pub below_health: f32,
    pub weight: f64,
    range: f64,
    damage: f32,
    min_spins: i32,
    max_spins: i32,
}

impl Settings {
    pub fn load() -> Self {
        let values = config::current(super::NAME);
        let key = |name: &str| format!("soul_whirl.{name}");
        let min_spins = values.ranged(&key("min_spins"), 2.0, 1.0, 10.0) as i32;
        Self {
            below_health: values.ranged(&key("below_health"), 0.5, 0.0, 1.0) as f32,
            weight: values.ranged(&key("weight"), 1.0, 0.0, 100.0),
            range: values.ranged(&key("range"), 12.0, 1.0, 64.0),
            damage: values.ranged(&key("damage"), 10.0, 0.0, 1000.0) as f32,
            min_spins,
            max_spins: (values.ranged(&key("max_spins"), 3.0, 1.0, 10.0) as i32).max(min_spins),
        }
    }
}

#[derive(Clone, Copy)]
enum Step {
    /// Calling the sword, which swings out to its side.
    Draw {
        left: i32,
        from: [f64; 3],
        to: [f64; 3],
    },
    WindUp {
        left: i32,
    },
    /// Spinning, at tick `t`.
    Spin {
        t: i32,
    },
    Shatter {
        left: i32,
    },
}

pub struct SoulWhirl {
    /// Who it goes after (`Ctx::aim_at`).
    focus: Option<u32>,
    settings: Settings,
    sword: Option<u32>,
    step: Step,
    /// The blade's height above its feet, and where it drifts while it spins (its target as
    /// the aim locked).
    blade: f64,
    chase: Option<[f64; 3]>,
    /// Its feet: the centre of the spin.
    centre: [f64; 3],
    /// The blade's heading (radians), and which way it turns (1 or -1).
    angle: f64,
    turn: f64,
    spins_left: i32,
    /// What this spin has hit.
    hit: HashSet<u32>,
}

impl SoulWhirl {
    /// Starts when a player (or what it's after) is within its range; None otherwise.
    /// `focus`: who it goes after (`Ctx::pick_target`); the nearest when it's gone.
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>) -> Option<Self> {
        let settings = Settings::load();
        let from = cx.position()?;
        let near = cx.fighters(settings.range);
        if near.is_empty() && cx.target_position(settings.range).is_none() {
            return None;
        }
        let [width, height] = cx.entity.dimensions(&*cx.host).unwrap_or([0.9, 3.5]);
        let blade = height * BLADE_AT;
        // Down (or up) to carry the blade at its target's level, unless that's in a wall.
        let target = cx.aim_at(focus, settings.range).unwrap_or(from);
        let level = [from[0], target[1] + BLADE_OVER_TARGET - blade, from[2]];
        let half = width / 2.0;
        let body = [
            level[0] - half,
            level[1] + 0.05,
            level[2] - half,
            level[0] + half,
            level[1] + height,
            level[2] + half,
        ];
        let open = !cx.level.has_collisions(&*cx.host, body).unwrap_or(true);
        let centre = if open { level } else { from };
        let span = (settings.max_spins - settings.min_spins + 1) as f64;
        let spins_left = settings.min_spins + (rng.unit() * span) as i32;
        let mut nbt = fx::item_display(SWORD, SCALE, GLOW, 1);
        fx::set_transformation(&mut nbt, upright_rotation(), [0.0, HILT_OFFSET, 0.0], SCALE);
        let sword = fx::summon_helper(
            cx.host,
            cx.dimension,
            "minecraft:item_display",
            lift(from, blade),
            nbt,
        );
        if let Some(eyes) = cx.eyes() {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.wither.ambient",
                eyes,
                3.0,
                0.7,
            );
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:block.respawn_anchor.charge",
                eyes,
                3.0,
                0.8,
            );
        }
        Some(Self {
            focus,
            settings,
            sword,
            step: Step::Draw {
                left: DRAW,
                from,
                to: centre,
            },
            blade,
            chase: None,
            centre,
            angle: rng.range(0.0, TAU),
            turn: if rng.unit() < 0.5 { 1.0 } else { -1.0 },
            spins_left,
            hit: HashSet::new(),
        })
    }

    /// The sword held out flat at `angle`, its hilt at the Wither.
    fn hold(&self, cx: &mut Ctx<'_>, angle: f64) {
        let Some(entity) = self.sword.and_then(|id| cx.host.entity(id)) else {
            return;
        };
        let dir = [angle.cos(), angle.sin()];
        let yaw = (-dir[0]).atan2(dir[1]).to_degrees() as f32;
        entity.teleport_to(cx.host, lift(self.centre, self.blade), Some([yaw, 90.0]));
    }

    /// The ring of its reach: blue, or orange once locked.
    fn telegraph(&self, cx: &mut Ctx<'_>, locked: bool, t: i32) {
        let Some(particles) = fx::particles() else {
            return;
        };
        let flame = if locked {
            particles.flame
        } else {
            particles.soul_fire_flame
        };
        let ring = fx::ring(lift(self.centre, self.blade), REACH, 40, t as f64 * 0.1);
        fx::points(cx.host, cx.level, flame, &ring);
    }

    /// Hits what the blade passed between headings `a0` and `a1` this tick.
    fn sweep(&mut self, cx: &mut Ctx<'_>, a0: f64, a1: f64) {
        let c = self.centre;
        let y = c[1] + self.blade;
        let min = [c[0] - REACH, y - HIT_BELOW, c[2] - REACH];
        let max = [c[0] + REACH, y + HIT_ABOVE + 2.0, c[2] + REACH];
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
            if pos[1] < y - HIT_BELOW || pos[1] > y + HIT_ABOVE {
                continue;
            }
            let (dx, dz) = (pos[0] - c[0], pos[2] - c[2]);
            let d = (dx * dx + dz * dz).sqrt();
            if d > REACH
                || self.hit.contains(&entity.id())
                || !passed(a0, a1, dz.atan2(dx)) && d > 1.0
            {
                continue;
            }
            self.hit.insert(entity.id());
            let from = lift(c, self.blade);
            let away = if d > 0.01 {
                [dx / d, dz / d]
            } else {
                [1.0, 0.0]
            };
            let (flat, up) = match guarding_against(&*cx.host, entity, from, KIND) {
                Some(slot) => {
                    block(cx.host, cx.level, entity, slot, self.settings.damage);
                    (PUSH_BLOCKED, 0.1)
                }
                None => {
                    let sword = self.sword.and_then(|id| cx.host.entity(id));
                    entity.hurt(
                        cx.host,
                        KIND.damage_type(true),
                        self.settings.damage,
                        sword.or(Some(cx.entity)),
                        Some(cx.entity),
                    );
                    (PUSH, PUSH_UP)
                }
            };
            entity.push(cx.host, [away[0] * flat, up, away[1] * flat]);
        }
    }

    /// It drifts toward its target while it spins, the blade with it (stopping short of
    /// walls, and close to the target).
    fn drift(&mut self, cx: &mut Ctx<'_>) {
        let Some(to) = self.chase else { return };
        let c = self.centre;
        let (dx, dz) = (to[0] - c[0], to[2] - c[2]);
        let d = (dx * dx + dz * dz).sqrt();
        if d <= DRIFT_STOP {
            return;
        }
        let next = [c[0] + dx / d * DRIFT, c[1], c[2] + dz / d * DRIFT];
        let [width, height] = cx.entity.dimensions(&*cx.host).unwrap_or([0.9, 3.5]);
        let half = width / 2.0;
        let body = [
            next[0] - half,
            next[1] + 0.05,
            next[2] - half,
            next[0] + half,
            next[1] + height,
            next[2] + half,
        ];
        if cx.level.has_collisions(&*cx.host, body).unwrap_or(true) {
            return;
        }
        cx.entity.teleport_to(cx.host, next, None);
        self.centre = next;
    }

    fn drop_sword(&mut self, host: &mut dyn ServerHost) {
        if let Some(id) = self.sword.take() {
            fx::discard_helper(host, id);
        }
    }

    fn wind_up(rng: &mut Rng) -> i32 {
        if rng.unit() < HOLD_CHANCE {
            HOLD + (rng.unit() * 10.0) as i32
        } else {
            WIND_UP_LATER + (rng.unit() * 6.0) as i32
        }
    }
}

impl Attack for SoulWhirl {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        if self.sword.is_none() {
            return Progress::Done;
        }
        let Some(particles) = fx::particles() else {
            return Progress::Done;
        };
        self.step = match self.step {
            Step::Draw { left, from, to } => {
                // It glides to its target's level as the sword swings out to its side, held
                // by nothing.
                let p = 1.0 - (left - 1) as f64 / DRAW as f64;
                let at = [
                    from[0] + (to[0] - from[0]) * p,
                    from[1] + (to[1] - from[1]) * p,
                    from[2] + (to[2] - from[2]) * p,
                ];
                cx.entity.teleport_to(cx.host, at, None);
                self.centre = at;
                self.hold(cx, self.angle - self.turn * (1.0 - p) * 1.5);
                if left <= 1 {
                    fx::sound(
                        cx.host,
                        cx.level,
                        "minecraft:item.trident.return",
                        lift(self.centre, self.blade),
                        2.0,
                        0.7,
                    );
                    let left = WIND_UP + (rng.unit() * WIND_UP_JITTER as f64) as i32;
                    Step::WindUp { left }
                } else {
                    Step::Draw {
                        left: left - 1,
                        from,
                        to,
                    }
                }
            }
            Step::WindUp { left } => {
                // The blade draws back a little, trembling, against its turn.
                let locked = left <= LOCK;
                let draw = -self.turn * 0.4 * (1.0 - (left as f64 / 40.0).min(1.0));
                self.hold(cx, self.angle + draw);
                if left % 2 == 0 {
                    self.telegraph(cx, locked, left);
                }
                if left == LOCK {
                    self.chase = cx.aim_at(self.focus, self.settings.range * 1.5);
                    fx::sound(
                        cx.host,
                        cx.level,
                        "minecraft:item.trident.return",
                        self.centre,
                        3.0,
                        0.6,
                    );
                }
                if left <= 1 {
                    self.angle += draw;
                    self.hit.clear();
                    fx::sound(
                        cx.host,
                        cx.level,
                        "minecraft:entity.player.attack.sweep",
                        self.centre,
                        4.0,
                        0.5,
                    );
                    fx::sound(
                        cx.host,
                        cx.level,
                        "minecraft:item.trident.riptide_2",
                        self.centre,
                        3.0,
                        0.8,
                    );
                    Step::Spin { t: 0 }
                } else {
                    Step::WindUp { left: left - 1 }
                }
            }
            Step::Spin { t } => {
                self.drift(cx);
                let step = self.turn * TAU / SPIN as f64;
                let (a0, a1) = (self.angle, self.angle + step);
                self.hold(cx, a1);
                self.sweep(cx, a0, a1);
                // A trail of soul fire behind the blade's tip.
                let tip = |a: f64| {
                    let c = lift(self.centre, self.blade);
                    [
                        c[0] + a.cos() * REACH * 0.9,
                        c[1],
                        c[2] + a.sin() * REACH * 0.9,
                    ]
                };
                if t % 2 == 0 {
                    self.telegraph(cx, true, t);
                }
                let trail = fx::line(tip(a0), tip(a1), 5);
                fx::points(cx.host, cx.level, particles.soul_fire_flame, &trail);
                self.angle = a1;
                if t + 1 < SPIN {
                    Step::Spin { t: t + 1 }
                } else {
                    self.spins_left -= 1;
                    if self.spins_left > 0 {
                        Step::WindUp {
                            left: Self::wind_up(rng),
                        }
                    } else {
                        fx::sound(
                            cx.host,
                            cx.level,
                            "minecraft:block.glass.break",
                            self.centre,
                            3.0,
                            0.5,
                        );
                        fx::sound(
                            cx.host,
                            cx.level,
                            "minecraft:entity.wither.hurt",
                            self.centre,
                            2.0,
                            0.5,
                        );
                        Step::Shatter { left: SHATTER }
                    }
                }
            }
            Step::Shatter { left } => {
                let c = lift(self.centre, self.blade);
                let tip = [
                    c[0] + self.angle.cos() * REACH,
                    c[1],
                    c[2] + self.angle.sin() * REACH,
                ];
                let line = fx::line(c, tip, 8);
                fx::points(cx.host, cx.level, particles.large_smoke, &line);
                if left == SHATTER {
                    fx::points(cx.host, cx.level, particles.soul_fire_flame, &line);
                }
                if left <= SHATTER - 2 {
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

/// Whether heading `a` lies in the sweep from `a0` to `a1` (either way round, under a turn).
fn passed(a0: f64, a1: f64, a: f64) -> bool {
    let (lo, hi) = if a1 >= a0 { (a0, a1) } else { (a1, a0) };
    let d = (a - lo).rem_euclid(TAU);
    d <= hi - lo
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spin_passes_everything_once() {
        let step = TAU / SPIN as f64;
        for k in 0..36 {
            let a = k as f64 * TAU / 36.0 - std::f64::consts::PI;
            for turn in [1.0, -1.0] {
                let start = 1.3;
                let hits = (0..SPIN)
                    .filter(|t| {
                        let a0 = start + turn * step * *t as f64;
                        passed(a0, a0 + turn * step, a)
                    })
                    .count();
                assert!((1..=2).contains(&hits), "{a} {turn} {hits}");
            }
        }
        assert!(LOCK < WIND_UP_LATER);
    }
}
