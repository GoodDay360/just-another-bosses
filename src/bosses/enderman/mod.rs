//! The Rift Seer, an enderman that carries part of the Rift in its stare. A mini-boss in two
//! phases: its first shell (35% of the fight) is **The Rift Seer**, its second (65%) is **The
//! Unblinking Eye**.
//!
//! Its kit (`kit`) is all its own: **Staring Tether** (the signature — a gaze tether that only
//! breaks on cover or water), **Blink Strike** (a blink beyond its prey and a crossing slash),
//! **Pillar Take** (obsidian pillars torn from the floor — terrain that can hide you from the
//! Gaze), **Rift Step** (a delayed blink onto your marked spot that bursts) and **Rift Bloom**
//! (a ring of eye-petals with safe gaps around it). Below half health each move turns up.
use crate::common::altar::{Altar, Trigger};
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use crate::common::neutral::profile::{Ability, Profile, Shape};

mod blink;
mod bloom;
mod kit;
mod pillars;
mod step;
mod take;
mod tether;
mod rite;
mod rise;

// The moves reach the kit's shared palette and helpers through the boss module.
pub use kit::{
    apply_effect, danger, gaze_clear, hit_disc, in_water, landing, look_puff, mark_points, score,
    warn_sound, FLARE, LOCK, RIFT_BLAST, VIOLET,
};

pub const KIND: &str = "minecraft:enderman";
pub const NAME: &str = "enderman";
pub const MARKER: &str = "just_another_bosses.long_look";

// Obsidian and crying obsidian: the End's own stone would be unreachable while the End is
// sealed, and this boss's advancement is one of the seals.
/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["O.O.O", ".....", "O.@.O", ".....", "O.O.O"],
    key: &[('O', "minecraft:obsidian")],
    trigger: Trigger::Offering("minecraft:ender_eye", 3),
};

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "enderman",
    title: "The Rift Seer",
    description: "Slay the seer that cannot look away",
    icon: "minecraft:ender_eye",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Altar(&ALTAR),
};

pub const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: "The Rift Seer",
        bar_color: "purple",
        health_percent: 35.0,
        delay_seconds: None,
        death_line: "You only shut one eye.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "I saw what lies behind the Rift, and I cannot look away.",
        text_color: "dark_purple",
        // The shared size table (`common::sizes`) is the source of truth; this is its fallback.
        size: 1.21,
    },
    PhaseSpec {
        key: "phase_2",
        name: "The Unblinking Eye",
        bar_color: "red",
        health_percent: 65.0,
        delay_seconds: Some(7.0),
        death_line: "Now I can finally look away.",
        rise_title: "The Rift Opens",
        rise_subtitle: "The Unblinking Eye",
        rise_line: "The Rift opens behind me, and nothing escapes my sight.",
        text_color: "dark_purple",
        size: 1.21,
    },
];

const TETHER_CUE: Cue = &[
    cue::layer(0, "entity.enderman.stare", 0.7, 2.4),
    cue::layer(4, "entity.enderman.ambient", 1.2, 1.8),
    cue::layer(14, "block.respawn_anchor.charge", 0.6, 2.0),
];
const BLINK_CUE: Cue = &[
    cue::layer(0, "entity.enderman.teleport", 0.8, 2.2),
    cue::layer(3, "entity.player.attack.sweep", 1.4, 1.6),
    cue::layer(8, "entity.enderman.scream", 1.2, 1.8),
];
const PILLAR_CUE: Cue = &[
    cue::layer(0, "block.stone.break", 0.6, 2.2),
    cue::layer(2, "entity.enderman.stare", 0.6, 2.0),
    cue::layer(10, "block.anvil.land", 0.7, 1.8),
];
const STEP_CUE: Cue = &[
    cue::layer(0, "block.portal.trigger", 0.8, 2.2),
    cue::layer(5, "entity.enderman.teleport", 0.9, 1.8),
    cue::layer(12, "block.portal.travel", 0.7, 2.0),
];
const BLOOM_CUE: Cue = &[
    cue::layer(0, "entity.enderman.death", 0.75, 2.4),
    cue::layer(6, "block.respawn_anchor.deplete", 0.7, 2.0),
    cue::layer(12, "entity.enderman.scream", 1.3, 1.8),
];

// The neutral brain reads these entries for which moves are available above and below half
// health and for their weights; the moves themselves are the kit's (`kit`), each with its own
// soundtrack there.
const ABILITIES: [Ability; 5] = [
    Ability {
        section: "staring_tether",
        shape: Shape::Gaze,
        cue: TETHER_CUE,
        item: "minecraft:ender_eye",
        color: [0.55, 0.20, 0.85],
        damage: 12.0,
        kind: Kind::Soul,
        blockable: false,
        radius: 3.8,
        count: 1,
        windup: 42,
        weight: 1.15,
        tease: true,
        early: true,
        sound: "minecraft:entity.enderman.stare",
        summon: None,
        effect: Some("minecraft:blindness"),
    },
    Ability {
        section: "blink_strike",
        shape: Shape::Blink,
        cue: BLINK_CUE,
        item: "minecraft:ender_pearl",
        color: [0.55, 0.20, 0.85],
        damage: 14.0,
        kind: Kind::Physical,
        blockable: true,
        radius: 2.8,
        count: 1,
        windup: 18,
        weight: 1.0,
        tease: true,
        early: true,
        sound: "minecraft:entity.enderman.teleport",
        summon: None,
        effect: None,
    },
    Ability {
        section: "pillar_take",
        shape: Shape::Verdict,
        cue: PILLAR_CUE,
        item: "minecraft:obsidian",
        color: [0.55, 0.20, 0.85],
        damage: 13.0,
        kind: Kind::Physical,
        blockable: false,
        radius: 2.4,
        count: 3,
        windup: 24,
        weight: 0.95,
        tease: true,
        early: true,
        sound: "minecraft:block.anvil.land",
        summon: None,
        effect: None,
    },
    Ability {
        section: "rift_step",
        shape: Shape::Cross,
        cue: STEP_CUE,
        item: "minecraft:ender_pearl",
        color: [0.55, 0.20, 0.85],
        damage: 11.0,
        kind: Kind::Soul,
        blockable: false,
        radius: 3.0,
        count: 1,
        windup: 22,
        weight: 0.9,
        tease: false,
        early: false,
        sound: "minecraft:block.portal.travel",
        summon: None,
        effect: None,
    },
    Ability {
        section: "rift_bloom",
        shape: Shape::Bloom,
        cue: BLOOM_CUE,
        item: "minecraft:ender_eye",
        color: [0.55, 0.20, 0.85],
        damage: 12.0,
        kind: Kind::Soul,
        blockable: false,
        radius: 2.0,
        count: 6,
        windup: 26,
        weight: 0.85,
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
    first_cooldown: 46,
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
    voice: "minecraft:enderman.scream",
    cadence_rate_above: 0.95,
    cadence_rate_below: 1.35,
    kit: Some(&kit::KIT),
};
