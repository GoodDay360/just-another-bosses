//! The Grey Alpha, a wolf who found the Rift's leak and brought its pack with it.
//!
//! A normal boss whose identity is the hunt: bites, pounce and the pack howl above half health;
//! below it a bounding pursuit that chases a fighter across the ground and a blood ring. Fast,
//! low health, and never alone.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use crate::common::neutral::profile::{Ability, Profile, Shape};

pub const KIND: &str = "minecraft:wolf";
pub const NAME: &str = "wolf";
pub const MARKER: &str = "just_another_bosses.grey_hunt";

const RITE: [[Option<&'static str>; 3]; 3] = [
    [Some("minecraft:bone_block"), Some("minecraft:white_wool"), Some("minecraft:bone_block")],
    [Some("minecraft:white_wool"), None, Some("minecraft:white_wool")],
    [Some("minecraft:bone_block"), Some("minecraft:white_wool"), Some("minecraft:bone_block")],
];

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "wolf",
    title: "The Grey Alpha",
    description: "End the pack's endless hunt",
    icon: "minecraft:bone",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Rite {
        grid: RITE,
        note: &[
            "Lay it flat on the ground",
            "Drop 6 bones at the center",
        ],
        offering: Some(("minecraft:bone", 6)),
    },
};

const PHASES: [PhaseSpec; 1] = [PhaseSpec {
    key: "phase_1",
    name: "The Grey Alpha",
    bar_color: "white",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "The pack can rest now, and the hunt is over.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "We found the Rift's power in the snow, and now we never tire.",
    text_color: "gray",
    size: 1.45,
}];

const BITE_CUE: Cue = &[
    cue::layer(0, "entity.wolf.growl", 0.9, 2.4),
    cue::layer(3, "entity.wolf.growl", 1.0, 1.8),
    cue::layer(7, "entity.player.attack.strong", 1.4, 1.5),
];
const POUNCE_CUE: Cue = &[
    cue::layer(0, "entity.wolf.growl", 0.7, 2.2),
    cue::layer(5, "entity.wolf.step", 0.6, 1.8),
    cue::layer(9, "entity.wolf.pant", 1.2, 1.6),
];
const HOWL_CUE: Cue = &[
    cue::layer(0, "entity.wolf.howl", 0.8, 3.0),
    cue::layer(6, "entity.wolf.whine", 0.9, 1.8),
    cue::layer(12, "entity.wolf.growl", 0.6, 2.0),
];
const PURSUIT_CUE: Cue = &[
    cue::layer(0, "entity.wolf.growl", 1.1, 2.4),
    cue::layer(4, "entity.wolf.step", 0.6, 2.0),
    cue::layer(8, "entity.wolf.growl", 1.2, 2.0),
];
const NOVA_CUE: Cue = &[
    cue::layer(0, "entity.wolf.howl", 0.6, 2.8),
    cue::layer(5, "entity.wolf.shake", 0.8, 2.0),
    cue::layer(12, "entity.wolf.growl", 0.8, 2.2),
];

const ABILITIES: [Ability; 5] = [
    Ability {
        section: "savage_bite",
        shape: Shape::Cleave,
        cue: BITE_CUE,
        item: "minecraft:bone",
        color: [0.78, 0.75, 0.66],
        damage: 10.0,
        kind: Kind::Physical,
        blockable: true,
        radius: 4.5,
        count: 3,
        windup: 20,
        weight: 1.2,
        tease: false,
        early: true,
        sound: "minecraft:entity.wolf.growl",
        summon: None,
        effect: None,
    },
    Ability {
        section: "pounce",
        shape: Shape::Leap,
        cue: POUNCE_CUE,
        item: "minecraft:bone",
        color: [0.78, 0.75, 0.66],
        damage: 12.0,
        kind: Kind::Physical,
        blockable: false,
        radius: 3.2,
        count: 1,
        windup: 24,
        weight: 1.0,
        tease: false,
        early: true,
        sound: "minecraft:entity.wolf.growl",
        summon: None,
        effect: None,
    },
    Ability {
        section: "pack_howl",
        shape: Shape::Howl,
        cue: HOWL_CUE,
        item: "minecraft:bone",
        color: [0.78, 0.75, 0.66],
        damage: 0.0,
        kind: Kind::Physical,
        blockable: false,
        radius: 3.0,
        count: 3,
        windup: 20,
        weight: 0.9,
        tease: false,
        early: true,
        sound: "minecraft:entity.wolf.howl",
        summon: Some("minecraft:wolf"),
        effect: None,
    },
    Ability {
        section: "frenzy",
        shape: Shape::Pursuit,
        cue: PURSUIT_CUE,
        item: "minecraft:bone",
        color: [0.78, 0.75, 0.66],
        damage: 9.0,
        kind: Kind::Physical,
        blockable: false,
        radius: 2.2,
        count: 1,
        windup: 18,
        weight: 1.0,
        tease: false,
        early: false,
        sound: "minecraft:entity.wolf.growl",
        summon: None,
        effect: None,
    },
    Ability {
        section: "blood_nova",
        shape: Shape::Nova,
        cue: NOVA_CUE,
        item: "minecraft:bone",
        color: [0.78, 0.75, 0.66],
        damage: 11.0,
        kind: Kind::Physical,
        blockable: false,
        radius: 6.0,
        count: 1,
        windup: 30,
        weight: 0.9,
        tease: false,
        early: false,
        sound: "minecraft:entity.wolf.howl",
        summon: None,
        effect: None,
    },
];

pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    own_name: "The Grey Alpha",
    marker: MARKER,
    reach: 40.0,
    first_cooldown: 60,
    fight_scale: 60.0,
    phases: &PHASES,
    abilities: &ABILITIES,
    armor: 2.0,
    toughness: 0.0,
    knockback: 0.5,
    worn_below_half: false,
    advancement: &ADVANCEMENT,
    weapon: None,
    weapon_enchantments: &[],
    death_color: [0.78, 0.75, 0.66],
    death_item: "minecraft:bone",
    voice: "minecraft:entity.wolf.howl",
    cadence_rate_above: 0.9,
    cadence_rate_below: 1.3,
};
