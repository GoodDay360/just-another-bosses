//! The Drowned Admiral, a captain who went down with his ship and could not leave it.
//!
//! A normal boss: the trident and the anchor above half health; the undertow, the geysers and
//! his crew below it.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use super::profile::{Ability, Profile, Shape};

pub const KIND: &str = "minecraft:drowned";
pub const NAME: &str = "drowned";
pub const MARKER: &str = "just_another_bosses.drowned_admiral";

const RITE: [[Option<&'static str>; 3]; 3] = [
    [Some("minecraft:prismarine_bricks"), Some("minecraft:dark_prismarine"), Some("minecraft:prismarine_bricks")],
    [Some("minecraft:dark_prismarine"), None, Some("minecraft:dark_prismarine")],
    [Some("minecraft:prismarine_bricks"), Some("minecraft:dark_prismarine"), Some("minecraft:prismarine_bricks")],
];

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "drowned",
    title: "The Last Voyage",
    description: "Sink the captain who cannot drown",
    icon: "minecraft:trident",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Rite {
        grid: RITE,
        note: &[
            "Lay it flat on the ground",
            "Drop 4 prismarine shards at the center",
        ],
        offering: Some(("minecraft:prismarine_shard", 4)),
    },
};

const PHASES: [PhaseSpec; 1] = [PhaseSpec {
    key: "phase_1",
    name: "The Drowned Admiral",
    bar_color: "blue",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "The tide is still.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "The sea keeps what it takes. It kept me.",
    text_color: "dark_aqua",
    size: 1.55,
}];

const TRIDENT_CUE: Cue = &[
    cue::layer(0, "item.trident.throw", 1.0, 2.4),
    cue::layer(4, "entity.drowned.shoot", 0.8, 1.8),
];
const ANCHOR_CUE: Cue = &[
    cue::layer(0, "block.anvil.land", 0.9, 2.4),
    cue::layer(4, "entity.drowned.ambient", 0.7, 1.8),
];
const UNDERTOW_CUE: Cue = &[
    cue::layer(0, "entity.drowned.shoot", 0.9, 2.2),
    cue::layer(6, "block.conduit.activate", 0.7, 1.8),
];
const GEYSER_CUE: Cue = &[
    cue::layer(0, "block.conduit.attack.target", 0.9, 2.0),
    cue::layer(5, "entity.drowned.ambient", 0.8, 1.8),
];
const CREW_CUE: Cue = &[
    cue::layer(0, "entity.drowned.death", 0.8, 2.2),
    cue::layer(6, "entity.drowned.shoot", 0.6, 2.0),
];

const ABILITIES: [Ability; 5] = [
    Ability {
        section: "trident_volley",
        shape: Shape::Volley,
        cue: TRIDENT_CUE,
        item: "minecraft:trident",
        color: [0.28, 0.68, 0.72],
        damage: 10.0,
        kind: Kind::Physical,
        blockable: true,
        radius: 2.5,
        count: 3,
        windup: 30,
        weight: 1.1,
        tease: false,
        early: true,
        sound: "minecraft:item.trident.throw",
        summon: None,
        effect: None,
    },
    Ability {
        section: "anchor_slam",
        shape: Shape::Slam,
        cue: ANCHOR_CUE,
        item: "minecraft:nautilus_shell",
        color: [0.28, 0.68, 0.72],
        damage: 16.0,
        kind: Kind::Physical,
        blockable: false,
        radius: 5.5,
        count: 1,
        windup: 34,
        weight: 1.0,
        tease: false,
        early: true,
        sound: "minecraft:block.anvil.land",
        summon: None,
        effect: None,
    },
    Ability {
        section: "undertow",
        shape: Shape::Pull,
        cue: UNDERTOW_CUE,
        item: "minecraft:prismarine_shard",
        color: [0.28, 0.68, 0.72],
        damage: 12.0,
        kind: Kind::Physical,
        blockable: false,
        radius: 9.0,
        count: 1,
        windup: 36,
        weight: 0.9,
        tease: false,
        early: false,
        sound: "minecraft:entity.drowned.shoot",
        summon: None,
        effect: None,
    },
    Ability {
        section: "brine_geyser",
        shape: Shape::Hex,
        cue: GEYSER_CUE,
        item: "minecraft:prismarine_crystals",
        color: [0.28, 0.68, 0.72],
        damage: 9.0,
        kind: Kind::Soul,
        blockable: false,
        radius: 3.0,
        count: 3,
        windup: 34,
        weight: 1.0,
        tease: false,
        early: false,
        sound: "minecraft:block.conduit.attack.target",
        summon: None,
        effect: Some("minecraft:weakness"),
    },
    Ability {
        section: "drowned_crew",
        shape: Shape::Summon,
        cue: CREW_CUE,
        item: "minecraft:prismarine_shard",
        color: [0.28, 0.68, 0.72],
        damage: 0.0,
        kind: Kind::Physical,
        blockable: false,
        radius: 3.0,
        count: 3,
        windup: 22,
        weight: 0.8,
        tease: false,
        early: false,
        sound: "minecraft:entity.drowned.ambient",
        summon: Some("minecraft:drowned"),
        effect: None,
    },
];

const TRIDENT_ENCHANTMENTS: [(&str, i32); 2] = [
    ("minecraft:impaling", 3),
    ("minecraft:unbreaking", 2),
];

pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    own_name: "The Drowned Admiral",
    marker: MARKER,
    reach: 44.0,
    first_cooldown: 60,
    fight_scale: 24.0,
    phases: &PHASES,
    abilities: &ABILITIES,
    armor: 8.0,
    toughness: 3.0,
    knockback: 0.3,
    worn_below_half: false,
    advancement: &ADVANCEMENT,
    weapon: Some("minecraft:trident"),
    weapon_enchantments: &TRIDENT_ENCHANTMENTS,
    death_color: [0.28, 0.68, 0.72],
    death_item: "minecraft:prismarine_shard",
    voice: "minecraft:entity.drowned.ambient",
    cadence_rate_above: 0.9,
    cadence_rate_below: 1.2,
};
