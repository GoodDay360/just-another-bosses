//! The Last Vindicator: a vindicator whose orders outlived the one who gave them. Two phases.
//!
//! It keeps the house's **List**: one player's name is written on it in crimson, and the next
//! Verdict Cleave is carried out on that player as a three-cut execution whose held final cut
//! is the duel's whole read — dodge or shield it and the axe bites the ground. Its axe throws
//! ricochet off the arena's walls along a path drawn before it flies; and below half health,
//! its Executioner's Stance punishes anyone who strikes it mid-guard while rewarding whoever
//! baits the held cut. Its moves are its own (`brain`, `cleave`, `mark`, `axe`, `stance`).
use crate::common::altar::{Altar, Trigger};
use mod_api::Host;

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::boss::Boss;
use crate::common::phases::PhaseSpec;
use crate::common::rite::RiteSpec;
use crate::common::variant::{self, Variant, VariantSpec};

mod axe;
mod brain;
mod cleave;
mod mark;
mod shared;
mod stance;

pub const KIND: &str = "minecraft:vindicator";
pub const NAME: &str = "vindicator";
pub const MARKER_TAG: &str = "just_another_bosses.vindicator";

const OWN_NAME: &str = "The Last Vindicator";
const REACH: f64 = 30.0;
/// 25 x a vindicator's 24 HP = 600 effective HP: a heavy hitter with a heavy body.
const FIGHT_SCALE: f64 = 25.0;

const AXE: &str = "minecraft:iron_axe";

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["CPC", "P@P", "CPC"],
    key: &[('C', "minecraft:cobblestone"), ('P', "minecraft:dark_oak_planks")],
    trigger: Trigger::Offering("minecraft:writable_book", 1),
};

const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: OWN_NAME,
        bar_color: "red",
        health_percent: 35.0,
        delay_seconds: None,
        death_line: "The List is torn, but the order still stands.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "The house gave me an order before it fell. I am still carrying it out.",
        text_color: "dark_red",
        size: 1.79,
    },
    PhaseSpec {
        key: "phase_2",
        name: "The Final Verdict",
        bar_color: "yellow",
        health_percent: 65.0,
        delay_seconds: Some(7.0),
        death_line: "The order is finished, and the last vindicator falls.",
        rise_title: "The Rift Opens",
        rise_subtitle: "The Final Verdict",
        rise_line: "The Rift writes my name back on the List.",
        text_color: "dark_red",
        size: 1.79,
    },
];

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "vindicator",
    title: "The Last Vindicator",
    description: "End the order that outlived its house",
    icon: AXE,
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Altar(&ALTAR),
};

pub const RITE: RiteSpec = RiteSpec {
    name: NAME,
    kind: KIND,
    marker: MARKER_TAG,
    altar: &ALTAR,
    icon: AXE,
    glow: 0xA84030,
    sound: "minecraft:entity.vindicator.ambient",
};

static SPEC: VariantSpec = VariantSpec {
    name: NAME,
    kind: KIND,
    own_name: OWN_NAME,
    reach: REACH,
    phases: &PHASES,
    advancement: &ADVANCEMENT,
    fight_scale: FIGHT_SCALE,
    vanilla_melee: 8.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    first_cooldown: 32,
    // The opening after every move, on top of any stumble the move itself leaves: the window
    // to punish the executioner.
    recovery_seconds: 1.15,
    base_armor: 16.0,
    base_toughness: 5.0,
    melee_damage: 16.0,
    knockback: 0.4,
    fire_resistance: false,
    icon: AXE,
    glow: 0xA84030,
    transition_sound: "minecraft:entity.vindicator.ambient",
    death_sound: "minecraft:entity.vindicator.death",
};

pub fn is_marked(host: &dyn Host, id: u32) -> bool {
    host.entity(id)
        .and_then(|entity| entity.tags(host))
        .is_some_and(|tags| tags.iter().any(|tag| tag == MARKER_TAG))
}

pub fn new(id: u32) -> Box<dyn Boss> {
    Box::new(Variant::new(id, &SPEC, brain::Vindicator::new()))
}

pub fn config_text() -> String {
    let mut text = String::from(
        "# The Last Vindicator, a vindicator still carrying out an order nobody survives to recall.\n\
         # Saved changes apply within a second.\n",
    );
    text.push_str(&variant::config_text(&SPEC));
    for phase in &PHASES {
        text.push('\n');
        text.push_str(&phase.config());
    }
    for section in [cleave::CONFIG, mark::CONFIG, axe::CONFIG, stance::CONFIG] {
        text.push('\n');
        text.push_str(section);
    }
    text.push_str(
        "\n[rite]\n\
         # How many books and quills the altar's offering needs.\n\
         offerings = 1\n",
    );
    text
}
