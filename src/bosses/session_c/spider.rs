//! The Widow, a spider grown huge on souls caught in its web.
//!
//! The dead cannot cross the Rift, and some of them end up in her threads. A normal boss: the
//! bite and the pounce above half health; the web, the brood and the skittering rush below it.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use super::profile::{Ability, Profile, Shape};

pub const KIND: &str = "minecraft:spider";
pub const NAME: &str = "spider";
pub const MARKER: &str = "just_another_bosses.the_widow";

const RITE: [[Option<&'static str>; 3]; 3] = [
    [Some("minecraft:cobweb"), Some("minecraft:mossy_cobblestone"), Some("minecraft:cobweb")],
    [Some("minecraft:mossy_cobblestone"), None, Some("minecraft:mossy_cobblestone")],
    [Some("minecraft:cobweb"), Some("minecraft:mossy_cobblestone"), Some("minecraft:cobweb")],
];

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "spider",
    title: "The Widow's Web",
    description: "Cut the brood from its web",
    icon: "minecraft:spider_eye",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Rite {
        grid: RITE,
        note: &[
            "Lay it flat on the ground",
            "Drop 3 spider eyes at the center",
        ],
        offering: Some(("minecraft:spider_eye", 3)),
    },
};

const PHASES: [PhaseSpec; 1] = [PhaseSpec {
    key: "phase_1",
    name: "The Widow",
    bar_color: "red",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "The web is empty.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "The dead come to my web. They stay.",
    text_color: "dark_red",
    size: 1.8,
}];

const BITE_CUE: Cue = &[
    cue::layer(0, "entity.spider.ambient", 0.6, 2.2),
    cue::layer(4, "entity.spider.hiss", 0.8, 1.8),
];
const POUNCE_CUE: Cue = &[
    cue::layer(0, "entity.spider.step", 0.5, 2.2),
    cue::layer(4, "entity.spider.ambient", 0.7, 1.8),
];
const WEB_CUE: Cue = &[
    cue::layer(0, "block.cobweb.break", 0.7, 2.0),
    cue::layer(5, "entity.spider.hiss", 1.0, 1.6),
];
const BROOD_CUE: Cue = &[
    cue::layer(0, "entity.spider.death", 0.8, 2.2),
    cue::layer(6, "entity.spider.ambient", 0.6, 2.0),
];
const SKITTER_CUE: Cue = &[
    cue::layer(0, "entity.spider.step", 0.5, 2.2),
    cue::layer(3, "entity.spider.hiss", 1.1, 1.7),
];

const ABILITIES: [Ability; 5] = [
    Ability {
        section: "venom_fang",
        shape: Shape::Cleave,
        cue: BITE_CUE,
        item: "minecraft:spider_eye",
        color: [0.36, 0.55, 0.24],
        damage: 11.0,
        kind: Kind::Physical,
        blockable: true,
        radius: 4.5,
        count: 2,
        windup: 22,
        weight: 1.1,
        tease: false,
        early: true,
        sound: "minecraft:entity.spider.ambient",
        summon: None,
        effect: Some("minecraft:poison"),
    },
    Ability {
        section: "pounce",
        shape: Shape::Leap,
        cue: POUNCE_CUE,
        item: "minecraft:string",
        color: [0.72, 0.72, 0.68],
        damage: 13.0,
        kind: Kind::Physical,
        blockable: false,
        radius: 3.5,
        count: 1,
        windup: 26,
        weight: 1.0,
        tease: false,
        early: true,
        sound: "minecraft:entity.spider.ambient",
        summon: None,
        effect: None,
    },
    Ability {
        section: "web_storm",
        shape: Shape::Hex,
        cue: WEB_CUE,
        item: "minecraft:cobweb",
        color: [0.78, 0.78, 0.76],
        damage: 6.0,
        kind: Kind::Physical,
        blockable: false,
        radius: 3.0,
        count: 3,
        windup: 34,
        weight: 1.0,
        tease: false,
        early: false,
        sound: "minecraft:block.cobweb.break",
        summon: None,
        effect: Some("minecraft:slowness"),
    },
    Ability {
        section: "brood_call",
        shape: Shape::Summon,
        cue: BROOD_CUE,
        item: "minecraft:spider_eye",
        color: [0.36, 0.55, 0.24],
        damage: 0.0,
        kind: Kind::Physical,
        blockable: false,
        radius: 3.0,
        count: 3,
        windup: 20,
        weight: 0.9,
        tease: false,
        early: false,
        sound: "minecraft:entity.spider.ambient",
        summon: Some("minecraft:spider"),
        effect: None,
    },
    Ability {
        section: "skitter",
        shape: Shape::Dash,
        cue: SKITTER_CUE,
        item: "minecraft:string",
        color: [0.72, 0.72, 0.68],
        damage: 10.0,
        kind: Kind::Physical,
        blockable: true,
        radius: 2.2,
        count: 1,
        windup: 22,
        weight: 1.0,
        tease: false,
        early: false,
        sound: "minecraft:entity.spider.hiss",
        summon: None,
        effect: None,
    },
];

pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    own_name: "The Widow",
    marker: MARKER,
    reach: 42.0,
    first_cooldown: 60,
    fight_scale: 30.0,
    phases: &PHASES,
    abilities: &ABILITIES,
    armor: 4.0,
    toughness: 1.0,
    knockback: 0.2,
    worn_below_half: false,
    advancement: &ADVANCEMENT,
    weapon: None,
    weapon_enchantments: &[],
    death_color: [0.72, 0.72, 0.68],
    death_item: "minecraft:string",
    voice: "minecraft:entity.spider.ambient",
    cadence_rate_above: 0.9,
    cadence_rate_below: 1.25,
};
