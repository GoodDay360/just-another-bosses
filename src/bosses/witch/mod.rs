//! The Coven Matriarch: the Witch's boss version. Her potions no longer fade. Two phases.
//!
//! Her fight is a risk-and-interruption puzzle: she plants a cauldron and channels **The Brew** —
//! break her channel with any hit and it spoils harmlessly while she reels; let it finish and the
//! flask lands as a curse. Around it she lobs arcing flasks whose pools linger (overhead cover
//! catches them before they reach the mark), raises a triangle of three brewing stands that hex
//! everyone inside, and vanishes behind a delayed flask. Milk lifts her hexes.
use crate::common::altar::{Altar, Trigger};
use mod_api::{ActiveEffect, EntityRef, EquipmentSlot, Host, ServerHost};

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::boss::{Attack, Boss, Ctx};
use crate::common::cine::budget::Tier as FxTier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Score, hit, roll};
use crate::common::cine::stage::{self, Column, Shockwave};
use crate::common::cine::tell::Palette;
use crate::common::phases::PhaseSpec;
use crate::common::rng::Rng;
use crate::common::sizes;
use crate::common::variant::{self, Brain, Variant, VariantSpec};
use crate::common::rite::RiteSpec;

mod brew;
mod circle;
mod toss;
mod vanish;
mod rite;

pub const KIND: &str = "minecraft:witch";
pub const NAME: &str = "witch";
pub const MARKER_TAG: &str = "just_another_bosses.witch";

const OWN_NAME: &str = "The Coven Matriarch";
const REACH: f64 = 36.0;
/// 16 x a witch's 26 HP = 416 effective HP: magic does the work, her body does not.
const FIGHT_SCALE: f64 = 16.0;

const POTION: &str = "minecraft:splash_potion";
const STAND: &str = "minecraft:brewing_stand";

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["..N..", ".SSS.", "NS@SN", ".SSS.", "..N.."],
    key: &[('N', "minecraft:nether_wart_block"), ('S', "minecraft:spruce_planks")],
    trigger: Trigger::Keystone("minecraft:cauldron"),
};

const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: OWN_NAME,
        bar_color: "purple",
        health_percent: 35.0,
        delay_seconds: None,
        death_line: "The cauldron tips, and the brew runs dry.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "I brewed these potions with power from the Rift, and they are mine.",
        text_color: "light_purple",
        // The shared size table (`common::sizes`) is the source of truth; this is its fallback.
        size: 1.54,
    },
    PhaseSpec {
        key: "phase_2",
        name: "The Unending Brew",
        bar_color: "green",
        health_percent: 65.0,
        delay_seconds: Some(7.0),
        death_line: "The cauldron is cold, and her brews are finally still.",
        rise_title: "The Rift Opens",
        rise_subtitle: "The Unending Brew",
        rise_line: "The Rift spills into the cauldron, and the brew starts over.",
        text_color: "light_purple",
        size: 1.54,
    },
];

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "witch",
    title: "The Coven Matriarch",
    description: "Break the hex that outlived its maker",
    icon: STAND,
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Altar(&ALTAR),
};

pub const RITE: RiteSpec = RiteSpec {
    name: NAME,
    kind: KIND,
    marker: MARKER_TAG,
    altar: &ALTAR,
    icon: STAND,
    glow: 0xA050B0,
    sound: "minecraft:entity.witch.ambient",
    show: Some(rite::coven_stirs),
};

// --- The palette: cauldron violet while a danger is still choosing, acid green once it locks ---

/// A danger still being aimed.
pub const VIOLET: u32 = 0x9B30FF;
/// A danger locked in: it lands where it is drawn.
pub const ACID: u32 = 0xE6FF8A;
/// Ticks a danger stays acid green before it lands.
pub const LOCK: i32 = 7;

pub const AIM: Look = Look::dust(VIOLET, 1.5);
pub const LOCKED: Look = Look::dust(ACID, 1.8);
pub const PALETTE: Palette = Palette::new(AIM, LOCKED, LOCK);

