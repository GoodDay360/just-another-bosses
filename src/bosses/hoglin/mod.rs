//! Crimson Hoglin: the Hoglin's boss version. It leads the crimson wood's hunt: a tusk charge,
//! a stampede, gore, a bellow and the ground itself answering.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use crate::common::mob::profile::*;

pub const KIND: &str = "minecraft:hoglin";
pub const NAME: &str = "hoglin";
const TITLE: &str = "Crimson Hoglin";

const RITE_BLOCK: &str = "minecraft:crimson_stem";
const OFFERING: &str = "minecraft:crimson_fungus";
const OFFERING_COUNT: u32 = 8;
const RITE: [[Option<&'static str>; 3]; 3] = crate::common::mob::profile::rite_grid(RITE_BLOCK);

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "hoglin",
    title: "Crimson Hoglin",
    description: "Break the beast that leads the herd",
    icon: "minecraft:crimson_fungus",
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
    bar_color: "red",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "My herd will find its own way now.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "I led my herd through the Rift, and we came back changed.",
    text_color: "dark_red",
    size: 2.2,
};

const CUE_CHARGE: Cue = &[
    cue::layer(0, "entity.hoglin.angry", 0.5, 3.0),
    cue::layer(4, "entity.hoglin.attack", 0.6, 2.0),
    cue::layer(14, "entity.hoglin.hurt", 0.7, 1.5),
];
const CUE_ORBIT: Cue = &[
    cue::layer(0, "entity.hoglin.ambient", 0.5, 3.0),
    cue::layer(4, "entity.hoglin.angry", 0.6, 2.0),
    cue::layer(14, "entity.hoglin.step", 0.7, 1.5),
];
const CUE_CAGE: Cue = &[
    cue::layer(0, "entity.hoglin.step", 0.5, 3.0),
    cue::layer(4, "block.netherrack.break", 0.6, 2.0),
    cue::layer(16, "entity.generic.explode", 0.8, 1.5),
];
const CUE_WALL: Cue = &[
    cue::layer(0, "entity.hoglin.angry", 0.5, 4.0),
    cue::layer(4, "entity.ravager.ambient", 0.6, 2.0),
    cue::layer(16, "entity.warden.sonic_boom", 0.8, 1.5),
];
const CUE_STAMPEDE: Cue = &[
    cue::layer(0, "entity.hoglin.step", 0.6, 2.5),
    cue::layer(4, "entity.hoglin.ambient", 0.7, 2.0),
    cue::layer(10, "entity.hoglin.hurt", 0.5, 1.6),
];

const ABILITIES: [Ability; 5] = [
    Ability {
        name: "tusk_charge",
        cue: CUE_CHARGE,
        pattern: Pattern::Line(crate::common::mob::profile::LineSpec {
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
        name: "gore_orbit",
        cue: CUE_ORBIT,
        pattern: Pattern::Orbit(crate::common::mob::profile::OrbitSpec {
            damage: 9.0,
            radius: 3.5,
            width: 1.0,
            height: 1.8,
            orbit_y: 1.4,
            blades: 3,
            windup: 24,
            lock: 8,
            spin_ticks: 32,
            kind: Kind::Physical,
            particle: P::LargeSmoke,
            display: Some("minecraft:crimson_fungus"),
            display_scale: 1.5,
            glow: 0xcc3333,
        }),
    },
    Ability {
        name: "quake_cage",
        cue: CUE_CAGE,
        pattern: Pattern::Cage(crate::common::mob::profile::CageSpec {
            damage: 8.0,
            radius: 7.0,
            inner: 2.5,
            width: 1.0,
            height: 3.0,
            pillars: 8,
            windup: 28,
            lock: 8,
            shrink_ticks: 32,
            kind: Kind::Physical,
            particle: P::LargeSmoke,
            display: Some("block:minecraft:netherrack"),
            display_scale: 0.5,
            glow: 0xcc3333,
        }),
    },
    Ability {
        name: "stampede_front",
        cue: CUE_WALL,
        pattern: Pattern::Wall(crate::common::mob::profile::WallSpec {
            damage: 10.0,
            width: 3.2,
            length: 16.0,
            height: 2.8,
            columns: 6,
            windup: 28,
            lock: 8,
            travel_ticks: 26,
            kind: Kind::Physical,
            particle: P::LargeSmoke,
            display: Some("block:minecraft:crimson_stem"),
            display_scale: 0.4,
            glow: 0xcc3333,
        }),
    },
    Ability {
        name: "stampede",
        cue: CUE_STAMPEDE,
        pattern: Pattern::Summon(crate::common::mob::profile::SummonSpec {
            kind: "minecraft:hoglin",
            count: 2,
            lifetime: 200,
            ring: 4.0,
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
    rite: Some(RiteDef {
        block: RITE_BLOCK,
        offering: OFFERING,
        count: OFFERING_COUNT,
    }),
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
    half_pool: &[0, 3],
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
    showpiece: crate::common::mob::profile::Showpiece {

        display: "minecraft:crimson_fungus",
        count: 2,
        radius: 2.0,
        height: 1.6,
        scale: 1.2,
        glow: 0xcc3333,
        enrage_glow: 0xff7700,
        spin: 0.10,
    },
    kit: None,
};
