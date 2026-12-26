//! Ancient Guardian: the Elder Guardian's boss version, a two-phase major boss found in Ocean
//! Monuments. No rite calls it.
//!
//! Its kit (`kit`) is all its own: **Hall Curse** (the signature: prismarine curse pylons) plants
//! strikeable pylons in a ring and channels the curse (Darkness and Mining Fatigue while any
//! pylon stands); break them all and the curse lifts and the Elder reels dazed. Around it:
//! **Beam Cross** (two crossing soul beams), **Tide Push** (a charged outward shove), **Deep
//! Pressure** (a crushing circle around it with one mint safe air pocket), **Whirlpool** (a
//! placed pull-and-pulse) and **Sweeping Beam** (a ray sweeping a wide sector). Phase 1 (25%)
//! only teases Hall Curse and
//! Beam Cross; at 25% the first body falls, the Rising Tide prelude gathers in the silence, and
//! the full kit rises: above half Hall Curse, Beam Cross and Tide Push; below half all six.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::phases::PhaseSpec;

use crate::common::mob::profile::*;

mod beam_cross;
mod curse;
mod kit;
mod pressure;
mod push;
mod pylons;
mod sweep;
mod whirl;
mod rite;

// The moves reach the kit's shared palette and helpers through the boss module.
pub use kit::{
    apply_effect, danger, ground_at, hit_disc, landing, mark_points, score, warn_sound, ABYSS,
    CURSE, DEEP_BLAST, GLINT, LOCK,
};

pub const KIND: &str = "minecraft:elder_guardian";
pub const NAME: &str = "elder_guardian";
const TITLE: &str = "Ancient Guardian";

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "elder_guardian",
    title: "Ancient Guardian",
    description: "Break the ancient guardian beneath the waves.",
    icon: "minecraft:heart_of_the_sea",
    head: None,
    tier: Tier::MajorBoss,
    encounter: Encounter::Lingering("It keeps watch in an Ocean Monument"),
};

pub const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: TITLE,
        bar_color: "blue",
        health_percent: 25.0,
        delay_seconds: None,
        death_line: "The deep still calls|You have broken my body, but the deep still needs a keeper.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "I have guarded these drowned halls since long before you came.",
        text_color: "dark_aqua",
        // The shared size table (`common::sizes`) is the source of truth; this is its fallback.
        size: 5.6,
    },
    PhaseSpec {
        key: "phase_2",
        name: TITLE,
        bar_color: "red",
        health_percent: 75.0,
        delay_seconds: Some(5.0),
        death_line: "My watch is over, and the drowned halls can finally rest.",
        rise_title: "The Deep Rises",
        rise_subtitle: "The ancient guardian returns",
        rise_line: "I took the Rift's power to keep this watch, and I will keep it.",
        text_color: "dark_blue",
        size: 5.6,
    },
];

pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    title: TITLE,
    advancement: ADVANCEMENT,
    phases: &PHASES,
    reach: 40.0,
    first_cooldown: 45,
    spawn_chance: 0.5,
    natural_only: false,
    marker: "just_another_bosses.tyrant_of_the_deep",
    rite: None,
    base_armor: 11.0,
    base_toughness: 5.0,
    melee_damage: 11.0,
    knockback: 0.8,
    health_scale: 12.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 8.0,
    effects: &["minecraft:water_breathing"],
    defuse: false,
    abilities: &[],
    // Phase 2 above half health: Hall Curse, Beam Cross and Tide Push. Below half: all six.
    half_pool: &[0, 1, 2],
    phase1_pool: &[0, 1],
    gear: &[],
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::Soul,
        radius: 1.5,
        height: 1.0,
        every: 4,
    }),
    spawn_sound: "minecraft:entity.elder_guardian.ambient",
    enrage_sound: "minecraft:entity.elder_guardian.curse",
    enrage_particle: P::Soul,
    death: DeathFx {
        particle: P::Soul,
        burst: P::Sonic,
        display: Some("minecraft:heart_of_the_sea"),
        pieces: 20,
        sound: "minecraft:entity.elder_guardian.death",
        glow: 0x33ffff,
    },
    showpiece: crate::common::mob::profile::Showpiece {
        display: "minecraft:heart_of_the_sea",
        count: 1,
        radius: 2.4,
        height: 2.2,
        scale: 1.4,
        glow: 0x33ffff,
        enrage_glow: 0xaa55ff,
        spin: 0.12,
    },
    kit: Some(&kit::KIT),
};
