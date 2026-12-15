//! The Snow Guardian: the Snow Golem's boss version. A small guardian that still watches the
//! door its builder left beneath the snow, changed by power from the Rift. It throws packed
//! snow, raises lances of ice and rolls through the white; below half, the whole storm comes
//! down.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use crate::common::passive::profile::{
    Ability, Aura, ConeSpec, ConstructSpec, DeathFx, LineSpec, P, Pattern, Profile, RiteDef,
    RollSpec, VolleySpec,
};

pub const KIND: &str = "minecraft:snow_golem";
pub const NAME: &str = "snow_golem";
const TITLE: &str = "The Snow Guardian";

const SNOW_BLOCK: &str = "minecraft:snow_block";
const PUMPKIN: &str = "minecraft:carved_pumpkin";

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "snow_golem",
    title: TITLE,
    description: "End the watch beneath the snow",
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
    death_line: "I have guarded this door long enough. Now I can rest.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "I was built to guard this door. My builder never came back.",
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
const CUE_SENTINELS: Cue = &[
    cue::layer(0, "entity.snow_golem.ambient", 0.8, 4.0),
    cue::layer(0, "block.snow.place", 0.7, 3.5),
    cue::layer(0, "block.glass.break", 0.6, 3.0),
    cue::layer(10, "entity.snow_golem.death", 0.5, 2.5),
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
        pattern: Pattern::Cone(ConeSpec {
            damage: 5.0,
            radius: 7.0,
            half_angle: 38.0,
            windup: 28,
            lock: 10,
            kind: Kind::Soul,
            particle: P::Snowflake,
            blockable: false,
        }),
    },
    Ability {
        name: "powder_roll",
        cue: CUE_ROLL,
        pattern: Pattern::Roll(RollSpec {
            damage: 6.0,
            crash_damage: 8.0,
            radius: 3.0,
            length: 10.0,
            width: 1.2,
            windup: 22,
            lock: 8,
            speed: 0.6,
            kind: Kind::Physical,
            particle: P::Poof,
            display: "block:minecraft:snow_block",
            display_scale: 1.0,
            glow: 0xddeeff,
            blockable: true,
        }),
    },
    Ability {
        name: "snowbound_sentinels",
        cue: CUE_SENTINELS,
        pattern: Pattern::Construct(ConstructSpec {
            damage: 5.0,
            radius: 2.5,
            ring: 4.5,
            count: 3,
            windup: 30,
            lock: 10,
            kind: Kind::Physical,
            particle: P::Snowflake,
            display: "block:minecraft:snow_block",
            top: Some("block:minecraft:carved_pumpkin"),
            pieces: 2,
            stack: 1.05,
            display_scale: 0.95,
            glow: 0xddeeff,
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
