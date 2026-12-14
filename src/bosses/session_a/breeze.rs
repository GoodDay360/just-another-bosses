//! The Hollow Gale: the Breeze's boss version. It never quite lands: it bursts, circles, drags
//! the fight inward, and cuts the air with arcs of wind.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use super::profile::{
    Ability, Aura, DeathFx, LineSpec, MarkSpec, NovaSpec, P, Pattern, Profile, PullSpec,
    RiteDef, WaveSpec,
};

pub const KIND: &str = "minecraft:breeze";
pub const NAME: &str = "breeze";
const TITLE: &str = "The Hollow Gale";

const RITE_BLOCK: &str = "minecraft:tuff_bricks";
const OFFERING: &str = "minecraft:wind_charge";
const OFFERING_COUNT: u32 = 4;
const RITE: [[Option<&'static str>; 3]; 3] = super::profile::rite_grid(RITE_BLOCK);

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "breeze",
    title: "What the Wind Left",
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
    death_line: "Nothing left to carry.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "It has never touched the ground.",
    text_color: "aqua",
    size: 1.8,
};

const CUE_BURST: Cue = &[
    cue::layer(0, "entity.breeze.charge", 0.5, 3.0),
    cue::layer(0, "entity.breeze.wind_burst", 0.6, 2.0),
    cue::layer(8, "entity.generic.explode", 0.8, 2.0),
];

const CUE_LEAP: Cue = &[
    cue::layer(0, "entity.breeze.jump", 0.5, 3.0),
    cue::layer(4, "entity.breeze.wind_burst", 0.6, 2.0),
    cue::layer(14, "entity.breeze.land", 0.7, 1.5),
];

const CUE_VORTEX: Cue = &[
    cue::layer(0, "entity.breeze.idle_air", 0.4, 3.0),
    cue::layer(0, "entity.breeze.charge", 0.5, 2.0),
    cue::layer(12, "entity.breeze.wind_burst", 0.6, 1.8),
];

const CUE_ARCS: Cue = &[
    cue::layer(0, "entity.breeze.charge", 0.6, 2.5),
    cue::layer(4, "entity.breeze.shoot", 0.7, 2.0),
    cue::layer(10, "entity.breeze.wind_burst", 0.8, 1.6),
];

const CUE_TEMPEST: Cue = &[
    cue::layer(0, "entity.breeze.idle_air", 0.5, 4.0),
    cue::layer(4, "entity.breeze.wind_burst", 0.6, 2.5),
    cue::layer(12, "entity.breeze.jump", 0.7, 2.0),
];

const ABILITIES: [Ability; 5] = [
    Ability {
        name: "wind_burst",
        cue: CUE_BURST,
        pattern: Pattern::Nova(NovaSpec {
            damage: 8.0,
            radius: 5.0,
            windup: 24,
            warn: 8,
            pulses: 1,
            pulse_every: 20,
            kind: Kind::Physical,
            particle: P::Sonic,
            display: Some("minecraft:wind_charge"),
            display_scale: 1.6,
            glow: 0xaaddff,
        }),
    },
    Ability {
        name: "gale_leap",
        cue: CUE_LEAP,
        pattern: Pattern::Mark(MarkSpec {
            damage: 9.0,
            radius: 4.0,
            count: 2,
            aim: 22,
            lock: 8,
            fall: 18,
            height: 20.0,
            spacing: 18,
            kind: Kind::Physical,
            particle: P::Sonic,
            display: Some("minecraft:wind_charge"),
            display_scale: 1.4,
            glow: 0xaaddff,
        }),
    },
    Ability {
        name: "vortex",
        cue: CUE_VORTEX,
        pattern: Pattern::Pull(PullSpec {
            radius: 7.0,
            windup: 26,
            strength: 0.9,
            upward: 0.5,
            damage: 4.0,
            kind: Kind::Physical,
            particle: P::Sonic,
            toward: true,
        }),
    },
    Ability {
        name: "cyclone_arcs",
        cue: CUE_ARCS,
        pattern: Pattern::Line(LineSpec {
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
        name: "tempest",
        cue: CUE_TEMPEST,
        pattern: Pattern::Wave(WaveSpec {
            damage: 6.0,
            radius: 9.0,
            speed: 0.8,
            band: 0.7,
            height: 1.5,
            charge: 22,
            lock: 8,
            kind: Kind::Physical,
            particle: P::Sonic,
            inner_particle: P::Electric,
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
    rite: RiteDef {
        block: RITE_BLOCK,
        offering: OFFERING,
        count: OFFERING_COUNT,
    },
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
    half_pool: &[0, 1],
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
};
