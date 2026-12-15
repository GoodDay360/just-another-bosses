//! The Rift Seer, an enderman that carries part of the Rift in its stare.
//!
//! A normal boss whose identity is the stare and the rift: crossing slash wounds, a blink
//! strike, a giant eye that locks a tether on you, and (below half) a gravity well and a bloom
//! of eye-petals with safe gaps between them.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use crate::common::neutral::profile::{Ability, Profile, Shape};

pub const KIND: &str = "minecraft:enderman";
pub const NAME: &str = "enderman";
pub const MARKER: &str = "just_another_bosses.long_look";

// Obsidian and crying obsidian: the End's own stone would be unreachable while the End is
// sealed, and this boss's advancement is one of the seals.
const RITE: [[Option<&'static str>; 3]; 3] = [
    [Some("minecraft:obsidian"), Some("minecraft:crying_obsidian"), Some("minecraft:obsidian")],
    [Some("minecraft:crying_obsidian"), None, Some("minecraft:crying_obsidian")],
    [Some("minecraft:obsidian"), Some("minecraft:crying_obsidian"), Some("minecraft:obsidian")],
];

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "enderman",
    title: "The Rift Seer",
    description: "Slay the seer that cannot look away",
    icon: "minecraft:ender_eye",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Rite {
        grid: RITE,
        note: &[
            "Lay it flat on the ground",
            "Drop 4 ender pearls at the center",
        ],
        offering: Some(("minecraft:ender_pearl", 4)),
    },
};

const PHASES: [PhaseSpec; 1] = [PhaseSpec {
    key: "phase_1",
    name: "The Rift Seer",
    bar_color: "purple",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "Now I can finally look away.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "I saw what lies behind the Rift, and I cannot look away.",
    text_color: "dark_purple",
    size: 1.45,
}];

const CLEAVE_CUE: Cue = &[
    cue::layer(0, "entity.enderman.scream", 0.8, 2.4),
    cue::layer(3, "entity.player.attack.sweep", 1.1, 1.6),
    cue::layer(8, "entity.enderman.stare", 0.9, 1.6),
];
const STEP_CUE: Cue = &[
    cue::layer(0, "entity.enderman.teleport", 1.2, 2.2),
    cue::layer(4, "entity.enderman.stare", 0.8, 1.8),
    cue::layer(9, "entity.enderman.teleport", 0.7, 1.6),
];
const GAZE_CUE: Cue = &[
    cue::layer(0, "entity.enderman.stare", 0.9, 2.4),
    cue::layer(6, "entity.enderman.ambient", 1.4, 1.6),
    cue::layer(14, "block.respawn_anchor.charge", 0.7, 1.8),
];
const PULL_CUE: Cue = &[
    cue::layer(0, "block.portal.travel", 0.6, 2.4),
    cue::layer(6, "entity.enderman.stare", 0.9, 2.0),
    cue::layer(12, "block.portal.ambient", 0.6, 1.8),
];
const BLOOM_CUE: Cue = &[
    cue::layer(0, "entity.enderman.death", 0.7, 2.4),
    cue::layer(5, "block.portal.trigger", 0.6, 2.0),
    cue::layer(12, "entity.enderman.scream", 1.1, 1.8),
];

const ABILITIES: [Ability; 5] = [
    Ability {
        section: "void_cleave",
        shape: Shape::Cross,
        cue: CLEAVE_CUE,
        item: "minecraft:ender_eye",
        color: [0.55, 0.20, 0.85],
        damage: 13.0,
        kind: Kind::Physical,
        blockable: true,
        radius: 5.0,
        count: 2,
        windup: 24,
        weight: 1.0,
        tease: false,
        early: true,
        sound: "minecraft:entity.enderman.scream",
        summon: None,
        effect: None,
    },
    Ability {
        section: "rift_step",
        shape: Shape::Blink,
        cue: STEP_CUE,
        item: "minecraft:ender_pearl",
        color: [0.55, 0.20, 0.85],
        damage: 14.0,
        kind: Kind::Physical,
        blockable: true,
        radius: 2.6,
        count: 1,
        windup: 26,
        weight: 1.1,
        tease: false,
        early: true,
        sound: "minecraft:entity.enderman.teleport",
        summon: None,
        effect: None,
    },
    Ability {
        section: "long_look",
        shape: Shape::Gaze,
        cue: GAZE_CUE,
        item: "minecraft:ender_eye",
        color: [0.55, 0.20, 0.85],
        damage: 9.0,
        kind: Kind::Soul,
        blockable: false,
        radius: 2.8,
        count: 1,
        windup: 32,
        weight: 0.9,
        tease: false,
        early: true,
        sound: "minecraft:entity.enderman.stare",
        summon: None,
        effect: None,
    },
    Ability {
        section: "gravity_well",
        shape: Shape::Pull,
        cue: PULL_CUE,
        item: "minecraft:ender_pearl",
        color: [0.55, 0.20, 0.85],
        damage: 12.0,
        kind: Kind::Soul,
        blockable: false,
        radius: 9.0,
        count: 1,
        windup: 38,
        weight: 0.9,
        tease: false,
        early: false,
        sound: "minecraft:entity.enderman.stare",
        summon: None,
        effect: None,
    },
    Ability {
        section: "void_bloom",
        shape: Shape::Bloom,
        cue: BLOOM_CUE,
        item: "minecraft:ender_eye",
        color: [0.55, 0.20, 0.85],
        damage: 10.0,
        kind: Kind::Soul,
        blockable: false,
        radius: 7.0,
        count: 5,
        windup: 34,
        weight: 0.9,
        tease: false,
        early: false,
        sound: "minecraft:entity.enderman.death",
        summon: None,
        effect: None,
    },
];

pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    own_name: "The Rift Seer",
    marker: MARKER,
    reach: 46.0,
    first_cooldown: 60,
    fight_scale: 12.0,
    phases: &PHASES,
    abilities: &ABILITIES,
    armor: 6.0,
    toughness: 2.0,
    knockback: 0.3,
    worn_below_half: false,
    advancement: &ADVANCEMENT,
    weapon: None,
    weapon_enchantments: &[],
    death_color: [0.55, 0.2, 0.85],
    death_item: "minecraft:ender_pearl",
    voice: "minecraft:entity.enderman.scream",
    cadence_rate_above: 0.85,
    cadence_rate_below: 1.25,
};