const ARRIVAL: Score = &[
    hit(0, "entity.witch.ambient", 0.55, 4.0),
    hit(4, "block.brewing_stand.brew", 0.55, 3.5),
    roll(8, "block.brewing_stand.brew", 0.5, 2.5, 6, 5, 0.07),
    hit(34, "entity.witch.ambient", 0.7, 3.5),
];
const DEATH: Score = &[
    hit(0, "entity.witch.death", 0.5, 4.0),
    hit(0, "block.brewing_stand.brew", 0.5, 4.0),
    roll(4, "entity.splash_potion.break", 0.6, 2.5, 4, 5, 0.08),
    hit(24, "entity.generic.extinguish_fire", 0.5, 3.0),
];

static SPEC: VariantSpec = VariantSpec {
    name: NAME,
    kind: KIND,
    own_name: OWN_NAME,
    reach: REACH,
    phases: &PHASES,
    advancement: &ADVANCEMENT,
    fight_scale: FIGHT_SCALE,
    vanilla_melee: 1.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    first_cooldown: 30,
    recovery_seconds: 1.1,
    base_armor: 7.0,
    base_toughness: 3.0,
    melee_damage: 11.0,
    knockback: 0.2,
    fire_resistance: false,
    icon: STAND,
    glow: 0xA050B0,
    transition_sound: "minecraft:entity.witch.ambient",
    death_sound: "minecraft:entity.witch.death",
};

pub fn is_marked(host: &dyn Host, id: u32) -> bool {
    crate::common::phases::is_marked(host, id, MARKER_TAG)
}

pub fn new(id: u32) -> Box<dyn Boss> {
    Box::new(Variant::new(id, &SPEC, Hex::new()))
}

pub fn config_text() -> String {
    let mut text = String::from(
        "# The Coven Matriarch, a witch whose brews kept working after the brewer was gone. Saved\n\
         # changes apply within a second.\n",
    );
    text.push_str(&variant::config_text(&SPEC));
    for phase in &PHASES {
        text.push('\n');
        text.push_str(&phase.config());
    }
    text.push_str(brew::CONFIG);
    text.push_str(toss::CONFIG);
    text.push_str(circle::CONFIG);
    text.push_str(vanish::CONFIG);
    text
}

// --- Shared helpers -------------------------------------------------------------------------

/// The boss's scale relative to this file's tuned constants: 1.0 at the shared table's scale for
/// her, more or less if the table is retuned. Attack radii, arcs and props multiply by it.
pub fn scaled(base: f64) -> f64 {
    base * sizes::scale_for(NAME, PHASES[0].key, PHASES[0].size) / PHASES[0].size
}

/// Draws a danger in the Matriarch's palette: violet while aiming, acid green once locked.
pub fn danger(cx: &mut Ctx<'_>, points: &[P], left: i32) {
    PALETTE.draw(cx, points, left);
}

/// Draws one `Look` once at `at` in `tier`.
pub fn look_puff(cx: &mut Ctx<'_>, look: &Look, at: P, tier: FxTier) {
    look::puff(cx.host, cx.level, look, at, tier);
}

/// A marked circle: the outer ring is the true hitbox and the inner ring grows to meet it as
/// `left` runs out (the last `LOCK` ticks in the locked look).
pub fn mark_points(at: P, radius: f64, left: i32, total: i32) -> Vec<P> {
    let ground = shape::up(at, 0.12);
    let n = ((radius * 8.0) as usize).clamp(12, 56);
    let mut points = shape::ring(ground, radius, n, 0.0);
    let grow = 1.0 - (left - 1).max(0) as f64 / total.max(1) as f64;
    let inner = (radius * grow).max(0.25);
    points.extend(shape::ring(
        ground,
        inner,
        ((n as f64) * grow) as usize + 4,
        left as f64 * 0.15,
    ));
    points
}

/// The ground under a spot where an attack will land: where `target` stands, snapped down.
pub fn landing(cx: &Ctx<'_>, target: P) -> P {
    cx.ground_below(shape::up(target, 0.5), 2.0, 6.0).unwrap_or(target)
}

/// Puts vanilla effects on `victims`: each `(effect, ticks, amplifier)`. Milk clears them.
pub fn hex(cx: &mut Ctx<'_>, victims: &[EntityRef], effects: &[(&str, i32, i32)]) {
    for &(name, ticks, amplifier) in effects {
        let Some(key) = cx.host.effect_key(name) else {
            continue;
        };
        let active = ActiveEffect::new(key, ticks.max(1), amplifier, false, true, true);
        for &entity in victims {
            if let Some(living) = cx.host.living(entity) {
                living.add_effect(cx.host, &active);
            }
        }
    }
}

