//! Night Phantom: the Phantom's boss version. It hunts the sleepless: a swoop, a
//! screech, its brood, a storm of talons, a fading shroud and the midnight hunt.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use crate::common::mob::profile::*;

pub const KIND: &str = "minecraft:phantom";
pub const NAME: &str = "phantom";
const TITLE: &str = "Night Phantom";

const RITE_BLOCK: &str = "minecraft:cobbled_deepslate";
const OFFERING: &str = "minecraft:phantom_membrane";
const OFFERING_COUNT: u32 = 4;
const RITE: [[Option<&'static str>; 3]; 3] = crate::common::mob::profile::rite_grid(RITE_BLOCK);

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "phantom",
    title: "Night Phantom",
    description: "Ground the phantom that hunts the sleepless.",
    icon: "minecraft:phantom_membrane",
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
    bar_color: "blue",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "The night is over, and I can sleep at last.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "I hunted the sleepless until I forgot what sleep was.",
    text_color: "dark_blue",
    size: 1.4,
};

const CUE_SWOOP: Cue = &[
    cue::layer(0, "entity.phantom.swoop", 0.5, 3.0),
    cue::layer(0, "entity.phantom.ambient", 0.6, 2.0),
    cue::layer(12, "entity.player.attack.sweep", 0.7, 1.5),
];
const CUE_ORBIT: Cue = &[
    cue::layer(0, "entity.phantom.ambient", 0.5, 3.0),
    cue::layer(4, "entity.phantom.flap", 0.6, 2.0),
    cue::layer(12, "entity.phantom.swoop", 0.7, 1.5),
];
const CUE_CAGE: Cue = &[
    cue::layer(0, "entity.phantom.flap", 0.5, 3.0),
    cue::layer(4, "entity.phantom.bite", 0.6, 2.0),
    cue::layer(14, "entity.phantom.hurt", 0.7, 1.5),
];
const CUE_CHAIN: Cue = &[
    cue::layer(0, "entity.phantom.swoop", 0.6, 4.0),
    cue::layer(4, "entity.phantom.bite", 0.5, 2.0),
    cue::layer(14, "entity.phantom.death", 0.8, 1.5),
];
const CUE_BROOD: Cue = &[
    cue::layer(0, "entity.phantom.ambient", 0.6, 3.0),
    cue::layer(4, "entity.phantom.flap", 0.5, 2.0),
    cue::layer(14, "entity.phantom.swoop", 0.7, 1.5),
];

const ABILITIES: [Ability; 5] = [
    Ability {
        name: "swoop",
        cue: CUE_SWOOP,
        pattern: Pattern::Line(crate::common::mob::profile::LineSpec {
            damage: 10.0,
            length: 14.0,
            width: 1.4,
            windup: 24,
            lock: 8,
            kind: Kind::Physical,
            particle: P::Soul,
            display: Some("minecraft:phantom_membrane"),
            display_scale: 1.8,
            glow: 0x5555ff,
            dash: true,
            dash_speed: 1.4,
            crash_damage: 12.0,
            crash_radius: 3.5,
            blockable: true,
        }),
    },
    Ability {
        name: "talon_orbit",
        cue: CUE_ORBIT,
        pattern: Pattern::Orbit(crate::common::mob::profile::OrbitSpec {
            damage: 8.0,
            radius: 4.0,
            width: 1.0,
            height: 1.6,
            orbit_y: 1.3,
            blades: 3,
            windup: 22,
            lock: 8,
            spin_ticks: 32,
            kind: Kind::Physical,
            particle: P::Soul,
            display: Some("minecraft:phantom_membrane"),
            display_scale: 1.4,
            glow: 0x5555ff,
        }),
    },
    Ability {
        name: "night_cage",
        cue: CUE_CAGE,
        pattern: Pattern::Cage(crate::common::mob::profile::CageSpec {
            damage: 6.0,
            radius: 6.0,
            inner: 2.0,
            width: 0.9,
            height: 3.0,
            pillars: 8,
            windup: 24,
            lock: 8,
            shrink_ticks: 30,
            kind: Kind::Physical,
            particle: P::Soul,
            display: Some("block:minecraft:cobbled_deepslate"),
            display_scale: 0.5,
            glow: 0x5555ff,
        }),
    },
    Ability {
        name: "dive_chain",
        cue: CUE_CHAIN,
        pattern: Pattern::Chain(crate::common::mob::profile::ChainSpec {
            damage: 7.0,
            radius: 2.2,
            count: 4,
            step_ticks: 8,
            warn: 6,
            kind: Kind::Physical,
            particle: P::Soul,
            display: Some("minecraft:phantom_membrane"),
            display_scale: 1.4,
            glow: 0x5555ff,
        }),
    },
    Ability {
        name: "nightmare",
        cue: CUE_BROOD,
        pattern: Pattern::Summon(crate::common::mob::profile::SummonSpec {
            kind: "minecraft:phantom",
            count: 2,
            lifetime: 240,
            ring: 3.0,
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
    first_cooldown: 50,
    spawn_chance: 0.05,
    natural_only: false,
    marker: "just_another_bosses.wings_in_the_dark",
    rite: Some(RiteDef {
        block: RITE_BLOCK,
        offering: OFFERING,
        count: OFFERING_COUNT,
    }),
    base_armor: 2.0,
    base_toughness: 0.0,
    melee_damage: 5.0,
    knockback: 0.3,
    health_scale: 25.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 2.0,
    effects: &["minecraft:fire_resistance"],
    defuse: false,
    abilities: &ABILITIES,
    half_pool: &[0, 3],
    phase1_pool: &[],
    gear: &[],
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::Soul,
        radius: 1.0,
        height: 1.0,
        every: 5,
    }),
    spawn_sound: "minecraft:entity.phantom.ambient",
    enrage_sound: "minecraft:entity.phantom.swoop",
    enrage_particle: P::Soul,
    death: DeathFx {
        particle: P::Soul,
        burst: P::LargeSmoke,
        display: Some("minecraft:phantom_membrane"),
        pieces: 14,
        sound: "minecraft:entity.phantom.death",
        glow: 0x5555ff,
    },
    showpiece: crate::common::mob::profile::Showpiece {

        display: "minecraft:phantom_membrane",
        count: 3,
        radius: 1.8,
        height: 1.6,
        scale: 1.1,
        glow: 0x5555ff,
        enrage_glow: 0xff3333,
        spin: 0.16,
    },
    kit: None,
};
