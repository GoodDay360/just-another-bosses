//! Ancient Guardian: the Elder Guardian's boss version, a two-phase mini-boss.
//!
//! Phase 1 keeps its ancient watch: tide, lance and its vanilla beam. At 25% the shell cracks;
//! the icon pieces pull together and the Tyrant rises with the whirlpool, its guardian call, a
//! sweeping lance and the abyssal wave.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use super::profile::*;

pub const KIND: &str = "minecraft:elder_guardian";
pub const NAME: &str = "elder_guardian";
const TITLE: &str = "Ancient Guardian";

const RITE_BLOCK: &str = "minecraft:prismarine_bricks";
const OFFERING: &str = "minecraft:prismarine_shard";
const OFFERING_COUNT: u32 = 4;
const RITE: [[Option<&'static str>; 3]; 3] = super::profile::rite_grid(RITE_BLOCK);

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "elder_guardian",
    title: "Deep Tyrant",
    description: "Break the ancient guardian beneath the waves.",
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
        name: "Ancient Guardian",
        bar_color: "blue",
        health_percent: 25.0,
        delay_seconds: None,
        death_line: "The deep still calls|You have broken my body, but the deep still needs a keeper.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "I have guarded these drowned halls since long before you came.",
        text_color: "dark_aqua",
        size: 2.2,
    },
    PhaseSpec {
        key: "phase_2",
        name: "Deep Guardian",
        bar_color: "red",
        health_percent: 75.0,
        delay_seconds: Some(5.0),
        death_line: "My watch is over, and the drowned halls can finally rest.",
        rise_title: "The Deep Rises",
        rise_subtitle: "The ancient guardian returns",
        rise_line: "I took the Rift's power to keep this watch, and I will keep it.",
        text_color: "dark_blue",
        size: 2.4,
    },
];

const CUE_SWEEP: Cue = &[
    cue::layer(0, "entity.elder_guardian.ambient", 0.5, 3.0),
    cue::layer(4, "block.conduit.activate", 0.6, 2.0),
    cue::layer(16, "entity.guardian.attack", 0.7, 1.5),
];
const CUE_CAGE: Cue = &[
    cue::layer(0, "block.bubble_column.upwards_inside", 0.5, 3.0),
    cue::layer(4, "entity.elder_guardian.curse", 0.6, 2.0),
    cue::layer(14, "entity.elder_guardian.ambient_land", 0.7, 1.5),
];
const CUE_PILLARS: Cue = &[
    cue::layer(0, "block.conduit.ambient", 0.5, 2.5),
    cue::layer(4, "entity.guardian.ambient", 0.6, 2.0),
    cue::layer(14, "entity.guardian.death", 0.7, 1.5),
];
const CUE_CALL: Cue = &[
    cue::layer(0, "entity.elder_guardian.curse", 0.5, 2.5),
    cue::layer(4, "entity.guardian.ambient", 0.6, 2.0),
    cue::layer(14, "block.conduit.ambient", 0.7, 1.6),
];
const CUE_ORBIT: Cue = &[
    cue::layer(0, "entity.guardian.attack", 0.6, 4.0),
    cue::layer(6, "block.conduit.attack.target", 0.7, 2.0),
    cue::layer(18, "entity.guardian.death", 0.8, 1.4),
];
const CUE_WALL: Cue = &[
    cue::layer(0, "entity.elder_guardian.ambient_land", 0.5, 4.0),
    cue::layer(4, "entity.elder_guardian.curse", 0.6, 2.5),
    cue::layer(22, "entity.warden.sonic_boom", 0.8, 1.5),
];

const ABILITIES: [Ability; 6] = [
    Ability {
        name: "prismarine_sweep",
        cue: CUE_SWEEP,
        pattern: Pattern::Sweep(super::profile::SweepSpec {
            damage: 8.0,
            length: 16.0,
            width: 1.6,
            arc_degrees: 140.0,
            height: 2.5,
            windup: 28,
            lock: 10,
            sweep_ticks: 32,
            kind: Kind::Soul,
            particle: P::Electric,
            display: Some("minecraft:prismarine_shard"),
            display_scale: 2.2,
            glow: 0x33ffff,
        }),
    },
    Ability {
        name: "tide_cage",
        cue: CUE_CAGE,
        pattern: Pattern::Cage(super::profile::CageSpec {
            damage: 5.0,
            radius: 8.0,
            inner: 2.5,
            width: 0.9,
            height: 3.0,
            pillars: 8,
            windup: 30,
            lock: 10,
            shrink_ticks: 34,
            kind: Kind::Soul,
            particle: P::Soul,
            display: Some("block:minecraft:prismarine"),
            display_scale: 0.55,
            glow: 0x33ffff,
        }),
    },
    Ability {
        name: "abyssal_pillars",
        cue: CUE_PILLARS,
        pattern: Pattern::Pillar(super::profile::PillarSpec {
            damage: 10.0,
            radius: 3.0,
            rise: 3.5,
            height: 4.0,
            count: 3,
            aim: 28,
            lock: 10,
            rise_ticks: 18,
            spacing: 16,
            kind: Kind::Soul,
            particle: P::Soul,
            display: Some("block:minecraft:prismarine_bricks"),
            display_scale: 0.55,
            glow: 0x33ffff,
        }),
    },
    Ability {
        name: "guardian_call",
        cue: CUE_CALL,
        pattern: Pattern::Summon(super::profile::SummonSpec {
            kind: "minecraft:guardian",
            count: 2,
            lifetime: 240,
            ring: 3.0,
        }),
    },
    Ability {
        name: "rift_orbit",
        cue: CUE_ORBIT,
        pattern: Pattern::Orbit(super::profile::OrbitSpec {
            damage: 9.0,
            radius: 6.0,
            width: 1.2,
            height: 1.8,
            orbit_y: 1.6,
            blades: 3,
            windup: 28,
            lock: 10,
            spin_ticks: 36,
            kind: Kind::Soul,
            particle: P::Electric,
            display: Some("minecraft:prismarine_crystals"),
            display_scale: 1.5,
            glow: 0x33ffff,
        }),
    },
    Ability {
        name: "tidal_wall",
        cue: CUE_WALL,
        pattern: Pattern::Wall(super::profile::WallSpec {
            damage: 9.0,
            width: 3.0,
            length: 16.0,
            height: 3.0,
            columns: 6,
            windup: 30,
            lock: 10,
            travel_ticks: 28,
            kind: Kind::Soul,
            particle: P::Soul,
            display: Some("block:minecraft:prismarine_bricks"),
            display_scale: 0.5,
            glow: 0x33ffff,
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
    half_pool: &[0, 4],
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
    showpiece: super::profile::Showpiece {

        display: "minecraft:heart_of_the_sea",
        count: 1,
        radius: 2.4,
        height: 2.2,
        scale: 1.4,
        glow: 0x33ffff,
        enrage_glow: 0xaa55ff,
        spin: 0.12,
    },
};
