//! Tyrant of the Deep: the Elder Guardian's boss version, a two-phase mini-boss.
//!
//! Phase 1 keeps its ancient watch: tide, lance and its vanilla beam. At 25% the shell cracks;
//! the icon pieces pull together and the Tyrant rises with the whirlpool, its guardian call, a
//! sweeping lance and the abyssal wave.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use super::profile::{
    Ability, Aura, DeathFx, LineSpec, P, Pattern, Profile, PullSpec, RiteDef, SummonSpec,
    WaveSpec,
};

pub const KIND: &str = "minecraft:elder_guardian";
pub const NAME: &str = "elder_guardian";
const TITLE: &str = "Tyrant of the Deep";

const RITE_BLOCK: &str = "minecraft:prismarine_bricks";
const OFFERING: &str = "minecraft:prismarine_shard";
const OFFERING_COUNT: u32 = 4;
const RITE: [[Option<&'static str>; 3]; 3] = super::profile::rite_grid(RITE_BLOCK);

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "elder_guardian",
    title: "Tyrant of the Deep",
    description: "Break the ancient sentinel beneath the waves",
    icon: "minecraft:heart_of_the_sea",
    head: None,
    tier: Tier::MiniBoss,
    encounter: Encounter::Rite {
        grid: RITE,
        note: super::profile::RITE_NOTE,
        offering: Some((OFFERING, OFFERING_COUNT)),
    },
};

const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: "The Drowned Sentinel",
        bar_color: "blue",
        health_percent: 25.0,
        delay_seconds: None,
        death_line: "The deep is silent|It has kept its watch too long.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "Something old has heard you.",
        text_color: "dark_aqua",
        size: 2.2,
    },
    PhaseSpec {
        key: "phase_2",
        name: TITLE,
        bar_color: "red",
        health_percent: 75.0,
        delay_seconds: Some(5.0),
        death_line: "Let the deep lie still.",
        rise_title: "The Deep Answers",
        rise_subtitle: "",
        rise_line: "It will not let go.",
        text_color: "dark_blue",
        size: 2.4,
    },
];

const CUE_PULL: Cue = &[
    cue::layer(0, "entity.elder_guardian.ambient", 0.5, 3.0),
    cue::layer(0, "block.bubble_column.upwards_inside", 0.6, 2.0),
    cue::layer(10, "entity.elder_guardian.curse", 0.7, 1.5),
];

const CUE_LANCE: Cue = &[
    cue::layer(0, "entity.guardian.attack", 0.5, 3.0),
    cue::layer(0, "block.conduit.activate", 0.6, 2.0),
    cue::layer(12, "entity.guardian.death", 0.7, 1.5),
];

const CUE_WHIRL: Cue = &[
    cue::layer(0, "block.bubble_column.whirlpool_inside", 0.5, 3.0),
    cue::layer(4, "entity.elder_guardian.ambient", 0.6, 2.0),
    cue::layer(18, "entity.elder_guardian.curse", 0.8, 1.5),
];

const CUE_CALL: Cue = &[
    cue::layer(0, "entity.elder_guardian.curse", 0.5, 2.5),
    cue::layer(4, "entity.guardian.ambient", 0.6, 2.0),
    cue::layer(14, "block.conduit.ambient", 0.7, 1.6),
];

const CUE_SWEEP: Cue = &[
    cue::layer(0, "entity.guardian.attack", 0.6, 4.0),
    cue::layer(6, "block.conduit.attack.target", 0.7, 2.0),
    cue::layer(18, "entity.guardian.death", 0.8, 1.4),
];

const CUE_ABYSS: Cue = &[
    cue::layer(0, "entity.elder_guardian.ambient_land", 0.5, 4.0),
    cue::layer(4, "entity.elder_guardian.curse", 0.6, 2.5),
    cue::layer(22, "entity.warden.sonic_boom", 0.8, 1.5),
];

