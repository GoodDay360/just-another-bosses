//! The Bonewright: a skeleton lord in old diamond armor, with a bow it never let fall.
//!
//! Only a summoned skeleton is a boss: the summon tags it with [`MARKER_TAG`], so ordinary
//! skeletons are left alone. For now it fights with a vanilla skeleton's own bow, made a boss's
//! bow: Power V, Punch II, Flame I, Infinity I and Unbreaking III. Its armor and its hide beneath
//! are the Hollow's (the zombie lord's): a full diamond set at 5–15% durability, and 10 base
//! armor with 4 toughness, so a broken set leaves it scarred, not bare.
//!
//! Summon one with:
//! `/summon minecraft:skeleton ~ ~ ~ {Tags:["just_another_bosses.bonewright"]}`
use std::sync::Arc;

use mod_api::{ActiveEffect, EquipmentSlot, Host, Identifier, ItemStack, ServerHost, Tag};

use crate::common::boss::{Boss, Ctx};
use crate::common::config;
use crate::common::fx;
use crate::common::health;
use crate::common::phases::{self, Bar, Phase, PhaseSpec};
use crate::common::rng::Rng;
use crate::common::speech;

pub const KIND: &str = "minecraft:skeleton";
/// Its config file's name: `config/just_another_bosses/skeleton.toml`.
pub const NAME: &str = "skeleton";

const OWN_NAME: &str = "The Bonewright";
const REACH: f64 = 40.0;
/// The fight's health, in times vanilla's: 25 x a skeleton's 20 HP = 500 effective HP for one
/// player, the Hollow's. It has a single phase (100% of that).
const FIGHT_SCALE: f64 = 25.0;
/// A vanilla skeleton's attributes, put back in `clean_up`.
const VANILLA_ARMOR: f64 = 2.0;
const VANILLA_TOUGHNESS: f64 = 0.0;
const VANILLA_KNOCKBACK: f64 = 0.0;
/// The tag a summon puts on the skeleton: only these are the boss, never a natural skeleton.
pub const MARKER_TAG: &str = "just_another_bosses.bonewright";
/// The diamond set it wears, with Protection V and Unbreaking I on every piece.
const ARMOR: [(&str, EquipmentSlot); 4] = [
    ("minecraft:diamond_helmet", EquipmentSlot::Head),
    ("minecraft:diamond_chestplate", EquipmentSlot::Chest),
    ("minecraft:diamond_leggings", EquipmentSlot::Legs),
    ("minecraft:diamond_boots", EquipmentSlot::Feet),
];
/// How long its armor lasts: 5–15% of a fresh piece, random per piece, as the Hollow's.
const ARMOR_REMAINING_MIN: f64 = 0.05;
const ARMOR_REMAINING_MAX: f64 = 0.15;
/// Durability every worn armor piece loses when it is hurt.
const ARMOR_WEAR: u32 = 4;
/// What each breaking piece says in chat.
const BREAK_LINES: [&str; 4] = [
    "The helm was another skull's crown.",
    "Bone cannot be armored for long.",
    "The dead walk on what is left.",
    "These feet have carried it far enough.",
];
/// The bow's enchantments: every one a bow takes, at its highest level (Infinity and Mending
/// cannot share a bow; the lord keeps the endless quiver).
const BOW_ENCHANTMENTS: [(&str, i32); 5] = [
    ("minecraft:power", 5),
    ("minecraft:punch", 2),
    ("minecraft:flame", 1),
    ("minecraft:infinity", 1),
    ("minecraft:unbreaking", 3),
];

/// A single phase (the whole fight).
const PHASES: [PhaseSpec; 1] = [PhaseSpec {
    key: "phase_1",
    name: OWN_NAME,
    bar_color: "white",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "The bow falls still|Even the dead must lie down.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "The dead are patient|It kept its last arrow for you.",
    text_color: "gray",
    size: 1.0,
}];

/// Its config file's default text.
pub fn config_text() -> String {
    let mut text = String::from(
        "# The Bonewright, a skeleton lord in old diamond armor.\n\
         # Saved changes apply within a second.\n\n[boss]\n",
    );
    text.push_str(&health::config(FIGHT_SCALE));
    text.push_str(Tuning::BOSS_TEXT);
    for phase in &PHASES {
        text.push('\n');
        text.push_str(&phase.config());
    }
    text
}

