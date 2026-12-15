//! The Deep Stalker, a cave spider of an old mineshaft grown strong on the Rift's leak.
//!
//! A normal boss, and deliberately smaller than the Silk Widow: it stays near vanilla size and fights
//! from above and with venom. Its kit is a cone of venom, the ceiling drop, spore eruptions,
//! a collapsing ring (the outer ring first, then the safe core) and falling stalactites.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use crate::common::neutral::profile::{Ability, Profile, Shape};

pub const KIND: &str = "minecraft:cave_spider";
pub const NAME: &str = "cave_spider";
pub const MARKER: &str = "just_another_bosses.deep_brood";

const RITE: [[Option<&'static str>; 3]; 3] = [
    [Some("minecraft:cobweb"), Some("minecraft:deepslate_tiles"), Some("minecraft:cobweb")],
    [Some("minecraft:deepslate_tiles"), None, Some("minecraft:deepslate_tiles")],
    [Some("minecraft:cobweb"), Some("minecraft:deepslate_tiles"), Some("minecraft:cobweb")],
];

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "cave_spider",
    title: "The Deep Stalker",
    description: "Silence the spider in the deep shaft",
    icon: "minecraft:fermented_spider_eye",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Rite {
        grid: RITE,
        note: &[
            "Lay it flat on the ground",
            "Drop 3 fermented spider eyes at the center",
        ],
        offering: Some(("minecraft:fermented_spider_eye", 3)),
    },
};

const PHASES: [PhaseSpec; 1] = [PhaseSpec {
    key: "phase_1",
    name: "The Deep Stalker",
    bar_color: "green",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "The mine is quiet again.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "The miners died down here, and my venom carries what they left behind.",
    text_color: "dark_green",
    size: 1.15,
}];

const SPRAY_CUE: Cue = &[
    cue::layer(0, "entity.spider.hiss", 1.1, 2.4),
    cue::layer(4, "block.cobweb.break", 0.9, 1.8),
    cue::layer(9, "entity.cave_spider.ambient", 0.8, 1.8),
];
const DROP_CUE: Cue = &[
    cue::layer(0, "entity.cave_spider.ambient", 1.2, 2.4),
    cue::layer(4, "entity.spider.step", 0.6, 1.8),
    cue::layer(10, "block.cobweb.place", 1.3, 1.6),
];
const VEIL_CUE: Cue = &[
    cue::layer(0, "entity.spider.hiss", 0.8, 2.0),
    cue::layer(6, "block.cobweb.break", 1.1, 1.7),
    cue::layer(12, "entity.spider.ambient", 0.5, 2.0),
];
const COLLAPSE_CUE: Cue = &[
    cue::layer(0, "block.pointed_dripstone.land", 0.7, 2.4),
    cue::layer(4, "block.dripstone_block.step", 0.5, 2.0),
    cue::layer(9, "entity.cave_spider.ambient", 1.0, 2.0),
];
const STALACTITE_CUE: Cue = &[
    cue::layer(0, "block.pointed_dripstone.fall", 1.0, 2.2),
    cue::layer(6, "block.dripstone_block.place", 0.6, 1.8),
    cue::layer(12, "entity.cave_spider.ambient", 0.7, 1.9),
];

const ABILITIES: [Ability; 5] = [
    Ability {
        section: "venom_spray",
        shape: Shape::Cone,
        cue: SPRAY_CUE,
        item: "minecraft:spider_eye",
        color: [0.42, 0.82, 0.30],
        damage: 7.0,
        kind: Kind::Soul,
        blockable: false,
        radius: 5.0,
        count: 1,
        windup: 28,
        weight: 1.1,
        tease: false,
        early: true,
        sound: "minecraft:entity.spider.hiss",
        summon: None,
        effect: Some("minecraft:poison"),
    },
    Ability {
        section: "ceiling_drop",
        shape: Shape::Ambush,
        cue: DROP_CUE,
        item: "minecraft:cobweb",
        color: [0.42, 0.82, 0.30],
        damage: 12.0,
        kind: Kind::Physical,
        blockable: false,
        radius: 3.2,
        count: 1,
        windup: 30,
        weight: 1.0,
        tease: false,
        early: true,
        sound: "minecraft:entity.cave_spider.ambient",
        summon: None,
        effect: None,
    },
    Ability {
        section: "toxic_veil",
        shape: Shape::Hex,
        cue: VEIL_CUE,
        item: "minecraft:fermented_spider_eye",
        color: [0.42, 0.82, 0.30],
        damage: 7.0,
        kind: Kind::Soul,
        blockable: false,
        radius: 3.2,
        count: 3,
        windup: 32,
        weight: 1.0,
        tease: false,
        early: true,
        sound: "minecraft:block.cobweb.break",
        summon: None,
        effect: Some("minecraft:poison"),
    },
    Ability {
        section: "tunnel_collapse",
        shape: Shape::Collapse,
        cue: COLLAPSE_CUE,
        item: "minecraft:pointed_dripstone",
        color: [0.50, 0.70, 0.45],
        damage: 9.0,
        kind: Kind::Physical,
        blockable: false,
        radius: 4.8,
        count: 1,
        windup: 26,
        weight: 1.1,
        tease: false,
        early: false,
        sound: "minecraft:block.pointed_dripstone.land",
        summon: None,
        effect: None,
    },
    Ability {
        section: "stalactites",
        shape: Shape::Drop,
        cue: STALACTITE_CUE,
        item: "minecraft:pointed_dripstone",
        color: [0.42, 0.82, 0.30],
        damage: 8.0,
        kind: Kind::Physical,
        blockable: false,
        radius: 2.4,
        count: 3,
        windup: 30,
        weight: 0.9,
        tease: false,
        early: false,
        sound: "minecraft:block.pointed_dripstone.land",
        summon: None,
        effect: None,
    },
];

pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    own_name: "The Deep Stalker",
    marker: MARKER,
    reach: 40.0,
    first_cooldown: 60,
    fight_scale: 40.0,
    phases: &PHASES,
    abilities: &ABILITIES,
    armor: 4.0,
    toughness: 1.0,
    knockback: 0.1,
    worn_below_half: false,
    advancement: &ADVANCEMENT,
    weapon: None,
    weapon_enchantments: &[],
    death_color: [0.42, 0.82, 0.3],
    death_item: "minecraft:spider_eye",
    voice: "minecraft:entity.cave_spider.ambient",
    cadence_rate_above: 0.95,
    cadence_rate_below: 1.35,
};
