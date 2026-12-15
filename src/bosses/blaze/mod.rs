//! Cinder Blaze: the Blaze's boss version. Fire given a crown. Its moves, look, turn, death
//! and rite are its own (`kit`): thrown cinder rods that burst in crosses, a lattice of fire
//! lanes, a step through the flame, and in its second wind the Sunfall.
mod kit;
mod lattice;
mod rods;
mod step;
mod sunfall;

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::phases::PhaseSpec;

use crate::common::mob::profile::*;

pub const KIND: &str = "minecraft:blaze";
pub const NAME: &str = "blaze";
const TITLE: &str = "Cinder Blaze";

const RITE_BLOCK: &str = "minecraft:magma_block";
const OFFERING: &str = "minecraft:blaze_powder";
const OFFERING_COUNT: u32 = 8;
const RITE: [[Option<&'static str>; 3]; 3] = crate::common::mob::profile::rite_grid(RITE_BLOCK);

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "blaze",
    title: "Cinder Blaze",
    description: "Put out the fire that stole from the Rift.",
    icon: "minecraft:blaze_rod",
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
    death_line: "At last, the fire I stole from the Rift is out.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "I took the Rift's fire, and I have kept it.",
    text_color: "gold",
    size: 2.0,
};

pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    title: TITLE,
    advancement: ADVANCEMENT,
    phases: &[PHASE],
    reach: 40.0,
    first_cooldown: 60,
    spawn_chance: 0.03,
    natural_only: true,
    marker: "just_another_bosses.cinder_sovereign",
    rite: Some(RiteDef {
        block: RITE_BLOCK,
        offering: OFFERING,
        count: OFFERING_COUNT,
    }),
    base_armor: 2.0,
    base_toughness: 0.0,
    melee_damage: 6.0,
    knockback: 0.4,
    health_scale: 25.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 6.0,
    effects: &["minecraft:fire_resistance"],
    defuse: false,
    abilities: &[],
    // Rods, lattice and step from the start; the Sunfall joins in its second wind.
    half_pool: &[0, 1, 2],
    phase1_pool: &[],
    gear: &[],
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::Flame,
        radius: 1.2,
        height: 1.0,
        every: 4,
    }),
    spawn_sound: "minecraft:entity.blaze.burn",
    enrage_sound: "minecraft:entity.blaze.shoot",
    enrage_particle: P::Flame,
    death: DeathFx {
        particle: P::Flame,
        burst: P::Explosion,
        display: Some("minecraft:blaze_rod"),
        pieces: 18,
        sound: "minecraft:entity.blaze.death",
        glow: 0xffaa00,
    },
    showpiece: crate::common::mob::profile::Showpiece {

        display: "minecraft:blaze_rod",
        count: 3,
        radius: 2.2,
        height: 1.8,
        scale: 1.2,
        glow: 0xffaa00,
        enrage_glow: 0xff3300,
        spin: 0.14,
    },
    kit: Some(&kit::KIT),
};
