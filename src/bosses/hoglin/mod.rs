//! Crimson Hoglin: the Hoglin's boss version. It leads its herd still, a beat behind something
//! it cannot see: **Herd Momentum** (`kit`, `stampede`) — it paws the ground and its lane turns
//! only slowly toward you, then it runs the whole lane building speed, and a wall stops it
//! dazed. Around that: `Tusks Shove` (`tusks`), `Gore` (`gore`) and, in its second wind, `Toss`
//! (`toss`).
mod gore;
mod hit;
mod kit;
mod stampede;
mod toss;
mod tusks;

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

const PHASE: PhaseSpec = PhaseSpec {
    key: "phase_1",
    name: TITLE,
    bar_color: "red",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "My herd will find its own way now.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "I led my herd through the Rift, and we came back changed.",
    text_color: "dark_red",
    size: 3.0,
};

pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    title: TITLE,
    advancement: ADVANCEMENT,
    phases: &[PHASE],
    reach: REACH,
    first_cooldown: 60,
    spawn_chance: 0.0,
    natural_only: true,
    marker: "just_another_bosses.blooded_herd",
    rite: Some(&ALTAR),
    base_armor: 8.0,
    base_toughness: 4.0,
    melee_damage: 8.0,
    knockback: 0.9,
    health_scale: 12.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 6.0,
    effects: &["minecraft:fire_resistance"],
    defuse: false,
    // Above half: Tusks Shove, Stampede Run, Gore. Toss joins in the second wind.
    abilities: &[],
    half_pool: &[0, 1, 2],
    phase1_pool: &[],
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
