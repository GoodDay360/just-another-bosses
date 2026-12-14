//! The Last Fuse: the Creeper's boss version. Its own fuse never lights; the fight is a series
//! of marked blasts, a charge that ends in one, and a charged core that sweeps the ground.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use super::profile::{
    Ability, Aura, DeathFx, LineSpec, MarkSpec, NovaSpec, P, Pattern, Profile, RiteDef,
    WaveSpec,
};

pub const KIND: &str = "minecraft:creeper";
pub const NAME: &str = "creeper";
const TITLE: &str = "The Last Fuse";

const RITE_BLOCK: &str = "minecraft:mossy_cobblestone";
const OFFERING: &str = "minecraft:gunpowder";
const OFFERING_COUNT: u32 = 4;
const RITE: [[Option<&'static str>; 3]; 3] = super::profile::rite_grid(RITE_BLOCK);

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "creeper",
    title: "The Last Spark",
    description: "Snuff the fuse before it ends you",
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
    death_line: "Nothing left to burn.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "Every step was a countdown.",
    text_color: "green",
    size: 2.0,
};

const CUE_RING: Cue = &[
    cue::layer(0, "entity.creeper.primed", 0.5, 3.0),
    cue::layer(0, "block.tnt.primed", 0.6, 2.0),
    cue::layer(18, "entity.generic.explode", 0.7, 1.5),
];

const CUE_CHARGE: Cue = &[
    cue::layer(0, "entity.creeper.primed", 0.6, 2.0),
    cue::layer(6, "entity.creeper.hurt", 0.7, 1.5),
    cue::layer(20, "entity.generic.explode", 0.8, 1.4),
];

const CUE_CLUSTER: Cue = &[
    cue::layer(0, "block.tnt.primed", 0.5, 3.0),
    cue::layer(0, "entity.creeper.primed", 0.6, 2.0),
    cue::layer(12, "block.tnt.primed", 0.7, 1.8),
];

const CUE_LINE: Cue = &[
    cue::layer(0, "entity.creeper.primed", 0.5, 4.0),
    cue::layer(4, "block.tnt.primed", 0.6, 2.5),
    cue::layer(16, "entity.generic.explode", 0.7, 1.6),
];

const CUE_CORE: Cue = &[
    cue::layer(0, "entity.lightning_bolt.thunder", 0.5, 3.0),
    cue::layer(2, "entity.creeper.primed", 0.6, 2.0),
    cue::layer(22, "entity.generic.explode", 0.8, 1.5),
];

const ABILITIES: [Ability; 5] = [
    Ability {
        name: "blast_ring",
        cue: CUE_RING,
        pattern: Pattern::Nova(NovaSpec {
            damage: 18.0,
            radius: 7.0,
            windup: 40,
            warn: 12,
            pulses: 1,
            pulse_every: 20,
            kind: Kind::Physical,
            particle: P::LargeSmoke,
            display: Some("minecraft:gunpowder"),
            display_scale: 1.5,
            glow: 0x55ff55,
        }),
    },
    Ability {
        name: "fuse_charge",
        cue: CUE_CHARGE,
        pattern: Pattern::Line(LineSpec {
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
        name: "cluster_fuse",
        cue: CUE_CLUSTER,
        pattern: Pattern::Mark(MarkSpec {
            damage: 10.0,
            radius: 4.0,
            count: 3,
            aim: 26,
            lock: 8,
            fall: 18,
            height: 20.0,
            spacing: 18,
            kind: Kind::Physical,
            particle: P::LargeSmoke,
            display: Some("block:minecraft:tnt"),
            display_scale: 1.0,
            glow: 0xff5555,
        }),
    },
    Ability {
        name: "shock_line",
        cue: CUE_LINE,
        pattern: Pattern::Line(LineSpec {
            damage: 10.0,
            length: 16.0,
            width: 2.0,
            windup: 24,
            lock: 8,
            kind: Kind::Physical,
            particle: P::Explosion,
            display: Some("block:minecraft:tnt"),
            display_scale: 1.0,
            glow: 0xff5555,
            dash: false,
            dash_speed: 1.0,
            crash_damage: 0.0,
            crash_radius: 2.0,
            blockable: false,
        }),
    },
    Ability {
        name: "charged_core",
        cue: CUE_CORE,
        pattern: Pattern::Wave(WaveSpec {
            damage: 12.0,
            radius: 10.0,
            speed: 0.9,
            band: 0.8,
            height: 1.2,
            charge: 30,
            lock: 10,
            kind: Kind::Physical,
            particle: P::Electric,
            inner_particle: P::Explosion,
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
    rite: RiteDef {
        block: RITE_BLOCK,
        offering: OFFERING,
        count: OFFERING_COUNT,
    },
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
    half_pool: &[0, 1],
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
};
