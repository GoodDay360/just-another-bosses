//! Fuse Creeper: the Creeper's boss version. Its own fuse never lights; the fight is a series
//! of marked blasts, a charge that ends in one, and a charged core that sweeps the ground.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use super::profile::*;

pub const KIND: &str = "minecraft:creeper";
pub const NAME: &str = "creeper";
const TITLE: &str = "Fuse Creeper";

const RITE_BLOCK: &str = "minecraft:mossy_cobblestone";
const OFFERING: &str = "minecraft:gunpowder";
const OFFERING_COUNT: u32 = 4;
const RITE: [[Option<&'static str>; 3]; 3] = super::profile::rite_grid(RITE_BLOCK);

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "creeper",
    title: "Fuse Creeper",
    description: "End the creeper that chose its own end.",
    icon: "minecraft:gunpowder",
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
    bar_color: "green",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "I finally chose when my own end would come.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "I was made to explode, but I chose to wait.",
    text_color: "green",
    size: 2.0,
};

const CUE_CHARGE: Cue = &[
    cue::layer(0, "entity.creeper.primed", 0.6, 2.0),
    cue::layer(6, "entity.creeper.hurt", 0.7, 1.5),
    cue::layer(20, "entity.generic.explode", 0.8, 1.4),
];
const CUE_CHAIN: Cue = &[
    cue::layer(0, "block.tnt.primed", 0.5, 3.0),
    cue::layer(4, "entity.creeper.primed", 0.6, 2.0),
    cue::layer(12, "block.tnt.primed", 0.7, 1.8),
];
const CUE_ORBIT: Cue = &[
    cue::layer(0, "entity.creeper.primed", 0.5, 3.0),
    cue::layer(0, "block.tnt.primed", 0.6, 2.0),
    cue::layer(10, "entity.generic.explode", 0.7, 1.4),
];
const CUE_WALL: Cue = &[
    cue::layer(0, "entity.creeper.primed", 0.5, 4.0),
    cue::layer(4, "block.tnt.primed", 0.6, 2.5),
    cue::layer(16, "entity.generic.explode", 0.7, 1.6),
];
const CUE_POOL: Cue = &[
    cue::layer(0, "block.tnt.primed", 0.6, 2.0),
    cue::layer(4, "entity.creeper.hurt", 0.5, 1.6),
    cue::layer(16, "entity.generic.explode", 0.8, 1.3),
];

const ABILITIES: [Ability; 5] = [
    Ability {
        name: "fuse_charge",
        cue: CUE_CHARGE,
        pattern: Pattern::Line(super::profile::LineSpec {
            damage: 8.0,
            length: 8.0,
            width: 1.3,
            windup: 26,
            lock: 8,
            kind: Kind::Physical,
            particle: P::LargeSmoke,
            display: Some("minecraft:gunpowder"),
            display_scale: 2.0,
            glow: 0x55ff55,
            dash: true,
            dash_speed: 0.5,
            crash_damage: 20.0,
            crash_radius: 5.0,
            blockable: true,
        }),
    },
    Ability {
        name: "chain_detonation",
        cue: CUE_CHAIN,
        pattern: Pattern::Chain(super::profile::ChainSpec {
            damage: 10.0,
            radius: 3.0,
            count: 4,
            step_ticks: 12,
            warn: 8,
            kind: Kind::Physical,
            particle: P::Explosion,
            display: Some("block:minecraft:tnt"),
            display_scale: 0.5,
            glow: 0xff5555,
        }),
    },
    Ability {
        name: "tnt_orbit",
        cue: CUE_ORBIT,
        pattern: Pattern::Orbit(super::profile::OrbitSpec {
            damage: 8.0,
            radius: 4.5,
            width: 1.1,
            height: 1.8,
            orbit_y: 1.4,
            blades: 4,
            windup: 26,
            lock: 8,
            spin_ticks: 32,
            kind: Kind::Physical,
            particle: P::LargeSmoke,
            display: Some("block:minecraft:tnt"),
            display_scale: 0.5,
            glow: 0xff5555,
        }),
    },
    Ability {
        name: "blast_wall",
        cue: CUE_WALL,
        pattern: Pattern::Wall(super::profile::WallSpec {
            damage: 9.0,
            width: 2.4,
            length: 12.0,
            height: 2.5,
            columns: 5,
            windup: 26,
            lock: 8,
            travel_ticks: 22,
            kind: Kind::Physical,
            particle: P::Explosion,
            display: Some("block:minecraft:tnt"),
            display_scale: 0.5,
            glow: 0xff5555,
        }),
    },
    Ability {
        name: "blast_field",
        cue: CUE_POOL,
        pattern: Pattern::Pool(super::profile::PoolSpec {
            damage: 4.0,
            radius: 4.0,
            at_target: false,
            windup: 24,
            duration: 80,
            interval: 20,
            kind: Kind::Physical,
            particle: P::LargeSmoke,
            effect: "",
            effect_duration: 0,
            effect_amplifier: 0,
            display: Some("block:minecraft:tnt"),
            display_scale: 0.5,
            glow: 0xff5555,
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
    first_cooldown: 70,
    spawn_chance: 0.02,
    natural_only: true,
    marker: "just_another_bosses.last_fuse",
    rite: Some(RiteDef {
        block: RITE_BLOCK,
        offering: OFFERING,
        count: OFFERING_COUNT,
    }),
    base_armor: 0.0,
    base_toughness: 0.0,
    melee_damage: 4.0,
    knockback: 0.3,
    health_scale: 25.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 0.0,
    effects: &[],
    defuse: true,
    abilities: &ABILITIES,
    half_pool: &[1, 2],
    phase1_pool: &[],
    gear: &[],
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::LargeSmoke,
        radius: 0.8,
        height: 1.0,
        every: 5,
    }),
    spawn_sound: "minecraft:entity.creeper.primed",
    enrage_sound: "minecraft:entity.creeper.primed",
    enrage_particle: P::Explosion,
    death: DeathFx {
        particle: P::Explosion,
        burst: P::LargeSmoke,
        display: Some("minecraft:gunpowder"),
        pieces: 16,
        sound: "minecraft:entity.generic.explode",
        glow: 0x55ff55,
    },
    showpiece: super::profile::Showpiece {

        display: "minecraft:gunpowder",
        count: 3,
        radius: 1.8,
        height: 1.6,
        scale: 1.2,
        glow: 0x55ff55,
        enrage_glow: 0x66ddff,
        spin: 0.10,
    },
};
