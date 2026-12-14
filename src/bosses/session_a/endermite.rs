//! The Pearl's Debt: the Endermite's boss version. Small, fast, and always arriving from a
//! place it should not have reached: burrows, blinks, broods, and a bite that is already there.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use super::profile::{
    Ability, Aura, DeathFx, DebuffSpec, LineSpec, MarkSpec, NovaSpec, P, Pattern, Profile,
    RiteDef, SummonSpec,
};

pub const KIND: &str = "minecraft:endermite";
pub const NAME: &str = "endermite";
const TITLE: &str = "The Pearl's Debt";

const RITE_BLOCK: &str = "minecraft:obsidian";
const OFFERING: &str = "minecraft:ender_pearl";
const OFFERING_COUNT: u32 = 4;
const RITE: [[Option<&'static str>; 3]; 3] = super::profile::rite_grid(RITE_BLOCK);

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "endermite",
    title: "The Unwelcome Guest",
    description: "Crush what the pearl let through",
    icon: "minecraft:ender_pearl",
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
    bar_color: "purple",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "Nothing else came through.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "The pearl only opened the door.",
    text_color: "dark_purple",
    size: 1.2,
};

const CUE_BURROW: Cue = &[
    cue::layer(0, "entity.endermite.ambient", 0.6, 3.0),
    cue::layer(2, "entity.enderman.teleport", 0.5, 2.0),
    cue::layer(10, "block.chorus_flower.grow", 0.7, 1.5),
];

const CUE_BLINK: Cue = &[
    cue::layer(0, "entity.enderman.teleport", 0.6, 3.0),
    cue::layer(0, "entity.endermite.hurt", 0.5, 2.0),
    cue::layer(6, "entity.endermite.death", 0.7, 1.5),
];

const CUE_RUSH: Cue = &[
    cue::layer(0, "entity.endermite.ambient", 0.5, 4.0),
    cue::layer(4, "block.chorus_flower.grow", 0.6, 2.0),
    cue::layer(10, "entity.endermite.hurt", 0.7, 1.6),
];

const CUE_BROOD: Cue = &[
    cue::layer(0, "entity.endermite.death", 0.5, 2.5),
    cue::layer(4, "entity.enderman.teleport", 0.6, 2.0),
    cue::layer(12, "entity.endermite.ambient", 0.7, 1.5),
];

const CUE_MOLT: Cue = &[
    cue::layer(0, "entity.endermite.ambient", 0.4, 3.0),
    cue::layer(0, "block.chorus_flower.death", 0.5, 2.0),
    cue::layer(14, "entity.enderman.teleport", 0.6, 1.5),
];

const ABILITIES: [Ability; 5] = [
    Ability {
        name: "burrow",
        cue: CUE_BURROW,
        pattern: Pattern::Mark(MarkSpec {
            damage: 8.0,
            radius: 2.5,
            count: 3,
            aim: 18,
            lock: 6,
            fall: 12,
            height: 14.0,
            spacing: 12,
            kind: Kind::Physical,
            particle: P::Portal,
            display: Some("minecraft:ender_pearl"),
            display_scale: 1.2,
            glow: 0xaa55ff,
        }),
    },
    Ability {
        name: "blink_bite",
        cue: CUE_BLINK,
        pattern: Pattern::Line(LineSpec {
            damage: 7.0,
            length: 6.0,
            width: 1.0,
            windup: 14,
            lock: 6,
            kind: Kind::Physical,
            particle: P::Portal,
            display: Some("minecraft:ender_pearl"),
            display_scale: 1.6,
            glow: 0xaa55ff,
            dash: true,
            dash_speed: 1.5,
            crash_damage: 9.0,
            crash_radius: 2.5,
            blockable: true,
        }),
    },
    Ability {
        name: "chitin_rush",
        cue: CUE_RUSH,
        pattern: Pattern::Nova(NovaSpec {
            damage: 6.0,
            radius: 3.5,
            windup: 16,
            warn: 6,
            pulses: 2,
            pulse_every: 12,
            kind: Kind::Physical,
            particle: P::Portal,
            display: Some("minecraft:ender_pearl"),
            display_scale: 1.2,
            glow: 0xaa55ff,
        }),
    },
    Ability {
        name: "brood",
        cue: CUE_BROOD,
        pattern: Pattern::Summon(SummonSpec {
            kind: "minecraft:endermite",
            count: 3,
            lifetime: 240,
            ring: 2.0,
        }),
    },
    Ability {
        name: "molt",
        cue: CUE_MOLT,
        pattern: Pattern::Debuff(DebuffSpec {
            effect: "minecraft:nausea",
            duration: 80,
            amplifier: 0,
            radius: 5.0,
            windup: 18,
            damage: 0.0,
            kind: Kind::Physical,
            particle: P::ReversePortal,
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
    first_cooldown: 45,
    spawn_chance: 0.35,
    natural_only: false,
    marker: "just_another_bosses.pearls_debt",
    rite: RiteDef {
        block: RITE_BLOCK,
        offering: OFFERING,
        count: OFFERING_COUNT,
    },
    base_armor: 2.0,
    base_toughness: 0.0,
    melee_damage: 4.0,
    knockback: 0.2,
    health_scale: 60.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 2.0,
    effects: &[],
    defuse: false,
    abilities: &ABILITIES,
    half_pool: &[0, 1],
    phase1_pool: &[],
    gear: &[],
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::Portal,
        radius: 0.6,
        height: 0.6,
        every: 4,
    }),
    spawn_sound: "minecraft:entity.endermite.ambient",
    enrage_sound: "minecraft:entity.endermite.hurt",
    enrage_particle: P::Portal,
    death: DeathFx {
        particle: P::Portal,
        burst: P::ReversePortal,
        display: Some("minecraft:ender_pearl"),
        pieces: 12,
        sound: "minecraft:entity.endermite.death",
        glow: 0xaa55ff,
    },
};
