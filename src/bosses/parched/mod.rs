//! Desert Parched: the Parched's boss version. A gilded archer the desert would not finish.
//!
//! Its kit (`kit`) is all its own, built around **The Debt**: it marks its prey with a Debt; every
//! bit of damage it takes meanwhile is repaid as homing arrows when the debt falls due — unless
//! the prey deals nothing, or turns the arrows back with a raised shield. Around it: **Bone
//! Shards** (a fanned fan of lanes), **Withering Volley** (arcing blighting arrows), **Sun Sweep**
//! (a curved row of solar bursts), **Mirage** (a vanishing sun-flash trick) and **Arrow Hail** (a
//! cluster of arrows falling together). Its first phase uses Debt Mark and Bone Shards; in its
//! second phase Withering Volley joins above half health, and Sun Sweep, Mirage and Arrow Hail
//! join below half and every move turns up.
use mod_api::EquipmentSlot;

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::phases::PhaseSpec;

use crate::common::mob::profile::*;

mod debt;
mod hail;
mod kit;
mod mirage;
mod shards;
mod sunsweep;
mod volley;
mod rise;

// The moves reach the kit's shared palette and helpers through the boss module.
pub use kit::{
    apply_effect, arrow, danger, ground_at, hit_disc, landing, mark_points, score, warn_sound,
    CRIMSON, DUE, GOLD, LOCK, SUN_BLAST,
};

pub const KIND: &str = "minecraft:parched";
pub const NAME: &str = "parched";
const TITLE: &str = "Desert Parched";

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &[".B.", "SSS", "S@S", "SSS", ".B."],
    key: &[('B', "minecraft:bone_block"), ('S', "minecraft:smooth_sandstone")],
    trigger: Trigger::Offering("minecraft:skull_pottery_sherd", 1),
};

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "parched",
    title: "Desert Parched",
    description: "Settle the debt the desert left behind.",
    icon: "minecraft:bone",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Altar(&ALTAR),
};

pub const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: TITLE,
        bar_color: "yellow",
        health_percent: 35.0,
        delay_seconds: None,
        death_line: "Not yet|The debt is not settled.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "The desert took my life, and I am here to collect its debt.",
        text_color: "gold",
        // The shared size table (`common::sizes`) is the source of truth; this is its fallback.
        size: 1.51,
    },
    PhaseSpec {
        key: "phase_2",
        name: "Desert Parched: The Dry Answer",
        bar_color: "red",
        health_percent: 65.0,
        delay_seconds: Some(7.0),
        death_line: "The debt is paid in full, and the sand keeps me.",
        rise_title: "The Rift Opens",
        rise_subtitle: "The debt comes due",
        rise_line: "The desert took my life, and the Rift gave me back the will to collect.",
        text_color: "gold",
        size: 1.51,
    },
];

const GEAR: [GearPiece; 2] = [
    GearPiece {
        slot: EquipmentSlot::Head,
        item: "minecraft:golden_helmet",
        name: "Crown of Dust",
        lore: &["The gilding outlived the king."],
        enchants: &[("minecraft:protection", 2), ("minecraft:unbreaking", 1)],
        color: None,
    },
    GearPiece {
        slot: EquipmentSlot::MainHand,
        item: "minecraft:bow",
        name: "The Dry Answer",
        lore: &["Every arrow is a mouthful of sand."],
        enchants: &[
            ("minecraft:power", 3),
            ("minecraft:punch", 1),
            ("minecraft:unbreaking", 2),
        ],
        color: None,
    },
];

pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    title: TITLE,
    advancement: ADVANCEMENT,
    phases: &PHASES,
    reach: 40.0,
    first_cooldown: 40,
    spawn_chance: 0.0,
    natural_only: false,
    marker: "just_another_bosses.suns_debt",
    rite: Some(&ALTAR),
    base_armor: 4.0,
    base_toughness: 2.0,
    melee_damage: 7.0,
    knockback: 0.1,
    health_scale: 25.0,
    vanilla_armor: 2.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 2.0,
    effects: &["minecraft:fire_resistance"],
    defuse: false,
    abilities: &[],
    // Phase 1: Debt Mark and Bone Shards. Phase 2 above half adds Withering Volley; Sun Sweep,
    // Mirage and Arrow Hail join below half.
    half_pool: &[0, 2, 4],
    phase1_pool: &[0, 2],
    gear: &GEAR,
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::Soul,
        radius: 1.0,
        height: 1.0,
        every: 5,
    }),
    spawn_sound: "minecraft:entity.parched.ambient",
    enrage_sound: "minecraft:entity.parched.hurt",
    enrage_particle: P::Soul,
    death: DeathFx {
        particle: P::Soul,
        burst: P::LargeSmoke,
        display: Some("minecraft:bone"),
        pieces: 16,
        sound: "minecraft:entity.parched.death",
        glow: 0xffdd88,
    },
    showpiece: crate::common::mob::profile::Showpiece {
        display: "minecraft:bone",
        count: 3,
        radius: 1.8,
        height: 1.6,
        scale: 1.1,
        glow: 0xffdd88,
        enrage_glow: 0xff6600,
        spin: 0.10,
    },
    kit: Some(&kit::KIT),
};
