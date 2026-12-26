//! Fuse Creeper: the Creeper's boss version. Its own fuse never lights; the fight is a series
//! of marked blasts, a charge that ends in one, and a charged core that sweeps the ground.
//! Its first phase is a false end: the fuse is not done with it, and through the Rift it rises
//! unbound.
//! Its kit (`kit`): Minefield, Fuse Line, Shrapnel Bloom and, in its second wind, the Last Fuse.
mod fuse;
mod kit;
mod moves;
mod rise;
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::phases::PhaseSpec;

use crate::common::mob::profile::*;

pub const KIND: &str = "minecraft:creeper";
pub const NAME: &str = "creeper";
const TITLE: &str = "Fuse Creeper";

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["M...M", ".M.M.", "..@..", ".M.M.", "M...M"],
    key: &[('M', "minecraft:mossy_cobblestone")],
    trigger: Trigger::Keystone("minecraft:tnt"),
};

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "creeper",
    title: "Fuse Creeper",
    description: "End the creeper that chose its own end.",
    icon: "minecraft:gunpowder",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Altar(&ALTAR),
};

const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: TITLE,
        bar_color: "green",
        health_percent: 35.0,
        delay_seconds: None,
        death_line: "Not yet|The fuse is not done with me.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "I was made to explode, but I chose to wait.",
        text_color: "green",
        size: 2.0,
    },
    PhaseSpec {
        key: "phase_2",
        name: "Fuse Creeper: Fuse Unbound",
        bar_color: "red",
        health_percent: 65.0,
        delay_seconds: Some(7.0),
        death_line: "I chose when it ended, and I chose right.",
        rise_title: "The Rift Opens",
        rise_subtitle: "The fuse lights at last",
        rise_line: "I held it in all this time, and the Rift has lit the fuse.",
        text_color: "green",
        size: 2.0,
    },
];


pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    title: TITLE,
    advancement: ADVANCEMENT,
    phases: &PHASES,
    reach: 40.0,
    first_cooldown: 45,
    spawn_chance: 0.0,
    natural_only: true,
    marker: "just_another_bosses.last_fuse",
    rite: Some(&ALTAR),
    base_armor: 2.0,
    base_toughness: 1.0,
    melee_damage: 7.0,
    knockback: 0.3,
    health_scale: 25.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 0.0,
    effects: &[],
    defuse: true,
    abilities: &[],
    // Phase 1: Fuse and Chain Blast. Phase 2: Shrapnel Bloom joins above half health, the Last Fuse below.
    half_pool: &[0, 1, 2],
    phase1_pool: &[0, 1],
    gear: &[],
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::LargeSmoke,
        radius: 0.8,
        height: 1.0,
        every: 5,
    }),
    spawn_sound: "minecraft:entity.creeper.primed",
    enrage_sound: "minecraft:entity.creeper.primed",
    enrage_particle: P::Explosion,
    death: DeathFx {
        particle: P::Explosion,
        burst: P::LargeSmoke,
        display: Some("minecraft:gunpowder"),
        pieces: 16,
        sound: "minecraft:entity.generic.explode",
        glow: 0x55ff55,
    },
    showpiece: crate::common::mob::profile::Showpiece {

        display: "minecraft:gunpowder",
        count: 3,
        radius: 1.8,
        height: 1.6,
        scale: 1.2,
        glow: 0x55ff55,
        enrage_glow: 0x66ddff,
        spin: 0.10,
    },
    kit: Some(&kit::KIT),
};
