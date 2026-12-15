//! Dune Husk: the Husk's boss version. A sand-worn soldier in dyed leather, with
//! a blade it never dropped: sandstorms, burrow strikes, a dry grasp, its advance and the
//! desert's own thirst.
use mod_api::EquipmentSlot;

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use crate::common::mob::profile::*;

pub const KIND: &str = "minecraft:husk";
pub const NAME: &str = "husk";
const TITLE: &str = "Dune Husk";

const RITE_BLOCK: &str = "minecraft:cut_sandstone";
const OFFERING: &str = "minecraft:sand";
const OFFERING_COUNT: u32 = 8;
const RITE: [[Option<&'static str>; 3]; 3] = crate::common::mob::profile::rite_grid(RITE_BLOCK);

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "husk",
    title: "Dune Husk",
    description: "Lay the desert's debt to rest",
    icon: "minecraft:dead_bush",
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
    death_line: "The debt is settled, and the sand can keep me now.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "The desert took everything from me, but it still owes me a debt.",
    text_color: "gold",
    size: 2.0,
};

const CUE_ADVANCE: Cue = &[
    cue::layer(0, "entity.husk.attack", 0.5, 3.0),
    cue::layer(4, "entity.husk.step", 0.6, 2.0),
    cue::layer(12, "entity.player.attack.sweep", 0.7, 1.5),
];
const CUE_CAGE: Cue = &[
    cue::layer(0, "block.sand.break", 0.5, 3.0),
    cue::layer(0, "entity.husk.ambient", 0.6, 2.0),
    cue::layer(12, "block.sand.break", 0.7, 1.5),
];
const CUE_POOL: Cue = &[
    cue::layer(0, "entity.husk.ambient", 0.5, 2.5),
    cue::layer(4, "block.sand.break", 0.6, 2.0),
    cue::layer(14, "entity.husk.attack", 0.7, 1.5),
];
const CUE_PILLARS: Cue = &[
    cue::layer(0, "entity.husk.step", 0.6, 3.0),
    cue::layer(4, "block.sand.break", 0.5, 2.0),
    cue::layer(12, "entity.husk.hurt", 0.7, 1.5),
];
const CUE_ORBIT: Cue = &[
    cue::layer(0, "entity.husk.ambient", 0.4, 3.0),
    cue::layer(0, "block.sand.break", 0.5, 2.0),
    cue::layer(16, "entity.husk.death", 0.7, 1.5),
];

const ABILITIES: [Ability; 5] = [
    Ability {
        name: "relentless_advance",
        cue: CUE_ADVANCE,
        pattern: Pattern::Line(crate::common::mob::profile::LineSpec {
            damage: 8.0,
            length: 12.0,
            width: 1.4,
            windup: 20,
            lock: 8,
            kind: Kind::Physical,
            particle: P::Smoke,
            display: Some("minecraft:iron_sword"),
            display_scale: 2.0,
            glow: 0xffdd88,
            dash: true,
            dash_speed: 1.0,
            crash_damage: 10.0,
            crash_radius: 3.0,
            blockable: true,
        }),
    },
    Ability {
        name: "sand_tomb",
        cue: CUE_CAGE,
        pattern: Pattern::Cage(crate::common::mob::profile::CageSpec {
            damage: 7.0,
            radius: 6.5,
            inner: 2.2,
            width: 0.9,
            height: 3.0,
            pillars: 8,
            windup: 26,
            lock: 8,
            shrink_ticks: 30,
            kind: Kind::Physical,
            particle: P::Smoke,
            display: Some("block:minecraft:sand"),
            display_scale: 0.5,
            glow: 0xffdd88,
        }),
    },
    Ability {
        name: "quicksand",
        cue: CUE_POOL,
        pattern: Pattern::Pool(crate::common::mob::profile::PoolSpec {
            damage: 3.0,
            radius: 4.0,
            at_target: true,
            windup: 24,
            duration: 100,
            interval: 20,
            kind: Kind::Physical,
            particle: P::Smoke,
            effect: "minecraft:slowness",
            effect_duration: 40,
            effect_amplifier: 1,
            display: Some("block:minecraft:cut_sandstone"),
            display_scale: 0.4,
            glow: 0xffdd88,
        }),
    },
    Ability {
        name: "dune_pillars",
        cue: CUE_PILLARS,
        pattern: Pattern::Pillar(crate::common::mob::profile::PillarSpec {
            damage: 9.0,
            radius: 2.8,
            rise: 3.0,
            height: 3.5,
            count: 3,
            aim: 22,
            lock: 8,
            rise_ticks: 16,
            spacing: 14,
            kind: Kind::Physical,
            particle: P::Smoke,
            display: Some("block:minecraft:cut_sandstone"),
            display_scale: 0.55,
            glow: 0xffdd88,
        }),
    },
    Ability {
        name: "dry_orbit",
        cue: CUE_ORBIT,
        pattern: Pattern::Orbit(crate::common::mob::profile::OrbitSpec {
            damage: 7.0,
            radius: 4.5,
            width: 1.0,
            height: 1.7,
            orbit_y: 1.3,
            blades: 3,
            windup: 22,
            lock: 8,
            spin_ticks: 32,
            kind: Kind::Physical,
            particle: P::Smoke,
            display: Some("minecraft:iron_sword"),
            display_scale: 1.5,
            glow: 0xffdd88,
        }),
    },
];

const SAND: i32 = 0xd2b48c;

const GEAR: [GearPiece; 5] = [
    GearPiece {
        slot: EquipmentSlot::Head,
        item: "minecraft:leather_helmet",
        name: "Sun-Bleached Helm",
        lore: &["The dunes took the shine."],
        enchants: &[("minecraft:protection", 2), ("minecraft:unbreaking", 1)],
        color: Some(SAND),
    },
    GearPiece {
        slot: EquipmentSlot::Chest,
        item: "minecraft:leather_chestplate",
        name: "Sand-Worn Coat",
        lore: &["It has not been dry in years."],
        enchants: &[("minecraft:protection", 2), ("minecraft:unbreaking", 1)],
        color: Some(SAND),
    },
    GearPiece {
        slot: EquipmentSlot::Legs,
        item: "minecraft:leather_leggings",
        name: "Dune-Treader's Legs",
        lore: &["Every road ends in sand."],
        enchants: &[("minecraft:protection", 2), ("minecraft:unbreaking", 1)],
        color: Some(SAND),
    },
    GearPiece {
        slot: EquipmentSlot::Feet,
        item: "minecraft:leather_boots",
        name: "Thirsting Stride",
        lore: &["They never found water."],
        enchants: &[("minecraft:protection", 2), ("minecraft:unbreaking", 1)],
        color: Some(SAND),
    },
    GearPiece {
        slot: EquipmentSlot::MainHand,
        item: "minecraft:iron_sword",
        name: "The Last Drought",
        lore: &["It cuts what the sand could not."],
        enchants: &[
            ("minecraft:sharpness", 3),
            ("minecraft:knockback", 1),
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
    first_cooldown: 55,
    spawn_chance: 0.03,
    natural_only: true,
    marker: "just_another_bosses.thirst_that_remains",
    rite: Some(RiteDef {
        block: RITE_BLOCK,
        offering: OFFERING,
        count: OFFERING_COUNT,
    }),
    base_armor: 2.0,
    base_toughness: 1.0,
    melee_damage: 7.0,
    knockback: 0.4,
    health_scale: 25.0,
    vanilla_armor: 2.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 3.0,
    effects: &[],
    defuse: false,
    abilities: &ABILITIES,
    half_pool: &[1, 0],
    phase1_pool: &[],
    gear: &GEAR,
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::Smoke,
        radius: 1.0,
        height: 1.0,
        every: 5,
    }),
    spawn_sound: "minecraft:entity.husk.ambient",
    enrage_sound: "minecraft:entity.husk.hurt",
    enrage_particle: P::Smoke,
    death: DeathFx {
        particle: P::Smoke,
        burst: P::LargeSmoke,
        display: Some("minecraft:dead_bush"),
        pieces: 16,
        sound: "minecraft:entity.husk.death",
        glow: 0xffdd88,
    },
    showpiece: crate::common::mob::profile::Showpiece {

        display: "minecraft:dead_bush",
        count: 3,
        radius: 1.8,
        height: 1.5,
        scale: 1.0,
        glow: 0xffdd88,
        enrage_glow: 0xff8800,
        spin: 0.08,
    },
    kit: None,
};
