//! Molten Cube: the Magma Cube's boss version. It is kept small so it never splits into
//! ordinary cubes; the phase size gives it the body.
//!
//! Its fight is **Crust & Core**: while its shell is hot (Resistance V) blows glance off it.
//! A Bounce landing cools the shell for a few seconds — crusted, grey and crumbling, and wide
//! open to hits — and pouring water on it quenches it at once. Around that: Bounce (leap and
//! slam onto a marked circle), Molten Core (an annulus of heat around its body), Eruption (a
//! staggered line of geysers), Lava Pool (a molten patch that pulses) and, in its second phase
//! below half health, Split (small magma cubes pinched off its shell). Its first phase uses
//! Bounce and Molten Core; its second phase adds Eruption and Lava Pool.
mod aim;
mod bounce;
mod eruption;
mod lava_pool;
mod molten_core;
mod presence;
mod split;
mod state;
mod rite;
mod rise;

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::boss::{Attack, Ctx};
use crate::common::kit::{Kit, Presence};
use crate::common::phases::PhaseSpec;
use crate::common::rng::Rng;

use crate::common::mob::profile::*;

pub const KIND: &str = "minecraft:magma_cube";
pub const NAME: &str = "magma_cube";
const TITLE: &str = "Molten Cube";

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["KBK", "B@B", "KBK"],
    key: &[('B', "minecraft:basalt"), ('K', "minecraft:blackstone")],
    trigger: Trigger::Offering("minecraft:magma_cream", 6),
};

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "magma_cube",
    title: "Molten Cube",
    description: "Cool the fire beneath the world",
    icon: "minecraft:magma_cream",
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
        death_line: "The shell cools|The soul in the fire is not done burning.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "I found a soul in the fire, and I kept it for myself.",
        text_color: "gold",
        size: 3.0,
    },
    PhaseSpec {
        key: "phase_2",
        name: "Molten Cube: The Kept Soul",
        bar_color: "yellow",
        health_percent: 65.0,
        delay_seconds: Some(7.0),
        death_line: "The fire is out, and the soul I kept is free to go.",
        rise_title: "The Rift Opens",
        rise_subtitle: "The kept soul wakes",
        rise_line: "The soul I kept came through the Rift, and it wants the fire back.",
        text_color: "gold",
        size: 3.0,
    },
];

pub struct MagmaKit;
static KIT: MagmaKit = MagmaKit;

impl Kit for MagmaKit {
    fn prelude(&self) -> Option<Box<dyn crate::common::phases::Prelude>> {
        Some(Box::new(rise::KeptSoul::new()))
    }

    fn rite(&self, at: [f64; 3]) -> Option<Box<dyn crate::common::kit::RiteShow>> {
        Some(rite::core_forms(at))
    }

    fn count(&self) -> usize {
        5
    }

    fn config(&self) -> String {
        let mut text = String::from(
            "\n[crust]\n\
             # Crust & Core: after a Bounce landing (or a splash of water) the shell cools and is\n\
             # vulnerable for this many seconds before it heats white again.\n\
             crust_seconds = 2.4\n",
        );
        text.push_str(bounce::CONFIG);
        text.push_str(molten_core::CONFIG);
        text.push_str(eruption::CONFIG);
        text.push_str(lava_pool::CONFIG);
        text.push_str(split::CONFIG);
        text
    }

    fn start(&self, index: usize, cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Box<dyn Attack>> {
        match index {
            0 => Some(Box::new(bounce::Bounce::start(cx, rng, focus, enraged)?)),
            1 => Some(Box::new(molten_core::MoltenCore::start(cx, rng, enraged)?)),
            2 => Some(Box::new(eruption::Eruption::start(cx, rng, focus, enraged)?)),
            3 => Some(Box::new(lava_pool::LavaPool::start(cx, rng, focus, enraged)?)),
            4 => Some(Box::new(split::Split::start(cx, rng, enraged)?)),
            _ => None,
        }
    }

    fn presence(&self) -> Box<dyn Presence> {
        Box::new(presence::Magma::default())
    }
}

pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    title: TITLE,
    advancement: ADVANCEMENT,
    phases: &PHASES,
    reach: 40.0,
    first_cooldown: 40,
    spawn_chance: 0.0,
    natural_only: true,
    marker: "just_another_bosses.molten_heart",
    rite: Some(&ALTAR),
    base_armor: 5.0,
    base_toughness: 3.0,
    melee_damage: 9.0,
    knockback: 0.5,
    health_scale: 120.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 6.0,
    effects: &["minecraft:fire_resistance"],
    defuse: false,
    abilities: &[],
    half_pool: &[0, 1, 2, 3],
    phase1_pool: &[0, 1],
    gear: &[],
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::Flame,
        radius: 1.2,
        height: 0.8,
        every: 4,
    }),
    spawn_sound: "minecraft:entity.magma_cube.squish",
    enrage_sound: "minecraft:entity.magma_cube.hurt",
    enrage_particle: P::Flame,
    death: DeathFx {
        particle: P::Flame,
        burst: P::Explosion,
        display: Some("minecraft:magma_cream"),
        pieces: 16,
        sound: "minecraft:entity.magma_cube.death",
        glow: 0xff6600,
    },
    showpiece: crate::common::mob::profile::Showpiece {
        display: "block:minecraft:magma_block",
        count: 2,
        radius: 2.2,
        height: 1.2,
        scale: 0.4,
        glow: 0xff6600,
        enrage_glow: 0xffaa00,
        spin: 0.12,
    },
    kit: Some(&KIT),
};
