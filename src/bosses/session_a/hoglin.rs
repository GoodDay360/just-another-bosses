//! The Blooded Herd: the Hoglin's boss version. It leads the crimson wood's hunt: a tusk charge,
//! a stampede, gore, a bellow and the ground itself answering.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use super::profile::{
    Ability, Aura, DeathFx, LineSpec, MarkSpec, NovaSpec, P, Pattern, Profile, RiteDef,
    SummonSpec, WaveSpec,
};

pub const KIND: &str = "minecraft:hoglin";
pub const NAME: &str = "hoglin";
const TITLE: &str = "The Blooded Herd";

const RITE_BLOCK: &str = "minecraft:crimson_stem";
const OFFERING: &str = "minecraft:crimson_fungus";
const OFFERING_COUNT: u32 = 8;
const RITE: [[Option<&'static str>; 3]; 3] = super::profile::rite_grid(RITE_BLOCK);

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "hoglin",
    title: "The Blooded Herd",
    description: "Break the beast that leads the herd",
    icon: "minecraft:crimson_fungus",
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
    bar_color: "red",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "The crimson wood is quiet.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "It will not stop.",
    text_color: "dark_red",
    size: 2.2,
};

const CUE_CHARGE: Cue = &[
    cue::layer(0, "entity.hoglin.angry", 0.5, 3.0),
    cue::layer(4, "entity.hoglin.attack", 0.6, 2.0),
    cue::layer(14, "entity.hoglin.hurt", 0.7, 1.5),
];

const CUE_STAMPEDE: Cue = &[
    cue::layer(0, "entity.hoglin.ambient", 0.5, 3.0),
    cue::layer(4, "entity.hoglin.angry", 0.6, 2.0),
    cue::layer(14, "entity.hoglin.step", 0.7, 1.5),
];

const CUE_GORE: Cue = &[
    cue::layer(0, "entity.hoglin.attack", 0.5, 2.5),
    cue::layer(0, "entity.hoglin.hurt", 0.6, 2.0),
    cue::layer(8, "entity.hoglin.death", 0.7, 1.5),
];

const CUE_BELLOW: Cue = &[
    cue::layer(0, "entity.hoglin.angry", 0.5, 4.0),
    cue::layer(4, "entity.ravager.ambient", 0.6, 2.0),
    cue::layer(16, "entity.warden.sonic_boom", 0.8, 1.5),
];

const CUE_EARTH: Cue = &[
    cue::layer(0, "entity.hoglin.step", 0.5, 3.0),
    cue::layer(4, "block.netherrack.break", 0.6, 2.0),
    cue::layer(16, "entity.generic.explode", 0.8, 1.5),
];

const ABILITIES: [Ability; 5] = [
    Ability {
        name: "tusk_charge",
        cue: CUE_CHARGE,
        pattern: Pattern::Line(LineSpec {
            damage: 12.0,
            length: 16.0,
            width: 1.8,
            windup: 26,
            lock: 8,
            kind: Kind::Physical,
            particle: P::LargeSmoke,
            display: Some("minecraft:crimson_fungus"),
            display_scale: 2.0,
            glow: 0xcc3333,
            dash: true,
            dash_speed: 1.2,
            crash_damage: 14.0,
            crash_radius: 4.0,
            blockable: true,
        }),
    },
    Ability {
        name: "stampede",
        cue: CUE_STAMPEDE,
        pattern: Pattern::Summon(SummonSpec {
            kind: "minecraft:hoglin",
            count: 2,
            lifetime: 200,
            ring: 4.0,
        }),
    },
    Ability {
        name: "gore",
        cue: CUE_GORE,
        pattern: Pattern::Nova(NovaSpec {
            damage: 10.0,
            radius: 4.0,
            windup: 20,
            warn: 8,
            pulses: 2,
            pulse_every: 12,
            kind: Kind::Physical,
            particle: P::Smoke,
            display: Some("minecraft:crimson_fungus"),
            display_scale: 1.5,
            glow: 0xcc3333,
        }),
    },
    Ability {
        name: "bellow",
        cue: CUE_BELLOW,
        pattern: Pattern::Wave(WaveSpec {
            damage: 8.0,
            radius: 9.0,
            speed: 0.8,
            band: 0.7,
            height: 1.2,
            charge: 24,
            lock: 8,
            kind: Kind::Physical,
            particle: P::Smoke,
            inner_particle: P::LargeSmoke,
        }),
    },
    Ability {
        name: "earthshaker",
        cue: CUE_EARTH,
        pattern: Pattern::Mark(MarkSpec {
            damage: 14.0,
            radius: 4.0,
            count: 2,
            aim: 24,
            lock: 8,
            fall: 18,
            height: 22.0,
            spacing: 18,
            kind: Kind::Physical,
            particle: P::LargeSmoke,
            display: Some("block:minecraft:netherrack"),
            display_scale: 1.0,
            glow: 0xcc3333,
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
    first_cooldown: 60,
    spawn_chance: 0.05,
    natural_only: true,
    marker: "just_another_bosses.blooded_herd",
    rite: RiteDef {
        block: RITE_BLOCK,
        offering: OFFERING,
        count: OFFERING_COUNT,
    },
    base_armor: 8.0,
    base_toughness: 4.0,
    melee_damage: 8.0,
    knockback: 0.9,
    health_scale: 12.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 6.0,
    effects: &["minecraft:fire_resistance"],
    defuse: false,
    abilities: &ABILITIES,
    half_pool: &[0, 1],
    phase1_pool: &[],
    gear: &[],
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::Smoke,
        radius: 1.2,
        height: 1.0,
        every: 5,
    }),
    spawn_sound: "minecraft:entity.hoglin.ambient",
    enrage_sound: "minecraft:entity.hoglin.angry",
    enrage_particle: P::Smoke,
    death: DeathFx {
        particle: P::LargeSmoke,
        burst: P::Smoke,
        display: Some("minecraft:crimson_fungus"),
        pieces: 18,
        sound: "minecraft:entity.hoglin.death",
        glow: 0xcc3333,
    },
};
