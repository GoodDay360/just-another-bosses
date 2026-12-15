//! Desert Parched: the Parched's boss version. A gilded archer the desert would not finish:
//! weakness volleys, a sand shroud, bone shards, a heat-haze strike, a dry rain and desiccation.
use mod_api::EquipmentSlot;

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use crate::common::mob::profile::*;

pub const KIND: &str = "minecraft:parched";
pub const NAME: &str = "parched";
const TITLE: &str = "Desert Parched";

const RITE_BLOCK: &str = "minecraft:smooth_sandstone";
const OFFERING: &str = "minecraft:bone";
const OFFERING_COUNT: u32 = 4;
const RITE: [[Option<&'static str>; 3]; 3] = crate::common::mob::profile::rite_grid(RITE_BLOCK);

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "parched",
    title: "Desert Parched",
    description: "Settle the debt the desert left behind.",
    icon: "minecraft:bone",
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
    bar_color: "yellow",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "The sun has taken its due, and my debt is paid.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "The desert took my life, and I am here to collect its debt.",
    text_color: "gold",
    size: 2.0,
};

const CUE_VOLLEY: Cue = &[
    cue::layer(0, "entity.skeleton.shoot", 0.5, 3.0),
    cue::layer(0, "entity.parched.ambient", 0.6, 2.0),
    cue::layer(8, "entity.arrow.hit_player", 0.7, 1.5),
];
const CUE_RAIN: Cue = &[
    cue::layer(0, "entity.skeleton.shoot", 0.5, 4.0),
    cue::layer(4, "entity.arrow.shoot", 0.6, 2.5),
    cue::layer(12, "entity.arrow.hit_player", 0.7, 1.5),
];
const CUE_SHARDS: Cue = &[
    cue::layer(0, "entity.skeleton.shoot", 0.6, 2.5),
    cue::layer(4, "entity.arrow.shoot", 0.5, 2.0),
    cue::layer(12, "entity.skeleton.hurt", 0.7, 1.5),
];
const CUE_SWEEP: Cue = &[
    cue::layer(0, "entity.parched.ambient", 0.4, 3.0),
    cue::layer(4, "block.fire.ambient", 0.5, 2.0),
    cue::layer(14, "entity.blaze.shoot", 0.7, 1.5),
];
const CUE_PILLARS: Cue = &[
    cue::layer(0, "block.sand.break", 0.5, 3.0),
    cue::layer(4, "entity.parched.ambient", 0.6, 2.0),
    cue::layer(12, "block.sand.break", 0.8, 1.5),
];
const CUE_CAGE: Cue = &[
    cue::layer(0, "entity.parched.hurt", 0.4, 3.0),
    cue::layer(0, "block.sand.break", 0.5, 2.0),
    cue::layer(16, "entity.parched.death", 0.7, 1.5),
];

const ABILITIES: [Ability; 6] = [
    Ability {
        name: "withering_volley",
        cue: CUE_VOLLEY,
        pattern: Pattern::Volley(crate::common::mob::profile::VolleySpec {
            damage: 6.0,
            radius: 2.2,
            count: 3,
            interval: 8,
            speed: 1.2,
            kind: Kind::Physical,
            particle: P::Soul,
            display: Some("minecraft:arrow"),
            display_scale: 1.2,
            glow: 0xffdd88,
            blockable: true,
        }),
    },
    Ability {
        name: "dune_chain",
        cue: CUE_RAIN,
        pattern: Pattern::Chain(crate::common::mob::profile::ChainSpec {
            damage: 5.0,
            radius: 1.9,
            count: 4,
            step_ticks: 6,
            warn: 4,
            kind: Kind::Physical,
            particle: P::Soul,
            display: Some("minecraft:arrow"),
            display_scale: 1.2,
            glow: 0xffdd88,
        }),
    },
    Ability {
        name: "bone_shards",
        cue: CUE_SHARDS,
        pattern: Pattern::Line(crate::common::mob::profile::LineSpec {
            damage: 8.0,
            length: 14.0,
            width: 1.2,
            windup: 22,
            lock: 8,
            kind: Kind::Physical,
            particle: P::Soul,
            display: Some("minecraft:bone"),
            display_scale: 1.8,
            glow: 0xffdd88,
            dash: false,
            dash_speed: 1.0,
            crash_damage: 0.0,
            crash_radius: 1.5,
            blockable: true,
        }),
    },
    Ability {
        name: "sun_sweep",
        cue: CUE_SWEEP,
        pattern: Pattern::Sweep(crate::common::mob::profile::SweepSpec {
            damage: 5.0,
            length: 12.0,
            width: 1.4,
            arc_degrees: 160.0,
            height: 2.0,
            windup: 26,
            lock: 8,
            sweep_ticks: 30,
            kind: Kind::Soul,
            particle: P::Flame,
            display: Some("minecraft:glowstone_dust"),
            display_scale: 1.4,
            glow: 0xffdd88,
        }),
    },
    Ability {
        name: "sandstone_pillars",
        cue: CUE_PILLARS,
        pattern: Pattern::Pillar(crate::common::mob::profile::PillarSpec {
            damage: 9.0,
            radius: 2.6,
            rise: 3.0,
            height: 3.5,
            count: 3,
            aim: 22,
            lock: 8,
            rise_ticks: 16,
            spacing: 12,
            kind: Kind::Physical,
            particle: P::Smoke,
            display: Some("block:minecraft:smooth_sandstone"),
            display_scale: 0.55,
            glow: 0xffdd88,
        }),
    },
    Ability {
        name: "mirage_cage",
        cue: CUE_CAGE,
        pattern: Pattern::Cage(crate::common::mob::profile::CageSpec {
            damage: 6.0,
            radius: 6.0,
            inner: 2.0,
            width: 0.9,
            height: 3.0,
            pillars: 8,
            windup: 24,
            lock: 8,
            shrink_ticks: 28,
            kind: Kind::Physical,
            particle: P::Smoke,
            display: Some("block:minecraft:cut_sandstone"),
            display_scale: 0.5,
            glow: 0xffdd88,
        }),
    },
];

const GEAR: [GearPiece; 2] = [
    GearPiece {
        slot: EquipmentSlot::Head,
        item: "minecraft:golden_helmet",
        name: "Crown of Dust",
        lore: &["The gilding outlived the king."],
        enchants: &[("minecraft:protection", 2), ("minecraft:unbreaking", 1)],
        color: None,
    },
    GearPiece {
        slot: EquipmentSlot::MainHand,
        item: "minecraft:bow",
        name: "The Dry Answer",
        lore: &["Every arrow is a mouthful of sand."],
        enchants: &[
            ("minecraft:power", 3),
            ("minecraft:punch", 1),
            ("minecraft:unbreaking", 2),
        ],
        color: None,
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
    spawn_chance: 0.05,
    natural_only: false,
    marker: "just_another_bosses.suns_debt",
    rite: Some(RiteDef {
        block: RITE_BLOCK,
        offering: OFFERING,
        count: OFFERING_COUNT,
    }),
    base_armor: 2.0,
    base_toughness: 1.0,
    melee_damage: 4.0,
    knockback: 0.1,
    health_scale: 25.0,
    vanilla_armor: 2.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 2.0,
    effects: &["minecraft:fire_resistance"],
    defuse: false,
    abilities: &ABILITIES,
    half_pool: &[0, 4],
    phase1_pool: &[],
    gear: &GEAR,
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::Soul,
        radius: 1.0,
        height: 1.0,
        every: 5,
    }),
    spawn_sound: "minecraft:entity.parched.ambient",
    enrage_sound: "minecraft:entity.parched.hurt",
    enrage_particle: P::Soul,
    death: DeathFx {
        particle: P::Soul,
        burst: P::LargeSmoke,
        display: Some("minecraft:bone"),
        pieces: 16,
        sound: "minecraft:entity.parched.death",
        glow: 0xffdd88,
    },
    showpiece: crate::common::mob::profile::Showpiece {

        display: "minecraft:bone",
        count: 3,
        radius: 1.8,
        height: 1.6,
        scale: 1.1,
        glow: 0xffdd88,
        enrage_glow: 0xff6600,
        spin: 0.10,
    },
    kit: None,
};
