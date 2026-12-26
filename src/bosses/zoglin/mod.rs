//! The Fearless Zoglin: a zoglin that came back from the Rift without the sense to be afraid.
//! Mini-boss, two phases: the first is a beast, the second is what the beast becomes.
//!
//! Its **Wall Runner** (`brain`, `charge`): its Fearless Charge does not stop for anyone — it
//! runs the whole lane and only a wall stops it, and a wall impact **dazes** it for the opening.
//! In the second wind `Wall Bounce` (`bounce`) caroms off a wall on a bent path drawn in full;
//! `Tusks` (`tusks`) is its fast close gore and `Trample` (`trample`) a walking string of ground
//! slams.
use crate::common::altar::{Altar, Trigger};
use mod_api::Host;

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::boss::Boss;
use crate::common::phases::PhaseSpec;
use crate::common::rite::RiteSpec;
use crate::common::variant::{self, Variant, VariantSpec};

mod bounce;
mod brain;
mod charge;
mod hit;
mod trample;
mod tusks;

pub const KIND: &str = "minecraft:zoglin";
pub const NAME: &str = "zoglin";
pub const MARKER_TAG: &str = "just_another_bosses.zoglin";

const OWN_NAME: &str = "The Fearless Zoglin";
const REACH: f64 = 30.0;
/// 18 x a zoglin's 40 HP = 720 effective HP across both phases: a mini-boss wall.
const FIGHT_SCALE: f64 = 18.0;

const FUNGUS: &str = "minecraft:crimson_fungus";

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &[".C.C.", "C...C", "..@..", "C...C", ".C.C."],
    key: &[('C', "minecraft:crimson_stem")],
    trigger: Trigger::Offering("minecraft:warped_fungus", 4),
};

const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: OWN_NAME,
        bar_color: "red",
        health_percent: 25.0,
        delay_seconds: None,
        death_line: "It fell, but the Rift did not let it stay down.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "I do not fear you, and I will not stop fighting.",
        text_color: "red",
        size: 3.21,
    },
    PhaseSpec {
        key: "phase_2",
        name: OWN_NAME,
        bar_color: "red",
        health_percent: 75.0,
        delay_seconds: Some(5.0),
        death_line: "It is dead for good, and it will not rise again.",
        rise_title: "The Rift Opens",
        rise_subtitle: "The Fearless Zoglin",
        rise_line: "Still not afraid|The Rift brought me back once, and I am not done yet.",
        text_color: "red",
        size: 3.21,
    },
];

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "zoglin",
    title: "The Fearless Zoglin",
    description: "Put down what the Rift left unafraid",
    icon: FUNGUS,
    head: None,
    tier: Tier::MiniBoss,
    encounter: Encounter::Altar(&ALTAR),
};

pub const RITE: RiteSpec = RiteSpec {
    name: NAME,
    kind: KIND,
    marker: MARKER_TAG,
    altar: &ALTAR,
    icon: FUNGUS,
    glow: 0x9A3040,
    sound: "minecraft:entity.zoglin.ambient",
};

static SPEC: VariantSpec = VariantSpec {
    name: NAME,
    kind: KIND,
    own_name: OWN_NAME,
    reach: REACH,
    phases: &PHASES,
    advancement: &ADVANCEMENT,
    fight_scale: FIGHT_SCALE,
    vanilla_melee: 6.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    first_cooldown: 28,
    recovery_seconds: 1.1,
    base_armor: 11.0,
    base_toughness: 5.0,
    melee_damage: 14.0,
    knockback: 0.5,
    fire_resistance: true,
    icon: FUNGUS,
    glow: 0x9A3040,
    transition_sound: "minecraft:entity.zoglin.angry",
    death_sound: "minecraft:entity.zoglin.death",
};

pub fn is_marked(host: &dyn Host, id: u32) -> bool {
    host.entity(id)
        .and_then(|entity| entity.tags(host))
        .is_some_and(|tags| tags.iter().any(|tag| tag == MARKER_TAG))
}

pub fn new(id: u32) -> Box<dyn Boss> {
    Box::new(Variant::new(id, &SPEC, brain::Rampager::new()))
}

pub fn config_text() -> String {
    let mut text = String::from(
        "# The Fearless Zoglin, a zoglin that came back without the sense to be afraid. Saved changes\n\
         # apply within a second.\n",
    );
    text.push_str(&variant::config_text(&SPEC));
    for phase in &PHASES {
        text.push('\n');
        text.push_str(&phase.config());
    }
    for section in [
        charge::CONFIG,
        bounce::CONFIG,
        tusks::CONFIG,
        trample::CONFIG,
    ] {
        text.push('\n');
        text.push_str(section);
    }
    text.push_str(
        "\n[rite]\n\
         # How many warped fungi the altar's offering needs.\n\
         offerings = 4\n",
    );
    text
}
