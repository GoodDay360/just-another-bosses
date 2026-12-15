//! Pale Creaking: the Creaking's boss version, a two-phase mini-boss.
//!
//! The first phase is the heart-bound shell: it holds the fight with roots and a pale stare.
//! At 25% its heart shatters; its icon pieces pull together and the heartless thing rises,
//! bigger and faster, with the full kit. The boss is summoned without a creaking-heart link, so
//! it can be hurt; the heart is a display, not a block.
//! Its kit (`kit`): Stillbreak, Rootsquares, Heartbeat and, in its second wind, the Pale Grove.
mod kit;
mod moves;
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::phases::PhaseSpec;

use crate::common::mob::profile::*;

pub const KIND: &str = "minecraft:creaking";
pub const NAME: &str = "creaking";
const TITLE: &str = "Pale Creaking";

const RITE_BLOCK: &str = "minecraft:pale_oak_log";
const OFFERING: &str = "minecraft:resin_brick";
const OFFERING_COUNT: u32 = 4;
const RITE: [[Option<&'static str>; 3]; 3] = crate::common::mob::profile::rite_grid(RITE_BLOCK);

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "creaking",
    title: "Pale Creaking",
    description: "Fell the guardian of the pale garden.",
    icon: "minecraft:resin_brick",
    head: None,
    tier: Tier::MiniBoss,
    encounter: Encounter::Rite {
        grid: RITE,
        note: crate::common::mob::profile::RITE_NOTE,
        offering: Some((OFFERING, OFFERING_COUNT)),
    },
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
        size: 2.2,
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
        size: 2.4,
    },
];


pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    title: TITLE,
    advancement: ADVANCEMENT,
    phases: &PHASES,
    reach: 40.0,
    first_cooldown: 60,
    spawn_chance: 0.5,
    natural_only: false,
    marker: "just_another_bosses.heartless_wood",
    rite: Some(RiteDef {
        block: RITE_BLOCK,
        offering: OFFERING,
        count: OFFERING_COUNT,
    }),
    base_armor: 6.0,
    base_toughness: 3.0,
    melee_damage: 6.0,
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
