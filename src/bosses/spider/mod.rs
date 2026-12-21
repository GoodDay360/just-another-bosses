//! The Silk Widow, a spider grown huge on souls caught in her web.
//!
//! The dead cannot cross the Rift, and some of them end up in her threads. Her fight is about
//! the web's geometry: she spins a lattice of strands around herself with safe wedges between
//! them, drops silk from above onto marked spots one after another, pounces onto the ground
//! she marks, bursts cobweb patches that linger and slow, and below half health looses glowing
//! brood sacs that scurry at the fighters and burst with venom.
//!
//! NOTE: the spider is carried by the shared `common::neutral` brain (`common/neutral/boss.rs`),
//! so its moves are the shapes the neutral brain implements: this profile chooses and tunes
//! them. Everything is driven from the `Profile` below (see `docs/REDESIGN_S3.md`).
use crate::common::altar::{Altar, Trigger};
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use crate::common::neutral::profile::{Ability, Profile, Shape};

pub const KIND: &str = "minecraft:spider";
pub const NAME: &str = "spider";
pub const MARKER: &str = "just_another_bosses.the_widow";

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["W...W", ".W.W.", "..@..", ".W.W.", "W...W"],
    key: &[('W', "minecraft:cobweb")],
    trigger: Trigger::Offering("minecraft:spider_eye", 4),
};

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "spider",
    title: "The Silk Widow",
    description: "Free the souls caught in her web",
    icon: "minecraft:spider_eye",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Altar(&ALTAR),
};

const PHASES: [PhaseSpec; 1] = [PhaseSpec {
    key: "phase_1",
    name: "The Silk Widow",
    bar_color: "red",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "The dead can finally leave my web.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "The dead cannot pass on here, so I keep them in my web.",
    text_color: "dark_red",
    size: 3.44,
}];

// The Widow's own voice: silk pulled, thread snapped, chitin scraping, the hiss under it.
const POUNCE_CUE: Cue = &[
    cue::layer(0, "entity.spider.step", 0.5, 2.6),
    cue::layer(2, "entity.spider.ambient", 0.55, 2.2),
    cue::layer(8, "entity.spider.hiss", 0.75, 2.2),
    cue::layer(14, "block.cobweb.place", 0.9, 1.8),
];
const SNARE_CUE: Cue = &[
    cue::layer(0, "block.cobweb.place", 0.8, 2.2),
    cue::layer(3, "block.tripwire.click_on", 0.7, 2.0),
    cue::layer(10, "entity.spider.ambient", 0.65, 2.0),
];
const PERCH_CUE: Cue = &[
    cue::layer(0, "block.cobweb.place", 0.55, 2.4),
    cue::layer(0, "entity.spider.hiss", 0.5, 2.4),
    cue::layer(6, "block.tripwire.detach", 0.6, 2.2),
    cue::layer(12, "entity.spider.step", 0.45, 2.4),
];
const LATTICE_CUE: Cue = &[
    cue::layer(0, "entity.spider.hiss", 0.55, 2.4),
    cue::layer(0, "block.cobweb.place", 0.7, 2.0),
    cue::layer(6, "block.tripwire.attach", 0.6, 2.0),
    cue::layer(12, "entity.spider.step", 0.5, 2.2),
];
const BROOD_CUE: Cue = &[
    cue::layer(0, "entity.spider.death", 0.85, 2.2),
    cue::layer(3, "entity.spider.hiss", 1.2, 2.0),
    cue::layer(8, "block.cobweb.break", 1.1, 2.0),
    cue::layer(12, "entity.spider.ambient", 0.9, 1.8),
];

/// Silk white, venom green and soul-teal: the Widow's palette, one per ability.
const SILK: [f32; 3] = [0.86, 0.86, 0.82];
const WEB: [f32; 3] = [0.78, 0.78, 0.74];
const VENOM: [f32; 3] = [0.42, 0.62, 0.28];
const BROOD: [f32; 3] = [0.50, 0.78, 0.36];
const DEEP_SILK: [f32; 3] = [0.55, 0.72, 0.66];

const ABILITIES: [Ability; 5] = [
    // Pounce: she leaps onto the ground she marks; step off the circle.
    Ability {
        section: "pounce",
        shape: Shape::Leap,
        cue: POUNCE_CUE,
        item: "minecraft:spider_eye",
        color: VENOM,
        damage: 14.0,
        kind: Kind::Physical,
        blockable: false,
        radius: 5.0,
        count: 1,
        windup: 26,
        weight: 1.2,
        tease: false,
        early: true,
        sound: "minecraft:entity.spider.ambient",
        summon: None,
        effect: None,
    },
    // Web Snare: a cobweb patch bursts (soul), then lingers slowing anyone inside it.
    Ability {
        section: "web_weave",
        shape: Shape::Patch,
        cue: SNARE_CUE,
        item: "minecraft:cobweb",
        color: WEB,
        damage: 5.0,
        kind: Kind::Soul,
        blockable: false,
        radius: 4.5,
        count: 2,
        windup: 28,
        weight: 1.0,
        tease: false,
        early: true,
        sound: "minecraft:block.cobweb.place",
        summon: None,
        effect: Some("minecraft:slowness"),
    },
    // Silk Drop: she webs the air above and drops bundles of silk onto marked spots in turn.
    Ability {
        section: "silk_drop",
        shape: Shape::Drop,
        cue: PERCH_CUE,
        item: "minecraft:cobweb",
        color: DEEP_SILK,
        damage: 10.0,
        kind: Kind::Physical,
        blockable: false,
        radius: 3.2,
        count: 4,
        windup: 24,
        weight: 1.0,
        tease: false,
        early: true,
        sound: "minecraft:block.cobweb.place",
        summon: None,
        effect: None,
    },
    // Web Lattice: seven silk strands radiate from her; the wedges between them are safe.
    // Below half health only: the closing of the web.
    Ability {
        section: "web_lattice",
        shape: Shape::Spokes,
        cue: LATTICE_CUE,
        item: "minecraft:string",
        color: SILK,
        damage: 10.0,
        kind: Kind::Physical,
        blockable: false,
        radius: 9.0,
        count: 7,
        windup: 26,
        weight: 1.2,
        tease: false,
        early: false,
        sound: "minecraft:block.cobweb.break",
        summon: None,
        effect: None,
    },
    // Brood Sac: glowing sacs of soul-fed brood scurry at the fighters and burst with venom.
    // Below half health only.
    Ability {
        section: "brood_swarm",
        shape: Shape::Swarm,
        cue: BROOD_CUE,
        item: "minecraft:fermented_spider_eye",
        color: BROOD,
        damage: 8.0,
        kind: Kind::Soul,
        blockable: false,
        radius: 3.0,
        count: 4,
        windup: 22,
        weight: 1.1,
        tease: false,
        early: false,
        sound: "minecraft:entity.spider.hiss",
        summon: None,
        effect: Some("minecraft:poison"),
    },
];

pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    own_name: "The Silk Widow",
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
    cadence_rate_below: 1.3,
    kit: None,
};
