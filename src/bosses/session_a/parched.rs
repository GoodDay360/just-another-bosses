//! The Sun's Debt: the Parched's boss version. A gilded archer the desert would not finish:
//! weakness volleys, a sand shroud, bone shards, a heat-haze strike, a dry rain and desiccation.
use mod_api::EquipmentSlot;

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use super::profile::{
    Ability, Aura, DeathFx, DebuffSpec, GearPiece, LineSpec, MarkSpec, P, Pattern, Profile,
    RiteDef, VolleySpec,
};

pub const KIND: &str = "minecraft:parched";
pub const NAME: &str = "parched";
const TITLE: &str = "The Sun's Debt";

const RITE_BLOCK: &str = "minecraft:smooth_sandstone";
const OFFERING: &str = "minecraft:bone";
const OFFERING_COUNT: u32 = 4;
const RITE: [[Option<&'static str>; 3]; 3] = super::profile::rite_grid(RITE_BLOCK);

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "parched",
    title: "The Sun's Debt",
    description: "Return what the sand refused",
    icon: "minecraft:bone",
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
    death_line: "The sand has its due.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "The sun did not finish it.",
    text_color: "gold",
    size: 2.0,
};

const CUE_VOLLEY: Cue = &[
    cue::layer(0, "entity.skeleton.shoot", 0.5, 3.0),
    cue::layer(0, "entity.parched.ambient", 0.6, 2.0),
    cue::layer(8, "entity.arrow.hit_player", 0.7, 1.5),
];

const CUE_SHROUD: Cue = &[
    cue::layer(0, "block.sand.break", 0.5, 3.0),
    cue::layer(0, "entity.parched.ambient", 0.6, 2.0),
    cue::layer(12, "block.sand.break", 0.8, 1.5),
];

const CUE_SHARDS: Cue = &[
    cue::layer(0, "entity.skeleton.shoot", 0.6, 2.5),
    cue::layer(4, "entity.arrow.shoot", 0.5, 2.0),
    cue::layer(12, "entity.skeleton.hurt", 0.7, 1.5),
];

const CUE_HAZE: Cue = &[
    cue::layer(0, "entity.parched.ambient", 0.4, 3.0),
    cue::layer(4, "block.fire.ambient", 0.5, 2.0),
    cue::layer(14, "entity.blaze.shoot", 0.7, 1.5),
];

const CUE_RAIN: Cue = &[
    cue::layer(0, "entity.skeleton.shoot", 0.5, 4.0),
    cue::layer(4, "entity.arrow.shoot", 0.6, 2.5),
    cue::layer(12, "entity.arrow.hit_player", 0.7, 1.5),
];

const CUE_DRY: Cue = &[
    cue::layer(0, "entity.parched.hurt", 0.4, 3.0),
    cue::layer(0, "block.sand.break", 0.5, 2.0),
    cue::layer(16, "entity.parched.death", 0.7, 1.5),
];

const ABILITIES: [Ability; 6] = [
    Ability {
        name: "withering_volley",
        cue: CUE_VOLLEY,
        pattern: Pattern::Volley(VolleySpec {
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
        name: "sand_shroud",
        cue: CUE_SHROUD,
        pattern: Pattern::Debuff(DebuffSpec {
            effect: "minecraft:blindness",
            duration: 80,
            amplifier: 0,
            radius: 6.0,
            windup: 24,
            damage: 0.0,
            kind: Kind::Physical,
            particle: P::Smoke,
        }),
    },
    Ability {
        name: "bone_shards",
        cue: CUE_SHARDS,
        pattern: Pattern::Line(LineSpec {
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
        name: "heat_haze",
        cue: CUE_HAZE,
        pattern: Pattern::Mark(MarkSpec {
            damage: 9.0,
            radius: 3.0,
            count: 3,
            aim: 22,
            lock: 8,
            fall: 14,
            height: 18.0,
            spacing: 14,
            kind: Kind::Physical,
            particle: P::Flame,
            display: Some("minecraft:arrow"),
            display_scale: 1.4,
            glow: 0xffdd88,
        }),
    },
    Ability {
        name: "dry_rain",
        cue: CUE_RAIN,
        pattern: Pattern::Volley(VolleySpec {
            damage: 5.0,
            radius: 2.0,
            count: 6,
            interval: 4,
            speed: 1.4,
            kind: Kind::Physical,
            particle: P::Soul,
            display: Some("minecraft:arrow"),
            display_scale: 1.2,
            glow: 0xffdd88,
            blockable: true,
        }),
    },
    Ability {
        name: "desiccation",
        cue: CUE_DRY,
        pattern: Pattern::Debuff(DebuffSpec {
            effect: "minecraft:weakness",
            duration: 100,
            amplifier: 1,
            radius: 6.0,
            windup: 24,
            damage: 0.0,
            kind: Kind::Physical,
            particle: P::LargeSmoke,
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
    rite: RiteDef {
        block: RITE_BLOCK,
        offering: OFFERING,
        count: OFFERING_COUNT,
    },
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
    half_pool: &[0, 1, 2],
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
};
