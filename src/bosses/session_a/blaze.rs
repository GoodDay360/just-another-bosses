//! The Cinder Sovereign: the Blaze's boss version. Fire given a crown: it opens with rings of
//! flame, throws embers, calls columns from the sky, and steps through the fire it makes.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use super::profile::{
    Ability, Aura, DeathFx, NovaSpec, P, Pattern, Profile, RiteDef,
};

pub const KIND: &str = "minecraft:blaze";
pub const NAME: &str = "blaze";
const TITLE: &str = "The Cinder Sovereign";

const RITE_BLOCK: &str = "minecraft:magma_block";
const OFFERING: &str = "minecraft:blaze_powder";
const OFFERING_COUNT: u32 = 8;
const RITE: [[Option<&'static str>; 3]; 3] = super::profile::rite_grid(RITE_BLOCK);

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "blaze",
    title: "Heart of the Furnace",
    description: "Quench the fire that never dies",
    icon: "minecraft:blaze_rod",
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
    bar_color: "yellow",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "Even fire must end.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "It has burned since before the world.",
    text_color: "gold",
    size: 2.0,
};

const CUE_NOVA: Cue = &[
    cue::layer(0, "entity.blaze.charge", 0.5, 3.0),
    cue::layer(0, "block.fire.extinguish", 0.6, 2.0),
    cue::layer(6, "entity.generic.explode", 0.7, 1.5),
];

const CUE_VOLLEY: Cue = &[
    cue::layer(0, "entity.blaze.shoot", 0.7, 3.0),
    cue::layer(2, "item.firecharge.use", 0.6, 2.5),
];

const CUE_COLUMN: Cue = &[
    cue::layer(0, "block.fire.ambient", 0.5, 2.0),
    cue::layer(0, "entity.blaze.burn", 0.6, 2.0),
    cue::layer(8, "block.lava.pop", 0.8, 1.5),
];

const CUE_SPIN: Cue = &[
    cue::layer(0, "entity.blaze.shoot", 0.5, 4.0),
    cue::layer(4, "block.fire.ambient", 0.7, 2.0),
    cue::layer(10, "entity.blaze.burn", 0.8, 2.0),
];

const CUE_STEP: Cue = &[
    cue::layer(0, "block.fire.ambient", 0.6, 2.5),
    cue::layer(0, "entity.blaze.shoot", 0.7, 1.5),
    cue::layer(8, "entity.generic.explode", 0.7, 1.8),
];

const ABILITIES: [Ability; 5] = [
    Ability {
        name: "cinder_nova",
        cue: CUE_NOVA,
        pattern: Pattern::Nova(NovaSpec {
            damage: 10.0,
            radius: 6.0,
            windup: 34,
            warn: 10,
            pulses: 1,
            pulse_every: 20,
            kind: Kind::Soul,
            particle: P::Flame,
            display: Some("minecraft:blaze_rod"),
            display_scale: 1.6,
            glow: 0xffaa00,
        }),
    },
    Ability {
        name: "ember_volley",
        cue: CUE_VOLLEY,
        pattern: Pattern::Volley(super::profile::VolleySpec {
            damage: 6.0,
            radius: 2.5,
            count: 4,
            interval: 8,
            speed: 1.2,
            kind: Kind::Soul,
            particle: P::Flame,
            display: Some("minecraft:fire_charge"),
            display_scale: 1.4,
            glow: 0xff8800,
            blockable: false,
        }),
    },
    Ability {
        name: "flame_column",
        cue: CUE_COLUMN,
        pattern: Pattern::Mark(super::profile::MarkSpec {
            damage: 12.0,
            radius: 3.0,
            count: 3,
            aim: 26,
            lock: 8,
            fall: 20,
            height: 24.0,
            spacing: 16,
            kind: Kind::Soul,
            particle: P::Flame,
            display: Some("block:minecraft:magma_block"),
            display_scale: 1.0,
            glow: 0xff6600,
        }),
    },
    Ability {
        name: "inferno_spin",
        cue: CUE_SPIN,
        pattern: Pattern::Wave(super::profile::WaveSpec {
            damage: 8.0,
            radius: 8.0,
            speed: 0.7,
            band: 0.6,
            height: 1.2,
            charge: 26,
            lock: 8,
            kind: Kind::Soul,
            particle: P::Flame,
            inner_particle: P::SoulFire,
        }),
    },
    Ability {
        name: "cinder_step",
        cue: CUE_STEP,
        pattern: Pattern::Line(super::profile::LineSpec {
            damage: 8.0,
            length: 12.0,
            width: 1.2,
            windup: 22,
            lock: 8,
            kind: Kind::Soul,
            particle: P::Flame,
            display: Some("minecraft:blaze_rod"),
            display_scale: 2.5,
            glow: 0xffaa00,
            dash: true,
            dash_speed: 0.8,
            crash_damage: 10.0,
            crash_radius: 3.5,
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
    first_cooldown: 60,
    spawn_chance: 0.03,
    natural_only: true,
    marker: "just_another_bosses.cinder_sovereign",
    rite: RiteDef {
        block: RITE_BLOCK,
        offering: OFFERING,
        count: OFFERING_COUNT,
    },
    base_armor: 2.0,
    base_toughness: 0.0,
    melee_damage: 6.0,
    knockback: 0.4,
    health_scale: 25.0,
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
        height: 1.0,
        every: 4,
    }),
    spawn_sound: "minecraft:entity.blaze.burn",
    enrage_sound: "minecraft:entity.blaze.shoot",
    enrage_particle: P::Flame,
    death: DeathFx {
        particle: P::Flame,
        burst: P::Explosion,
        display: Some("minecraft:blaze_rod"),
        pieces: 18,
        sound: "minecraft:entity.blaze.death",
        glow: 0xffaa00,
    },
};
