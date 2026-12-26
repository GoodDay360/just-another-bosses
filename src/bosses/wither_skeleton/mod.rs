//! The Cinder Knight: a wither skeleton that swore to hold a gate long after the gate burned.
//! Two phases.
//!
//! Its **Gate Oath** (`oath`): it plants a blighted line across the ground in front of it
//! (`oath_line`); the line burns anyone standing on it and burns the Knight too if he steps
//! over his own oath — leaving him reeling and open (`Stagger`). Its own moves are its own
//! (`wave`, `flame`, `slam`): a rolling Cinder Wave of soul fire, a Black Flame cluster, and a
//! Gate Slam that throws you back — across a blight line if you let it.
use crate::common::altar::{Altar, Trigger};
use mod_api::Host;

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::boss::Boss;
use crate::common::phases::PhaseSpec;
use crate::common::rite::RiteSpec;
use crate::common::variant::{self, Variant, VariantSpec};

mod brain;
mod flame;
mod hit;
mod oath;
mod oath_line;
mod slam;
mod wave;

pub const KIND: &str = "minecraft:wither_skeleton";
pub const NAME: &str = "wither_skeleton";
pub const MARKER_TAG: &str = "just_another_bosses.wither_skeleton";

const OWN_NAME: &str = "The Cinder Knight";
const REACH: f64 = 30.0;
/// 25 x a wither skeleton's 20 HP = 500 effective HP.
const FIGHT_SCALE: f64 = 25.0;

const SWORD: &str = "minecraft:stone_sword";
const SKULL: &str = "minecraft:wither_skeleton_skull";

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["BNB", "S.S", "S@S", "S.S", "BNB"],
    key: &[('B', "minecraft:blackstone"), ('N', "minecraft:nether_bricks"), ('S', "minecraft:soul_sand")],
    trigger: Trigger::Offering("minecraft:wither_skeleton_skull", 1),
};

const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: OWN_NAME,
        bar_color: "white",
        health_percent: 35.0,
        delay_seconds: None,
        death_line: "The gate burns behind him, and the oath still holds.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "I swore to hold this gate, and death has not released me.",
        text_color: "gray",
        size: 1.75,
    },
    PhaseSpec {
        key: "phase_2",
        name: "The Oath Unbroken",
        bar_color: "red",
        health_percent: 65.0,
        delay_seconds: Some(7.0),
        death_line: "The oath is kept, and the knight can finally rest.",
        rise_title: "The Rift Opens",
        rise_subtitle: "The Oath Unbroken",
        rise_line: "The Rift feeds the flame, and the oath takes hold again.",
        text_color: "gray",
        size: 1.75,
    },
];

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "wither_skeleton",
    title: "The Cinder Knight",
    description: "Release the knight from its oath",
    icon: SKULL,
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Altar(&ALTAR),
};

pub const RITE: RiteSpec = RiteSpec {
    name: NAME,
    kind: KIND,
    marker: MARKER_TAG,
    altar: &ALTAR,
    icon: SKULL,
    glow: 0x606060,
    sound: "minecraft:entity.wither_skeleton.ambient",
};

static SPEC: VariantSpec = VariantSpec {
    name: NAME,
    kind: KIND,
    own_name: OWN_NAME,
    reach: REACH,
    phases: &PHASES,
    advancement: &ADVANCEMENT,
    fight_scale: FIGHT_SCALE,
    vanilla_melee: 2.0,
    vanilla_armor: 2.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    first_cooldown: 30,
    recovery_seconds: 1.1,
    base_armor: 13.0,
    base_toughness: 4.0,
    melee_damage: 14.0,
    knockback: 0.35,
    fire_resistance: true,
    icon: SKULL,
    glow: 0x606060,
    transition_sound: "minecraft:entity.wither_skeleton.ambient",
    death_sound: "minecraft:entity.wither_skeleton.death",
};

pub fn is_marked(host: &dyn Host, id: u32) -> bool {
    host.entity(id)
        .and_then(|entity| entity.tags(host))
        .is_some_and(|tags| tags.iter().any(|tag| tag == MARKER_TAG))
}

pub fn new(id: u32) -> Box<dyn Boss> {
    Box::new(Variant::new(id, &SPEC, brain::Knight::new()))
}

pub fn config_text() -> String {
    let mut text = String::from(
        "# The Cinder Knight, a wither skeleton that kept a burned gate. Saved changes apply within\n\
         # a second.\n",
    );
    text.push_str(&variant::config_text(&SPEC));
    for phase in &PHASES {
        text.push('\n');
        text.push_str(&phase.config());
    }
    for section in [
        oath::CONFIG,
        wave::CONFIG,
        flame::CONFIG,
        slam::CONFIG,
    ] {
        text.push('\n');
        text.push_str(section);
    }
    text.push_str(
        "\n[rite]\n\
         # How many wither skeleton skulls the altar's offering needs.\n\
         offerings = 1\n",
    );
    text
}
