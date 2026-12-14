//! Gale Breeze: the Breeze's boss version. It never quite lands: it bursts, circles, drags
//! the fight inward, and cuts the air with arcs of wind.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use super::profile::*;

pub const KIND: &str = "minecraft:breeze";
pub const NAME: &str = "breeze";
const TITLE: &str = "Gale Breeze";

const RITE_BLOCK: &str = "minecraft:tuff_bricks";
const OFFERING: &str = "minecraft:wind_charge";
const OFFERING_COUNT: u32 = 4;
const RITE: [[Option<&'static str>; 3]; 3] = super::profile::rite_grid(RITE_BLOCK);

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "breeze",
    title: "Gale Breeze",
    description: "Scatter the gale that will not settle",
    icon: "minecraft:wind_charge",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Rite {
        grid: RITE,
        note: super::profile::RITE_NOTE,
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

const CUE_ARCS: Cue = &[
    cue::layer(0, "entity.breeze.charge", 0.6, 2.5),
    cue::layer(4, "entity.breeze.shoot", 0.7, 2.0),
    cue::layer(10, "entity.breeze.wind_burst", 0.8, 1.6),
];
const CUE_WALL: Cue = &[
    cue::layer(0, "entity.breeze.idle_air", 0.4, 3.0),
    cue::layer(4, "entity.breeze.wind_burst", 0.6, 2.2),
    cue::layer(14, "entity.breeze.jump", 0.7, 1.5),
];
const CUE_ORBIT: Cue = &[
    cue::layer(0, "entity.breeze.charge", 0.5, 3.0),
    cue::layer(4, "entity.breeze.idle_air", 0.6, 2.0),
    cue::layer(10, "entity.breeze.wind_burst", 0.8, 1.5),
];
const CUE_CAGE: Cue = &[
    cue::layer(0, "entity.breeze.jump", 0.5, 3.0),
    cue::layer(4, "entity.breeze.charge", 0.6, 2.0),
    cue::layer(12, "entity.breeze.land", 0.7, 1.5),
];
const CUE_SHEAR: Cue = &[
    cue::layer(0, "entity.breeze.shoot", 0.5, 3.0),
    cue::layer(4, "entity.breeze.charge", 0.6, 2.0),
    cue::layer(12, "entity.breeze.wind_burst", 0.8, 1.5),
];

const ABILITIES: [Ability; 5] = [
    Ability {
        name: "cyclone_arcs",
        cue: CUE_ARCS,
        pattern: Pattern::Line(super::profile::LineSpec {
            damage: 7.0,
            length: 14.0,
            width: 1.5,
            windup: 20,
            lock: 8,
            kind: Kind::Physical,
            particle: P::Sonic,
            display: Some("minecraft:wind_charge"),
            display_scale: 2.2,
            glow: 0xaaddff,
            dash: false,
            dash_speed: 1.0,
            crash_damage: 0.0,
            crash_radius: 2.0,
            blockable: true,
        }),
    },
    Ability {
        name: "gale_wall",
        cue: CUE_WALL,
        pattern: Pattern::Wall(super::profile::WallSpec {
            damage: 7.0,
            width: 2.6,
            length: 14.0,
            height: 2.5,
            columns: 5,
            windup: 24,
            lock: 8,
            travel_ticks: 24,
            kind: Kind::Physical,
            particle: P::Sonic,
            display: Some("minecraft:wind_charge"),
            display_scale: 1.4,
            glow: 0xaaddff,
        }),
    },
    Ability {
        name: "tempest_orbit",
        cue: CUE_ORBIT,
        pattern: Pattern::Orbit(super::profile::OrbitSpec {
            damage: 6.0,
            radius: 6.0,
            width: 1.0,
            height: 1.8,
            orbit_y: 1.5,
            blades: 3,
            windup: 26,
            lock: 8,
            spin_ticks: 36,
            kind: Kind::Physical,
            particle: P::Sonic,
            display: Some("minecraft:wind_charge"),
            display_scale: 1.5,
            glow: 0xaaddff,
        }),
    },
    Ability {
        name: "vacuum_cage",
        cue: CUE_CAGE,
        pattern: Pattern::Cage(super::profile::CageSpec {
            damage: 5.0,
            radius: 7.0,
            inner: 2.0,
            width: 1.0,
            height: 3.0,
            pillars: 8,
            windup: 26,
            lock: 8,
            shrink_ticks: 30,
            kind: Kind::Physical,
            particle: P::Sonic,
            display: Some("minecraft:wind_charge"),
            display_scale: 1.2,
            glow: 0xaaddff,
        }),
    },
    Ability {
        name: "wind_shear",
        cue: CUE_SHEAR,
        pattern: Pattern::Sweep(super::profile::SweepSpec {
            damage: 6.0,
            length: 10.0,
            width: 1.4,
            arc_degrees: 160.0,
            height: 2.0,
            windup: 22,
            lock: 8,
            sweep_ticks: 30,
            kind: Kind::Physical,
            particle: P::Sonic,
            display: Some("minecraft:wind_charge"),
            display_scale: 1.8,
            glow: 0xaaddff,
        }),
    },
];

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
    abilities: &ABILITIES,
    half_pool: &[0, 2],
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
    showpiece: super::profile::Showpiece {

        display: "minecraft:wind_charge",
        count: 3,
        radius: 2.0,
        height: 1.8,
        scale: 1.1,
        glow: 0xaaddff,
        enrage_glow: 0xffffff,
        spin: 0.18,
    },
};