/// Whether `id` is the summoned skeleton (the marker tag), not a natural one.
pub fn is_marked(host: &dyn Host, id: u32) -> bool {
    host.entity(id)
        .and_then(|entity| entity.tags(host))
        .is_some_and(|tags| tags.iter().any(|tag| tag == MARKER_TAG))
}

/// The `[boss]` values its body needs.
struct Settings {
    tuning: Tuning,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(NAME);
        Self {
            tuning: Tuning::load(&values),
        }
    }
}

/// Every number that shapes the fight, loaded from the boss file so it can be retuned without
/// a rebuild.
#[derive(Clone)]
pub struct Tuning {
    pub base_armor: f64,
    pub base_toughness: f64,
    pub knockback: f64,
}

impl Tuning {
    const BOSS_TEXT: &str = "# The lord's own hide, beneath the plates.
base_armor = 10
base_toughness = 4
knockback_resistance = 1.0
";

    fn load(values: &config::Values) -> Self {
        Self {
            base_armor: values.ranged("boss.base_armor", 10.0, 0.0, 30.0),
            base_toughness: values.ranged("boss.base_toughness", 4.0, 0.0, 20.0),
            knockback: values.ranged("boss.knockback_resistance", 1.0, 0.0, 1.0),
        }
    }
}

pub struct Skeleton {
    id: u32,
    /// The first tick is still to come: make it persistent and mark its phase.
    loaded: bool,
    /// It died; its bar is gone, and no more ticking is needed.
    dead: bool,
    /// Its phase, read from the config again every so often so edits apply.
    cached: Option<Arc<Phase>>,
    cache_in: i32,
    bar: Bar,
    /// Its damage scale, from the phase and the players in the fight (`common::health`).
    scaling: health::Scaling,
    /// Which armor slots were still worn at the last check.
    worn: [bool; 4],
    /// Its health last tick, to see a hit land and wear the armor.
    last_health: f32,
    /// The gear's own randomness (the initial wear and Unbreaking).
    rng: Rng,
    settings: Settings,
    /// Ticks to reloading the config and setting its name again.
    refresh_in: i32,
}

impl Skeleton {
    pub fn new(id: u32) -> Self {
        Self {
            id,
            loaded: false,
            dead: false,
            cached: None,
            cache_in: 0,
            bar: Bar::default(),
            scaling: health::Scaling::with_scale(NAME, REACH, FIGHT_SCALE),
            worn: [false; 4],
            last_health: 0.0,
            rng: Rng::new(u64::from(id)),
            settings: Settings::load(),
            refresh_in: 0,
        }
    }

    fn current_phase(&mut self) -> Arc<Phase> {
        self.cache_in -= 1;
        match &self.cached {
            Some(phase) if self.cache_in > 0 => phase.clone(),
            _ => {
                let phase = Arc::new(phases::load_all(&PHASES, NAME).swap_remove(0));
                self.cached = Some(phase.clone());
                self.cache_in = 20;
                phase
            }
        }
    }

    /// The first tick: persistence, the phase tag a reload resumes, the gear, and the ward.
    fn load(&mut self, cx: &mut Ctx<'_>) {
        self.loaded = true;
        cx.entity.merge_nbt(cx.host, fx::persistent());
        if phases::saved_phase(&*cx.host, cx.entity).is_none() {
            phases::mark_phase(cx.host, cx.entity, 0);
            self.dress(cx);
            // Just summoned: its greeting, once (the phase tag keeps a reload from greeting again).
            self.greet(cx);
        } else {
            self.adopt_gear(cx);
        }
        self.resistance(cx);
        self.last_health = cx.living.health(&*cx.host).unwrap_or(0.0);
    }

    /// A fresh lord: the armor it was buried in, each piece at its own low durability (5–15%),
    /// and its bow.
    fn dress(&mut self, cx: &mut Ctx<'_>) {
        for (index, &(id, slot)) in ARMOR.iter().enumerate() {
            let remaining =
                ARMOR_REMAINING_MIN + self.rng.unit() * (ARMOR_REMAINING_MAX - ARMOR_REMAINING_MIN);
            if let Some(piece) = armored(cx.host, id, remaining) {
                let _ = cx.living.set_equipment(cx.host, slot, Some(piece));
                self.worn[index] = true;
            }
        }
        if let Some(bow) = bow(cx.host) {
            let _ = cx
                .living
                .set_equipment(cx.host, EquipmentSlot::MainHand, Some(bow));
        }
    }

