//! Fuse Creeper: the Creeper's boss version. Its own fuse never lights; the fight is a series
//! of marked blasts, a charge that ends in one, and a charged core that sweeps the ground.
//! Its kit (`kit`): Minefield, Fuse Line, Shrapnel Bloom and, in its second wind, the Last Fuse.
mod kit;
mod moves;
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::phases::PhaseSpec;

use crate::common::mob::profile::*;

pub const KIND: &str = "minecraft:creeper";
pub const NAME: &str = "creeper";
const TITLE: &str = "Fuse Creeper";

const RITE_BLOCK: &str = "minecraft:mossy_cobblestone";
const OFFERING: &str = "minecraft:gunpowder";
const OFFERING_COUNT: u32 = 4;
const RITE: [[Option<&'static str>; 3]; 3] = crate::common::mob::profile::rite_grid(RITE_BLOCK);

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "creeper",
    title: "Fuse Creeper",
    description: "End the creeper that chose its own end.",
    icon: "minecraft:gunpowder",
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
    bar_color: "green",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "I finally chose when my own end would come.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "I was made to explode, but I chose to wait.",
    text_color: "green",
    size: 2.0,
};


pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    title: TITLE,
    advancement: ADVANCEMENT,
    phases: &[PHASE],
    reach: 40.0,
    first_cooldown: 70,
    spawn_chance: 0.02,
    natural_only: true,
    marker: "just_another_bosses.last_fuse",
    rite: Some(RiteDef {
        block: RITE_BLOCK,
        offering: OFFERING,
        count: OFFERING_COUNT,
    }),
    base_armor: 0.0,
    base_toughness: 0.0,
    melee_damage: 4.0,
    knockback: 0.3,
    health_scale: 25.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 0.0,
    effects: &[],
    defuse: true,
    abilities: &[],
    half_pool: &[0, 1, 2],
    phase1_pool: &[],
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
