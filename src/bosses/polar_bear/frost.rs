//! Blizzard Aura and Ice Armor.
//!
//! **Blizzard Aura**: the bear roars and an 11-block blizzard field rises around it (a ring drawn
//! pale, locking deep blue; then its locked boundary stands for ~6 s). Inside the ring Cold builds
//! three times as fast (see `cold.rs`) and the blizzard pulses soul damage every second (80% at
//! the rim). Leave the ring.
//!
//! **Ice Armor**: the bear coats itself in blue ice for ~6 s: +10 armor and +5 toughness (vanilla
//! attribute modifiers, removed at the end or on clean-up) while the cold builds faster and the
//! aura tightens. **Fire melts it**: while the bear is burning the armor runs down twice as fast.
use mod_api::{AttributeModifier, AttributeOperation, Identifier, ModifierLifetime, ServerHost};

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::{cold, danger, ground_at, hit_disc, mark_points, score, warn_sound, FREEZE, FROST, GLINT, LOCK, NAME};

pub const CONFIG: &str = "\
[blizzard_aura]
# A blizzard field around the bear: inside its ring Cold builds three times as fast and it pulses
# soul damage every pulse_seconds. Leave the ring.
radius = 11.0
windup_seconds = 0.9
duration_seconds = 6.0
pulse_seconds = 1.0
pulse_damage = 7.5
cold = 15.0

[ice_armor]
# The bear coats itself in blue ice: +armor and toughness for duration_seconds while the cold
# builds faster and its aura tightens. While the bear burns, the armor runs down faster.
duration_seconds = 6.0
windup_seconds = 0.5
armor_bonus = 10.0
toughness_bonus = 5.0
fire_melt_multiplier = 2.0
";

const ARMOR_ID: &str = "just_another_bosses:ice_armor";
const TOUGH_ID: &str = "just_another_bosses:ice_armor_toughness";

// --- Blizzard Aura ---------------------------------------------------------------------------

const CALL: Score = &[
    hit(0, "entity.polar_bear.warning", 0.5, 4.5),
    hit(0, "block.powder_snow.place", 0.6, 3.5),
    roll(4, "entity.polar_bear.growl", 0.6, 3.2, 2, 6, 0.06),
];
const PULSE: Score = &[
    hit(0, "block.powder_snow.break", 0.7, 4.0),
    hit(0, "entity.polar_bear.ambient", 0.7, 3.5),
    hit(1, "entity.wind_charge.wind_burst", 1.2, 2.5),
];

#[derive(Clone, Copy)]
struct BlizzardSettings {
    radius: f64,
    windup: i32,
    duration: i32,
    pulse_every: i32,
    pulse_damage: f32,
    cold: f32,
}

impl BlizzardSettings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let ticks = |key: &str, default: f64| -> i32 {
            (v.ranged(key, default, 0.1, 30.0) * 20.0).round() as i32
        };
        let windup = ticks("blizzard_aura.windup_seconds", 0.9);
        Self {
            radius: v.ranged("blizzard_aura.radius", 11.0, 3.0, 16.0),
            windup: if enraged {
                (windup as f64 * 0.84).round() as i32
            } else {
                windup
            },
            duration: ticks("blizzard_aura.duration_seconds", 6.0).max(10),
            pulse_every: ticks("blizzard_aura.pulse_seconds", 1.0).max(6),
            pulse_damage: v.ranged("blizzard_aura.pulse_damage", 7.5, 0.0, 1000.0) as f32,
            cold: v.ranged("blizzard_aura.cold", 15.0, 0.0, 100.0) as f32,
        }
    }
}

enum BlizzardPhase {
    Wind { left: i32, total: i32, warned: bool },
    Storm { left: i32, pulse_in: i32 },
    Settle { left: i32 },
    Done,
}

pub struct BlizzardAura {
    settings: BlizzardSettings,
    k: f64,
    center: P,
    tick: i32,
    phase: BlizzardPhase,
    sound: Vec<(P, Playing)>,
}

impl BlizzardAura {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        _focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = BlizzardSettings::load(enraged);
        let center = ground_at(cx, cx.position()?);
        let total = tell::windup(rng, (settings.windup - 4).max(LOCK + 4), 5, 0.2).max(LOCK + 4);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, CALL);
        }
        Some(Self {
            settings,
            k,
            center,
            tick: 0,
            phase: BlizzardPhase::Wind {
                left: total,
                total,
                warned: false,
            },
            sound,
        })
    }
}

