//! Molten Cube: the Magma Cube's boss version. It is kept small so it never splits into
//! ordinary cubes; the phase size gives it the body. Lava leaps, a split that calls smaller
//! cubes, a molten wave, eruptions and a meltdown of shots.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use crate::common::mob::profile::*;

pub const KIND: &str = "minecraft:magma_cube";
pub const NAME: &str = "magma_cube";
const TITLE: &str = "Molten Cube";

const RITE_BLOCK: &str = "minecraft:blackstone";
const OFFERING: &str = "minecraft:magma_cream";
const OFFERING_COUNT: u32 = 4;
const RITE: [[Option<&'static str>; 3]; 3] = crate::common::mob::profile::rite_grid(RITE_BLOCK);

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "magma_cube",
    title: "Molten Cube",
    description: "Cool the fire beneath the world",
    icon: "minecraft:magma_cream",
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
    death_line: "My fire is out, and the soul inside it is free.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "I found a soul in the fire, and I kept it for myself.",
    text_color: "gold",
    size: 2.5,
};

const CUE_POOL: Cue = &[
    cue::layer(0, "block.lava.ambient", 0.5, 3.0),
    cue::layer(4, "entity.magma_cube.squish", 0.6, 2.0),
    cue::layer(12, "entity.blaze.burn", 0.7, 1.5),
];
const CUE_PILLARS: Cue = &[
    cue::layer(0, "entity.magma_cube.squish", 0.6, 3.0),
    cue::layer(4, "block.lava.pop", 0.5, 2.0),
    cue::layer(12, "entity.generic.explode", 0.8, 1.5),
];
const CUE_ORBIT: Cue = &[
    cue::layer(0, "block.lava.ambient", 0.4, 4.0),
    cue::layer(4, "entity.magma_cube.hurt", 0.5, 2.0),
    cue::layer(12, "entity.blaze.shoot", 0.7, 1.5),
];
const CUE_SPLIT: Cue = &[
    cue::layer(0, "entity.magma_cube.death_small", 0.5, 2.5),
    cue::layer(4, "entity.magma_cube.squish", 0.6, 2.0),
    cue::layer(14, "block.lava.pop", 0.7, 1.5),
];
const CUE_WALL: Cue = &[
    cue::layer(0, "entity.magma_cube.squish", 0.6, 3.5),
    cue::layer(4, "block.lava.pop", 0.5, 2.2),
    cue::layer(16, "entity.blaze.burn", 0.8, 1.5),
];

const ABILITIES: [Ability; 5] = [
    Ability {
        name: "lava_pool",
        cue: CUE_POOL,
        pattern: Pattern::Pool(crate::common::mob::profile::PoolSpec {
            damage: 4.0,
            radius: 4.5,
            at_target: false,
            windup: 26,
            duration: 100,
            interval: 20,
            kind: Kind::Soul,
            particle: P::Flame,
            effect: "",
            effect_duration: 0,
            effect_amplifier: 0,
            display: Some("block:minecraft:magma_block"),
            display_scale: 0.5,
            glow: 0xff6600,
        }),
    },
    Ability {
        name: "eruption_pillars",
        cue: CUE_PILLARS,
        pattern: Pattern::Pillar(crate::common::mob::profile::PillarSpec {
            damage: 10.0,
            radius: 3.0,
            rise: 3.0,
            height: 3.5,
            count: 4,
            aim: 24,
            lock: 8,
            rise_ticks: 16,
            spacing: 10,
            kind: Kind::Soul,
            particle: P::Flame,
            display: Some("block:minecraft:magma_block"),
            display_scale: 0.6,
            glow: 0xff6600,
        }),
    },
    Ability {
        name: "molten_orbit",
        cue: CUE_ORBIT,
        pattern: Pattern::Orbit(crate::common::mob::profile::OrbitSpec {
            damage: 8.0,
            radius: 4.5,
            width: 1.1,
            height: 1.7,
            orbit_y: 1.4,
            blades: 5,
            windup: 26,
            lock: 8,
            spin_ticks: 34,
            kind: Kind::Soul,
            particle: P::Flame,
            display: Some("block:minecraft:magma_block"),
            display_scale: 0.4,
            glow: 0xff6600,
        }),
    },
    Ability {
        name: "split",
        cue: CUE_SPLIT,
        pattern: Pattern::Summon(crate::common::mob::profile::SummonSpec {
            kind: "minecraft:magma_cube",
            count: 2,
            lifetime: 200,
            ring: 2.0,
        }),
    },
    Ability {
        name: "lava_wall",
        cue: CUE_WALL,
        pattern: Pattern::Wall(crate::common::mob::profile::WallSpec {
            damage: 8.0,
            width: 3.0,
            length: 12.0,
            height: 2.6,
            columns: 5,
            windup: 24,
            lock: 8,
            travel_ticks: 24,
            kind: Kind::Soul,
            particle: P::Flame,
            display: Some("block:minecraft:magma_block"),
            display_scale: 0.5,
            glow: 0xff6600,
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
    spawn_chance: 0.05,
    natural_only: true,
    marker: "just_another_bosses.molten_heart",
    rite: Some(RiteDef {
        block: RITE_BLOCK,
        offering: OFFERING,
        count: OFFERING_COUNT,
    }),
    base_armor: 4.0,
    base_toughness: 2.0,
    melee_damage: 6.0,
    knockback: 0.5,
    health_scale: 120.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 6.0,
    effects: &["minecraft:fire_resistance"],
    defuse: false,
    abilities: &ABILITIES,
    half_pool: &[0, 2],
    phase1_pool: &[],
    gear: &[],
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::Flame,
        radius: 1.2,
        height: 0.8,
        every: 4,
    }),
    spawn_sound: "minecraft:entity.magma_cube.squish",
    enrage_sound: "minecraft:entity.magma_cube.hurt",
    enrage_particle: P::Flame,
    death: DeathFx {
        particle: P::Flame,
        burst: P::Explosion,
        display: Some("minecraft:magma_cream"),
        pieces: 16,
        sound: "minecraft:entity.magma_cube.death",
        glow: 0xff6600,
    },
    showpiece: crate::common::mob::profile::Showpiece {

        display: "block:minecraft:magma_block",
        count: 2,
        radius: 2.2,
        height: 1.2,
        scale: 0.4,
        glow: 0xff6600,
        enrage_glow: 0xffaa00,
        spin: 0.12,
    },
    kit: None,
};
