//! The Gilded Warden, keeper of a golden hall that outlived its lord: a piglin brute made a
//! mini-boss. Two phases.
//!
//! Its **Gilded Crown** (`brain`, `crown`): a ring of gold blocks over its head soaks hits and
//! is knocked off block by block; when the last falls it reels and is open until it `Reforges`
//! the crown (`reforge`). Its own moves (`cyclone`, `hook`, `guard`): Axe Cyclone, Golden Hook
//! and Crown Guard (a golden shell that swallows hits whole). Phase 1 is still mostly the beast
//! with the odd golden move; phase 2 is the full hall's warden.
use crate::common::altar::{Altar, Trigger};
use mod_api::Host;

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::boss::Boss;
use crate::common::phases::PhaseSpec;
use crate::common::rite::RiteSpec;
use crate::common::variant::{self, Variant, VariantSpec};

mod brain;
mod cyclone;
mod guard;
mod hit;
mod reforge;
mod hook;

pub const KIND: &str = "minecraft:piglin_brute";
pub const NAME: &str = "piglin_brute";
pub const MARKER_TAG: &str = "just_another_bosses.piglin_brute";

const OWN_NAME: &str = "The Gilded Warden";
const REACH: f64 = 40.0;
/// The fight's health, in times a vanilla brute's 50 HP: 800 effective HP for one player.
const FIGHT_SCALE: f64 = 16.0;

const GOLDEN_AXE: &str = "minecraft:golden_axe";

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["G...G", ".PPP.", ".P@P.", ".PPP.", "G...G"],
    key: &[('G', "minecraft:gilded_blackstone"), ('P', "minecraft:polished_blackstone_bricks")],
    trigger: Trigger::Offering("minecraft:golden_helmet", 1),
};

const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: OWN_NAME,
        bar_color: "yellow",
        health_percent: 25.0,
        delay_seconds: None,
        death_line: "The hall has lost its last warden.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "This hall still has a warden. Its gold stays where it is.",
        text_color: "gold",
        size: 2.31,
    },
    PhaseSpec {
        key: "phase_2",
        name: OWN_NAME,
        bar_color: "red",
        health_percent: 75.0,
        delay_seconds: Some(6.0),
        death_line: "The hall's gold is unguarded at last.",
        rise_title: "The Rift Opens",
        rise_subtitle: "The Gilded Warden",
        rise_line: "I will not yield|The gold in this hall is my charge, and I will not leave it.",
        text_color: "gold",
        size: 2.31,
    },
];

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "piglin_brute",
    title: "The Gilded Warden",
    description: "Take the golden hall from its warden",
    icon: GOLDEN_AXE,
    head: None,
    tier: Tier::MiniBoss,
    encounter: Encounter::Altar(&ALTAR),
};

pub const RITE: RiteSpec = RiteSpec {
    name: NAME,
    kind: KIND,
    marker: MARKER_TAG,
    altar: &ALTAR,
    icon: GOLDEN_AXE,
    glow: 0xF2C230,
    sound: "minecraft:entity.piglin_brute.angry",
};

static SPEC: VariantSpec = VariantSpec {
    name: NAME,
    kind: KIND,
    own_name: OWN_NAME,
    reach: REACH,
    phases: &PHASES,
    advancement: &ADVANCEMENT,
    fight_scale: FIGHT_SCALE,
    vanilla_melee: 7.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    first_cooldown: 40,
    recovery_seconds: 1.25,
    base_armor: 17.0,
    base_toughness: 5.0,
    melee_damage: 18.0,
    knockback: 1.0,
    fire_resistance: false,
    icon: GOLDEN_AXE,
    glow: 0xF2C230,
    transition_sound: "minecraft:entity.piglin_brute.angry",
    death_sound: "minecraft:entity.piglin_brute.death",
};

/// Whether `id` is the summoned brute (the marker tag), not a natural one.
pub fn is_marked(host: &dyn Host, id: u32) -> bool {
    host.entity(id)
        .and_then(|entity| entity.tags(host))
        .is_some_and(|tags| tags.iter().any(|tag| tag == MARKER_TAG))
}

pub fn new(id: u32) -> Box<dyn Boss> {
    Box::new(Variant::new(id, &SPEC, brain::Warden::new()))
}

pub fn config_text() -> String {
    let mut text = String::from(
        "# The Gilded Warden, keeper of the golden hall. Saved changes apply within a second.\n",
    );
    text.push_str(&variant::config_text(&SPEC));
    for phase in &PHASES {
        text.push('\n');
        text.push_str(&phase.config());
    }
    for section in [
        brain::CONFIG,
        cyclone::CONFIG,
        hook::CONFIG,
        guard::CONFIG,
        reforge::CONFIG,
    ] {
        text.push('\n');
        text.push_str(section);
    }
    text.push_str(
        "\n[rite]\n\
         # How many golden helmets the altar's offering needs.\n\
         offerings = 1\n",
    );
    text
}
