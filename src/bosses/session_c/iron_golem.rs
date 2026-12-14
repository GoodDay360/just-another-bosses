//! The Iron Oath, a village guardian that took Rift power without knowing what it was.
//!
//! A mini-boss: its first phase is a shell (25% of the fight), its second the real one (75%).
//! Phase 1 teases one wide sweep; phase 2 brings the ground, the iron and the pull.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use super::profile::{Ability, Profile, Shape};

pub const KIND: &str = "minecraft:iron_golem";
pub const NAME: &str = "iron_golem";
pub const MARKER: &str = "just_another_bosses.iron_oath";

// Two iron blocks and six carved pumpkins around the offering: a village's recipe, without
// asking for a full spare set of armor in ingots.
const RITE: [[Option<&'static str>; 3]; 3] = [
    [Some("minecraft:iron_block"), Some("minecraft:carved_pumpkin"), Some("minecraft:iron_block")],
    [Some("minecraft:carved_pumpkin"), None, Some("minecraft:carved_pumpkin")],
    [Some("minecraft:carved_pumpkin"), Some("minecraft:carved_pumpkin"), Some("minecraft:carved_pumpkin")],
];

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "iron_golem",
    title: "Warden of the Hearth",
    description: "Release the guardian from its oath",
    icon: "minecraft:iron_block",
    head: None,
    tier: Tier::MiniBoss,
    encounter: Encounter::Rite {
        grid: RITE,
        note: &[
            "Lay it flat on the ground",
            "Drop 8 iron ingots at the center",
        ],
        offering: Some(("minecraft:iron_ingot", 8)),
    },
};

const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: "The Iron Oath",
        bar_color: "yellow",
        health_percent: 25.0,
        delay_seconds: None,
        death_line: "The oath does not end with a body.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "The village is gone. The oath is not.",
        text_color: "gold",
        size: 1.35,
    },
    PhaseSpec {
        key: "phase_2",
        name: "The Iron Oath Unbound",
        bar_color: "red",
        health_percent: 75.0,
        delay_seconds: Some(4.0),
        death_line: "At last... the watch is over.",
        rise_title: "Reforged",
        rise_subtitle: "It has nothing left to guard, so it keeps the graves.",
        rise_line: "Nothing is left to guard. It guards the graves.",
        text_color: "gold",
        size: 1.55,
    },
];

const SWEEP_CUE: Cue = &[
    cue::layer(0, "entity.iron_golem.attack", 0.6, 2.4),
    cue::layer(2, "block.metal.place", 0.7, 1.6),
];
const SLAM_CUE: Cue = &[
    cue::layer(0, "block.anvil.land", 0.8, 2.4),
    cue::layer(3, "entity.iron_golem.step", 0.5, 2.0),
];
const VOLLEY_CUE: Cue = &[
    cue::layer(0, "block.metal.place", 1.2, 1.8),
    cue::layer(4, "entity.iron_golem.attack", 0.9, 1.6),
];
const CHARGE_CUE: Cue = &[
    cue::layer(0, "entity.iron_golem.step", 0.5, 2.4),
    cue::layer(4, "block.metal.place", 1.0, 1.6),
];
const PULL_CUE: Cue = &[
    cue::layer(0, "block.beacon.activate", 0.6, 1.8),
    cue::layer(5, "entity.warden.sonic_charge", 0.8, 2.0),
];

const ABILITIES: [Ability; 5] = [
    Ability {
        section: "sweep",
        shape: Shape::Cleave,
        cue: SWEEP_CUE,
        item: "minecraft:iron_ingot",
        color: [0.78, 0.79, 0.84],
        damage: 16.0,
        kind: Kind::Physical,
        blockable: true,
        radius: 5.5,
        count: 1,
        windup: 28,
        weight: 1.0,
        tease: true,
        early: true,
        sound: "minecraft:entity.iron_golem.attack",
        summon: None,
        effect: None,
    },
    Ability {
        section: "seismic_slam",
        shape: Shape::Slam,
        cue: SLAM_CUE,
        item: "minecraft:iron_block",
        color: [0.72, 0.73, 0.78],
        damage: 20.0,
        kind: Kind::Physical,
        blockable: false,
        radius: 6.5,
        count: 1,
        windup: 36,
        weight: 1.1,
        tease: false,
        early: true,
        sound: "minecraft:block.anvil.land",
        summon: None,
        effect: None,
    },
    Ability {
        section: "iron_volley",
        shape: Shape::Volley,
        cue: VOLLEY_CUE,
        item: "minecraft:iron_ingot",
        color: [0.72, 0.73, 0.78],
        damage: 8.0,
        kind: Kind::Physical,
        blockable: false,
        radius: 2.6,
        count: 4,
        windup: 34,
        weight: 1.0,
        tease: false,
        early: true,
        sound: "minecraft:block.metal.place",
        summon: None,
        effect: None,
    },
    Ability {
        section: "iron_charge",
        shape: Shape::Dash,
        cue: CHARGE_CUE,
        item: "minecraft:iron_block",
        color: [0.78, 0.79, 0.84],
        damage: 15.0,
        kind: Kind::Physical,
        blockable: true,
        radius: 2.6,
        count: 1,
        windup: 30,
        weight: 1.0,
        tease: false,
        early: false,
        sound: "minecraft:entity.iron_golem.attack",
        summon: None,
        effect: None,
    },
    Ability {
        section: "magnetic_nova",
        shape: Shape::Pull,
        cue: PULL_CUE,
        item: "minecraft:lodestone",
        color: [0.85, 0.64, 0.28],
        damage: 14.0,
        kind: Kind::Physical,
        blockable: false,
        radius: 9.0,
        count: 1,
        windup: 40,
        weight: 0.9,
        tease: false,
        early: false,
        sound: "minecraft:block.beacon.activate",
        summon: None,
        effect: None,
    },
];

pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    own_name: "The Iron Oath",
    marker: MARKER,
    reach: 44.0,
    first_cooldown: 60,
    fight_scale: 8.0,
    phases: &PHASES,
    abilities: &ABILITIES,
    armor: 14.0,
    toughness: 8.0,
    knockback: 1.0,
    worn_below_half: true,
    advancement: &ADVANCEMENT,
    weapon: None,
    weapon_enchantments: &[],
    death_color: [0.78, 0.79, 0.84],
    death_item: "minecraft:iron_block",
    voice: "minecraft:entity.iron_golem.attack",
    cadence_rate_above: 0.85,
    cadence_rate_below: 1.2,
};
