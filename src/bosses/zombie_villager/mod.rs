//! The Greedy Villager: a villager whose stall the rot never closed — greedy for emeralds and
//! cunning as a player (it sprints, throws ender pearls, places blocks and eats golden apples). Two phases.
//!
//! It still keeps its stall: it tosses emeralds onto the ground — some **good** trades (healing
//! and a cure), some **bad** ones (a hex, and the rot feeds him) — and watches you decide which
//! to take before they close. Its own moves (`bargain`, `drain`, `plague`) are rot-green and
//! soul-flavoured: a hexing bargain, a draining feast of rot, and a lingering plague cloud.
use crate::common::altar::{Altar, Trigger};
use mod_api::Host;

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::boss::Boss;
use crate::common::phases::PhaseSpec;
use crate::common::rite::RiteSpec;
use crate::common::variant::{self, Variant, VariantSpec};

mod bargain;
mod brain;
mod build;
mod gapple;
mod hit;
mod drain;
mod pearl;
mod plague;
mod rite;
mod toss;
mod trade;

pub const KIND: &str = "minecraft:villager";
pub const NAME: &str = "zombie_villager";
pub const MARKER_TAG: &str = "just_another_bosses.zombie_villager";

const OWN_NAME: &str = "The Greedy Villager";
const REACH: f64 = 28.0;
/// 22 x a zombie villager's 20 HP = 440 effective HP.
const FIGHT_SCALE: f64 = 22.0;

const EMERALD: &str = "minecraft:emerald";

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["P.P", "C@C", "PCP"],
    key: &[('P', "minecraft:oak_planks"), ('C', "minecraft:cobblestone")],
    trigger: Trigger::Keystone("minecraft:emerald_block"),
};

const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: OWN_NAME,
        bar_color: "green",
        health_percent: 35.0,
        delay_seconds: None,
        death_line: "The rot loosens its grip, and the stall goes quiet.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "I kept my emerald, and I am still waiting for a customer.",
        text_color: "dark_green",
        size: 1.44,
    },
    PhaseSpec {
        key: "phase_2",
        name: "The Rot Unbound",
        bar_color: "red",
        health_percent: 65.0,
        delay_seconds: Some(7.0),
        death_line: "The rot is gone, and the villager finally rests.",
        rise_title: "The Rift Opens",
        rise_subtitle: "The Rot Unbound",
        rise_line: "The Rift keeps the stall open, and the rot comes back to trade.",
        text_color: "dark_green",
        size: 1.44,
    },
];

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "zombie_villager",
    title: "The Greedy Villager",
    description: "End what the rot kept standing",
    icon: EMERALD,
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Altar(&ALTAR),
};

pub const RITE: RiteSpec = RiteSpec {
    name: NAME,
    kind: KIND,
    marker: MARKER_TAG,
    altar: &ALTAR,
    icon: EMERALD,
    glow: 0x50A060,
    sound: "minecraft:entity.villager.ambient",
    show: Some(rite::stall_rises),
};

static SPEC: VariantSpec = VariantSpec {
    name: NAME,
    kind: KIND,
    own_name: OWN_NAME,
    reach: REACH,
    phases: &PHASES,
    advancement: &ADVANCEMENT,
    fight_scale: FIGHT_SCALE,
    vanilla_melee: 3.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    first_cooldown: 12,
    recovery_seconds: 0.4,
    base_armor: 6.0,
    base_toughness: 2.0,
    melee_damage: 11.0,
    knockback: 0.2,
    fire_resistance: false,
    icon: EMERALD,
    glow: 0x50A060,
    transition_sound: "minecraft:entity.villager.ambient",
    death_sound: "minecraft:entity.villager.death",
};

pub fn is_marked(host: &dyn Host, id: u32) -> bool {
    crate::common::phases::is_marked(host, id, MARKER_TAG)
}

pub fn new(id: u32) -> Box<dyn Boss> {
    Box::new(Variant::new(id, &SPEC, brain::Rotting::new()))
}

pub fn config_text() -> String {
    let mut text = String::from(
        "# The Greedy Villager, a villager the rot never finished taking and greed never let go. Saved changes apply within\n\
         # a second.\n",
    );
    text.push_str(&variant::config_text(&SPEC));
    for phase in &PHASES {
        text.push('\n');
        text.push_str(&phase.config());
    }
    for section in [
        brain::CONFIG,
        toss::CONFIG,
        bargain::CONFIG,
        drain::CONFIG,
        plague::CONFIG,
    ] {
        text.push('\n');
        text.push_str(section);
    }
    text
}
