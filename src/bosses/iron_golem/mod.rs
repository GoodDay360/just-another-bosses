//! The Iron Warden, a village guardian that took Rift power without knowing what it was.
//!
//! A mini-boss: its first phase is a shell (25% of the fight), its second the real one (75%).
//! Its **Ironhide** (`ironhide`, `kit`): iron plates ride on its chest, back and shoulders; one
//! falls off at each health gate (75%, 50%, 25% of the phase) taking armor with it, and with
//! every plate gone it is exposed — its blows come faster and heavier. Around that its own moves
//! (`fist`, `plate_break`, `shield_wall`, `vine`): Fist Slam, Plate Break, Shield Wall (flank
//! it: hits from the front are swallowed while it cannot turn) and Vine Grasp (below half).
//! The legacy `ABILITIES` below are metadata for the neutral brain's pool weighting and the
//! shared profile tests; the kit does the fighting.
use crate::common::altar::{Altar, Trigger};
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use crate::common::neutral::profile::{Ability, Profile, Shape};

mod fist;
mod hit;
mod ironhide;
mod kit;
mod plate_break;
mod shield_wall;
mod vine;
mod rite;
mod rise;

pub const KIND: &str = "minecraft:iron_golem";
pub const NAME: &str = "iron_golem";
pub const MARKER: &str = "just_another_bosses.iron_oath";
/// The fight reach the profile and the moves share.
pub(crate) const REACH: f64 = 44.0;

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["MIM", "I@I", "MIM"],
    key: &[('I', "minecraft:iron_block"), ('M', "minecraft:mossy_cobblestone")],
    trigger: Trigger::Keystone("minecraft:carved_pumpkin"),
};

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "iron_golem",
    title: "The Iron Warden",
    description: "Release the guardian from its oath",
    icon: "minecraft:iron_block",
    head: None,
    tier: Tier::MiniBoss,
    encounter: Encounter::Altar(&ALTAR),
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
        size: 2.78,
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
        size: 2.78,
    },
];

const FIST_CUE: Cue = &[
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

const ABILITIES: [Ability; 4] = [
    Ability {
        section: "fist_slam",
        shape: Shape::Cleave,
        cue: FIST_CUE,
        item: "minecraft:iron_ingot",
        color: [0.78, 0.79, 0.84],
        damage: 17.0,
        kind: Kind::Physical,
        blockable: true,
        radius: 7.5,
        count: 1,
        windup: 12,
        weight: 1.1,
        tease: true,
        early: true,
        sound: "minecraft:entity.iron_golem.attack",
        summon: None,
        effect: None,
    },
    Ability {
        section: "plate_break",
        shape: Shape::Verdict,
        cue: VERDICT_CUE,
        item: "minecraft:anvil",
        color: [0.85, 0.72, 0.42],
        damage: 14.0,
        kind: Kind::Soul,
        blockable: false,
        radius: 6.9,
        count: 1,
        windup: 22,
        weight: 1.1,
        tease: true,
        early: true,
        sound: "minecraft:block.anvil.land",
        summon: None,
        effect: None,
    },
    Ability {
        section: "shield_wall",
        shape: Shape::Cage,
        cue: CAGE_CUE,
        item: "minecraft:iron_bars",
        color: [0.85, 0.66, 0.30],
        damage: 11.0,
        kind: Kind::Physical,
        blockable: false,
        radius: 7.5,
        count: 1,
        windup: 14,
        weight: 1.0,
        tease: false,
        early: true,
        sound: "minecraft:block.iron_trapdoor.close",
        summon: None,
        effect: None,
    },
    Ability {
        section: "vine_grasp",
        shape: Shape::Dash,
        cue: CHARGE_CUE,
        item: "minecraft:iron_block",
        color: [0.78, 0.79, 0.84],
        damage: 13.0,
        kind: Kind::Physical,
        blockable: true,
        radius: 5.6,
        count: 1,
        windup: 15,
        weight: 1.0,
        tease: false,
        early: false,
        sound: "minecraft:block.roots.break",
        summon: None,
        effect: None,
    },
];

pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    own_name: "The Iron Warden",
    marker: MARKER,
    reach: REACH,
    first_cooldown: 46,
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
    cadence_rate_above: 0.95,
    cadence_rate_below: 1.3,
    kit: Some(&kit::KIT),
};