/// The flask prop: a splash potion, glowing violet.
pub fn flask_prop(cx: &mut Ctx<'_>, at: P, scale: f32) -> Option<crate::common::cine::prop::Prop> {
    use crate::common::cine::prop::{Body, Pose, Prop, Style};
    Prop::spawn(
        cx.host,
        cx.dimension,
        Body::Item("minecraft:splash_potion"),
        at,
        [0.0, 0.0],
        Pose::sized(scale),
        Style::glowing(VIOLET as i32).glide(2),
    )
}

// --- The brain ------------------------------------------------------------------------------

struct Hex {
    last_target: Option<u32>,
    last_move: Option<u8>,
    circle_in: i32,
    aura_in: i32,
    /// Health at the end of her last tick: a rise she didn't earn with The Brew (vanilla's
    /// witch AI gulping healing potions) is rolled back.
    last_health: f32,
}

/// Healing the boss's own moves are about to apply this tick (settled in the brain's tick).
static HEAL_CREDIT: std::sync::Mutex<Vec<(u32, f32)>> = std::sync::Mutex::new(Vec::new());

/// Heals the Matriarch from The Brew, on credit so her brain lets its own heal through.
pub fn brew_heal(cx: &mut Ctx<'_>, amount: f32) {
    if amount <= 0.0 {
        return;
    }
    if cx.living.heal(cx.host, amount) {
        HEAL_CREDIT
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .push((cx.entity.id(), amount));
    }
}

impl Hex {
    fn new() -> Self {
        Self {
            last_target: None,
            last_move: None,
            circle_in: 0,
            aura_in: 0,
            last_health: 0.0,
        }
    }

    fn choose(&self, rng: &mut Rng, low: bool, phase: usize) -> u8 {
        let mut options: Vec<(u8, f64)> = vec![
            (0, if low { 1.5 } else { 1.25 }), // Cauldron Hex (The Brew)
            (1, 1.0),                          // Bottle Toss
            (3, if low { 0.95 } else { 0.7 }), // Vanish
        ];
        if phase == 0 {
            // Phase 1: the cauldron and the flasks, with the odd vanish.
            options = vec![(0, 1.25), (1, 1.0), (3, 0.7)];
        } else if self.circle_in <= 0 {
            options.push((2, if low { 1.1 } else { 0.85 })); // Coven Circle
        }
        if let Some(last) = self.last_move {
            for (move_, weight) in options.iter_mut() {
                if *move_ == last {
                    *weight *= 0.25;
                }
            }
        }
        let total: f64 = options.iter().map(|(_, w)| w).sum();
        let mut roll = rng.unit() * total;
        for (move_, weight) in &options {
            roll -= weight;
            if roll < 0.0 {
                return *move_;
            }
        }
        options.last().map_or(0, |(m, _)| *m)
    }
}

impl Brain for Hex {
    fn transition(
        &mut self,
        _from: usize,
    ) -> Option<Box<dyn crate::common::phases::Prelude>> {
        Some(Box::new(rite::UnendingBrew::new()))
    }

    fn dress(&mut self, cx: &mut Ctx<'_>) {
        let gear = [
            (POTION, EquipmentSlot::MainHand, "The Unbound Brew"),
            ("minecraft:potion", EquipmentSlot::OffHand, "Last Measure"),
        ];
        for (id, slot, name) in gear {
            if let Some(item) = variant::gear(cx.host, id, name, true) {
                let _ = cx.living.set_equipment(cx.host, slot, Some(item));
            }
        }
    }

