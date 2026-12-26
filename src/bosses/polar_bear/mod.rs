//! The Glacier Bear: the Polar Bear's boss version, a two-phase mini-boss. A bear kept alive
//! by a winter fed by the Rift. It mauls, charges, and drags the cold up out of the ground;
//! brought low, it rises again larger, with the winter still on its side.
use crate::common::altar::{Altar, Trigger};
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use crate::common::passive::profile::{
    Ability, Aura, ConeSpec, DeathFx, LineSpec, P, Pattern, Profile, RiteDef, WallSpec,
    WaveSpec,
};

mod charge;
mod cold;
mod frost;
mod hibernate;
mod kit;
mod quake;
mod rite;

// The moves reach the kit's shared palette and helpers through the boss module.
pub use kit::{
    danger, ground_at, hit_disc, landing, mark_points, score, warn_sound, FREEZE, FROST, GLINT,
    LOCK, SNOW_BLAST,
};

pub const KIND: &str = "minecraft:polar_bear";
pub const NAME: &str = "polar_bear";
const TITLE: &str = "The Glacier Bear";


/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["S.P.S", "..P..", "PP@PP", "..P..", "S.P.S"],
    key: &[('P', "minecraft:packed_ice"), ('S', "minecraft:snow_block")],
    trigger: Trigger::Offering("minecraft:salmon", 8),
};

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "polar_bear",
    title: TITLE,
    description: "Break the winter that never ends",
    icon: "minecraft:packed_ice",
    head: None,
    tier: Tier::MiniBoss,
    encounter: Encounter::Altar(&ALTAR),
};

/// Phase 1: a quarter of the fight, and only its two plainest moves.
const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: TITLE,
        bar_color: "blue",
        health_percent: 25.0,
        delay_seconds: None,
        death_line: "The cold has not finished with me yet.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "I wintered in this pass once. The Rift made the winter stay.",
        text_color: "aqua",
        size: 3.21,
    },
    PhaseSpec {
        key: "phase_2",
        name: "The Glacier Bear",
        bar_color: "blue",
        health_percent: 75.0,
        delay_seconds: Some(9.0),
        death_line: "The winter is finally over for me. I can rest.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "The Winter Returns|The cold kept me alive. It will not let me fall.",
        text_color: "aqua",
        size: 3.21,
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
const CUE_BREATH: Cue = &[
    cue::layer(0, "entity.polar_bear.warning", 0.8, 4.5),
    cue::layer(0, "block.powder_snow.place", 0.7, 3.5),
    cue::layer(10, "entity.warden.roar", 0.6, 4.0),
    cue::layer(12, "block.glass.break", 0.6, 2.5),
];

const ABILITIES: [Ability; 5] = [
    Ability {
        name: "snow_quake",
        cue: CUE_MAUL,
        pattern: Pattern::Cone(ConeSpec {
            damage: 10.0,
            radius: 4.0,
            half_angle: 50.0,
            windup: 20,
            lock: 8,
            kind: Kind::Physical,
            particle: P::Snowflake,
            blockable: true,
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
        name: "blizzard_aura",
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
        name: "ice_armor",
        cue: CUE_AVALANCHE,
        pattern: Pattern::Wall(WallSpec {
            damage: 11.0,
            length: 11.0,
            width: 4.5,
            windup: 30,
            lock: 8,
            kind: Kind::Physical,
            particle: P::Snowflake,
            display: "block:minecraft:snow_block",
            display_scale: 1.15,
            glow: 0xddeeff,
        }),
    },
    Ability {
        name: "hibernate",
        cue: CUE_BREATH,
        pattern: Pattern::Cone(ConeSpec {
            damage: 6.0,
            radius: 8.0,
            half_angle: 28.0,
            windup: 28,
            lock: 10,
            kind: Kind::Soul,
            particle: P::Snowflake,
            blockable: false,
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
    first_cooldown: 50,
    marker: "just_another_bosses.the_long_cold",
    rite: RiteDef {
        altar: &ALTAR,
        display: "minecraft:packed_ice",
        particle: P::Snowflake,
        sound: "minecraft:entity.polar_bear.warning",
    },
    base_armor: 5.0,
    base_toughness: 4.0,
    melee_damage: 11.5,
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
    kit: Some(&kit::KIT),
};
