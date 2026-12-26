//! The Unyoked Ravager, a ravager that tore its own reins and kept the raid: a two-phase
//! mini-boss.
//!
//! **Shatterfloor** (`brain`, `stomp`, `sweep`): its stomps crack a cross of floor tiles into
//! hazard pits — dark tiles that pulse soul damage to anyone standing on them — so the arena
//! itself wears away and you hold to intact floor. Around that: `Gore` (`gore`), `Roar` (`roar`)
//! and Horn Sweep (`sweep`), an arc that tears up the tiles it touches. Phase 1 is the beast; phase 2 is the full rampage. Weakness: keep to
//! intact tiles, and punish the stomp's kneel.
use crate::common::altar::{Altar, Trigger};
use mod_api::Host;

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::boss::Boss;
use crate::common::phases::PhaseSpec;
use crate::common::rite::RiteSpec;
use crate::common::variant::{self, Variant, VariantSpec};

mod brain;
mod charge;
mod gore;
mod hit;
mod sweep;
mod roar;
mod stomp;
mod rite;

pub const KIND: &str = "minecraft:ravager";
pub const NAME: &str = "ravager";
pub const MARKER_TAG: &str = "just_another_bosses.ravager";

const OWN_NAME: &str = "The Unyoked Ravager";
const REACH: f64 = 44.0;
/// 8.5 x a ravager's 100 HP = 850 effective HP for one player: a mini-boss, not a wall.
const FIGHT_SCALE: f64 = 8.5;

const SADDLE: &str = "minecraft:saddle";

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &[".H.", "HLH", "H@H", "HLH", ".H."],
    key: &[('H', "minecraft:hay_block"), ('L', "minecraft:dark_oak_log")],
    trigger: Trigger::Offering("minecraft:saddle", 1),
};

const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: OWN_NAME,
        bar_color: "red",
        health_percent: 25.0,
        delay_seconds: None,
        death_line: "The beast falls, but the road is not safe yet.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "The rider is dead, and I answer to no one now.",
        text_color: "dark_red",
        size: 2.18,
    },
    PhaseSpec {
        key: "phase_2",
        name: OWN_NAME,
        bar_color: "purple",
        health_percent: 75.0,
        delay_seconds: Some(6.0),
        death_line: "The ravager is dead. The road is safe now.",
        rise_title: "The Rift Opens",
        rise_subtitle: "The Unyoked Ravager",
        rise_line: "The road is mine|The riders are dead, and this road belongs to the ravager.",
        text_color: "dark_red",
        size: 2.18,
    },
];

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "ravager",
    title: "The Unyoked Ravager",
    description: "Break the beast that broke its chains",
    icon: SADDLE,
    head: None,
    tier: Tier::MiniBoss,
    encounter: Encounter::Altar(&ALTAR),
};

pub const RITE: RiteSpec = RiteSpec {
    name: NAME,
    kind: KIND,
    marker: MARKER_TAG,
    altar: &ALTAR,
    icon: SADDLE,
    glow: 0x6B4A2E,
    sound: "minecraft:entity.ravager.roar",
    show: Some(rite::unyoked_breaks_free),
};

static SPEC: VariantSpec = VariantSpec {
    name: NAME,
    kind: KIND,
    own_name: OWN_NAME,
    reach: REACH,
    phases: &PHASES,
    advancement: &ADVANCEMENT,
    fight_scale: FIGHT_SCALE,
    vanilla_melee: 12.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    first_cooldown: 40,
    recovery_seconds: 1.3,
    base_armor: 13.0,
    base_toughness: 6.0,
    melee_damage: 19.0,
    knockback: 1.0,
    fire_resistance: false,
    icon: SADDLE,
    glow: 0x6B4A2E,
    transition_sound: "minecraft:entity.ravager.roar",
    death_sound: "minecraft:entity.ravager.death",
};

pub fn is_marked(host: &dyn Host, id: u32) -> bool {
    crate::common::phases::is_marked(host, id, MARKER_TAG)
}

pub fn new(id: u32) -> Box<dyn Boss> {
    Box::new(Variant::new(id, &SPEC, brain::Unyoked::new()))
}

pub fn config_text() -> String {
    let mut text = String::from(
        "# The Unyoked Ravager, a ravager that kept the raid. Saved changes apply within a second.\n",
    );
    text.push_str(&variant::config_text(&SPEC));
    for phase in &PHASES {
        text.push('\n');
        text.push_str(&phase.config());
    }
    for section in [
        brain::CONFIG,
        stomp::CONFIG,
        gore::CONFIG,
        roar::CONFIG,
        sweep::CONFIG,
        charge::CONFIG,
    ] {
        text.push('\n');
        text.push_str(section);
    }
    text.push_str(
        "\n[rite]\n\
         # How many saddles the altar's offering needs.\n\
         offerings = 1\n",
    );
    text
}