impl Attack for BlizzardAura {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let phase = std::mem::replace(&mut self.phase, BlizzardPhase::Done);
        self.phase = match phase {
            BlizzardPhase::Wind {
                left,
                total,
                mut warned,
            } => {
                let radius = self.settings.radius * self.k;
                let pts = mark_points(self.center, radius, left, total);
                danger(cx, &pts, left);
                if left % 3 == 0 {
                    let swirl = shape::ring(shape::up(self.center, 0.14), radius * 0.7, 18, left as f64 * 0.08);
                    look::draw(cx.host, cx.level, &Look::of(Pt::Snowflake).spread(0.15, 0.1, 0.15).count(1), &swirl, Tier::Ambient);
                }
                if !warned && left <= LOCK {
                    warned = true;
                    warn_sound(cx, "entity.polar_bear.warning", shape::up(self.center, 1.0), 2.0, 1.0);
                }
                if left <= 1 {
                    cold::set_blizzard(self.center, radius);
                    BlizzardPhase::Storm {
                        left: self.settings.duration,
                        pulse_in: 4,
                    }
                } else {
                    BlizzardPhase::Wind {
                        left: left - 1,
                        total,
                        warned,
                    }
                }
            }
            BlizzardPhase::Storm { left, mut pulse_in } => {
                let radius = self.settings.radius * self.k;
                cold::set_blizzard(self.center, radius);
                // The locked boundary of the blizzard.
                let ring = shape::ring(shape::up(self.center, 0.12), radius, 28, self.tick as f64 * 0.02);
                look::draw(cx.host, cx.level, &Look::dust(FREEZE, 1.8), &ring, Tier::Danger);
                if self.tick % 2 == 0 {
                    let inner = shape::ring(shape::up(self.center, 0.14), radius * 0.65, 16, -self.tick as f64 * 0.05);
                    look::draw(cx.host, cx.level, &Look::dust(FROST, 1.3), &inner, Tier::Ambient);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Snowflake).spread(radius * 0.6, 0.5, radius * 0.6).count(4),
                        shape::up(self.center, 1.5 * self.k),
                        Tier::Ambient,
                    );
                }
                pulse_in -= 1;
                if pulse_in <= 0 {
                    pulse_in = self.settings.pulse_every;
                    let blow = Blow::new(self.settings.pulse_damage, Kind::Soul).push(0.0, 0.15);
                    let _ = hit_disc(cx, self.center, radius, 3.5 * self.k, self.center, blow, 0.8);
                    for (entity, _) in strike::within(cx, self.center, radius, 3.5 * self.k) {
                        cold::add(cx, entity, self.settings.cold);
                    }
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Cloud).spread(0.3, 0.2, 0.3).count(2),
                        &shape::ring(shape::up(self.center, 0.4), radius * 0.7, 16, 0.0),
                        Tier::Show,
                    );
                    sound::play(cx.host, cx.level, "block.powder_snow.break", shape::up(self.center, 0.8), 2.0, 1.1, Tier::Show);
                    if let Some(eyes) = cx.eyes() {
                        self.sound.push((eyes, Playing::new(PULSE)));
                    }
                }
                if left <= 1 {
                    cold::clear_blizzard();
                    BlizzardPhase::Settle { left: 8 }
                } else {
                    BlizzardPhase::Storm {
                        left: left - 1,
                        pulse_in,
                    }
                }
            }
            BlizzardPhase::Settle { left } => {
                if left <= 1 {
                    BlizzardPhase::Done
                } else {
                    BlizzardPhase::Settle { left: left - 1 }
                }
            }
            BlizzardPhase::Done => BlizzardPhase::Done,
        };
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
        if matches!(self.phase, BlizzardPhase::Done) {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {
        cold::clear_blizzard();
    }
}

// --- Ice Armor -------------------------------------------------------------------------------

const COAT: Score = &[
    hit(0, "block.powder_snow.place", 0.5, 4.0),
    hit(0, "block.glass.break", 0.8, 3.5),
    hit(1, "entity.polar_bear.growl", 0.8, 3.0),
    roll(4, "block.snow.break", 0.7, 3.0, 3, 4, 0.05),
];

#[derive(Clone, Copy)]
struct ArmorSettings {
    duration: i32,
    windup: i32,
    armor_bonus: f64,
    toughness_bonus: f64,
    fire_mult: f64,
}

impl ArmorSettings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let ticks = |key: &str, default: f64| -> i32 {
            (v.ranged(key, default, 0.1, 30.0) * 20.0).round() as i32
        };
        let windup = ticks("ice_armor.windup_seconds", 0.5);
        Self {
            duration: ticks("ice_armor.duration_seconds", 6.0).max(10),
            windup: if enraged { (windup as f64 * 0.8).round() as i32 } else { windup },
            armor_bonus: v.ranged("ice_armor.armor_bonus", 10.0, 0.0, 30.0),
            toughness_bonus: v.ranged("ice_armor.toughness_bonus", 5.0, 0.0, 20.0),
            fire_mult: v.ranged("ice_armor.fire_melt_multiplier", 2.0, 1.0, 10.0),
        }
    }
}

