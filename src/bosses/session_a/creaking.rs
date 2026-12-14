//! The Heartless Wood: the Creaking's boss version, a two-phase mini-boss.
//!
//! The first phase is the heart-bound shell: it holds the fight with roots and a pale stare.
//! At 25% its heart shatters; its icon pieces pull together and the heartless thing rises,
//! bigger and faster, with the full kit. The boss is summoned without a creaking-heart link, so
//! it can be hurt; the heart is a display, not a block.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use super::profile::{
    Ability, Aura, DeathFx, DebuffSpec, LineSpec, MarkSpec, P, Pattern, Profile, RiteDef,
    WaveSpec,
};

pub const KIND: &str = "minecraft:creaking";
pub const NAME: &str = "creaking";
const TITLE: &str = "The Heartless Wood";

const RITE_BLOCK: &str = "minecraft:pale_oak_log";
const OFFERING: &str = "minecraft:resin_brick";
const OFFERING_COUNT: u32 = 4;
const RITE: [[Option<&'static str>; 3]; 3] = super::profile::rite_grid(RITE_BLOCK);

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "creaking",
    title: "The Wood Remembers",
    description: "Still the thing that will not sleep",
    icon: "minecraft:resin_brick",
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
        name: "The Heart-Bound",
        bar_color: "white",
        health_percent: 25.0,
        delay_seconds: None,
        death_line: "The heart is bare|Now it remembers pain.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "It was never the tree that woke.",
        text_color: "gray",
        size: 2.2,
    },
    PhaseSpec {
        key: "phase_2",
        name: "The Heartless Wood",
        bar_color: "red",
        health_percent: 75.0,
        delay_seconds: Some(6.0),
        death_line: "Let the pale garden sleep.",
        rise_title: "The Heart Breaks",
        rise_subtitle: "It will not stop",
        rise_line: "Only hunger.",
        text_color: "dark_red",
        size: 2.4,
    },
];

const CUE_SNARE: Cue = &[
    cue::layer(0, "block.roots.break", 0.5, 2.5),
    cue::layer(0, "entity.creaking.twitch", 0.6, 2.0),
    cue::layer(10, "block.wood.break", 0.7, 1.5),
];

const CUE_STARE: Cue = &[
    cue::layer(0, "entity.creaking.freeze", 0.5, 3.0),
    cue::layer(2, "entity.creaking.twitch", 0.6, 2.0),
    cue::layer(12, "block.sculk_shrieker.shriek", 0.7, 1.5),
];

const CUE_CHARGE: Cue = &[
    cue::layer(0, "entity.creaking.unfreeze", 0.5, 3.0),
    cue::layer(0, "entity.creaking.attack", 0.6, 2.0),
    cue::layer(10, "entity.creaking.death", 0.7, 1.6),
];

const CUE_ERUPT: Cue = &[
    cue::layer(0, "block.roots.break", 0.6, 3.0),
    cue::layer(4, "block.wood.break", 0.5, 2.0),
    cue::layer(14, "entity.creaking.death", 0.7, 1.5),
];

const CUE_WAIL: Cue = &[
    cue::layer(0, "entity.creaking.freeze", 0.6, 4.0),
    cue::layer(4, "entity.creaking.twitch", 0.7, 2.0),
    cue::layer(16, "entity.warden.sonic_boom", 0.8, 1.5),
];

const ABILITIES: [Ability; 5] = [
    Ability {
        name: "root_snare",
        cue: CUE_SNARE,
        pattern: Pattern::Debuff(DebuffSpec {
            effect: "minecraft:slowness",
            duration: 80,
            amplifier: 2,
            radius: 6.0,
            windup: 26,
            damage: 2.0,
            kind: Kind::Physical,
            particle: P::Soul,
        }),
    },
    Ability {
        name: "pale_stare",
        cue: CUE_STARE,
        pattern: Pattern::Debuff(DebuffSpec {
            effect: "minecraft:blindness",
            duration: 60,
            amplifier: 0,
            radius: 8.0,
            windup: 22,
            damage: 0.0,
            kind: Kind::Physical,
            particle: P::Soul,
        }),
    },
    Ability {
        name: "heartless_charge",
        cue: CUE_CHARGE,
        pattern: Pattern::Line(LineSpec {
            damage: 10.0,
            length: 14.0,
            width: 1.5,
            windup: 24,
            lock: 8,
            kind: Kind::Physical,
            particle: P::Soul,
            display: Some("block:minecraft:pale_oak_wood"),
            display_scale: 2.0,
            glow: 0xdddddd,
            dash: true,
            dash_speed: 1.0,
            crash_damage: 12.0,
            crash_radius: 4.0,
            blockable: true,
        }),
    },
    Ability {
        name: "root_eruption",
        cue: CUE_ERUPT,
        pattern: Pattern::Mark(MarkSpec {
            damage: 11.0,
            radius: 3.5,
            count: 3,
            aim: 24,
            lock: 8,
            fall: 16,
            height: 18.0,
            spacing: 14,
            kind: Kind::Physical,
            particle: P::Soul,
            display: Some("block:minecraft:pale_oak_log"),
            display_scale: 1.0,
            glow: 0xdddddd,
        }),
    },
    Ability {
        name: "pale_wail",
        cue: CUE_WAIL,
        pattern: Pattern::Wave(WaveSpec {
            damage: 9.0,
            radius: 10.0,
            speed: 0.8,
            band: 0.8,
            height: 1.5,
            charge: 30,
            lock: 10,
            kind: Kind::Soul,
            particle: P::Sculk,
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
    first_cooldown: 60,
    spawn_chance: 0.5,
    natural_only: false,
    marker: "just_another_bosses.heartless_wood",
    rite: RiteDef {
        block: RITE_BLOCK,
        offering: OFFERING,
        count: OFFERING_COUNT,
    },
    base_armor: 6.0,
    base_toughness: 3.0,
    melee_damage: 6.0,
    knockback: 0.6,
    health_scale: 900.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 3.0,
    effects: &[],
    defuse: false,
    abilities: &ABILITIES,
    half_pool: &[2, 3],
    phase1_pool: &[0, 1],
    gear: &[],
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::Soul,
        radius: 1.0,
        height: 1.0,
        every: 5,
    }),
    spawn_sound: "minecraft:entity.creaking.spawn",
    enrage_sound: "minecraft:entity.creaking.attack",
    enrage_particle: P::Soul,
    death: DeathFx {
        particle: P::Soul,
        burst: P::LargeSmoke,
        display: Some("minecraft:resin_brick"),
        pieces: 20,
        sound: "minecraft:entity.creaking.death",
        glow: 0xdddddd,
    },
};
