//! Crimson Hoglin: the Hoglin's boss version. It leads its herd still, a beat behind something
//! it cannot see: **Herd Momentum** (`kit`, `stampede`) — it paws the ground and its lane turns
//! only slowly toward you, then it runs the whole lane building speed, and a wall stops it
//! dazed. Around that: `Tusks Shove` (`tusks`), `Gore` (`gore`) and, in its second phase, `Toss`
//! (`toss`).
mod gore;
mod hit;
mod kit;
mod stampede;
mod toss;
mod tusks;
mod rite;
mod rise;

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::phases::PhaseSpec;

use crate::common::mob::profile::*;

pub const KIND: &str = "minecraft:hoglin";
pub const NAME: &str = "hoglin";
const TITLE: &str = "Crimson Hoglin";
/// The fight reach the profile and the moves share.
pub(crate) const REACH: f64 = 40.0;

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["C.C", "NNN", "N@N", "NNN", "C.C"],
    key: &[('C', "minecraft:crimson_stem"), ('N', "minecraft:nether_wart_block")],
    trigger: Trigger::Keystone("minecraft:shroomlight"),
};

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "hoglin",
    title: "Crimson Hoglin",
    description: "Break the beast that leads the herd",
    icon: "minecraft:crimson_fungus",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Altar(&ALTAR),
};

const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: TITLE,
        bar_color: "red",
        health_percent: 35.0,
        delay_seconds: None,
        death_line: "The herd runs on|It does not need me to lead it.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "I led my herd through the Rift, and we came back changed.",
        text_color: "dark_red",
        size: 3.0,
    },
    PhaseSpec {
        key: "phase_2",
        name: "Crimson Hoglin: The Blooded Herd",
        bar_color: "purple",
        health_percent: 65.0,
        delay_seconds: Some(7.0),
        death_line: "The herd is free of me, and the road is its own.",
        rise_title: "The Rift Opens",
        rise_subtitle: "The blooded herd answers",
        rise_line: "I led them through the Rift, and now they follow what came back with me.",
        text_color: "dark_red",
        size: 3.0,
    },
];

pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    title: TITLE,
    advancement: ADVANCEMENT,
    phases: &PHASES,
    reach: REACH,
    first_cooldown: 42,
    spawn_chance: 0.0,
    natural_only: true,
    marker: "just_another_bosses.blooded_herd",
    rite: Some(&ALTAR),
    base_armor: 9.0,
    base_toughness: 5.0,
    melee_damage: 11.0,
    knockback: 0.9,
    health_scale: 12.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 6.0,
    effects: &["minecraft:fire_resistance"],
    defuse: false,
    // Phase 1: Tusks Shove and Stampede Run. Phase 2 above half adds Gore; Toss joins below half.
    abilities: &[],
    half_pool: &[0, 1, 2],
    phase1_pool: &[0, 1],
    gear: &[],
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::Smoke,
        radius: 1.2,
        height: 1.0,
        every: 5,
    }),
    spawn_sound: "minecraft:entity.hoglin.ambient",
    enrage_sound: "minecraft:entity.hoglin.angry",
    enrage_particle: P::Smoke,
    death: DeathFx {
        particle: P::LargeSmoke,
        burst: P::Smoke,
        display: Some("minecraft:crimson_fungus"),
        pieces: 18,
        sound: "minecraft:entity.hoglin.death",
        glow: 0xcc3333,
    },
    showpiece: crate::common::mob::profile::Showpiece {

        display: "minecraft:crimson_fungus",
        count: 2,
        radius: 2.0,
        height: 1.6,
        scale: 1.2,
        glow: 0xcc3333,
        enrage_glow: 0xff7700,
        spin: 0.10,
    },
    kit: Some(&kit::KIT),
};
