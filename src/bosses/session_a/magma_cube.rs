//! The Molten Heart: the Magma Cube's boss version. It is kept small so it never splits into
//! ordinary cubes; the phase size gives it the body. Lava leaps, a split that calls smaller
//! cubes, a molten wave, eruptions and a meltdown of shots.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use super::profile::{
    Ability, Aura, DeathFx, MarkSpec, NovaSpec, P, Pattern, Profile, RiteDef, SummonSpec,
    VolleySpec, WaveSpec,
};

pub const KIND: &str = "minecraft:magma_cube";
pub const NAME: &str = "magma_cube";
const TITLE: &str = "The Molten Heart";

const RITE_BLOCK: &str = "minecraft:blackstone";
const OFFERING: &str = "minecraft:magma_cream";
const OFFERING_COUNT: u32 = 4;
const RITE: [[Option<&'static str>; 3]; 3] = super::profile::rite_grid(RITE_BLOCK);

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "magma_cube",
    title: "The Molten Heart",
    description: "Cool the fire beneath the world",
    icon: "minecraft:magma_cream",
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
    death_line: "The world is a little less hot.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "It will not cool.",
    text_color: "gold",
    size: 2.5,
};

const CUE_LEAP: Cue = &[
    cue::layer(0, "entity.magma_cube.squish", 0.5, 3.0),
    cue::layer(4, "entity.magma_cube.jump", 0.6, 2.0),
    cue::layer(14, "entity.magma_cube.squish", 0.7, 1.5),
];

const CUE_SPLIT: Cue = &[
    cue::layer(0, "entity.magma_cube.death_small", 0.5, 2.5),
    cue::layer(4, "entity.magma_cube.squish", 0.6, 2.0),
    cue::layer(14, "block.lava.pop", 0.7, 1.5),
];

const CUE_WAVE: Cue = &[
    cue::layer(0, "block.lava.ambient", 0.5, 3.0),
    cue::layer(4, "entity.magma_cube.squish", 0.6, 2.0),
    cue::layer(18, "entity.blaze.burn", 0.8, 1.5),
];

const CUE_ERUPT: Cue = &[
    cue::layer(0, "entity.magma_cube.squish", 0.6, 3.0),
    cue::layer(4, "block.lava.pop", 0.5, 2.0),
    cue::layer(12, "entity.generic.explode", 0.8, 1.5),
];

const CUE_MELT: Cue = &[
    cue::layer(0, "block.lava.ambient", 0.4, 4.0),
    cue::layer(4, "entity.magma_cube.hurt", 0.5, 2.0),
    cue::layer(12, "entity.blaze.shoot", 0.7, 1.5),
];

const ABILITIES: [Ability; 5] = [
    Ability {
        name: "lava_leap",
        cue: CUE_LEAP,
        pattern: Pattern::Mark(MarkSpec {
            damage: 12.0,
            radius: 4.0,
            count: 2,
            aim: 22,
            lock: 8,
            fall: 18,
            height: 20.0,
            spacing: 16,
            kind: Kind::Soul,
            particle: P::Flame,
            display: Some("block:minecraft:magma_block"),
            display_scale: 1.0,
            glow: 0xff6600,
        }),
    },
    Ability {
        name: "split",
        cue: CUE_SPLIT,
        pattern: Pattern::Summon(SummonSpec {
            kind: "minecraft:magma_cube",
            count: 2,
            lifetime: 200,
            ring: 2.0,
        }),
    },
    Ability {
        name: "molten_wave",
        cue: CUE_WAVE,
        pattern: Pattern::Wave(WaveSpec {
            damage: 9.0,
            radius: 9.0,
            speed: 0.7,
            band: 0.7,
            height: 1.2,
            charge: 26,
            lock: 8,
            kind: Kind::Soul,
            particle: P::Flame,
            inner_particle: P::SoulFire,
        }),
    },
    Ability {
        name: "eruption",
        cue: CUE_ERUPT,
        pattern: Pattern::Nova(NovaSpec {
            damage: 11.0,
            radius: 6.0,
            windup: 28,
            warn: 8,
            pulses: 3,
            pulse_every: 12,
            kind: Kind::Soul,
            particle: P::Flame,
            display: Some("block:minecraft:magma_block"),
            display_scale: 1.0,
            glow: 0xff6600,
        }),
    },
    Ability {
        name: "core_meltdown",
        cue: CUE_MELT,
        pattern: Pattern::Volley(VolleySpec {
            damage: 8.0,
            radius: 3.0,
            count: 5,
            interval: 6,
            speed: 1.0,
            kind: Kind::Soul,
            particle: P::Flame,
            display: Some("minecraft:magma_cream"),
            display_scale: 1.4,
            glow: 0xff6600,
            blockable: false,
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
    rite: RiteDef {
        block: RITE_BLOCK,
        offering: OFFERING,
        count: OFFERING_COUNT,
    },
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
    half_pool: &[0, 1],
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
};
