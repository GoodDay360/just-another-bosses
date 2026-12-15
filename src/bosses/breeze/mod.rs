//! Gale Breeze: the Breeze's boss version. It never quite lands: it bursts, circles, drags
//! the fight inward, and cuts the air with arcs of wind.
//! Its kit (`kit`): Cyclone Lanes, Downburst, Gale Crescents and, in its second wind, the Eye of the Storm.
mod kit;
mod moves;
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::phases::PhaseSpec;

use crate::common::mob::profile::*;

pub const KIND: &str = "minecraft:breeze";
pub const NAME: &str = "breeze";
const TITLE: &str = "Gale Breeze";

const RITE_BLOCK: &str = "minecraft:tuff_bricks";
const OFFERING: &str = "minecraft:wind_charge";
const OFFERING_COUNT: u32 = 4;
const RITE: [[Option<&'static str>; 3]; 3] = crate::common::mob::profile::rite_grid(RITE_BLOCK);

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "breeze",
    title: "Gale Breeze",
    description: "Scatter the gale that will not settle",
    icon: "minecraft:wind_charge",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Rite {
        grid: RITE,
        note: crate::common::mob::profile::RITE_NOTE,
        offering: Some((OFFERING, OFFERING_COUNT)),
    },
};

const PHASE: PhaseSpec = PhaseSpec {
    key: "phase_1",
    name: TITLE,
    bar_color: "white",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "The wind has stopped, and I can rest at last.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "I tried to be still, and the Rift took my place.",
    text_color: "aqua",
    size: 1.8,
};


pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    title: TITLE,
    advancement: ADVANCEMENT,
    phases: &[PHASE],
    reach: 40.0,
    first_cooldown: 55,
    spawn_chance: 0.08,
    natural_only: false,
    marker: "just_another_bosses.hollow_gale",
    rite: Some(RiteDef {
        block: RITE_BLOCK,
        offering: OFFERING,
        count: OFFERING_COUNT,
    }),
    base_armor: 2.0,
    base_toughness: 0.0,
    melee_damage: 3.0,
    knockback: 0.0,
    health_scale: 16.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 2.0,
    effects: &[],
    defuse: false,
    abilities: &[],
    half_pool: &[0, 1, 2],
    phase1_pool: &[],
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
