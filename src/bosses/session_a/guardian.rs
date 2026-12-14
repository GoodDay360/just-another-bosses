//! The Drowned Watch: the Guardian's boss version. A beam, a ring of spines, the tide's pull,
//! prismarine shots and a lock that falls from above.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use super::profile::{
    Ability, Aura, DeathFx, LineSpec, MarkSpec, NovaSpec, P, Pattern, Profile, PullSpec,
    RiteDef, VolleySpec,
};

pub const KIND: &str = "minecraft:guardian";
pub const NAME: &str = "guardian";
const TITLE: &str = "The Drowned Watch";

const RITE_BLOCK: &str = "minecraft:prismarine";
const OFFERING: &str = "minecraft:prismarine_shard";
const OFFERING_COUNT: u32 = 4;
const RITE: [[Option<&'static str>; 3]; 3] = super::profile::rite_grid(RITE_BLOCK);

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "guardian",
    title: "The Drowned Watch",
    description: "Break the watch beneath the tide",
    icon: "minecraft:prismarine_shard",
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
    bar_color: "aqua",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "Let the tide carry it.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "Nothing passes.",
    text_color: "dark_aqua",
    size: 1.8,
};

const CUE_SWEEP: Cue = &[
    cue::layer(0, "entity.guardian.attack", 0.5, 3.0),
    cue::layer(4, "block.conduit.attack.target", 0.6, 2.0),
    cue::layer(14, "entity.guardian.death", 0.7, 1.5),
];

const CUE_SPIKES: Cue = &[
    cue::layer(0, "entity.guardian.ambient", 0.5, 2.5),
    cue::layer(0, "block.coral_block.break", 0.6, 2.0),
    cue::layer(10, "entity.guardian.hurt", 0.7, 1.5),
];

const CUE_PULL: Cue = &[
    cue::layer(0, "block.bubble_column.upwards_inside", 0.5, 2.5),
    cue::layer(0, "entity.guardian.ambient", 0.6, 2.0),
    cue::layer(12, "entity.guardian.attack", 0.7, 1.6),
];

const CUE_SHOT: Cue = &[
    cue::layer(0, "entity.guardian.attack", 0.6, 3.0),
    cue::layer(2, "entity.guardian.hurt", 0.5, 2.0),
    cue::layer(8, "block.conduit.activate", 0.7, 1.5),
];

const CUE_LOCK: Cue = &[
    cue::layer(0, "block.conduit.ambient", 0.5, 3.0),
    cue::layer(4, "entity.guardian.attack", 0.6, 2.0),
    cue::layer(16, "entity.guardian.death", 0.8, 1.5),
];

const ABILITIES: [Ability; 5] = [
    Ability {
        name: "beam_sweep",
        cue: CUE_SWEEP,
        pattern: Pattern::Line(LineSpec {
            damage: 7.0,
            length: 14.0,
            width: 1.6,
            windup: 24,
            lock: 10,
            kind: Kind::Soul,
            particle: P::Electric,
            display: Some("minecraft:prismarine_shard"),
            display_scale: 2.0,
            glow: 0x33ffff,
            dash: false,
            dash_speed: 1.0,
            crash_damage: 0.0,
            crash_radius: 2.0,
            blockable: false,
        }),
    },
    Ability {
        name: "spike_ring",
        cue: CUE_SPIKES,
        pattern: Pattern::Nova(NovaSpec {
            damage: 8.0,
            radius: 5.0,
            windup: 22,
            warn: 8,
            pulses: 2,
            pulse_every: 14,
            kind: Kind::Physical,
            particle: P::Soul,
            display: Some("minecraft:prismarine_crystals"),
            display_scale: 1.6,
            glow: 0x33ffff,
        }),
    },
    Ability {
        name: "tide_pull",
        cue: CUE_PULL,
        pattern: Pattern::Pull(PullSpec {
            radius: 7.0,
            windup: 20,
            strength: 0.8,
            upward: 0.2,
            damage: 3.0,
            kind: Kind::Physical,
            particle: P::Soul,
            toward: true,
        }),
    },
    Ability {
        name: "prismarine_shot",
        cue: CUE_SHOT,
        pattern: Pattern::Volley(VolleySpec {
            damage: 6.0,
            radius: 2.2,
            count: 3,
            interval: 8,
            speed: 1.1,
            kind: Kind::Soul,
            particle: P::Soul,
            display: Some("minecraft:prismarine_shard"),
            display_scale: 1.4,
            glow: 0x33ffff,
            blockable: false,
        }),
    },
    Ability {
        name: "laser_lock",
        cue: CUE_LOCK,
        pattern: Pattern::Mark(MarkSpec {
            damage: 8.0,
            radius: 2.5,
            count: 3,
            aim: 24,
            lock: 8,
            fall: 14,
            height: 20.0,
            spacing: 12,
            kind: Kind::Soul,
            particle: P::Electric,
            display: Some("minecraft:prismarine_crystals"),
            display_scale: 2.0,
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
    rite: RiteDef {
        block: RITE_BLOCK,
        offering: OFFERING,
        count: OFFERING_COUNT,
    },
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
    half_pool: &[0, 1],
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
};
