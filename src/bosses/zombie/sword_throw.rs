//! The Hollow's sword throw: it tears the diamond sword out of its hand, and a giant blade falls
//! out of the sky onto a player — two or three times, each onto a fresh marked ring — before it
//! tears back through the air into its hand. The lord stands still while the blade is out.
//!
//! The flying blade is an item display (a helper, tagged `FX_TAG`), not an item entity: a
//! vanilla client sees a sword without anything installed. The real sword is kept in this
//! attack from the throw to the final return, so its remaining durability comes back with it.
use mod_api::{Compound, EquipmentSlot, ItemStack, ServerHost, Tag};

use crate::common::boss::{Attack, Ctx, Progress, distance};
use crate::common::cue::{self, Cue, Playing};
use crate::common::damage::Kind;
use crate::common::fx;
use crate::common::rng::Rng;

use super::Tuning;

/// The display's scale: a giant's blade, not a tiny held item.
const SWORD_SCALE: f32 = 10.0;
/// The ability's signature.
const CUE: Cue = &[
    cue::layer(0, "entity.zombie.attack_iron_door", 0.7, 2.0),
    cue::layer(0, "item.trident.throw", 1.1, 1.5),
    cue::layer(0, "entity.arrow.shoot", 0.8, 1.2),
];

enum Phase {
    /// Hovering high above the mark, aiming.
    Aim {
        left: i32,
    },
    /// Falling, at tick `t`.
    Fall {
        t: i32,
    },
    /// Flying back to the hand, at tick `t`.
    Return {
        t: i32,
    },
    Done,
}

pub struct SwordThrow {
    boss: u32,
    /// The real sword, out of the hand until the final return.
    sword: Option<ItemStack>,
    /// Who it keeps coming down on.
    target: Option<u32>,
    /// The mark on the ground.
    spot: [f64; 3],
    display: Option<u32>,
    phase: Phase,
    /// Falls still to come after this one.
    drops_left: i32,
    cue: Playing,
    tick: i32,
    tuning: Tuning,
}

impl SwordThrow {
    pub fn new(
        boss: u32,
        sword: ItemStack,
        spot: [f64; 3],
        target: Option<u32>,
        drops: i32,
        tuning: Tuning,
    ) -> Self {
        Self {
            boss,
            sword: Some(sword),
            target,
            spot,
            display: None,
            phase: Phase::Aim {
                left: tuning.throw_aim,
            },
            drops_left: drops.clamp(tuning.throw_drops_min, tuning.throw_drops_max),
            cue: Playing::new(CUE),
            tick: 0,
            tuning,
        }
    }

    fn display(&mut self, cx: &mut Ctx<'_>, at: [f64; 3], rotation: [f32; 2]) {
        let display = match self.display.and_then(|id| cx.host.entity(id)) {
            Some(display) => display,
            None => {
                let nbt = display_nbt();
                let Some(id) =
                    fx::summon_helper(cx.host, cx.dimension, "minecraft:item_display", at, nbt)
                else {
                    return;
                };
                self.display = Some(id);
                if let Some(display) = cx.host.entity(id) {
                    display.teleport_to(cx.host, at, Some(rotation));
                }
                return;
            }
        };
        display.teleport_to(cx.host, at, Some(rotation));
    }

    /// Souls and smoke behind the blade.
    fn trail(&self, cx: &mut Ctx<'_>, at: [f64; 3]) {
        let Some(particles) = fx::particles() else {
            return;
        };
        fx::burst(cx.host, cx.level, particles.soul, at, [0.25; 3], 0.02, 4);
        fx::burst(cx.host, cx.level, particles.smoke, at, [0.2; 3], 0.01, 2);
    }

    /// The marked ring on the ground; orange in the last moment before impact.
    fn ring(&self, cx: &mut Ctx<'_>, warning: bool) {
        let Some(particles) = fx::particles() else {
            return;
        };
        let center = [self.spot[0], self.spot[1] + 0.05, self.spot[2]];
        let points = fx::ring(
            center,
            self.tuning.throw_radius,
            36,
            self.tick as f64 * 0.08,
        );
        let particle = if warning {
            particles.flame
        } else {
            particles.soul
        };
        fx::points(cx.host, cx.level, particle, &points);
    }

    fn land(&mut self, cx: &mut Ctx<'_>) {
        let [x, y, z] = self.spot;
        let min = [
            x - self.tuning.throw_radius,
            y - 2.0,
            z - self.tuning.throw_radius,
        ];
        let max = [
            x + self.tuning.throw_radius,
            y + 2.0,
            z + self.tuning.throw_radius,
        ];
        for entity in cx
            .level
            .entities_in(&*cx.host, min, max)
            .unwrap_or_default()
        {
            if !cx.hits(entity) || cx.host.living(entity).is_none() {
                continue;
            }
            if entity
                .position(&*cx.host)
                .is_some_and(|at| distance(at, self.spot) <= self.tuning.throw_radius)
            {
                Kind::Physical.hurt(
                    cx.host,
                    entity,
                    self.tuning.throw_damage,
                    Some(cx.entity),
                    Some(cx.entity),
                );
            }
        }
        if let Some(particles) = fx::particles() {
            fx::burst(
                cx.host,
                cx.level,
                particles.large_smoke,
                self.spot,
                [1.5; 3],
                0.1,
                50,
            );
            fx::burst(
                cx.host,
                cx.level,
                particles.soul_fire_flame,
                self.spot,
                [1.2; 3],
                0.1,
                30,
            );
            fx::burst(
                cx.host,
                cx.level,
                particles.explosion,
                self.spot,
                [0.5; 3],
                0.0,
                1,
            );
        }
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:item.trident.hit_ground",
            self.spot,
            2.5,
            0.7,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.zombie.attack_iron_door",
            self.spot,
            2.0,
            0.6,
        );
    }

    fn return_sword(&mut self, cx: &mut Ctx<'_>) {
        if let Some(id) = self.display.take() {
            fx::discard_helper(cx.host, id);
        }
        if let Some(sword) = self.sword.take() {
            let _ = cx
                .living
                .set_equipment(cx.host, EquipmentSlot::MainHand, Some(sword));
        }
    }
}

