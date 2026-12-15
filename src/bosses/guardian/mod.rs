//! Tide Guardian: the Guardian's boss version. A beam, a ring of spines, the tide's pull,
//! prismarine shots and a lock that falls from above.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use crate::common::mob::profile::*;

pub const KIND: &str = "minecraft:guardian";
pub const NAME: &str = "guardian";
const TITLE: &str = "Tide Guardian";

const RITE_BLOCK: &str = "minecraft:prismarine";
const OFFERING: &str = "minecraft:prismarine_shard";
const OFFERING_COUNT: u32 = 4;
const RITE: [[Option<&'static str>; 3]; 3] = crate::common::mob::profile::rite_grid(RITE_BLOCK);

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "guardian",
    title: "Tide Guardian",
    description: "End the watch kept beneath the tide.",
    icon: "minecraft:prismarine_shard",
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
    bar_color: "aqua",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "My watch is over, and the drowned hall can rest.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "I kept this watch long after the drowned hall forgot me.",
    text_color: "dark_aqua",
    size: 1.8,
};

const CUE_SWEEP: Cue = &[
    cue::layer(0, "entity.guardian.attack", 0.5, 3.0),
    cue::layer(4, "block.conduit.attack.target", 0.6, 2.0),
    cue::layer(14, "entity.guardian.death", 0.7, 1.5),
];
const CUE_PILLARS: Cue = &[
    cue::layer(0, "entity.guardian.ambient", 0.5, 2.5),
    cue::layer(0, "block.coral_block.break", 0.6, 2.0),
    cue::layer(10, "entity.guardian.hurt", 0.7, 1.5),
];
const CUE_ORBIT: Cue = &[
    cue::layer(0, "block.bubble_column.upwards_inside", 0.5, 2.5),
    cue::layer(4, "entity.guardian.ambient", 0.6, 2.0),
    cue::layer(12, "entity.guardian.attack", 0.7, 1.6),
];
const CUE_CAGE: Cue = &[
    cue::layer(0, "block.conduit.ambient", 0.5, 3.0),
    cue::layer(4, "entity.guardian.attack", 0.6, 2.0),
    cue::layer(16, "entity.guardian.death", 0.8, 1.5),
];
const CUE_WALL: Cue = &[
    cue::layer(0, "entity.guardian.ambient", 0.5, 3.5),
    cue::layer(4, "block.coral_block.break", 0.6, 2.2),
    cue::layer(16, "block.bubble_column.whirlpool_inside", 0.7, 1.5),
];

const ABILITIES: [Ability; 5] = [
    Ability {
        name: "beam_sweep",
        cue: CUE_SWEEP,
        pattern: Pattern::Sweep(crate::common::mob::profile::SweepSpec {
            damage: 7.0,
            length: 12.0,
            width: 1.5,
            arc_degrees: 160.0,
            height: 2.2,
            windup: 24,
            lock: 10,
            sweep_ticks: 32,
            kind: Kind::Soul,
            particle: P::Electric,
            display: Some("minecraft:prismarine_shard"),
            display_scale: 2.0,
            glow: 0x33ffff,
        }),
    },
    Ability {
        name: "prismarine_pillars",
        cue: CUE_PILLARS,
        pattern: Pattern::Pillar(crate::common::mob::profile::PillarSpec {
            damage: 8.0,
            radius: 2.6,
            rise: 2.8,
            height: 3.5,
            count: 3,
            aim: 24,
            lock: 8,
            rise_ticks: 16,
            spacing: 14,
            kind: Kind::Soul,
            particle: P::Soul,
            display: Some("minecraft:prismarine_crystals"),
            display_scale: 1.5,
            glow: 0x33ffff,
        }),
    },
    Ability {
        name: "spike_orbit",
        cue: CUE_ORBIT,
        pattern: Pattern::Orbit(crate::common::mob::profile::OrbitSpec {
            damage: 7.0,
            radius: 4.0,
            width: 1.0,
            height: 1.6,
            orbit_y: 1.2,
            blades: 3,
            windup: 22,
            lock: 8,
            spin_ticks: 32,
            kind: Kind::Soul,
            particle: P::Electric,
            display: Some("minecraft:prismarine_shard"),
            display_scale: 1.4,
            glow: 0x33ffff,
        }),
    },
    Ability {
        name: "bubble_cage",
        cue: CUE_CAGE,
        pattern: Pattern::Cage(crate::common::mob::profile::CageSpec {
            damage: 5.0,
            radius: 6.0,
            inner: 2.0,
            width: 0.9,
            height: 3.0,
            pillars: 8,
            windup: 24,
            lock: 8,
            shrink_ticks: 28,
            kind: Kind::Soul,
            particle: P::Soul,
            display: Some("block:minecraft:prismarine"),
            display_scale: 0.5,
            glow: 0x33ffff,
        }),
    },
    Ability {
        name: "tidal_wall",
        cue: CUE_WALL,
        pattern: Pattern::Wall(crate::common::mob::profile::WallSpec {
            damage: 7.0,
            width: 2.5,
            length: 12.0,
            height: 2.8,
            columns: 5,
            windup: 24,
            lock: 8,
            travel_ticks: 24,
            kind: Kind::Soul,
            particle: P::Soul,
            display: Some("block:minecraft:prismarine"),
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
    phases: &[PHASE],
    reach: 40.0,
    first_cooldown: 55,
    spawn_chance: 0.03,
    natural_only: true,
    marker: "just_another_bosses.drowned_watch",
    rite: Some(RiteDef {
        block: RITE_BLOCK,
        offering: OFFERING,
        count: OFFERING_COUNT,
    }),
    base_armor: 4.0,
    base_toughness: 2.0,
    melee_damage: 6.0,
    knockback: 0.6,
    health_scale: 16.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 6.0,
    effects: &["minecraft:water_breathing"],
    defuse: false,
    abilities: &ABILITIES,
    half_pool: &[0, 2],
    phase1_pool: &[],
    gear: &[],
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::Soul,
        radius: 1.2,
        height: 1.0,
        every: 4,
    }),
    spawn_sound: "minecraft:entity.guardian.ambient",
    enrage_sound: "minecraft:entity.guardian.attack",
    enrage_particle: P::Soul,
    death: DeathFx {
        particle: P::Soul,
        burst: P::Electric,
        display: Some("minecraft:prismarine_shard"),
        pieces: 16,
        sound: "minecraft:entity.guardian.death",
        glow: 0x33ffff,
    },
    showpiece: crate::common::mob::profile::Showpiece {

        display: "minecraft:prismarine_crystals",
        count: 3,
        radius: 1.8,
        height: 1.4,
        scale: 1.1,
        glow: 0x33ffff,
        enrage_glow: 0xaa55ff,
        spin: 0.14,
    },
    kit: None,
};