enum ArmorPhase {
    Coat { left: i32, total: i32 },
    Up { left: i32, total: i32 },
    Done,
}

pub struct IceArmor {
    settings: ArmorSettings,
    k: f64,
    boss: u32,
    applied: bool,
    phase: ArmorPhase,
    sound: Vec<(P, Playing)>,
}

impl IceArmor {
    pub fn start(
        cx: &mut Ctx<'_>,
        _rng: &mut Rng,
        _focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = ArmorSettings::load(enraged);
        cx.position()?;
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, COAT);
        }
        let total = settings.windup.max(4);
        Some(Self {
            settings,
            k,
            boss: cx.entity.id(),
            applied: false,
            phase: ArmorPhase::Coat { left: total, total },
            sound,
        })
    }

    fn apply(&mut self, cx: &mut Ctx<'_>, on: bool) {
        let (Ok(armor_id), Ok(tough_id)) = (Identifier::parse(ARMOR_ID), Identifier::parse(TOUGH_ID)) else {
            return;
        };
        if on {
            cx.living.add_attribute_modifier(
                cx.host,
                "minecraft:armor",
                AttributeModifier::new(armor_id, self.settings.armor_bonus, AttributeOperation::AddValue),
                ModifierLifetime::Transient,
            );
            cx.living.add_attribute_modifier(
                cx.host,
                "minecraft:armor_toughness",
                AttributeModifier::new(tough_id, self.settings.toughness_bonus, AttributeOperation::AddValue),
                ModifierLifetime::Transient,
            );
            cold::set_ice_armor(true);
            self.applied = true;
        } else if self.applied {
            cx.living.remove_attribute_modifier(cx.host, "minecraft:armor", &armor_id);
            cx.living.remove_attribute_modifier(cx.host, "minecraft:armor_toughness", &tough_id);
            cold::set_ice_armor(false);
            self.applied = false;
        }
    }
}

impl Attack for IceArmor {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, ArmorPhase::Done);
        self.phase = match phase {
            ArmorPhase::Coat { left, total } => {
                let frac = 1.0 - left as f64 / total.max(1) as f64;
                if let Some(feet) = cx.position() {
                    let ring = shape::ring(shape::up(feet, 0.15), 0.8 + 1.4 * frac, 16, left as f64 * 0.12);
                    look::draw(cx.host, cx.level, &Look::dust(FROST, 1.5), &ring, Tier::Danger);
                    if left % 2 == 0 {
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::Snowflake).spread(0.9, 0.5, 0.9).count(3),
                            shape::up(feet, 1.2 * self.k),
                            Tier::Show,
                        );
                    }
                }
                if left <= 1 {
                    self.apply(cx, true);
                    let eyes = cx.eyes().unwrap_or([0.0; 3]);
                    impact::flash(cx.host, cx.level, eyes, GLINT, Tier::Show);
                    let up = self.settings.duration;
                    ArmorPhase::Up {
                        left: up,
                        total: up,
                    }
                } else {
                    ArmorPhase::Coat { left: left - 1, total }
                }
            }
            ArmorPhase::Up { left, total } => {
                // Burning melts the armor faster.
                let burning = cx.entity.fire_ticks(&*cx.host).unwrap_or(0) > 0;
                let mut step = 1;
                if burning {
                    let extra = (self.settings.fire_mult - 1.0).round() as i32;
                    step += extra.max(0);
                    if self.applied
                        && let Some(feet) = cx.position()
                        && left % 2 == 0
                    {
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::Cloud).spread(0.7, 0.5, 0.7).count(3),
                            shape::up(feet, 1.4 * self.k),
                            Tier::Show,
                        );
                    }
                }
                let _ = total;
                if left <= step {
                    self.apply(cx, false);
                    if let Some(feet) = cx.position() {
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::Snowflake).spread(1.0, 0.6, 1.0).count(10),
                            shape::up(feet, 1.2 * self.k),
                            Tier::Show,
                        );
                    }
                    ArmorPhase::Done
                } else {
                    ArmorPhase::Up {
                        left: left - step,
                        total,
                    }
                }
            }
            ArmorPhase::Done => ArmorPhase::Done,
        };
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
        if matches!(self.phase, ArmorPhase::Done) {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if self.applied {
            if let (Ok(armor_id), Ok(tough_id)) = (Identifier::parse(ARMOR_ID), Identifier::parse(TOUGH_ID))
                && let Some(living) = host.entity(self.boss).and_then(|e| host.living(e))
            {
                living.remove_attribute_modifier(host, "minecraft:armor", &armor_id);
                living.remove_attribute_modifier(host, "minecraft:armor_toughness", &tough_id);
            }
            self.applied = false;
        }
        cold::set_ice_armor(false);
    }
}
