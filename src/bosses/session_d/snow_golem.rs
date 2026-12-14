//! The Snowbound Sentinel: the Snow Golem's boss version. A small, patient thing that guards
//! what the snow buried. It throws packed snow, raises lances of ice and rolls through the
//! white; below half, the whole storm comes down.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use super::profile::{
    Ability, Aura, DeathFx, LineSpec, NovaSpec, P, Pattern, Profile, RiteDef, VolleySpec, WaveSpec,
};

pub const KIND: &str = "minecraft:snow_golem";
pub const NAME: &str = "snow_golem";
const TITLE: &str = "The Snowbound Sentinel";

const SNOW_BLOCK: &str = "minecraft:snow_block";
const PUMPKIN: &str = "minecraft:carved_pumpkin";

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "snow_golem",
    title: "The Buried Crown",
    description: "Break the crown the snow kept",
    icon: "minecraft:carved_pumpkin",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Rite {
        grid: [
            [Some(SNOW_BLOCK); 3],
            [Some(SNOW_BLOCK), None, Some(SNOW_BLOCK)],
            [Some(SNOW_BLOCK); 3],
        ],
        note: &["Lay it flat on the ground", "Drop 1 carved pumpkin in the middle"],
        offering: Some((PUMPKIN, 1)),
    },
};

const PHASE: PhaseSpec = PhaseSpec {
    key: "phase_1",
    name: TITLE,
    bar_color: "white",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "The thaw... comes...",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "The snow keeps its own.",
    text_color: "aqua",
    size: 1.35,
};

const CUE_VOLLEY: Cue = &[
    cue::layer(0, "entity.snow_golem.ambient", 0.6, 3.0),
    cue::layer(0, "entity.snowball.throw", 0.5, 3.0),
    cue::layer(8, "block.snow.place", 0.6, 2.0),
];
const CUE_LANCE: Cue = &[
    cue::layer(0, "block.glass.break", 0.5, 3.0),
    cue::layer(0, "entity.snow_golem.ambient", 0.5, 3.0),
    cue::layer(10, "block.powder_snow.place", 0.6, 2.0),
];
const CUE_BLIZZARD: Cue = &[
    cue::layer(0, "block.powder_snow.place", 0.7, 4.0),
    cue::layer(0, "entity.snow_golem.ambient", 0.6, 4.0),
    cue::layer(14, "entity.warden.sonic_boom", 0.5, 2.0),
];
const CUE_ROLL: Cue = &[
    cue::layer(0, "entity.snowball.throw", 0.6, 4.0),
    cue::layer(0, "block.snow.break", 0.6, 3.0),
    cue::layer(8, "entity.generic.explode", 0.5, 2.0),
];
const CUE_NOVA: Cue = &[
    cue::layer(0, "entity.snow_golem.ambient", 0.8, 4.0),
    cue::layer(0, "block.glass.break", 0.7, 3.0),
    cue::layer(10, "block.snow.place", 0.6, 3.0),
];

const ABILITIES: [Ability; 5] = [
    Ability {
        name: "snowball_volley",
        cue: CUE_VOLLEY,
        pattern: Pattern::Volley(VolleySpec {
            damage: 4.0,
            radius: 1.7,
            count: 8,
            interval: 5,
            speed: 1.3,
            kind: Kind::Physical,
            particle: P::Snowball,
            display: Some("minecraft:snowball"),
            display_scale: 1.0,
            glow: 0xffffff,
        }),
    },
    Ability {
        name: "ice_lance",
        cue: CUE_LANCE,
        pattern: Pattern::Line(LineSpec {
            damage: 8.0,
            length: 10.0,
            width: 1.0,
            windup: 26,
            lock: 8,
            kind: Kind::Physical,
            particle: P::Snowflake,
            display: Some("minecraft:packed_ice"),
            display_scale: 1.4,
            glow: 0xaaddff,
            dash: false,
            dash_speed: 0.0,
            crash_damage: 0.0,
            crash_radius: 1.0,
            blockable: false,
        }),
    },
    Ability {
        name: "whiteout",
        cue: CUE_BLIZZARD,
        pattern: Pattern::Wave(WaveSpec {
            damage: 5.0,
            radius: 7.0,
            speed: 0.6,
            band: 0.9,
            height: 1.2,
            charge: 28,
            lock: 10,
            kind: Kind::Soul,
            particle: P::Snowflake,
            inner_particle: P::Snowball,
        }),
    },
    Ability {
        name: "powder_roll",
        cue: CUE_ROLL,
        pattern: Pattern::Line(LineSpec {
            damage: 6.0,
            length: 10.0,
            width: 1.2,
            windup: 22,
            lock: 8,
            kind: Kind::Physical,
            particle: P::Poof,
            display: Some("minecraft:snow_block"),
            display_scale: 1.2,
            glow: 0xddeeff,
            dash: true,
            dash_speed: 0.85,
            crash_damage: 8.0,
            crash_radius: 3.0,
            blockable: true,
        }),
    },
    Ability {
        name: "frost_nova",
        cue: CUE_NOVA,
        pattern: Pattern::Nova(NovaSpec {
            damage: 6.0,
            radius: 5.0,
            windup: 28,
            warn: 10,
            pulses: 2,
            pulse_every: 16,
            kind: Kind::Soul,
            particle: P::Snowflake,
            display: Some("minecraft:carved_pumpkin"),
            display_scale: 1.6,
            glow: 0xffaa33,
        }),
    },
];

pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    title: TITLE,
    advancement: ADVANCEMENT,
    phases: &[PHASE],
    reach: 38.0,
    first_cooldown: 70,
    marker: "just_another_bosses.snowbound_sentinel",
    rite: RiteDef {
        grid: [
            [Some(SNOW_BLOCK); 3],
            [Some(SNOW_BLOCK), None, Some(SNOW_BLOCK)],
            [Some(SNOW_BLOCK); 3],
        ],
        offering: PUMPKIN,
        count: 1,
        note: &["Lay it flat on the ground", "Drop 1 carved pumpkin in the middle"],
        display: "minecraft:snowball",
        particle: P::Snowflake,
        sound: "minecraft:entity.snow_golem.ambient",
    },
    base_armor: 2.0,
    base_toughness: 0.0,
    melee_damage: 4.0,
    knockback: 0.3,
    health_scale: 100.0,
    armor_below: 0.5,
    armor_bonus: 4.0,
    toughness_bonus: 0.0,
    no_weathering: false,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 0.0,
    effects: &["minecraft:fire_resistance"],
    defuse: false,
    abilities: &ABILITIES,
    half_pool: &[0, 1],
    phase1_pool: &[],
    gear: &[],
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::Snowflake,
        radius: 1.2,
        height: 0.8,
        every: 4,
    }),
    spawn_sound: "minecraft:entity.snow_golem.ambient",
    enrage_sound: "minecraft:entity.snow_golem.ambient",
    enrage_particle: P::Snowflake,
    death: DeathFx {
        particle: P::Snowflake,
        burst: P::Poof,
        display: Some("minecraft:snowball"),
        pieces: 16,
        sound: "minecraft:entity.snow_golem.death",
        glow: 0xddeeff,
    },
};
