//! The Snow Guardian: the Snow Golem's boss version. A small guardian that still watches the
//! door its builder left beneath the snow, changed by power from the Rift.
//!
//! Its fight is **Whiteout**: a blizzard blinds everyone near, snow drifts across the arena,
//! and it slips away in the white leaving two snowmen decoys and phantom throws, while its own
//! volleys announce themselves by sound and circle. Around it: Snowball Volley (a spread of
//! snowballs onto marks), Ice Lance (a cover-limited lane of ice spikes), Powder Roll (a lane
//! it rolls down and smashes up at the end) and, below half health, Snowbound Sentinels
//! (snowmen it builds on marked circles that burst).
mod aim;
mod lance;
mod presence;
mod roll;
mod sentinels;
mod volley;
mod whiteout;

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::altar::{Altar, Trigger};
use crate::common::boss::{Attack, Ctx};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::kit::{Kit, Presence};
use crate::common::phases::PhaseSpec;
use crate::common::rng::Rng;

use crate::common::passive::profile::{
    Ability, ConeSpec, ConstructSpec, DeathFx, LineSpec, P, Pattern, Profile, RiteDef, RollSpec,
    VolleySpec,
};

pub const KIND: &str = "minecraft:snow_golem";
pub const NAME: &str = "snow_golem";
const TITLE: &str = "The Snow Guardian";

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["SSS", "S@S", "SSS"],
    key: &[('S', "minecraft:snow_block")],
    trigger: Trigger::Keystone("minecraft:iron_door"),
};

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "snow_golem",
    title: TITLE,
    description: "End the watch beneath the snow",
    icon: "minecraft:carved_pumpkin",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Altar(&ALTAR),
};

const PHASE: PhaseSpec = PhaseSpec {
    key: "phase_1",
    name: TITLE,
    bar_color: "white",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "I have guarded this door long enough. Now I can rest.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "I was built to guard this door. My builder never came back.",
    text_color: "aqua",
    size: 1.58,
};

// The Guardian's voice: snow packing and breaking, its own hollow call, and the wind under it.
const CUE_WHITEOUT: Cue = &[
    cue::layer(0, "block.powder_snow.place", 0.7, 4.0),
    cue::layer(0, "entity.snow_golem.ambient", 0.55, 4.0),
    cue::layer(12, "item.goat_horn.sound.2", 0.5, 3.5),
    cue::layer(16, "entity.phantom.flap", 0.6, 2.5),
];
const CUE_VOLLEY: Cue = &[
    cue::layer(0, "entity.snow_golem.ambient", 0.6, 3.0),
    cue::layer(0, "entity.snowball.throw", 0.5, 3.0),
    cue::layer(8, "block.snow.place", 0.6, 2.0),
];
const CUE_LANCE: Cue = &[
    cue::layer(0, "block.glass.place", 0.5, 3.0),
    cue::layer(0, "entity.snow_golem.ambient", 0.5, 3.0),
    cue::layer(10, "block.powder_snow.place", 0.6, 2.0),
];
const CUE_ROLL: Cue = &[
    cue::layer(0, "entity.snowball.throw", 0.6, 4.0),
    cue::layer(0, "block.snow.break", 0.6, 3.0),
    cue::layer(8, "entity.generic.explode", 0.5, 2.0),
];
const CUE_SENTINELS: Cue = &[
    cue::layer(0, "entity.snow_golem.ambient", 0.8, 4.0),
    cue::layer(0, "block.snow.place", 0.7, 3.5),
    cue::layer(0, "block.glass.break", 0.6, 3.0),
    cue::layer(10, "entity.snow_golem.death", 0.5, 2.5),
];

