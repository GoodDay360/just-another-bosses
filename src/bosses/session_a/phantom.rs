//! The Wings in the Dark: the Phantom's boss version. It hunts the sleepless: a swoop, a
//! screech, its brood, a storm of talons, a fading shroud and the midnight hunt.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use super::profile::{
    Ability, Aura, DeathFx, DebuffSpec, LineSpec, MarkSpec, NovaSpec, P, Pattern, Profile,
    RiteDef, SummonSpec, WaveSpec,
};

pub const KIND: &str = "minecraft:phantom";
pub const NAME: &str = "phantom";
const TITLE: &str = "The Wings in the Dark";

const RITE_BLOCK: &str = "minecraft:cobbled_deepslate";
const OFFERING: &str = "minecraft:phantom_membrane";
const OFFERING_COUNT: u32 = 4;
const RITE: [[Option<&'static str>; 3]; 3] = super::profile::rite_grid(RITE_BLOCK);

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "phantom",
    title: "The Wings in the Dark",
    description: "Ground the thing that hunts the sleepless",
    icon: "minecraft:phantom_membrane",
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
    bar_color: "blue",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "The sleepless can rest.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "It never sleeps.",
    text_color: "dark_blue",
    size: 1.4,
};

const CUE_SWOOP: Cue = &[
    cue::layer(0, "entity.phantom.swoop", 0.5, 3.0),
    cue::layer(0, "entity.phantom.ambient", 0.6, 2.0),
    cue::layer(12, "entity.player.attack.sweep", 0.7, 1.5),
];

const CUE_SCREECH: Cue = &[
    cue::layer(0, "entity.phantom.ambient", 0.5, 4.0),
    cue::layer(4, "entity.warden.sonic_boom", 0.6, 2.0),
    cue::layer(16, "entity.phantom.bite", 0.7, 1.5),
];

const CUE_BROOD: Cue = &[
    cue::layer(0, "entity.phantom.ambient", 0.6, 3.0),
    cue::layer(4, "entity.phantom.flap", 0.5, 2.0),
    cue::layer(14, "entity.phantom.swoop", 0.7, 1.5),
];

const CUE_TALONS: Cue = &[
    cue::layer(0, "entity.phantom.flap", 0.5, 3.0),
    cue::layer(4, "entity.phantom.bite", 0.6, 2.0),
    cue::layer(14, "entity.phantom.hurt", 0.7, 1.5),
];

const CUE_FADE: Cue = &[
    cue::layer(0, "entity.phantom.ambient", 0.4, 3.0),
    cue::layer(0, "entity.enderman.teleport", 0.5, 2.0),
    cue::layer(12, "entity.phantom.flap", 0.6, 1.5),
];

const CUE_HUNT: Cue = &[
    cue::layer(0, "entity.phantom.swoop", 0.6, 4.0),
    cue::layer(4, "entity.phantom.bite", 0.5, 2.0),
    cue::layer(14, "entity.phantom.death", 0.8, 1.5),
];

const ABILITIES: [Ability; 6] = [
    Ability {
        name: "swoop",
        cue: CUE_SWOOP,
        pattern: Pattern::Line(LineSpec {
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
        name: "screech",
        cue: CUE_SCREECH,
        pattern: Pattern::Wave(WaveSpec {
            damage: 7.0,
            radius: 10.0,
            speed: 0.8,
            band: 0.7,
            height: 1.5,
            charge: 24,
            lock: 8,
            kind: Kind::Soul,
            particle: P::Sonic,
            inner_particle: P::Soul,
        }),
    },
    Ability {
        name: "nightmare",
        cue: CUE_BROOD,
        pattern: Pattern::Summon(SummonSpec {
            kind: "minecraft:phantom",
            count: 2,
            lifetime: 240,
            ring: 3.0,
        }),
    },
    Ability {
        name: "talon_storm",
        cue: CUE_TALONS,
        pattern: Pattern::Mark(MarkSpec {
            damage: 9.0,
            radius: 3.0,
            count: 3,
            aim: 22,
            lock: 8,
            fall: 16,
            height: 24.0,
            spacing: 12,
            kind: Kind::Physical,
            particle: P::Soul,
            display: Some("minecraft:phantom_membrane"),
            display_scale: 1.4,
            glow: 0x5555ff,
        }),
    },
    Ability {
        name: "fade",
        cue: CUE_FADE,
        pattern: Pattern::Debuff(DebuffSpec {
            effect: "minecraft:blindness",
            duration: 60,
            amplifier: 0,
            radius: 7.0,
            windup: 20,
            damage: 0.0,
            kind: Kind::Physical,
            particle: P::Soul,
        }),
    },
    Ability {
        name: "midnight_hunt",
        cue: CUE_HUNT,
        pattern: Pattern::Nova(NovaSpec {
            damage: 11.0,
            radius: 5.0,
            windup: 24,
            warn: 8,
            pulses: 2,
            pulse_every: 14,
            kind: Kind::Physical,
            particle: P::Soul,
            display: Some("minecraft:phantom_membrane"),
            display_scale: 1.6,
            glow: 0x5555ff,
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
    rite: RiteDef {
        block: RITE_BLOCK,
        offering: OFFERING,
        count: OFFERING_COUNT,
    },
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
    half_pool: &[0, 1, 3],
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
};
