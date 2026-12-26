//! Pearl Endermite: the Endermite's boss version, a two-phase mini-boss: small, fast, and always
//! arriving through a pearl it should not have reached. At 35% the first body falls; the door
//! opens again and the Opened Door rises for the second phase.
//!
//! Its kit (`kit`) is all its own: **Gate Rush** (the signature Pearl Gates — it plants pearls
//! around its prey and rushes through them, bursting at each; break the pearls to close its
//! exits), **Blink Bite** (a bite lane from its nearest pearl; no pearl, no blink), **Debt Mark**
//! (a tracking circle that can be paid by a pearl inside it instead of by you), **Orbit Spin** (it
//! orbits its prey as a spinning blade) and **Burrow Bite** (it tunnels under the floor and
//! bursts up through the mark). Phase 1 uses only Gate Rush and Blink Bite; phase 2 above half
//! health adds Orbit Spin, and below half Debt Mark and Burrow Bite join in and every move turns
//! up. Pearls are planted by its arrival and by Gate Rush, and stand until struck, spent or
//! cleared when the fight ends.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::phases::PhaseSpec;

use crate::common::mob::profile::*;

mod bite;
mod burrow;
mod debt;
mod kit;
mod pearls;
mod rush;
mod spin;
mod rise;

// The moves reach the kit's shared palette and helpers through the boss module.
pub use kit::{
    apply_effect, danger, ground_at, hide, hit_disc, landing, look_puff, mark_points, score,
    show, warn_sound, DEEP, LOCK, MINT, PEARL, PEARL_BLAST,
};

pub const KIND: &str = "minecraft:endermite";
pub const NAME: &str = "endermite";
const TITLE: &str = "Pearl Endermite";

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["COC", "O@O", "COC"],
    key: &[('C', "minecraft:chiseled_stone_bricks"), ('O', "minecraft:obsidian")],
    trigger: Trigger::Offering("minecraft:ender_pearl", 4),
};

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "endermite",
    title: "Pearl Endermite",
    description: "Crush what the pearl let through",
    icon: "minecraft:ender_pearl",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Altar(&ALTAR),
};

pub const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: TITLE,
        bar_color: "purple",
        health_percent: 35.0,
        delay_seconds: None,
        death_line: "Not yet|I am not done coming through.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "You threw the pearl, and I came through the door it opened.",
        text_color: "dark_purple",
        // The shared size table (`common::sizes`) is the source of truth; this is its fallback.
        size: 4.5,
    },
    PhaseSpec {
        key: "phase_2",
        name: "Pearl Endermite: The Opened Door",
        bar_color: "red",
        health_percent: 65.0,
        delay_seconds: Some(6.0),
        death_line: "The pearl is dark, and the door is shut.",
        rise_title: "The Rift Opens",
        rise_subtitle: "The door opens again",
        rise_line: "Every pearl carries the door, and the Rift opens them all.",
        text_color: "dark_purple",
        size: 4.5,
    },
];

pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    title: TITLE,
    advancement: ADVANCEMENT,
    phases: &PHASES,
    reach: 40.0,
    first_cooldown: 40,
    spawn_chance: 0.0,
    natural_only: false,
    marker: "just_another_bosses.pearls_debt",
    rite: Some(&ALTAR),
    base_armor: 4.0,
    base_toughness: 1.0,
    melee_damage: 7.0,
    knockback: 0.2,
    health_scale: 60.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 2.0,
    effects: &[],
    defuse: false,
    abilities: &[],
    // Phase 1: Gate Rush and Blink Bite. Phase 2 above half health: Orbit Spin joins in. Below
    // half: all five.
    half_pool: &[0, 1, 3],
    phase1_pool: &[0, 1],
    gear: &[],
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::Portal,
        radius: 0.6,
        height: 0.6,
        every: 4,
    }),
    spawn_sound: "minecraft:entity.endermite.ambient",
    enrage_sound: "minecraft:entity.endermite.hurt",
    enrage_particle: P::Portal,
    death: DeathFx {
        particle: P::Portal,
        burst: P::ReversePortal,
        display: Some("minecraft:ender_pearl"),
        pieces: 12,
        sound: "minecraft:entity.endermite.death",
        glow: 0xaa55ff,
    },
    showpiece: crate::common::mob::profile::Showpiece {
        display: "minecraft:ender_eye",
        count: 2,
        radius: 1.2,
        height: 0.8,
        scale: 0.9,
        glow: 0xaa55ff,
        enrage_glow: 0xff55ff,
        spin: 0.20,
    },
    kit: Some(&kit::KIT),
};
