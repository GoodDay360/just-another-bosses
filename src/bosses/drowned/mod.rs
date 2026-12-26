//! The Drowned Captain, a captain who went down with his ship and could not leave it. A
//! mini-boss in two phases: its first shell (35% of the fight) is **The Drowned Captain**, its
//! second (65%) is **Admiral of the Sunken Fleet**.
//!
//! Its kit (`kit`) is all its own, built around **Anchor Chain**: it hurls an anchor on a chain
//! (Anchor Toss); if the anchor bites, the hooked player is hauled toward him and he reels in for
//! a slam — unless they strike the anchor's hitbox and sever the chain, which stumbles him for
//! the opening. Around it: **Undertow Pull** (a wide brine cone that drags its prey in),
//! **Trident Return** (a thrown trident that deals damage going out and coming back — shield the
//! return), **Bilge Burst** (soul brine bursting out around him) and **Barnacle Mines** (armed sea
//! mines that explode when stepped near). Above half health it uses Anchor Toss, Undertow Pull and
//! Trident Return; below half Bilge Burst and Barnacle Mines join in and every move turns up.
use crate::common::altar::{Altar, Trigger};
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use crate::common::neutral::profile::{Ability, Profile, Shape};

mod anchor;
mod bilge;
mod kit;
mod mines;
mod trident;
mod undertow;
mod rite;
mod rise;

// The moves reach the kit's shared palette and helpers through the boss module.
pub use kit::{
    danger, ground_at, hit_disc, landing, mark_points, score, warn_sound, BRASS, BRINE, BRINE_BLAST,
    DEPTH, LOCK,
};

pub const KIND: &str = "minecraft:drowned";
pub const NAME: &str = "drowned";
pub const MARKER: &str = "just_another_bosses.drowned_admiral";

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &[".S.", "S.S", "S@S", "S.S", ".S."],
    key: &[('S', "minecraft:spruce_planks")],
    trigger: Trigger::Offering("minecraft:heart_of_the_sea", 1),
};

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "drowned",
    title: "The Drowned Captain",
    description: "Lay the captain of the wreck to rest",
    icon: "minecraft:trident",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Altar(&ALTAR),
};

pub const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: "The Drowned Captain",
        bar_color: "blue",
        health_percent: 35.0,
        delay_seconds: None,
        death_line: "The sea takes me back... for now.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "I went down with my ship, and the sea would not let me rest.",
        text_color: "dark_aqua",
        // The shared size table (`common::sizes`) is the source of truth; this is its fallback.
        size: 1.54,
    },
    PhaseSpec {
        key: "phase_2",
        name: "Admiral of the Sunken Fleet",
        bar_color: "red",
        health_percent: 65.0,
        delay_seconds: Some(7.0),
        death_line: "My ship and crew can finally rest.",
        rise_title: "The Rift Opens",
        rise_subtitle: "Admiral of the Sunken Fleet",
        rise_line: "The Rift opens, and my whole sunken fleet answers.",
        text_color: "dark_aqua",
        size: 1.54,
    },
];

const ANCHOR_CUE: Cue = &[
    cue::layer(0, "item.trident.throw", 0.65, 2.6),
    cue::layer(3, "block.chain.place", 0.7, 2.2),
    cue::layer(10, "entity.drowned.ambient", 0.7, 2.0),
];
const UNDERTOW_CUE: Cue = &[
    cue::layer(0, "entity.drowned.ambient_water", 0.6, 2.8),
    cue::layer(4, "block.bubble_column.upwards_inside", 0.6, 2.4),
    cue::layer(12, "entity.generic.splash", 0.8, 2.0),
];
const TRIDENT_CUE: Cue = &[
    cue::layer(0, "item.trident.throw", 0.55, 3.0),
    cue::layer(5, "entity.drowned.shoot", 0.8, 2.2),
    cue::layer(12, "item.trident.riptide_2", 0.8, 2.4),
];
const BILGE_CUE: Cue = &[
    cue::layer(0, "block.bubble_column.whirlpool_inside", 0.6, 2.6),
    cue::layer(5, "entity.drowned.ambient", 0.7, 2.2),
    cue::layer(14, "entity.drowned.hurt", 0.8, 2.0),
];
const MINES_CUE: Cue = &[
    cue::layer(0, "block.chain.place", 0.9, 2.4),
    cue::layer(6, "block.conduit.ambient", 0.6, 2.2),
    cue::layer(14, "entity.drowned.shoot", 1.2, 2.0),
];

// The neutral brain reads these entries for which moves are available above and below half
// health and for their weights; the moves themselves are the kit's (`kit`), each with its own
// soundtrack there.
const ABILITIES: [Ability; 5] = [
    Ability {
        section: "anchor_toss",
        shape: Shape::Anchor,
        cue: ANCHOR_CUE,
        item: "minecraft:lodestone",
        color: [0.31, 0.76, 0.48],
        damage: 10.0,
        kind: Kind::Physical,
        blockable: false,
        radius: 3.0,
        count: 1,
        windup: 23,
        weight: 1.15,
        tease: true,
        early: true,
        sound: "minecraft:block.chain.place",
        summon: None,
        effect: None,
    },
    Ability {
        section: "undertow_pull",
        shape: Shape::Pull,
        cue: UNDERTOW_CUE,
        item: "minecraft:prismarine_shard",
        color: [0.31, 0.76, 0.48],
        damage: 10.0,
        kind: Kind::Soul,
        blockable: false,
        radius: 11.0,
        count: 1,
        windup: 18,
        weight: 1.0,
        tease: true,
        early: true,
        sound: "minecraft:entity.drowned.shoot",
        summon: None,
        effect: None,
    },
    Ability {
        section: "trident_return",
        shape: Shape::Volley,
        cue: TRIDENT_CUE,
        item: "minecraft:trident",
        color: [0.31, 0.76, 0.48],
        damage: 15.0,
        kind: Kind::Physical,
        blockable: true,
        radius: 2.5,
        count: 1,
        windup: 16,
        weight: 1.05,
        tease: true,
        early: true,
        sound: "minecraft:item.trident.throw",
        summon: None,
        effect: None,
    },
    Ability {
        section: "bilge_burst",
        shape: Shape::Nova,
        cue: BILGE_CUE,
        item: "minecraft:heart_of_the_sea",
        color: [0.31, 0.76, 0.48],
        damage: 12.0,
        kind: Kind::Soul,
        blockable: false,
        radius: 5.6,
        count: 1,
        windup: 16,
        weight: 0.9,
        tease: false,
        early: false,
        sound: "minecraft:entity.drowned.shoot",
        summon: None,
        effect: None,
    },
    Ability {
        section: "barnacle_mines",
        shape: Shape::Hex,
        cue: MINES_CUE,
        item: "minecraft:sea_lantern",
        color: [0.31, 0.76, 0.48],
        damage: 13.0,
        kind: Kind::Soul,
        blockable: false,
        radius: 2.9,
        count: 3,
        windup: 16,
        weight: 0.95,
        tease: false,
        early: false,
        sound: "minecraft:entity.generic.explode",
        summon: None,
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
    own_name: "The Drowned Captain",
    marker: MARKER,
    reach: 44.0,
    first_cooldown: 46,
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
    cadence_rate_above: 1.0,
    cadence_rate_below: 1.3,
    kit: Some(&kit::KIT),
};
