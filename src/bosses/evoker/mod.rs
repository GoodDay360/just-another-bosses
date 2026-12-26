//! Rift Evoker: the Evoker's boss version, a two-phase mini-boss whose word outlived him.
//!
//! Phase 1 is the voice of the rite testing you with **Spoken Runes** (the signature: hold a lit
//! rune to silence it, or it erupts). At 25% the totem in its offhand takes the blow; the rite
//! carries on, and the full kit rises: runes, **Fang Chase** (a curving fang trail that turns
//! too slowly to follow a strafing target), **Fang Jaws** (two parallel fang walls closing inward
//! across a marked corridor around the prey), **Wololo** (a cover-clipped wedge of spoken
//! power), **Fang Ring** (the classic fang circle, answering twice below half health) and,
//! below half health, **Rite Unbound** (a double spiral of fangs unwinding from its feet). Its
//! moves, look, phase prelude, death and rite are its own.
mod chase;
mod kit;
mod jaws;
mod ring;
mod runes;
mod spiral;
mod wololo;

// The moves reach the kit's shared palette and helpers through the boss module.
pub use kit::{
    clear_line, danger, hex, hit_disc, landing, mark_points, rune_points, score, windup, ASH,
    JADE, LOCK,
};

use mod_api::EquipmentSlot;

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::phases::PhaseSpec;

use crate::common::mob::profile::*;

pub const KIND: &str = "minecraft:evoker";
pub const NAME: &str = "evoker";
const TITLE: &str = "Rift Evoker";

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["D.D.D", ".WWW.", "DW@WD", ".WWW.", "D.D.D"],
    key: &[('D', "minecraft:dark_oak_log"), ('W', "minecraft:dark_oak_planks")],
    trigger: Trigger::Offering("minecraft:totem_of_undying", 1),
};

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "evoker",
    title: "Rift Evoker",
    description: "Silence the voice that speaks for the Rift.",
    icon: "minecraft:totem_of_undying",
    head: None,
    tier: Tier::MiniBoss,
    encounter: Encounter::Altar(&ALTAR),
};

pub const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: TITLE,
        bar_color: "white",
        health_percent: 25.0,
        delay_seconds: None,
        death_line: "The word goes on|You have silenced me, but the word still speaks through my totem.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "I spoke a word the Rift answered, and I have not stopped.",
        text_color: "dark_purple",
        // The shared size table (`common::sizes`) is the source of truth; this is its fallback.
        size: 1.74,
    },
    PhaseSpec {
        key: "phase_2",
        name: TITLE,
        bar_color: "purple",
        health_percent: 75.0,
        delay_seconds: Some(5.0),
        death_line: "The rite is over, and the silence is mine at last.",
        rise_title: "The Rite Continues",
        rise_subtitle: "The totem holds the word",
        rise_line: "The Rift is still listening, and I will finish what I began.",
        text_color: "dark_red",
        size: 1.74,
    },
];

const GEAR: [GearPiece; 2] = [
    GearPiece {
        slot: EquipmentSlot::MainHand,
        item: "minecraft:blaze_rod",
        name: "Riftwood Staff",
        lore: &["The words are older than the wood."],
        enchants: &[("minecraft:unbreaking", 3)],
        color: None,
    },
    GearPiece {
        slot: EquipmentSlot::OffHand,
        item: "minecraft:totem_of_undying",
        name: "The Rite's Promise",
        lore: &["It has one word left."],
        enchants: &[],
        color: None,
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
    spawn_chance: 0.4,
    natural_only: false,
    marker: "just_another_bosses.rite_unspoken",
    rite: Some(&ALTAR),
    base_armor: 9.0,
    base_toughness: 5.0,
    melee_damage: 7.0,
    knockback: 0.5,
    health_scale: 40.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 3.0,
    effects: &[],
    defuse: false,
    abilities: &[],
    // Phase 2 opens with runes, the chase, the jaws, the word and the ring; Rite Unbound joins
    // in its second wind (below half health).
    half_pool: &[0, 1, 2, 3, 4],
    phase1_pool: &[0],
    gear: &GEAR,
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::SoulFire,
        radius: 1.0,
        height: 1.0,
        every: 5,
    }),
    spawn_sound: "minecraft:entity.evoker.ambient",
    enrage_sound: "minecraft:entity.evoker.prepare_wololo",
    enrage_particle: P::SoulFire,
    death: DeathFx {
        particle: P::SoulFire,
        burst: P::Soul,
        display: Some("minecraft:totem_of_undying"),
        pieces: 18,
        sound: "minecraft:entity.evoker.death",
        glow: 0x55ff88,
    },
    showpiece: crate::common::mob::profile::Showpiece {
        display: "minecraft:totem_of_undying",
        count: 1,
        radius: 1.6,
        height: 1.8,
        scale: 1.1,
        glow: 0x55ff88,
        enrage_glow: 0xffaa00,
        spin: 0.10,
    },
    kit: Some(&kit::KIT),
};
