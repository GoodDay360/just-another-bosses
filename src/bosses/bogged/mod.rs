//! Bogged Archer: the Bogged's boss version. A drowned archer in rotten chain, its quiver full
//! of spores and its feet in the fen's roots. Its first phase is a false end: the fen gives it
//! back, and through the Rift it rises to keep its sunken oath.
//! Its kit (`kit`): Fen Rain, Rootsnare, Spore Bloom and, in its second wind, the Drowning Shot.
mod kit;
mod moves;
mod rise;
use mod_api::EquipmentSlot;

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::phases::PhaseSpec;

use crate::common::mob::profile::*;

pub const KIND: &str = "minecraft:bogged";
pub const NAME: &str = "bogged";
const TITLE: &str = "Bogged Archer";

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &[".R.R.", "RMMMR", ".M@M.", "RMMMR", ".R.R."],
    key: &[('R', "minecraft:mangrove_roots"), ('M', "minecraft:mud")],
    trigger: Trigger::Offering("minecraft:tipped_arrow", 4),
};

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "bogged",
    title: "Bogged Archer",
    description: "Lay the fen's archer to rest",
    icon: "minecraft:brown_mushroom",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Altar(&ALTAR),
};

const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: TITLE,
        bar_color: "green",
        health_percent: 35.0,
        delay_seconds: None,
        death_line: "The fen gives me back|The quiver is not empty yet.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "I drowned in this fen, and the Rift would not let me rest.",
        text_color: "dark_green",
        size: 2.0,
    },
    PhaseSpec {
        key: "phase_2",
        name: "Bogged Archer: The Sunken Oath",
        bar_color: "purple",
        health_percent: 65.0,
        delay_seconds: Some(7.0),
        death_line: "The fen is quiet, and the roots let me go.",
        rise_title: "The Rift Opens",
        rise_subtitle: "The sunken oath rises",
        rise_line: "The water never took me, and the Rift will not let me go under.",
        text_color: "dark_green",
        size: 2.0,
    },
];


const ARMOR: [GearPiece; 4] = [
    GearPiece {
        slot: EquipmentSlot::Head,
        item: "minecraft:chainmail_helmet",
        name: "Waterlogged Coif",
        lore: &["The fen keeps what it takes."],
        enchants: &[("minecraft:protection", 2), ("minecraft:unbreaking", 1)],
        color: None,
    },
    GearPiece {
        slot: EquipmentSlot::Chest,
        item: "minecraft:chainmail_chestplate",
        name: "Moss-Covered Byrnie",
        lore: &["Rust where the water reached."],
        enchants: &[("minecraft:protection", 2), ("minecraft:unbreaking", 1)],
        color: None,
    },
    GearPiece {
        slot: EquipmentSlot::Legs,
        item: "minecraft:chainmail_leggings",
        name: "Silt-Caked Greaves",
        lore: &["Every step a little deeper."],
        enchants: &[("minecraft:protection", 2), ("minecraft:unbreaking", 1)],
        color: None,
    },
    GearPiece {
        slot: EquipmentSlot::Feet,
        item: "minecraft:chainmail_boots",
        name: "Drowned March",
        lore: &["They never found the road again."],
        enchants: &[("minecraft:protection", 2), ("minecraft:unbreaking", 1)],
        color: None,
    },
];

const BOW: GearPiece = GearPiece {
    slot: EquipmentSlot::MainHand,
    item: "minecraft:bow",
    name: "The Fen's Answer",
    lore: &["Every arrow comes back greener."],
    enchants: &[
        ("minecraft:power", 3),
        ("minecraft:punch", 1),
        ("minecraft:unbreaking", 2),
    ],
    color: None,
};

const GEAR: [GearPiece; 5] = [ARMOR[0], ARMOR[1], ARMOR[2], ARMOR[3], BOW];

pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    title: TITLE,
    advancement: ADVANCEMENT,
    phases: &PHASES,
    reach: 40.0,
    first_cooldown: 45,
    spawn_chance: 0.0,
    natural_only: false,
    marker: "just_another_bosses.mirebound",
    rite: Some(&ALTAR),
    base_armor: 2.0,
    base_toughness: 2.0,
    melee_damage: 7.0,
    knockback: 0.1,
    health_scale: 30.0,
    vanilla_armor: 2.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 2.0,
    effects: &[],
    defuse: false,
    abilities: &[],
    // Phase 1: Fen Rain and Rootsnare. Phase 2: Spore Bloom joins above half health, the Drowning Shot below.
    half_pool: &[0, 1, 2],
    phase1_pool: &[0, 1],
    gear: &GEAR,
    offhand: None,
    offhand_name: None,
    aura: Some(crate::common::mob::profile::Aura {
        particle: P::Soul,
        radius: 0.9,
        height: 1.0,
        every: 6,
    }),
    spawn_sound: "minecraft:entity.bogged.ambient",
    enrage_sound: "minecraft:entity.bogged.hurt",
    enrage_particle: P::Soul,
    death: DeathFx {
        particle: P::Soul,
        burst: P::LargeSmoke,
        display: Some("minecraft:brown_mushroom"),
        pieces: 14,
        sound: "minecraft:entity.bogged.death",
        glow: 0x6b8f3a,
    },
    showpiece: crate::common::mob::profile::Showpiece {

        display: "minecraft:brown_mushroom",
        count: 3,
        radius: 1.8,
        height: 1.5,
        scale: 1.0,
        glow: 0x6b8f3a,
        enrage_glow: 0xb0ff66,
        spin: 0.10,
    },
    kit: Some(&kit::KIT),
};
