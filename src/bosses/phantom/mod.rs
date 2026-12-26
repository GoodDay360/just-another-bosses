//! Night Phantom: the Phantom's boss version. It hunts the sleepless from the dark sky.
//!
//! Its kit (`kit`) is all its own: **Shadow Dive** (the signature Sky Ambush — it vanishes and its
//! shadow slides after its prey before the Phantom drops onto the mark), **Sleepless Stare** (it
//! drops low and stares: look away or leave its ring, or strike it while it hovers low, twice
//! below half health), **Night Echo** (marked circles under the Phantom and its echoing
//! membranes, all dived together), **Perch** (a low, open hover: hit it to knock it out of the
//! air, or it shrieks and dives) and **Wing Gale** (a low gather that blasts a ring with one safe
//! gap around it). It is only low to the ground during its moves, and a hit while it is low
//! knocks it down for the opening. Its first phase uses Shadow Dive and Perch; in its second
//! phase Sleepless Stare joins above half health, and Night Echo and Wing Gale join below half
//! and every move turns up.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::phases::PhaseSpec;

use crate::common::mob::profile::*;

mod dive;
mod echo;
mod gale;
mod kit;
mod perch;
mod stare;
mod rise;

// The moves reach the kit's shared palette and helpers through the boss module.
pub use kit::{
    danger, daze, descend, hit_disc, knock_down, landing, mark_points, membrane, score, soar,
    struck, vanish, warn_sound, DUSK, HOVER, LOCK, MOON, NIGHT_BLAST, SHADE,
};

pub const KIND: &str = "minecraft:phantom";
pub const NAME: &str = "phantom";
const TITLE: &str = "Night Phantom";

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["..W..", "..W..", "WW@WW", "..W..", "..W.."],
    key: &[('W', "minecraft:black_wool")],
    trigger: Trigger::Offering("minecraft:phantom_membrane", 4),
};

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "phantom",
    title: "Night Phantom",
    description: "Ground the phantom that hunts the sleepless.",
    icon: "minecraft:phantom_membrane",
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
        death_line: "The sky is light again|I cannot rest while the Rift holds my sky.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "I hunted the sleepless until I forgot what sleep was.",
        text_color: "dark_blue",
        // The shared size table (`common::sizes`) is the source of truth; this is its fallback.
        size: 5.0,
    },
    PhaseSpec {
        key: "phase_2",
        name: "Night Phantom: The Sleepless Sky",
        bar_color: "purple",
        health_percent: 65.0,
        delay_seconds: Some(6.5),
        death_line: "The night ends, and I can finally close my eyes.",
        rise_title: "The Rift Opens",
        rise_subtitle: "The sleepless sky returns",
        rise_line: "The Rift gave me a sky with no dawn, and it is opening wider.",
        text_color: "dark_blue",
        size: 5.0,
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
    marker: "just_another_bosses.wings_in_the_dark",
    rite: Some(&ALTAR),
    base_armor: 4.0,
    base_toughness: 1.0,
    melee_damage: 8.0,
    knockback: 0.3,
    health_scale: 25.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 2.0,
    effects: &["minecraft:fire_resistance"],
    defuse: false,
    abilities: &[],
    // Phase 1: Shadow Dive and Perch. Phase 2 above half adds Swoop Pass; Night Echo and Wing
    // Gale join below half.
    half_pool: &[0, 1, 3],
    phase1_pool: &[0, 3],
    gear: &[],
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::Soul,
        radius: 1.0,
        height: 1.0,
        every: 5,
    }),
    spawn_sound: "minecraft:entity.phantom.ambient",
    enrage_sound: "minecraft:entity.phantom.swoop",
    enrage_particle: P::Soul,
    death: DeathFx {
        particle: P::Soul,
        burst: P::LargeSmoke,
        display: Some("minecraft:phantom_membrane"),
        pieces: 14,
        sound: "minecraft:entity.phantom.death",
        glow: 0x5555ff,
    },
    showpiece: crate::common::mob::profile::Showpiece {
        display: "minecraft:phantom_membrane",
        count: 3,
        radius: 1.8,
        height: 1.6,
        scale: 1.1,
        glow: 0x5555ff,
        enrage_glow: 0xff3333,
        spin: 0.16,
    },
    kit: Some(&kit::KIT),
};