    fn pick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, phase: usize) -> Option<Box<dyn Attack>> {
        let target = cx.pick_target(rng, REACH, self.last_target)?;
        self.last_target = Some(target.id());
        // Phase 2 fights with the full kit from the very start.
        let low = phase > 0;
        let move_ = self.choose(rng, low, phase);
        let k = scaled(1.0);
        let attack: Option<Box<dyn Attack>> = match move_ {
            0 => brew::Brew::start(cx, rng, target.id(), low, k)
                .map(|a| Box::new(a) as Box<dyn Attack>),
            1 => toss::BottleToss::start(cx, rng, target.id(), low, k)
                .map(|a| Box::new(a) as Box<dyn Attack>),
            2 => {
                let started = circle::CovenCircle::start(cx, rng, target.id(), low, k)
                    .map(|a| Box::new(a) as Box<dyn Attack>);
                if started.is_some() {
                    self.circle_in = 360;
                }
                started
            }
            _ => vanish::Vanish::start(cx, rng, target.id(), k)
                .map(|a| Box::new(a) as Box<dyn Attack>),
        };
        if attack.is_some() {
            self.last_move = Some(move_);
        }
        attack
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, _phase: usize) {
        // Vanilla witch AI drinks healing potions whenever it is hurt. Roll back any heal that
        // her own Brew didn't pay for, so players can actually bring her down.
        let health = cx.living.health(&*cx.host).unwrap_or(0.0);
        let credit = {
            let mut list = HEAL_CREDIT
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if let Some(pos) = list.iter().position(|(id, _)| *id == cx.entity.id()) {
                list.remove(pos).1
            } else {
                0.0
            }
        };
        if self.last_health > 0.0 && health > self.last_health + credit + 0.05 {
            let cap = cx.living.max_health(&*cx.host).unwrap_or(self.last_health);
            cx.living
                .set_health(cx.host, (self.last_health + credit).min(cap));
            for effect in ["minecraft:instant_health", "minecraft:regeneration"] {
                if let Some(key) = cx.host.effect_key(effect) {
                    cx.living.remove_effect(cx.host, key);
                }
            }
        }
        self.last_health = cx
            .living
            .health(&*cx.host)
            .unwrap_or(self.last_health)
            .max(0.0);
        if self.circle_in > 0 {
            self.circle_in -= 1;
        }
        self.aura_in -= 1;
        if self.aura_in <= 0 {
            self.aura_in = 4;
            let k = scaled(1.0);
            if let (Some(feet), Some(eyes)) = (cx.position(), cx.eyes()) {
                // Brew fumes curl up from her hem, and now and then a violet mote at her hand.
                let low = shape::up(feet, 0.4 * k);
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Witch).spread(0.45 * k, 0.25 * k, 0.45 * k).speed(0.02).count(2),
                    low,
                    FxTier::Ambient,
                );
                if rng.unit() < 0.3 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::tinted(Pt::Effect, VIOLET).spread(0.25, 0.25, 0.25).count(1),
                        eyes,
                        FxTier::Ambient,
                    );
                }
            }
        }
    }

    fn enter(&mut self, cx: &mut Ctx<'_>, _phase: usize) {
        let Some(feet) = cx.position() else {
            return;
        };
        let k = scaled(1.0);
        let at = shape::up(feet, 0.1);
        stage::play(
            cx.host,
            cx.dimension,
            stage::Sound::new(shape::up(feet, 1.4 * k), ARRIVAL),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(
                at,
                3.4 * k,
                0.8 * k,
                14,
                24,
                look::Look::of(Pt::Witch).spread(0.15, 0.35, 0.15),
            ),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(at, 5.2 * k, 18, Look::dust(VIOLET, 1.6)).trail(Look::of(Pt::LargeSmoke)),
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::LargeSmoke).spread(0.8 * k, 0.4, 0.8 * k).count(24),
            shape::up(feet, 0.5),
            FxTier::Show,
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Splash).spread(0.6, 0.3, 0.6).count(16),
            shape::up(feet, 0.9),
            FxTier::Show,
        );
    }

    fn rate(&self, phase: usize, health: f32) -> f64 {
        if phase == 0 {
            0.75
        } else if health > 0.5 {
            1.0
        } else {
            1.45
        }
    }

    fn death(&mut self, cx: &mut Ctx<'_>) {
        let Some(feet) = cx.position() else {
            return;
        };
        let k = scaled(1.0);
        let at = shape::up(feet, 0.1);
        stage::play(
            cx.host,
            cx.dimension,
            stage::Sound::new(shape::up(feet, 1.2), DEATH),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(
                at,
                4.0 * k,
                0.9 * k,
                18,
                30,
                Look::of(Pt::Witch).spread(0.2, 0.4, 0.2),
            ),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(at, 6.5 * k, 20, Look::dust(VIOLET, 1.8))
                .trail(Look::of(Pt::Splash)),
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::LargeSmoke).spread(1.0 * k, 0.5, 1.0 * k).count(30),
            shape::up(feet, 0.7),
            FxTier::Show,
        );
    }

    fn clean(&mut self, _host: &mut dyn ServerHost) {}
}
