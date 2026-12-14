//! Bogged Archer: the Bogged's boss version. A drowned archer in rotten chain, its quiver full
//! of spores and its feet in the fen's roots.
use mod_api::EquipmentSlot;

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use super::profile::*;

pub const KIND: &str = "minecraft:bogged";
pub const NAME: &str = "bogged";
const TITLE: &str = "Bogged Archer";

const RITE_BLOCK: &str = "minecraft:moss_block";
const OFFERING: &str = "minecraft:brown_mushroom";
const OFFERING_COUNT: u32 = 8;
const RITE: [[Option<&'static str>; 3]; 3] = super::profile::rite_grid(RITE_BLOCK);

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "bogged",
    title: "Bogged Archer",
    description: "Lay the fen's archer to rest",
    icon: "minecraft:brown_mushroom",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Rite {
        grid: RITE,
        note: super::profile::RITE_NOTE,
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

const CUE_VOLLEY: Cue = &[
    cue::layer(0, "entity.skeleton.shoot", 0.6, 3.0),
    cue::layer(0, "entity.bogged.ambient", 0.5, 2.0),
    cue::layer(6, "block.mushroom.break", 0.8, 1.5),
];
const CUE_FAN: Cue = &[
    cue::layer(0, "entity.skeleton.shoot", 0.5, 4.0),
    cue::layer(2, "entity.arrow.shoot", 0.6, 2.5),
    cue::layer(4, "entity.skeleton.shoot", 0.7, 2.0),
];
const CUE_POOL: Cue = &[
    cue::layer(0, "block.mushroom.place", 0.5, 2.5),
    cue::layer(0, "entity.bogged.step", 0.6, 2.0),
    cue::layer(10, "block.slime_block.place", 0.7, 1.5),
];
const CUE_WALL: Cue = &[
    cue::layer(0, "block.vine.break", 0.5, 2.5),
    cue::layer(0, "entity.bogged.hurt", 0.6, 2.0),
    cue::layer(8, "block.roots.break", 0.7, 1.8),
];
const CUE_PILLARS: Cue = &[
    cue::layer(0, "entity.bogged.ambient", 0.4, 3.0),
    cue::layer(4, "block.mushroom.break", 0.6, 2.0),
    cue::layer(12, "block.roots.break", 0.8, 1.5),
];

const ABILITIES: [Ability; 5] = [
    Ability {
        name: "mire_volley",
        cue: CUE_VOLLEY,
        pattern: Pattern::Volley(super::profile::VolleySpec {
            damage: 5.0,
            radius: 2.0,
            count: 3,
            interval: 10,
            speed: 1.0,
            kind: Kind::Physical,
            particle: P::Soul,
            display: Some("minecraft:arrow"),
            display_scale: 1.2,
            glow: 0x6b8f3a,
            blockable: true,
        }),
    },
    Ability {
        name: "mire_chain",
        cue: CUE_FAN,
        pattern: Pattern::Chain(super::profile::ChainSpec {
            damage: 5.0,
            radius: 1.9,
            count: 4,
            step_ticks: 5,
            warn: 4,
            kind: Kind::Physical,
            particle: P::Soul,
            display: Some("minecraft:arrow"),
            display_scale: 1.2,
            glow: 0x6b8f3a,
        }),
    },
    Ability {
        name: "spore_bloom",
        cue: CUE_POOL,
        pattern: Pattern::Pool(super::profile::PoolSpec {
            damage: 2.0,
            radius: 4.0,
            at_target: true,
            windup: 28,
            duration: 100,
            interval: 20,
            kind: Kind::Physical,
            particle: P::Soul,
            effect: "minecraft:poison",
            effect_duration: 60,
            effect_amplifier: 0,
            display: Some("minecraft:brown_mushroom"),
            display_scale: 1.6,
            glow: 0x6b8f3a,
        }),
    },
    Ability {
        name: "bog_wall",
        cue: CUE_WALL,
        pattern: Pattern::Wall(super::profile::WallSpec {
            damage: 8.0,
            width: 2.8,
            length: 12.0,
            height: 2.5,
            columns: 5,
            windup: 26,
            lock: 8,
            travel_ticks: 26,
            kind: Kind::Physical,
            particle: P::Soul,
            display: Some("minecraft:brown_mushroom"),
            display_scale: 1.4,
            glow: 0x6b8f3a,
        }),
    },
    Ability {
        name: "fungal_pillars",
        cue: CUE_PILLARS,
        pattern: Pattern::Pillar(super::profile::PillarSpec {
            damage: 9.0,
            radius: 2.4,
            rise: 2.5,
            height: 3.0,
            count: 3,
            aim: 22,
            lock: 8,
            rise_ticks: 16,
            spacing: 12,
            kind: Kind::Physical,
            particle: P::Soul,
            display: Some("minecraft:brown_mushroom"),
            display_scale: 1.6,
            glow: 0x6b8f3a,
        }),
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
    abilities: &ABILITIES,
    half_pool: &[0, 2],
    phase1_pool: &[],
    gear: &GEAR,
    offhand: None,
    offhand_name: None,
    aura: Some(super::profile::Aura {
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
    showpiece: super::profile::Showpiece {

        display: "minecraft:brown_mushroom",
        count: 3,
        radius: 1.8,
        height: 1.5,
        scale: 1.0,
        glow: 0x6b8f3a,
        enrage_glow: 0xb0ff66,
        spin: 0.10,
    },
};
