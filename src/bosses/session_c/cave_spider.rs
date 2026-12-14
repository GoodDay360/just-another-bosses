//! The Deep Brood, the cave spiders of an old mineshaft that grew fat on the Rift's leak.
//!
//! A normal boss, and deliberately smaller than the Widow: it stays near vanilla size and fights
//! with venom, the ceiling and numbers, never with her size or her web of souls.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use super::profile::{Ability, Profile, Shape};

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
    title: "What Waits Below",
    description: "Silence the brood beneath the mine",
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
    name: "The Deep Brood",
    bar_color: "green",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "The tunnels are quiet now.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "Down here, nothing has to die.",
    text_color: "dark_green",
    size: 1.15,
}];

const SPIT_CUE: Cue = &[
    cue::layer(0, "entity.spider.hiss", 1.1, 2.2),
    cue::layer(4, "block.cobweb.place", 0.9, 1.6),
];
const DROP_CUE: Cue = &[
    cue::layer(0, "entity.cave_spider.ambient", 1.2, 2.2),
    cue::layer(5, "entity.spider.step", 0.6, 1.8),
];
const VEIL_CUE: Cue = &[
    cue::layer(0, "entity.spider.hiss", 0.8, 2.0),
    cue::layer(6, "block.cobweb.break", 1.1, 1.7),
];
const FRENZY_CUE: Cue = &[
    cue::layer(0, "entity.cave_spider.ambient", 0.9, 2.2),
    cue::layer(3, "entity.spider.step", 0.5, 2.0),
];
const BROOD_CUE: Cue = &[
    cue::layer(0, "entity.cave_spider.death", 0.9, 2.2),
    cue::layer(6, "entity.cave_spider.ambient", 0.7, 2.0),
];

const ABILITIES: [Ability; 5] = [
    Ability {
        section: "venom_spit",
        shape: Shape::Volley,
        cue: SPIT_CUE,
        item: "minecraft:spider_eye",
        color: [0.42, 0.82, 0.3],
        damage: 7.0,
        kind: Kind::Soul,
        blockable: false,
        radius: 2.2,
        count: 3,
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
        color: [0.42, 0.82, 0.3],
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
        color: [0.42, 0.82, 0.3],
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
        section: "frenzy",
        shape: Shape::Dash,
        cue: FRENZY_CUE,
        item: "minecraft:spider_eye",
        color: [0.42, 0.82, 0.3],
        damage: 9.0,
        kind: Kind::Physical,
        blockable: true,
        radius: 2.0,
        count: 1,
        windup: 20,
        weight: 1.1,
        tease: false,
        early: false,
        sound: "minecraft:entity.spider.hiss",
        summon: None,
        effect: None,
    },
    Ability {
        section: "brood_call",
        shape: Shape::Summon,
        cue: BROOD_CUE,
        item: "minecraft:fermented_spider_eye",
        color: [0.42, 0.82, 0.3],
        damage: 0.0,
        kind: Kind::Physical,
        blockable: false,
        radius: 3.0,
        count: 4,
        windup: 18,
        weight: 0.8,
        tease: false,
        early: false,
        sound: "minecraft:entity.cave_spider.ambient",
        summon: Some("minecraft:cave_spider"),
        effect: None,
    },
];

pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    own_name: "The Deep Brood",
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
