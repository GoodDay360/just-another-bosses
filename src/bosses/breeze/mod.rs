//! Gale Breeze: the Breeze's boss version. It never quite lands: it bursts, circles, drags
//! the fight inward, and cuts the air with arcs of wind. Its first phase is a false end: the
//! air falls still, and through the Rift the endless gale returns.
//! Its kit (`kit`): Cyclone Lanes, Downburst, Gale Crescents and, in its second wind, the Eye of the Storm.
mod kit;
mod moves;
mod rise;
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::phases::PhaseSpec;

use crate::common::mob::profile::*;

pub const KIND: &str = "minecraft:breeze";
pub const NAME: &str = "breeze";
const TITLE: &str = "Gale Breeze";

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["..T..", ".CTC.", "TT@TT", ".CTC.", "..T.."],
    key: &[('T', "minecraft:tuff_bricks"), ('C', "minecraft:chiseled_tuff_bricks")],
    trigger: Trigger::Offering("minecraft:breeze_rod", 3),
};

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "breeze",
    title: "Gale Breeze",
    description: "Scatter the gale that will not settle",
    icon: "minecraft:wind_charge",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Altar(&ALTAR),
};

const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: TITLE,
        bar_color: "white",
        health_percent: 35.0,
        delay_seconds: None,
        death_line: "The air falls still|The Rift still holds the shape I left.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "I tried to be still, and the Rift took my place.",
        text_color: "aqua",
        size: 1.8,
    },
    PhaseSpec {
        key: "phase_2",
        name: "Gale Breeze: The Endless Gale",
        bar_color: "purple",
        health_percent: 65.0,
        delay_seconds: Some(6.5),
        death_line: "The wind stops, and the air is only air again.",
        rise_title: "The Rift Opens",
        rise_subtitle: "The endless gale returns",
        rise_line: "The Rift took my place, and now it wears my wind.",
        text_color: "aqua",
        size: 1.8,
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
    marker: "just_another_bosses.hollow_gale",
    rite: Some(&ALTAR),
    base_armor: 3.0,
    base_toughness: 1.0,
    melee_damage: 6.0,
    knockback: 0.0,
    health_scale: 16.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 2.0,
    effects: &[],
    defuse: false,
    abilities: &[],
    // Phase 1: Cyclone Lanes and Downburst. Phase 2: Gale Crescents joins above half health, the Eye of the Storm below.
    half_pool: &[0, 1, 2],
    phase1_pool: &[0, 1],
    gear: &[],
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::Sonic,
        radius: 1.2,
        height: 1.0,
        every: 4,
    }),
    spawn_sound: "minecraft:entity.breeze.idle_air",
    enrage_sound: "minecraft:entity.breeze.wind_burst",
    enrage_particle: P::Sonic,
    death: DeathFx {
        particle: P::Sonic,
        burst: P::Explosion,
        display: Some("minecraft:wind_charge"),
        pieces: 16,
        sound: "minecraft:entity.breeze.death",
        glow: 0xaaddff,
    },
    showpiece: crate::common::mob::profile::Showpiece {

        display: "minecraft:wind_charge",
        count: 3,
        radius: 2.0,
        height: 1.8,
        scale: 1.1,
        glow: 0xaaddff,
        enrage_glow: 0xffffff,
        spin: 0.18,
    },
    kit: Some(&kit::KIT),
};
