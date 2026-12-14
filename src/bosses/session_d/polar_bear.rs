//! The Long Cold: the Polar Bear's boss version, a two-phase mini-boss. The white that walked
//! out of the last winter and never thawed. It mauls, charges, and drags the cold up out of the
//! ground; brought low, it rises again larger, with the whole winter behind it.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use super::profile::{
    Ability, Aura, DeathFx, LineSpec, MarkSpec, NovaSpec, P, Pattern, Profile, RiteDef, VolleySpec,
    WaveSpec,
};

pub const KIND: &str = "minecraft:polar_bear";
pub const NAME: &str = "polar_bear";
const TITLE: &str = "The Long Cold";

const PACKED_ICE: &str = "minecraft:packed_ice";
const COD: &str = "minecraft:cod";

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "polar_bear",
    title: "The Long Cold",
    description: "Break the winter that never ends",
    icon: "minecraft:packed_ice",
    head: None,
    tier: Tier::MiniBoss,
    encounter: Encounter::Rite {
        grid: [
            [Some(PACKED_ICE); 3],
            [Some(PACKED_ICE), None, Some(PACKED_ICE)],
            [Some(PACKED_ICE); 3],
        ],
        note: &["Lay it flat on the ground", "Drop 8 cod in the middle"],
        offering: Some((COD, 8)),
    },
};

/// Phase 1: a quarter of the fight, and only its two plainest moves.
const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: TITLE,
        bar_color: "blue",
        health_percent: 25.0,
        delay_seconds: None,
        death_line: "The cold... is patient...",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "The cold keeps what it takes.",
        text_color: "aqua",
        size: 1.8,
    },
    PhaseSpec {
        key: "phase_2",
        name: "The Long Cold: Unending",
        bar_color: "blue",
        health_percent: 75.0,
        delay_seconds: Some(9.0),
        death_line: "Warm... at last...",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "The Long Cold|It does not end. It waits.",
        text_color: "aqua",
        size: 2.1,
    },
];

const CUE_MAUL: Cue = &[
    cue::layer(0, "entity.polar_bear.warning", 0.7, 4.0),
    cue::layer(4, "entity.player.attack.sweep", 0.6, 2.0),
    cue::layer(10, "entity.polar_bear.hurt", 0.5, 2.0),
];
const CUE_CHARGE: Cue = &[
    cue::layer(0, "entity.polar_bear.warning", 0.8, 5.0),
    cue::layer(0, "entity.ravager.roar", 0.6, 4.0),
    cue::layer(8, "block.powder_snow.break", 0.6, 2.0),
];
const CUE_ROAR: Cue = &[
    cue::layer(0, "entity.polar_bear.warning", 0.9, 5.0),
    cue::layer(0, "entity.warden.roar", 0.5, 4.0),
    cue::layer(12, "entity.warden.sonic_boom", 0.7, 2.0),
];
const CUE_AVALANCHE: Cue = &[
    cue::layer(0, "block.powder_snow.place", 0.7, 3.0),
    cue::layer(0, "entity.polar_bear.ambient", 0.6, 3.0),
    cue::layer(10, "entity.generic.explode", 0.6, 2.0),
];
const CUE_SHARDS: Cue = &[
    cue::layer(0, "entity.snowball.throw", 0.6, 3.0),
    cue::layer(4, "block.glass.break", 0.5, 2.5),
    cue::layer(8, "entity.polar_bear.ambient", 0.5, 2.0),
];

const ABILITIES: [Ability; 5] = [
    Ability {
        name: "maul",
        cue: CUE_MAUL,
        pattern: Pattern::Nova(NovaSpec {
            damage: 10.0,
            radius: 4.0,
            windup: 20,
            warn: 6,
            pulses: 2,
            pulse_every: 10,
            kind: Kind::Physical,
            particle: P::Snowflake,
            display: Some("minecraft:packed_ice"),
            display_scale: 1.2,
            glow: 0xaaddff,
        }),
    },
    Ability {
        name: "ice_charge",
        cue: CUE_CHARGE,
        pattern: Pattern::Line(LineSpec {
            damage: 8.0,
            length: 13.0,
            width: 1.3,
            windup: 26,
            lock: 8,
            kind: Kind::Physical,
            particle: P::Snowflake,
            display: Some("minecraft:packed_ice"),
            display_scale: 1.4,
            glow: 0xaaddff,
            dash: true,
            dash_speed: 0.9,
            crash_damage: 11.0,
            crash_radius: 3.5,
            blockable: true,
        }),
    },
    Ability {
        name: "glacial_roar",
        cue: CUE_ROAR,
        pattern: Pattern::Wave(WaveSpec {
            damage: 6.0,
            radius: 8.0,
            speed: 0.7,
            band: 0.7,
            height: 1.2,
            charge: 30,
            lock: 10,
            kind: Kind::Soul,
            particle: P::Snowflake,
            inner_particle: P::Snowball,
        }),
    },
    Ability {
        name: "avalanche",
        cue: CUE_AVALANCHE,
        pattern: Pattern::Mark(MarkSpec {
            damage: 11.0,
            radius: 3.2,
            count: 3,
            aim: 26,
            lock: 8,
            fall: 20,
            height: 26.0,
            spacing: 16,
            kind: Kind::Physical,
            particle: P::Snowflake,
            display: Some("minecraft:snow_block"),
            display_scale: 1.3,
            glow: 0xddeeff,
        }),
    },
    Ability {
        name: "ice_shards",
        cue: CUE_SHARDS,
        pattern: Pattern::Volley(VolleySpec {
            damage: 6.0,
            radius: 2.0,
            count: 6,
            interval: 6,
            speed: 1.2,
            kind: Kind::Physical,
            particle: P::Snowball,
            display: Some("minecraft:packed_ice"),
            display_scale: 0.8,
            glow: 0xaaddff,
        }),
    },
];

pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    title: TITLE,
    advancement: ADVANCEMENT,
    phases: &PHASES,
    reach: 42.0,
    first_cooldown: 70,
    marker: "just_another_bosses.the_long_cold",
    rite: RiteDef {
        grid: [
            [Some(PACKED_ICE); 3],
            [Some(PACKED_ICE), None, Some(PACKED_ICE)],
            [Some(PACKED_ICE); 3],
        ],
        offering: COD,
        count: 8,
        note: &["Lay it flat on the ground", "Drop 8 cod in the middle"],
        display: "minecraft:packed_ice",
        particle: P::Snowflake,
        sound: "minecraft:entity.polar_bear.warning",
    },
    base_armor: 4.0,
    base_toughness: 3.0,
    melee_damage: 8.0,
    knockback: 0.7,
    health_scale: 30.0,
    armor_below: 0.5,
    armor_bonus: 8.0,
    toughness_bonus: 4.0,
    no_weathering: false,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 6.0,
    effects: &[],
    defuse: false,
    abilities: &ABILITIES,
    half_pool: &[0, 1, 2],
    phase1_pool: &[0, 1],
    gear: &[],
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::Snowflake,
        radius: 1.6,
        height: 1.2,
        every: 4,
    }),
    spawn_sound: "minecraft:entity.polar_bear.warning",
    enrage_sound: "minecraft:entity.polar_bear.warning",
    enrage_particle: P::Snowflake,
    death: DeathFx {
        particle: P::Snowflake,
        burst: P::Explosion,
        display: Some("minecraft:packed_ice"),
        pieces: 20,
        sound: "minecraft:entity.polar_bear.death",
        glow: 0xaaddff,
    },
};
