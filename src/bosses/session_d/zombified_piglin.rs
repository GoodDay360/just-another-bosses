//! The Unquiet: the Zombified Piglin's boss version. Nothing left but anger, and a blade that
//! will not rust. It cleaves, leaps, and lets the rot out of the ground around it.
use mod_api::EquipmentSlot;

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use super::profile::{
    Ability, Aura, DeathFx, GearPiece, LineSpec, NovaSpec, P, Pattern, Profile, PullSpec, RiteDef,
    WaveSpec,
};

pub const KIND: &str = "minecraft:zombified_piglin";
pub const NAME: &str = "zombified_piglin";
const TITLE: &str = "The Unquiet";

const NETHER_BRICK: &str = "minecraft:nether_bricks";
const ROTTEN_FLESH: &str = "minecraft:rotten_flesh";

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "zombified_piglin",
    title: "What Wrath Leaves",
    description: "Lay the rage to rest",
    icon: "minecraft:golden_sword",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Rite {
        grid: [
            [Some(NETHER_BRICK); 3],
            [Some(NETHER_BRICK), None, Some(NETHER_BRICK)],
            [Some(NETHER_BRICK); 3],
        ],
        note: &["Lay it flat on the ground", "Drop 8 rotten flesh in the middle"],
        offering: Some((ROTTEN_FLESH, 8)),
    },
};

const PHASE: PhaseSpec = PhaseSpec {
    key: "phase_1",
    name: TITLE,
    bar_color: "red",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "Let the anger... end...",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "The rage outlived the body.",
    text_color: "dark_red",
    size: 1.9,
};

const CUE_CLEAVE: Cue = &[
    cue::layer(0, "entity.zombified_piglin.angry", 0.7, 4.0),
    cue::layer(4, "entity.player.attack.sweep", 0.6, 2.5),
    cue::layer(10, "entity.piglin.angry", 0.5, 2.0),
];
const CUE_LEAP: Cue = &[
    cue::layer(0, "entity.ravager.roar", 0.6, 4.0),
    cue::layer(0, "entity.zombie.hurt", 0.5, 3.0),
    cue::layer(8, "entity.hoglin.attack", 0.7, 3.0),
];
const CUE_ROT: Cue = &[
    cue::layer(0, "entity.zombified_piglin.ambient", 0.7, 4.0),
    cue::layer(0, "entity.warden.heartbeat", 0.6, 4.0),
    cue::layer(12, "block.soul_sand.place", 0.5, 3.0),
];
const CUE_FLURRY: Cue = &[
    cue::layer(0, "entity.zombified_piglin.angry", 0.6, 4.0),
    cue::layer(6, "entity.player.attack.sweep", 0.5, 2.0),
    cue::layer(12, "entity.player.attack.sweep", 0.6, 2.2),
];
const CUE_ROAR: Cue = &[
    cue::layer(0, "entity.zombified_piglin.angry", 0.8, 5.0),
    cue::layer(0, "entity.warden.roar", 0.5, 4.0),
    cue::layer(10, "entity.generic.explode", 0.5, 2.0),
];

