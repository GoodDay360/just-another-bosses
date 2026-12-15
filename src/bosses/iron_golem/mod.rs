//! The Iron Warden, a village guardian that took Rift power without knowing what it was.
//!
//! A mini-boss: its first phase is a shell (25% of the fight), its second the real one (75%).
//! Identity: iron constructs and gravity. Phase 1 teases one wide sweep; phase 2 brings the
//! falling iron hammer, the closing cage of bars and the magnetic pull, then the charge.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use crate::common::neutral::profile::{Ability, Profile, Shape};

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
    title: "The Iron Warden",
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
        name: "The Iron Warden",
        bar_color: "yellow",
        health_percent: 25.0,
        delay_seconds: None,
        death_line: "The village is gone, but I cannot stop watching.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "I guard this village still, though only the graves are left.",
        text_color: "gold",
        size: 1.35,
    },
    PhaseSpec {
        key: "phase_2",
        name: "The Iron Warden",
        bar_color: "red",
        health_percent: 75.0,
        delay_seconds: Some(4.0),
        death_line: "At last, my watch is over.",
        rise_title: "Forged Anew",
        rise_subtitle: "With nothing left to guard, it keeps the graves.",
        rise_line: "There is nothing left to guard, so I guard the graves.",
        text_color: "gold",
        size: 1.55,
    },
];

const SWEEP_CUE: Cue = &[
    cue::layer(0, "entity.iron_golem.attack", 0.6, 2.6),
    cue::layer(3, "block.metal.place", 0.8, 1.8),
    cue::layer(6, "entity.player.attack.sweep", 1.2, 1.5),
];
const VERDICT_CUE: Cue = &[
    cue::layer(0, "block.anvil.place", 1.0, 2.4),
    cue::layer(4, "block.beacon.activate", 0.7, 2.0),
    cue::layer(10, "entity.iron_golem.step", 0.5, 2.2),
    cue::layer(20, "block.beacon.power_select", 0.8, 1.8),
];
const CAGE_CUE: Cue = &[
    cue::layer(0, "block.chain.place", 1.0, 2.4),
    cue::layer(5, "block.chain.place", 1.0, 1.8),
    cue::layer(9, "block.metal.place", 0.6, 2.2),
];
const CHARGE_CUE: Cue = &[
    cue::layer(0, "entity.iron_golem.step", 0.5, 2.6),
    cue::layer(4, "block.metal.place", 0.9, 1.8),
    cue::layer(8, "entity.iron_golem.attack", 0.8, 2.0),
];
const PULL_CUE: Cue = &[
    cue::layer(0, "block.beacon.activate", 0.6, 2.0),
    cue::layer(5, "entity.warden.sonic_charge", 0.8, 2.2),
    cue::layer(12, "block.beacon.power_select", 0.7, 1.8),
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
        section: "iron_verdict",
        shape: Shape::Verdict,
        cue: VERDICT_CUE,
        item: "minecraft:anvil",
        color: [0.85, 0.72, 0.42],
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
        section: "iron_cage",
        shape: Shape::Cage,
        cue: CAGE_CUE,
        item: "minecraft:iron_bars",
        color: [0.85, 0.66, 0.30],
        damage: 12.0,
        kind: Kind::Physical,
        blockable: false,
        radius: 4.5,
        count: 1,
        windup: 34,
        weight: 1.0,
        tease: false,
        early: true,
        sound: "minecraft:block.chain.place",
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
    own_name: "The Iron Warden",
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
