//! Bogged Archer: the Bogged's boss version. A drowned archer in rotten chain, its quiver full
//! of spores and its feet in the fen's roots.
//! Its kit (`kit`): Fen Rain, Rootsnare, Spore Bloom and, in its second wind, the Drowning Shot.
mod kit;
mod moves;
use mod_api::EquipmentSlot;

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::phases::PhaseSpec;

use crate::common::mob::profile::*;

pub const KIND: &str = "minecraft:bogged";
pub const NAME: &str = "bogged";
const TITLE: &str = "Bogged Archer";

const RITE_BLOCK: &str = "minecraft:moss_block";
const OFFERING: &str = "minecraft:brown_mushroom";
const OFFERING_COUNT: u32 = 8;
const RITE: [[Option<&'static str>; 3]; 3] = crate::common::mob::profile::rite_grid(RITE_BLOCK);

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "bogged",
    title: "Bogged Archer",
    description: "Lay the fen's archer to rest",
    icon: "minecraft:brown_mushroom",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Rite {
        grid: RITE,
        note: crate::common::mob::profile::RITE_NOTE,
        offering: Some((OFFERING, OFFERING_COUNT)),
    },
};

const PHASE: PhaseSpec = PhaseSpec {
    key: "phase_1",
    name: TITLE,
    bar_color: "green",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "The Rift has let me go, and the fen can keep me.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "I drowned in this fen, and the Rift would not let me rest.",
    text_color: "dark_green",
    size: 2.0,
};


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
    phases: &[PHASE],
    reach: 40.0,
    first_cooldown: 70,
    spawn_chance: 0.05,
    natural_only: false,
    marker: "just_another_bosses.mirebound",
    rite: Some(RiteDef {
        block: RITE_BLOCK,
        offering: OFFERING,
        count: OFFERING_COUNT,
    }),
    base_armor: 1.0,
    base_toughness: 1.0,
    melee_damage: 4.0,
    knockback: 0.1,
    health_scale: 30.0,
    vanilla_armor: 2.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 2.0,
    effects: &[],
    defuse: false,
    abilities: &[],
    half_pool: &[0, 1, 2],
    phase1_pool: &[],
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