impl Attack for SwordThrow {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let Some(eyes) = cx.eyes() else {
            return Progress::Running;
        };
        self.cue.tick(cx.host, cx.level, eyes);
        self.tick += 1;
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Aim { left } => {
                let locked = left <= self.tuning.throw_lock;
                // The mark follows the target until the lock, then stays.
                if !locked && let Some(target) = cx.aim_at(self.target, self.tuning.throw_range) {
                    self.spot = cx.ground_below(target, 3.0, 10.0).unwrap_or(target);
                }
                let top = [
                    self.spot[0],
                    self.spot[1] + self.tuning.throw_height,
                    self.spot[2],
                ];
                self.display(cx, top, [0.0, 0.0]);
                self.ring(cx, locked);
                if left == self.tuning.throw_lock {
                    fx::sound(
                        cx.host,
                        cx.level,
                        "minecraft:item.trident.riptide_1",
                        self.spot,
                        3.0,
                        0.6,
                    );
                }
                if left <= 1 {
                    fx::sound(
                        cx.host,
                        cx.level,
                        "minecraft:item.trident.throw",
                        top,
                        3.0,
                        0.7,
                    );
                    Phase::Fall { t: 0 }
                } else {
                    Phase::Aim { left: left - 1 }
                }
            }
            Phase::Fall { t } => {
                let p = (t + 1) as f64 / self.tuning.throw_fall as f64;
                let at = [
                    self.spot[0],
                    self.spot[1] + self.tuning.throw_height * (1.0 - p * p),
                    self.spot[2],
                ];
                self.display(cx, at, [0.0, 0.0]);
                self.trail(cx, at);
                self.ring(cx, t >= (self.tuning.throw_fall - 8));
                if t + 1 >= self.tuning.throw_fall {
                    self.display(
                        cx,
                        [self.spot[0], self.spot[1] + 0.1, self.spot[2]],
                        [0.0, 0.0],
                    );
                    self.land(cx);
                    if self.drops_left > 1 {
                        self.drops_left -= 1;
                        Phase::Aim {
                            left: self.tuning.throw_aim,
                        }
                    } else {
                        Phase::Return { t: 0 }
                    }
                } else {
                    Phase::Fall { t: t + 1 }
                }
            }
            Phase::Return { t } => {
                if t == 0 {
                    fx::sound(
                        cx.host,
                        cx.level,
                        "minecraft:item.trident.return",
                        self.spot,
                        2.5,
                        0.8,
                    );
                }
                let p = ((t + 1) as f64 / self.tuning.throw_return as f64).min(1.0);
                let at = lerp(self.spot, eyes, p);
                self.display(cx, at, [0.0, 0.0]);
                self.trail(cx, at);
                if t + 1 >= self.tuning.throw_return {
                    self.return_sword(cx);
                    Phase::Done
                } else {
                    Phase::Return { t: t + 1 }
                }
            }
            Phase::Done => Phase::Done,
        };
        if matches!(self.phase, Phase::Done) {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(id) = self.display.take() {
            fx::discard_helper(host, id);
        }
        if let Some(sword) = self.sword.take()
            && let Some(living) = host
                .entity(self.boss)
                .and_then(|entity| host.living(entity))
            && living.equipment(&*host, EquipmentSlot::MainHand).is_none()
        {
            let _ = living.set_equipment(host, EquipmentSlot::MainHand, Some(sword));
        }
    }
}

fn display_nbt() -> Compound {
    let mut nbt = fx::item_display("minecraft:diamond_sword", SWORD_SCALE, 0, 0);
    nbt.insert("Glowing".into(), Tag::Byte(0));
    // The sword sprite's blade runs diagonally; the item display's `fixed` transform turns the
    // model 180° first, so its point ends up top-left. Roll it the other way (+135°) to point
    // the tip straight down.
    let Tag::Compound(transformation) = fx::compound(vec![
        (
            "left_rotation",
            fx::floats(&[0.0, 0.0, 0.923_879_5, 0.382_683_43]),
        ),
        ("right_rotation", fx::floats(&[0.0, 0.0, 0.0, 1.0])),
        ("translation", fx::floats(&[0.0, 0.0, 0.0])),
        ("scale", fx::floats(&[SWORD_SCALE; 3])),
    ]) else {
        unreachable!()
    };
    nbt.insert("transformation".into(), Tag::Compound(transformation));
    nbt
}

fn lerp(from: [f64; 3], to: [f64; 3], p: f64) -> [f64; 3] {
    [
        from[0] + (to[0] - from[0]) * p,
        from[1] + (to[1] - from[1]) * p,
        from[2] + (to[2] - from[2]) * p,
    ]
}