const ABILITIES: [Ability; 5] = [
    Ability {
        name: "rotting_cleave",
        cue: CUE_CLEAVE,
        pattern: Pattern::Line(LineSpec {
            damage: 12.0,
            length: 6.0,
            width: 1.8,
            windup: 20,
            lock: 8,
            kind: Kind::Physical,
            particle: P::Witch,
            display: Some("minecraft:golden_sword"),
            display_scale: 2.2,
            glow: 0xaa3355,
            dash: false,
            dash_speed: 0.0,
            crash_damage: 0.0,
            crash_radius: 1.0,
            blockable: true,
        }),
    },
    Ability {
        name: "frenzy_leap",
        cue: CUE_LEAP,
        pattern: Pattern::Line(LineSpec {
            damage: 8.0,
            length: 12.0,
            width: 1.2,
            windup: 24,
            lock: 8,
            kind: Kind::Physical,
            particle: P::Sculk,
            display: Some("minecraft:rotten_flesh"),
            display_scale: 1.8,
            glow: 0x7a3355,
            dash: true,
            dash_speed: 1.0,
            crash_damage: 10.0,
            crash_radius: 3.5,
            blockable: true,
        }),
    },
    Ability {
        name: "grave_rot",
        cue: CUE_ROT,
        pattern: Pattern::Wave(WaveSpec {
            damage: 6.0,
            radius: 7.0,
            speed: 0.75,
            band: 0.7,
            height: 1.2,
            charge: 30,
            lock: 10,
            kind: Kind::Soul,
            particle: P::Sculk,
            inner_particle: P::Witch,
        }),
    },
    Ability {
        name: "butcher_flurry",
        cue: CUE_FLURRY,
        pattern: Pattern::Nova(NovaSpec {
            damage: 5.0,
            radius: 4.5,
            windup: 18,
            warn: 6,
            pulses: 3,
            pulse_every: 10,
            kind: Kind::Physical,
            particle: P::Witch,
            display: Some("minecraft:golden_sword"),
            display_scale: 1.8,
            glow: 0xaa3355,
        }),
    },
    Ability {
        name: "dread_roar",
        cue: CUE_ROAR,
        pattern: Pattern::Pull(PullSpec {
            radius: 7.0,
            windup: 22,
            strength: 1.4,
            upward: 0.5,
            damage: 3.0,
            kind: Kind::Soul,
            particle: P::Sculk,
            toward: false,
        }),
    },
];

const GEAR: [GearPiece; 3] = [
    GearPiece {
        slot: EquipmentSlot::Head,
        item: "minecraft:golden_helmet",
        name: "Rusted Crown",
        lore: &["The gold outlived the face."],
        enchants: &[("minecraft:protection", 4), ("minecraft:unbreaking", 3)],
        color: None,
    },
    GearPiece {
        slot: EquipmentSlot::Chest,
        item: "minecraft:golden_chestplate",
        name: "Corroded Plate",
        lore: &["It kept the rot in once."],
        enchants: &[("minecraft:protection", 4), ("minecraft:unbreaking", 3)],
        color: None,
    },
    GearPiece {
        slot: EquipmentSlot::MainHand,
        item: "minecraft:golden_sword",
        name: "The Spite",
        lore: &["A blade that forgot who held it."],
        enchants: &[
            ("minecraft:sharpness", 5),
            ("minecraft:fire_aspect", 2),
            ("minecraft:unbreaking", 3),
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
    first_cooldown: 80,
    marker: "just_another_bosses.the_unquiet",
    rite: RiteDef {
        grid: [
            [Some(NETHER_BRICK); 3],
            [Some(NETHER_BRICK), None, Some(NETHER_BRICK)],
            [Some(NETHER_BRICK); 3],
        ],
        offering: ROTTEN_FLESH,
        count: 8,
        note: &["Lay it flat on the ground", "Drop 8 rotten flesh in the middle"],
        display: "minecraft:rotten_flesh",
        particle: P::Witch,
        sound: "minecraft:entity.zombified_piglin.ambient",
    },
    base_armor: 2.0,
    base_toughness: 2.0,
    melee_damage: 8.0,
    knockback: 0.6,
    health_scale: 25.0,
    armor_below: 0.5,
    armor_bonus: 10.0,
    toughness_bonus: 5.0,
    no_weathering: false,
    vanilla_armor: 2.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 5.0,
    effects: &[],
    defuse: false,
    abilities: &ABILITIES,
    half_pool: &[0, 1],
    phase1_pool: &[],
    gear: &GEAR,
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::Witch,
        radius: 1.5,
        height: 1.1,
        every: 5,
    }),
    spawn_sound: "minecraft:entity.zombified_piglin.ambient",
    enrage_sound: "minecraft:entity.zombified_piglin.angry",
    enrage_particle: P::Witch,
    death: DeathFx {
        particle: P::Sculk,
        burst: P::Explosion,
        display: Some("minecraft:rotten_flesh"),
        pieces: 22,
        sound: "minecraft:entity.zombified_piglin.death",
        glow: 0x7a3355,
    },
};