const ABILITIES: [Ability; 6] = [
    Ability {
        name: "tide_pull",
        cue: CUE_PULL,
        pattern: Pattern::Pull(PullSpec {
            radius: 9.0,
            windup: 24,
            strength: 0.9,
            upward: 0.2,
            damage: 4.0,
            kind: Kind::Physical,
            particle: P::Soul,
            toward: true,
        }),
    },
    Ability {
        name: "prismarine_lance",
        cue: CUE_LANCE,
        pattern: Pattern::Line(LineSpec {
            damage: 9.0,
            length: 16.0,
            width: 1.4,
            windup: 26,
            lock: 10,
            kind: Kind::Soul,
            particle: P::Electric,
            display: Some("minecraft:prismarine_shard"),
            display_scale: 2.2,
            glow: 0x33ffff,
            dash: false,
            dash_speed: 1.0,
            crash_damage: 0.0,
            crash_radius: 2.0,
            blockable: false,
        }),
    },
    Ability {
        name: "whirlpool",
        cue: CUE_WHIRL,
        pattern: Pattern::Wave(WaveSpec {
            damage: 7.0,
            radius: 9.0,
            speed: 0.6,
            band: 0.7,
            height: 1.5,
            charge: 30,
            lock: 10,
            kind: Kind::Soul,
            particle: P::Soul,
            inner_particle: P::Sculk,
        }),
    },
    Ability {
        name: "guardian_call",
        cue: CUE_CALL,
        pattern: Pattern::Summon(SummonSpec {
            kind: "minecraft:guardian",
            count: 2,
            lifetime: 240,
            ring: 3.0,
        }),
    },
    Ability {
        name: "laser_sweep",
        cue: CUE_SWEEP,
        pattern: Pattern::Line(LineSpec {
            damage: 8.0,
            length: 18.0,
            width: 2.0,
            windup: 28,
            lock: 10,
            kind: Kind::Soul,
            particle: P::Electric,
            display: Some("minecraft:prismarine_crystals"),
            display_scale: 2.4,
            glow: 0x33ffff,
            dash: false,
            dash_speed: 1.0,
            crash_damage: 0.0,
            crash_radius: 2.5,
            blockable: false,
        }),
    },
    Ability {
        name: "abyssal_wave",
        cue: CUE_ABYSS,
        pattern: Pattern::Wave(WaveSpec {
            damage: 9.0,
            radius: 12.0,
            speed: 0.9,
            band: 0.8,
            height: 1.5,
            charge: 34,
            lock: 12,
            kind: Kind::Soul,
            particle: P::Sonic,
            inner_particle: P::Soul,
        }),
    },
];

pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    title: TITLE,
    advancement: ADVANCEMENT,
    phases: &PHASES,
    reach: 40.0,
    first_cooldown: 65,
    spawn_chance: 0.5,
    natural_only: false,
    marker: "just_another_bosses.tyrant_of_the_deep",
    rite: RiteDef {
        block: RITE_BLOCK,
        offering: OFFERING,
        count: OFFERING_COUNT,
    },
    base_armor: 10.0,
    base_toughness: 4.0,
    melee_damage: 8.0,
    knockback: 0.8,
    health_scale: 12.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 8.0,
    effects: &["minecraft:water_breathing"],
    defuse: false,
    abilities: &ABILITIES,
    half_pool: &[1, 2],
    phase1_pool: &[0, 1],
    gear: &[],
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::Soul,
        radius: 1.5,
        height: 1.0,
        every: 4,
    }),
    spawn_sound: "minecraft:entity.elder_guardian.ambient",
    enrage_sound: "minecraft:entity.elder_guardian.curse",
    enrage_particle: P::Soul,
    death: DeathFx {
        particle: P::Soul,
        burst: P::Sonic,
        display: Some("minecraft:heart_of_the_sea"),
        pieces: 20,
        sound: "minecraft:entity.elder_guardian.death",
        glow: 0x33ffff,
    },
};
