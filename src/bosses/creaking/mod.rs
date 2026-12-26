//! Pale Creaking: the Creaking's boss version, a two-phase mini-boss.
//!
//! **The Watcher** (`watcher`, `kit`, `moves`): it never freezes or slows; it moves and attacks
//! whichever way a player looks. In its first phase it is the heart-bound shell: a creaking
//! heart beats in its chest; while a player stares at it (view cone + line of sight) the heart
//! is open and hits land in full, while unobserved its bark hides the heart and soaks half of
//! every hit. At 25% the heart shatters; a knot of roots closes in and the heartless thing
//! rises, bigger and faster — from then on the soak is gone, and the full kit is its own.
//! Its moves: Stillness Advance, Root Snare, Trunk Slam and, in its second wind, the Pale
//! Grove. The boss is summoned without a creaking-heart link, so it can be hurt; the heart is
//! a display, not a block.
mod kit;
mod moves;
mod watcher;
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::phases::PhaseSpec;

use crate::common::mob::profile::*;

pub const KIND: &str = "minecraft:creaking";
pub const NAME: &str = "creaking";
const TITLE: &str = "Pale Creaking";
/// The fight reach the profile and the watcher share.
pub(crate) const REACH: f64 = 40.0;

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["L...L", ".PPP.", ".P@P.", ".PPP.", "L...L"],
    key: &[('L', "minecraft:pale_oak_log"), ('P', "minecraft:pale_moss_block")],
    trigger: Trigger::Keystone("minecraft:creaking_heart"),
};

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "creaking",
    title: "Pale Creaking",
    description: "Fell the guardian of the pale garden.",
    icon: "minecraft:resin_brick",
    head: None,
    tier: Tier::MiniBoss,
    encounter: Encounter::Altar(&ALTAR),
};

const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: TITLE,
        bar_color: "white",
        health_percent: 25.0,
        delay_seconds: None,
        death_line: "The heart breaks|My heart is broken, and what the Rift put here is waking.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "I guarded this pale garden until the Rift took my heart.",
        text_color: "gray",
        size: 2.59,
    },
    PhaseSpec {
        key: "phase_2",
        name: TITLE,
        bar_color: "red",
        health_percent: 75.0,
        delay_seconds: Some(6.0),
        death_line: "The wood is still, and the Rift's gift is gone from it.",
        rise_title: "The Heart Is Gone",
        rise_subtitle: "The keeper of the garden wakes",
        rise_line: "Now the thing the Rift planted in me can move freely.",
        text_color: "dark_red",
        size: 2.59,
    },
];


pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    title: TITLE,
    advancement: ADVANCEMENT,
    phases: &PHASES,
    reach: REACH,
    first_cooldown: 45,
    spawn_chance: 0.5,
    natural_only: false,
    marker: "just_another_bosses.heartless_wood",
    rite: Some(&ALTAR),
    base_armor: 7.0,
    base_toughness: 4.0,
    melee_damage: 9.0,
    knockback: 0.6,
    health_scale: 900.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 3.0,
    effects: &[],
    defuse: false,
    abilities: &[],
    half_pool: &[0, 1, 2],
    phase1_pool: &[0, 1],
    gear: &[],
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::Soul,
        radius: 1.0,
        height: 1.0,
        every: 5,
    }),
    spawn_sound: "minecraft:entity.creaking.spawn",
    enrage_sound: "minecraft:entity.creaking.attack",
    enrage_particle: P::Soul,
    death: DeathFx {
        particle: P::Soul,
        burst: P::LargeSmoke,
        display: Some("minecraft:resin_brick"),
        pieces: 20,
        sound: "minecraft:entity.creaking.death",
        glow: 0xdddddd,
    },
    showpiece: crate::common::mob::profile::Showpiece {

        display: "minecraft:resin_brick",
        count: 3,
        radius: 2.2,
        height: 1.8,
        scale: 1.1,
        glow: 0xdddddd,
        enrage_glow: 0xff3333,
        spin: 0.08,
    },
    kit: Some(&kit::KIT),
};