/// Picker metadata (weights and pools for the shared passive brain); the moves live in the kit.
const ABILITIES: [Ability; 5] = [
    Ability {
        name: "whiteout",
        cue: CUE_WHITEOUT,
        pattern: Pattern::Cone(ConeSpec {
            damage: 5.0,
            radius: 7.0,
            half_angle: 38.0,
            windup: 28,
            lock: 10,
            kind: Kind::Soul,
            particle: P::Snowflake,
            blockable: false,
        }),
    },
    Ability {
        name: "snowball_volley",
        cue: CUE_VOLLEY,
        pattern: Pattern::Volley(VolleySpec {
            damage: 4.0,
            radius: 1.7,
            count: 8,
            interval: 5,
            speed: 1.3,
            kind: Kind::Physical,
            particle: P::Snowball,
            display: Some("minecraft:snowball"),
            display_scale: 1.0,
            glow: 0xffffff,
        }),
    },
    Ability {
        name: "ice_lance",
        cue: CUE_LANCE,
        pattern: Pattern::Line(LineSpec {
            damage: 8.0,
            length: 10.0,
            width: 1.0,
            windup: 26,
            lock: 8,
            kind: Kind::Physical,
            particle: P::Snowflake,
            display: Some("minecraft:packed_ice"),
            display_scale: 1.4,
            glow: 0xaaddff,
            dash: false,
            dash_speed: 0.0,
            crash_damage: 0.0,
            crash_radius: 1.0,
            blockable: false,
        }),
    },
    Ability {
        name: "powder_roll",
        cue: CUE_ROLL,
        pattern: Pattern::Roll(RollSpec {
            damage: 6.0,
            crash_damage: 8.0,
            radius: 3.0,
            length: 10.0,
            width: 1.2,
            windup: 22,
            lock: 8,
            speed: 0.6,
            kind: Kind::Physical,
            particle: P::Poof,
            display: "block:minecraft:snow_block",
            display_scale: 1.0,
            glow: 0xddeeff,
            blockable: true,
        }),
    },
    Ability {
        name: "snowbound_sentinels",
        cue: CUE_SENTINELS,
        pattern: Pattern::Construct(ConstructSpec {
            damage: 5.0,
            radius: 2.5,
            ring: 4.5,
            count: 3,
            windup: 30,
            lock: 10,
            kind: Kind::Physical,
            particle: P::Snowflake,
            display: "block:minecraft:snow_block",
            top: Some("block:minecraft:carved_pumpkin"),
            pieces: 2,
            stack: 1.05,
            display_scale: 0.95,
            glow: 0xddeeff,
        }),
    },
];

pub struct SnowKit;
static KIT: SnowKit = SnowKit;

impl Kit for SnowKit {
    fn count(&self) -> usize {
        5
    }

    fn config(&self) -> String {
        [
            whiteout::CONFIG,
            volley::CONFIG,
            lance::CONFIG,
            roll::CONFIG,
            sentinels::CONFIG,
        ]
        .join("\n")
    }

    fn start(&self, index: usize, cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Box<dyn Attack>> {
        match index {
            0 => Some(Box::new(whiteout::Whiteout::start(cx, rng, focus, enraged)?)),
            1 => Some(Box::new(volley::Volley::start(cx, rng, focus, enraged)?)),
            2 => Some(Box::new(lance::IceLance::start(cx, rng, focus, enraged)?)),
            3 => Some(Box::new(roll::PowderRoll::start(cx, rng, focus, enraged)?)),
            4 => Some(Box::new(sentinels::Sentinels::start(cx, rng, focus, enraged)?)),
            _ => None,
        }
    }

    fn presence(&self) -> Box<dyn Presence> {
        Box::new(presence::Snowman::default())
    }
}

pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    title: TITLE,
    advancement: ADVANCEMENT,
    phases: &[PHASE],
    reach: 38.0,
    first_cooldown: 70,
    marker: "just_another_bosses.snowbound_sentinel",
    rite: RiteDef {
        altar: &ALTAR,
        display: "minecraft:snowball",
        particle: P::Snowflake,
        sound: "minecraft:entity.snow_golem.ambient",
    },
    base_armor: 2.0,
    base_toughness: 0.0,
    melee_damage: 4.0,
    knockback: 0.3,
    health_scale: 100.0,
    armor_below: 0.5,
    armor_bonus: 4.0,
    toughness_bonus: 0.0,
    no_weathering: false,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 0.0,
    // No fire resistance: fire is its weakness (fire aspect swords, buckets of lava).
    effects: &[],
    defuse: false,
    abilities: &ABILITIES,
    half_pool: &[0, 1, 2],
    phase1_pool: &[],
    gear: &[],
    offhand: None,
    offhand_name: None,
    aura: None,
    spawn_sound: "minecraft:entity.snow_golem.ambient",
    enrage_sound: "minecraft:entity.snow_golem.ambient",
    enrage_particle: P::Snowflake,
    death: DeathFx {
        particle: P::Snowflake,
        burst: P::Poof,
        display: Some("minecraft:snowball"),
        pieces: 16,
        sound: "minecraft:entity.snow_golem.death",
        glow: 0xddeeff,
    },
    kit: Some(&KIT),
};
