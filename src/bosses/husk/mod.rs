mod cleave;
mod grip;
mod hit;
mod kit;
mod shroud;
mod thirst;
mod tomb;
mod rite;
mod rise;

use mod_api::EquipmentSlot;

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::phases::PhaseSpec;
use crate::common::mob::profile::*;

pub const KIND: &str = "minecraft:husk";
pub const NAME: &str = "husk";
const TITLE: &str = "Dune Husk";
/// The fight reach the profile and the moves share.
pub(crate) const REACH: f64 = 40.0;

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["..S..", ".S.S.", "S.@.S", ".S.S.", "..S.."],
    key: &[('S', "minecraft:chiseled_sandstone")],
    trigger: Trigger::Offering("minecraft:name_tag", 1),
};

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "husk",
    title: "Dune Husk",
    description: "Lay the desert's debt to rest",
    icon: "minecraft:dead_bush",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Altar(&ALTAR),
};

const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: TITLE,
        bar_color: "yellow",
        health_percent: 35.0,
        delay_seconds: None,
        death_line: "Not yet|The sand has not finished taking its due.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "The desert took everything from me, but it still owes me a debt.",
        text_color: "gold",
        size: 1.59,
    },
    PhaseSpec {
        key: "phase_2",
        name: "Dune Husk: The Thirst",
        bar_color: "red",
        health_percent: 65.0,
        delay_seconds: Some(7.0),
        death_line: "The debt is paid, and the desert can have what is left.",
        rise_title: "The Rift Opens",
        rise_subtitle: "The thirst returns",
        rise_line: "The desert took my name, but the Rift remembers what I am owed.",
        text_color: "gold",
        size: 1.59,
    },
];

const SAND: i32 = 0xd2b48c;

const GEAR: [GearPiece; 5] = [
    GearPiece {
        slot: EquipmentSlot::Head,
        item: "minecraft:leather_helmet",
        name: "Sun-Bleached Helm",
        lore: &["The dunes took the shine."],
        enchants: &[("minecraft:protection", 2), ("minecraft:unbreaking", 1)],
        color: Some(SAND),
    },
    GearPiece {
        slot: EquipmentSlot::Chest,
        item: "minecraft:leather_chestplate",
        name: "Sand-Worn Coat",
        lore: &["It has not been dry in years."],
        enchants: &[("minecraft:protection", 2), ("minecraft:unbreaking", 1)],
        color: Some(SAND),
    },
    GearPiece {
        slot: EquipmentSlot::Legs,
        item: "minecraft:leather_leggings",
        name: "Dune-Treader's Legs",
        lore: &["Every road ends in sand."],
        enchants: &[("minecraft:protection", 2), ("minecraft:unbreaking", 1)],
        color: Some(SAND),
    },
    GearPiece {
        slot: EquipmentSlot::Feet,
        item: "minecraft:leather_boots",
        name: "Thirsting Stride",
        lore: &["They never found water."],
        enchants: &[("minecraft:protection", 2), ("minecraft:unbreaking", 1)],
        color: Some(SAND),
    },
    GearPiece {
        slot: EquipmentSlot::MainHand,
        item: "minecraft:iron_sword",
        name: "The Last Drought",
        lore: &["It cuts what the sand could not."],
        enchants: &[
            ("minecraft:sharpness", 3),
            ("minecraft:knockback", 1),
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
    reach: REACH,
    first_cooldown: 40,
    spawn_chance: 0.0,
    natural_only: true,
    marker: "just_another_bosses.thirst_that_remains",
    rite: Some(&ALTAR),
    base_armor: 4.0,
    base_toughness: 2.0,
    melee_damage: 10.0,
    knockback: 0.4,
    health_scale: 25.0,
    vanilla_armor: 2.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 3.0,
    effects: &[],
    defuse: false,
    // Phase 1: Dry Cleave and Withering Grip. Phase 2 above half adds Dune Walk; Sand Tomb joins below half.
    abilities: &[],
    half_pool: &[0, 1, 2],
    phase1_pool: &[0, 1],
    gear: &GEAR,
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::Smoke,
        radius: 1.0,
        height: 1.0,
        every: 5,
    }),
    spawn_sound: "minecraft:entity.husk.ambient",
    enrage_sound: "minecraft:entity.husk.hurt",
    enrage_particle: P::Smoke,
    death: DeathFx {
        particle: P::Smoke,
        burst: P::LargeSmoke,
        display: Some("minecraft:dead_bush"),
        pieces: 16,
        sound: "minecraft:entity.husk.death",
        glow: 0xffdd88,
    },
    showpiece: crate::common::mob::profile::Showpiece {

        display: "minecraft:dead_bush",
        count: 3,
        radius: 1.8,
        height: 1.5,
        scale: 1.0,
        glow: 0xffdd88,
        enrage_glow: 0xff8800,
        spin: 0.08,
    },
    kit: Some(&kit::KIT),
};
