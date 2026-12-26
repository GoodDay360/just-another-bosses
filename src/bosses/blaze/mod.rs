//! Cinder Blaze: the Blaze's boss version. Fire given a crown. Its moves, look, turn, death
//! and rite are its own (`kit`): thrown cinder rods that burst in crosses, a lattice of fire
//! lanes, a step through the flame, and in its second wind the Sunfall. Its first phase is a
//! false end: the fire gutters, and through the Rift it rises unquenched.
mod kit;
mod lattice;
mod rods;
mod step;
mod sunfall;
mod rise;

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::phases::PhaseSpec;

use crate::common::mob::profile::*;

pub const KIND: &str = "minecraft:blaze";
pub const NAME: &str = "blaze";
const TITLE: &str = "Cinder Blaze";

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["MMMMM", "M...M", "M.@.M", "M...M", "MMMMM"],
    key: &[('M', "minecraft:magma_block")],
    trigger: Trigger::Offering("minecraft:fire_charge", 4),
};

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "blaze",
    title: "Cinder Blaze",
    description: "Put out the fire that stole from the Rift.",
    icon: "minecraft:blaze_rod",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Altar(&ALTAR),
};

const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: TITLE,
        bar_color: "yellow",
        health_percent: 35.0,
        delay_seconds: None,
        death_line: "The fire gutters|The Rift will not let its stolen flame go out.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "I took the Rift's fire, and I have kept it.",
        text_color: "gold",
        size: 2.0,
    },
    PhaseSpec {
        key: "phase_2",
        name: "Cinder Blaze: The Unquenched",
        bar_color: "red",
        health_percent: 65.0,
        delay_seconds: Some(7.0),
        death_line: "The stolen fire is out, and the Rift's heat leaves me at last.",
        rise_title: "The Rift Opens",
        rise_subtitle: "The unquenched fire rises",
        rise_line: "The hole the Rift left in me is open, and the fire comes through.",
        text_color: "gold",
        size: 2.0,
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
    natural_only: true,
    marker: "just_another_bosses.cinder_sovereign",
    rite: Some(&ALTAR),
    base_armor: 3.0,
    base_toughness: 1.0,
    melee_damage: 9.0,
    knockback: 0.4,
    health_scale: 25.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 6.0,
    effects: &["minecraft:fire_resistance"],
    defuse: false,
    abilities: &[],
    // Phase 1: rods and lattice only. Phase 2: the step joins above half health, the Sunfall below.
    half_pool: &[0, 1, 2],
    phase1_pool: &[0, 1],
    gear: &[],
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::Flame,
        radius: 1.2,
        height: 1.0,
        every: 4,
    }),
    spawn_sound: "minecraft:entity.blaze.burn",
    enrage_sound: "minecraft:entity.blaze.shoot",
    enrage_particle: P::Flame,
    death: DeathFx {
        particle: P::Flame,
        burst: P::Explosion,
        display: Some("minecraft:blaze_rod"),
        pieces: 18,
        sound: "minecraft:entity.blaze.death",
        glow: 0xffaa00,
    },
    showpiece: crate::common::mob::profile::Showpiece {

        display: "minecraft:blaze_rod",
        count: 3,
        radius: 2.2,
        height: 1.8,
        scale: 1.2,
        glow: 0xffaa00,
        enrage_glow: 0xff3300,
        spin: 0.14,
    },
    kit: Some(&kit::KIT),
};
