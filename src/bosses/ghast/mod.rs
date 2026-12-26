//! Wailing Ghast: the Ghast's boss version, a two-phase giant that never stops mourning. At 35%
//! the first body falls; the Rift opens, and the Endless Cry rises for the second phase.
//!
//! Its kit (`kit`) is all its own: **Wail Echo** (the signature — every tear repeats where its
//! prey stood a second earlier), **Sorrow Rain** (tears that overhead cover catches), **Mourning
//! Pull** (a cover-blocked inhale that drags you into a marked burst), **Grounded Wail** (a big
//! channel you break by wounding it, crashing it to the ground for a long opening) and **Sorrow
//! Bloom** (tears that open into rings of petal bursts). Phase 1 uses only Wail Echo and Sorrow
//! Rain; phase 2 above half health adds Sorrow Bloom, and below half health the two big grief
//! moves join in.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::phases::PhaseSpec;

use crate::common::mob::profile::*;

mod bloom;
mod echo;
mod kit;
mod pull;
mod rain;
mod wail;
mod rise;

// The moves reach the kit's shared palette and helpers through the boss module.
pub use kit::{
    clear_line, cover_above, danger, echo_points, ghost_draw, grounding_spot, hit_disc, landing,
    mark_points, score, tear_prop, warn_sound, GHOST, LOCK, TEAR, TEAR_BLAST,
};

pub const KIND: &str = "minecraft:ghast";
pub const NAME: &str = "ghast";
const TITLE: &str = "Wailing Ghast";

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["B.S.B", ".SSS.", "SS@SS", ".SSS.", "B.S.B"],
    key: &[('S', "minecraft:soul_soil"), ('B', "minecraft:bone_block")],
    trigger: Trigger::Keystone("minecraft:crying_obsidian"),
};

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "ghast",
    title: "Wailing Ghast",
    description: "End the grief that haunts the Nether.",
    icon: "minecraft:ghast_tear",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Altar(&ALTAR),
};

pub const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: TITLE,
        bar_color: "white",
        health_percent: 35.0,
        delay_seconds: None,
        death_line: "The grief quiets|The Rift keeps the loudest part of it.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "I have mourned the same loss since before the Rift was sealed.",
        text_color: "gray",
        // The shared size table (`common::sizes`) is the source of truth; this is its fallback.
        size: 1.75,
    },
    PhaseSpec {
        key: "phase_2",
        name: "Wailing Ghast: The Endless Cry",
        bar_color: "purple",
        health_percent: 65.0,
        delay_seconds: Some(7.0),
        death_line: "The crying stops, and at last the loss can rest.",
        rise_title: "The Rift Opens",
        rise_subtitle: "The endless cry returns",
        rise_line: "The Rift heard my grief and opened; now it will not close again.",
        text_color: "gray",
        size: 1.75,
    },
];

pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    title: TITLE,
    advancement: ADVANCEMENT,
    phases: &PHASES,
    reach: 48.0,
    first_cooldown: 45,
    spawn_chance: 0.0,
    natural_only: true,
    marker: "just_another_bosses.weeping_sky",
    rite: Some(&ALTAR),
    base_armor: 2.0,
    base_toughness: 1.0,
    melee_damage: 0.0,
    knockback: 0.0,
    health_scale: 50.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 0.0,
    effects: &["minecraft:fire_resistance"],
    defuse: false,
    abilities: &[],
    // Phase 1: Wail Echo and Sorrow Rain. Phase 2 above half health adds Sorrow Bloom; below
    // half health all five, with Mourning Pull and Grounded Wail joining in.
    half_pool: &[0, 1, 4],
    phase1_pool: &[0, 1],
    gear: &[],
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::Soul,
        radius: 1.5,
        height: 2.0,
        every: 5,
    }),
    spawn_sound: "minecraft:entity.ghast.ambient",
    enrage_sound: "minecraft:entity.ghast.scream",
    enrage_particle: P::Soul,
    death: DeathFx {
        particle: P::Soul,
        burst: P::LargeSmoke,
        display: Some("minecraft:ghast_tear"),
        pieces: 18,
        sound: "minecraft:entity.ghast.death",
        glow: 0xffffff,
    },
    showpiece: crate::common::mob::profile::Showpiece {
        display: "minecraft:ghast_tear",
        count: 3,
        radius: 2.8,
        height: 2.4,
        scale: 1.4,
        glow: 0xffffff,
        enrage_glow: 0xaa55ff,
        spin: 0.08,
    },
    kit: Some(&kit::KIT),
};