    /// A reload: whatever survived the fight is still worn; nothing is re-fitted but the bow.
    fn adopt_gear(&mut self, cx: &mut Ctx<'_>) {
        for (index, &(id, slot)) in ARMOR.iter().enumerate() {
            self.worn[index] = cx
                .living
                .equipment(&*cx.host, slot)
                .is_some_and(|item| item.item().id(&*cx.host) == id);
        }
        let has_bow = cx
            .living
            .equipment(&*cx.host, EquipmentSlot::MainHand)
            .is_some_and(|item| item.item().id(&*cx.host) == "minecraft:bow");
        if !has_bow && let Some(bow) = bow(cx.host) {
            let _ = cx
                .living
                .set_equipment(cx.host, EquipmentSlot::MainHand, Some(bow));
        }
    }

    /// The hide beneath the plates, and the ward: fire resistance, so neither fire nor lava can
    /// burn the dead.
    fn resistance(&mut self, cx: &mut Ctx<'_>) {
        cx.living
            .set_attribute_base(cx.host, "minecraft:armor", self.settings.tuning.base_armor);
        cx.living.set_attribute_base(
            cx.host,
            "minecraft:armor_toughness",
            self.settings.tuning.base_toughness,
        );
        cx.living.set_attribute_base(
            cx.host,
            "minecraft:knockback_resistance",
            self.settings.tuning.knockback,
        );
        let Some(effect) = cx.host.effect_key("minecraft:fire_resistance") else {
            return;
        };
        let resistance = ActiveEffect::new(effect, -1, 0, true, false, false);
        cx.living.add_effect(cx.host, &resistance);
    }

    /// An armor piece that was worn and is now gone broke; say its line.
    fn check_breaks(&mut self, cx: &mut Ctx<'_>) {
        for (index, &(_, slot)) in ARMOR.iter().enumerate() {
            if !self.worn[index] {
                continue;
            }
            if cx.living.equipment(&*cx.host, slot).is_none() {
                self.worn[index] = false;
                self.say(cx, BREAK_LINES[index]);
            }
        }
    }

    /// A hit landed: every worn armor piece loses some of what little durability it has left.
    fn wear_armor(&mut self, cx: &mut Ctx<'_>) {
        for (index, &(_, slot)) in ARMOR.iter().enumerate() {
            if !self.worn[index] {
                continue;
            }
            let Some(mut piece) = cx.living.equipment(&*cx.host, slot) else {
                self.worn[index] = false;
                self.say(cx, BREAK_LINES[index]);
                continue;
            };
            // Unbreaking I turns aside half of the wear.
            if self.rng.unit() < 0.5 {
                continue;
            }
            let Some(max) = cx.host.max_damage(piece.item()) else {
                continue;
            };
            let damage = piece.damage().saturating_add(ARMOR_WEAR);
            if damage >= max {
                let _ = cx.living.set_equipment(cx.host, slot, None);
                self.worn[index] = false;
                self.say(cx, BREAK_LINES[index]);
            } else {
                piece.set_damage(damage);
                let _ = cx.living.set_equipment(cx.host, slot, Some(piece));
            }
        }
    }

    fn say(&self, cx: &mut Ctx<'_>, line: &str) {
        speech::say(cx.host, cx.entity, REACH, OWN_NAME, line, "gray");
    }

    /// The arrival: an old string and settling plates, and its first words.
    fn greet(&mut self, cx: &mut Ctx<'_>) {
        let phase = self.current_phase();
        speech::say(
            cx.host,
            cx.entity,
            REACH,
            phase.speaker(OWN_NAME),
            &phase.rise_line,
            &phase.text_color,
        );
        let Some(at) = cx.eyes() else {
            return;
        };
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.skeleton.ambient",
            at,
            3.0,
            0.6,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:item.armor.equip_diamond",
            at,
            2.0,
            0.7,
        );
        if let Some(particles) = fx::particles() {
            fx::burst(cx.host, cx.level, particles.soul, at, [1.2; 3], 0.05, 30);
        }
    }

    /// It died: its last words and its bar.
    fn die(&mut self, cx: &mut Ctx<'_>) {
        self.dead = true;
        self.bar.remove(cx.host);
        health::clear(self.id);
        let phase = self.current_phase();
        speech::say(
            cx.host,
            cx.entity,
            REACH,
            phase.speaker(OWN_NAME),
            &phase.death_line,
            &phase.text_color,
        );
    }
}

