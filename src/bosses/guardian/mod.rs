//! Tide Guardian: the Guardian's boss version, a two-phase watcher of the drowned hall with one
//! open eye. At 35% the first body is broken; the eye opens again and the Unblinking Eye rises
//! for the second phase.
//!
//! Its kit (`kit`) is all its own: **The Watchful Eye** — while its shell is sealed between moves
//! it cannot be hurt; every attack parts the shell for a moment (a bright eye glints at its face)
//! and that is when it can be struck. **Watchful Beam** (the signature: eye open while a wide beam
//! wedge charges and while it recovers after firing), **Blinding Flash** (a short soul cone that
//! blinds), **Tail Sweep** (an arc band lashed around it, the shell cracking open after),
//! **Spike Ring** (prisms erupt in a ring around it, then it peeks out) and **Retreat** (seals the
//! shell and glides out of reach). Phase 1 uses only Watchful Beam and Blinding Flash; phase 2
//! above half health adds Spike Ring, and below half health Tail Sweep and Retreat join in and
//! every move turns up.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::phases::PhaseSpec;

use crate::common::mob::profile::*;

mod beam;
mod flash;
mod gate;
mod kit;
mod retreat;
mod ring;
mod tail;
mod rise;

// The moves reach the kit's shared palette and helpers through the boss module.
pub use kit::{
    apply_effect, danger, eye_flag, glint, ground_at, landing, score, set_eye, warn_sound, CORAL,
    GLINT, LOCK, TIDE, TIDE_BLAST,
};

pub const KIND: &str = "minecraft:guardian";
pub const NAME: &str = "guardian";
const TITLE: &str = "Tide Guardian";
/// How far it looks for its prey (also the reach the shell watcher counts players within).
pub const REACH: f64 = 40.0;
/// 16 x a Guardian's 30 HP = 480 effective HP.
pub const FIGHT_SCALE: f64 = 16.0;

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["DPD", "P@P", "DPD"],
    key: &[('P', "minecraft:prismarine_bricks"), ('D', "minecraft:dark_prismarine")],
    trigger: Trigger::Keystone("minecraft:sea_lantern"),
};

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "guardian",
    title: "Tide Guardian",
    description: "End the watch kept beneath the tide.",
    icon: "minecraft:prismarine_shard",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Altar(&ALTAR),
};

pub const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: TITLE,
        bar_color: "blue",
        health_percent: 35.0,
        delay_seconds: None,
        death_line: "The shell is broken|The watch does not end with the shell.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "I kept this watch long after the drowned hall forgot me.",
        text_color: "dark_aqua",
        // The shared size table (`common::sizes`) is the source of truth; this is its fallback.
        size: 3.6,
    },
    PhaseSpec {
        key: "phase_2",
        name: "Tide Guardian: The Unblinking Eye",
        bar_color: "red",
        health_percent: 65.0,
        delay_seconds: Some(6.5),
        death_line: "My watch is over; the tide can keep it.",
        rise_title: "The Rift Opens",
        rise_subtitle: "The eye opens again",
        rise_line: "I watched this hall until the Rift watched back, and it does not blink.",
        text_color: "dark_aqua",
        size: 3.6,
    },
];

pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    title: TITLE,
    advancement: ADVANCEMENT,
    phases: &PHASES,
    reach: REACH,
    first_cooldown: 40,
    spawn_chance: 0.0,
    natural_only: true,
    marker: "just_another_bosses.drowned_watch",
    rite: Some(&ALTAR),
    base_armor: 5.0,
    base_toughness: 3.0,
    melee_damage: 9.0,
    knockback: 0.6,
    health_scale: FIGHT_SCALE,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 6.0,
    effects: &["minecraft:water_breathing"],
    defuse: false,
    abilities: &[],
    // Phase 1: Watchful Beam and Blinding Flash. Phase 2 above half health adds Spike Ring;
    // below half health all five.
    half_pool: &[0, 1, 3],
    phase1_pool: &[0, 1],
    gear: &[],
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::Soul,
        radius: 1.2,
        height: 1.0,
        every: 4,
    }),
    spawn_sound: "minecraft:entity.guardian.ambient",
    enrage_sound: "minecraft:entity.guardian.attack",
    enrage_particle: P::Soul,
    death: DeathFx {
        particle: P::Soul,
        burst: P::Electric,
        display: Some("minecraft:prismarine_shard"),
        pieces: 16,
        sound: "minecraft:entity.guardian.death",
        glow: 0x33ffff,
    },
    showpiece: crate::common::mob::profile::Showpiece {
        display: "minecraft:prismarine_crystals",
        count: 3,
        radius: 1.8,
        height: 1.2,
        scale: 1.0,
        glow: 0x33ffff,
        enrage_glow: 0xff8a5c,
        spin: 0.14,
    },
    kit: Some(&kit::KIT),
};