impl Boss for Skeleton {
    fn tick(&mut self, cx: &mut Ctx<'_>) {
        if !self.loaded {
            self.load(cx);
        }
        let dead = cx
            .living
            .health(&*cx.host)
            .is_some_and(|health| health <= 0.0);
        if dead && !self.dead {
            self.die(cx);
        }
        if self.dead {
            return;
        }
        // A hit landed: the old armor takes its share of the wear.
        let health = cx.living.health(&*cx.host).unwrap_or(0.0);
        if health < self.last_health - 1e-4 {
            self.wear_armor(cx);
        }
        self.last_health = health;
        let phase = self.current_phase();
        self.bar.tick(cx, &phase);
        self.scaling.tick(cx, phase.health_share);
        self.refresh_in -= 1;
        if self.refresh_in <= 0 {
            self.refresh_in = 20;
            // Saved config edits apply within a second, like every other boss.
            self.settings = Settings::load();
            self.resistance(cx);
            phases::apply_name(cx.host, cx.entity, &phase);
        }
        self.check_breaks(cx);
        // The sun never burns through a helm, and the ward keeps what is left of it from fire.
        cx.entity.extinguish_fire(cx.host);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        self.bar.remove(host);
        health::clear(self.id);
        phases::forget(self.id);
        // The armor and bow stay with it: they are its, and what is left of them is part of the
        // fight across a reload. Only the transient fire resistance is undone.
        if let Some(living) = host.entity(self.id).and_then(|entity| host.living(entity)) {
            if let Some(effect) = host.effect_key("minecraft:fire_resistance") {
                living.remove_effect(host, effect);
            }
            living.set_attribute_base(host, "minecraft:armor", VANILLA_ARMOR);
            living.set_attribute_base(host, "minecraft:armor_toughness", VANILLA_TOUGHNESS);
            living.set_attribute_base(host, "minecraft:knockback_resistance", VANILLA_KNOCKBACK);
        }
    }
}

/// A piece of the diamond set, with Protection V and Unbreaking I, worn down to `remaining`.
fn armored(host: &mut dyn ServerHost, id: &str, remaining: f64) -> Option<ItemStack> {
    let id = Identifier::parse(id).ok()?;
    let mut piece = ItemStack::of(host.item_key(&id)?);
    let enchantments = fx::compound(vec![
        ("minecraft:protection", Tag::Int(5)),
        ("minecraft:unbreaking", Tag::Int(1)),
    ]);
    let Tag::Compound(patch) = fx::compound(vec![("minecraft:enchantments", enchantments)]) else {
        unreachable!()
    };
    let _ = piece.set_components(patch);
    worn_down(host, &mut piece, remaining);
    Some(piece)
}

/// The bow: every bow enchantment at its highest level, at full durability.
fn bow(host: &mut dyn ServerHost) -> Option<ItemStack> {
    let id = Identifier::parse("minecraft:bow").ok()?;
    let mut bow = ItemStack::of(host.item_key(&id)?);
    let enchantments = fx::compound(
        BOW_ENCHANTMENTS
            .iter()
            .map(|&(id, level)| (id, Tag::Int(level)))
            .collect(),
    );
    let Tag::Compound(patch) = fx::compound(vec![("minecraft:enchantments", enchantments)]) else {
        unreachable!()
    };
    let _ = bow.set_components(patch);
    Some(bow)
}

/// Sets `stack`'s damage so `remaining` of its maximum durability is left.
fn worn_down(host: &mut dyn ServerHost, stack: &mut ItemStack, remaining: f64) {
    let Some(max) = host.max_damage(stack.item()) else {
        return;
    };
    if max == 0 {
        return;
    }
    let damage = ((1.0 - remaining.clamp(0.0, 1.0)) * f64::from(max)).round() as u32;
    stack.set_damage(damage.min(max - 1));
}
