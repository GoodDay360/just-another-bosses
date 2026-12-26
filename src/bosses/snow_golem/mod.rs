//! The Snow Guardian: the Snow Golem's boss version, a two-phase boss. A small guardian that
//! still watches the door its builder left beneath the snow, changed by power from the Rift.
//!
//! Its fight is **Whiteout**: a blizzard blinds everyone near, snow drifts across the arena,
//! and it slips away in the white leaving two snowmen decoys and phantom throws, while its own
//! volleys announce themselves by sound and circle. Around it: Snowball Volley (a spread of
//! snowballs onto marks), Ice Lance (a cover-limited lane of ice spikes), Avalanche (a wide ring
//! of packed snow bursts out from its body) and, below half health, Snowbound Sentinels
//! (snowmen it builds on marked circles that burst). Phase 1 (The Snow Guardian) uses Snowball
//! Volley and Ice Lance; when the Rift opens, The Ever-Winter Warden adds Whiteout and
//! Avalanche, and Snowbound Sentinels join below half health.
mod aim;
mod avalanche;
mod lance;
mod presence;
mod sentinels;
mod volley;
mod whiteout;
mod rite;
mod rise;

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::altar::{Altar, Trigger};
use crate::common::boss::{Attack, Ctx};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::kit::{Kit, Presence};
use crate::common::phases::PhaseSpec;
use crate::common::rng::Rng;

use crate::common::passive::profile::{
    Ability, ConeSpec, ConstructSpec, DeathFx, LineSpec, NovaSpec, P, Pattern, Profile, RiteDef,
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

const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: TITLE,
        bar_color: "white",
        health_percent: 35.0,
        delay_seconds: None,
        death_line: "The snow... will not let me rest yet.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "I was built to guard this door. My builder never came back.",
        text_color: "aqua",
        size: 1.58,
    },
    PhaseSpec {
        key: "phase_2",
        name: "The Ever-Winter Warden",
        bar_color: "blue",
        health_percent: 65.0,
        delay_seconds: Some(7.0),
        death_line: "I have guarded this door long enough. Now I can rest.",
        rise_title: "The Rift Opens",
        rise_subtitle: "The Ever-Winter Warden",
        rise_line: "The Rift opens beneath the snow. My watch will not end while the cold remains.",
        text_color: "aqua",
        size: 1.58,
    },
];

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
const CUE_AVALANCHE: Cue = &[
    cue::layer(0, "block.snow.break", 0.65, 4.5),
    cue::layer(0, "block.powder_snow.place", 0.65, 3.5),
    cue::layer(8, "item.goat_horn.sound.6", 0.5, 4.0),
    cue::layer(12, "entity.generic.explode", 0.6, 3.0),
];
const CUE_SENTINELS: Cue = &[
    cue::layer(0, "entity.snow_golem.ambient", 0.8, 4.0),
    cue::layer(0, "block.snow.place", 0.7, 3.5),
    cue::layer(0, "block.glass.break", 0.6, 3.0),
    cue::layer(10, "entity.snow_golem.death", 0.5, 2.5),
];

/// Picker metadata (weights and pools for the shared passive brain); the moves live in the kit.
/// The indices are the kit's: 0 Whiteout, 1 Snowball Volley, 2 Ice Lance, 3 Avalanche,
/// 4 Snowbound Sentinels.
const ABILITIES: [Ability; 5] = [
    Ability {
        name: "whiteout",
        cue: CUE_WHITEOUT,
        pattern: Pattern::Cone(ConeSpec {
            damage: 9.5,
            radius: 7.0,
            half_angle: 38.0,
            windup: 14,
            lock: 8,
            kind: Kind::Physical,
            particle: P::Snowflake,
            blockable: false,
        }),
    },
    Ability {
        name: "snowball_volley",
        cue: CUE_VOLLEY,
        pattern: Pattern::Volley(VolleySpec {
            damage: 7.5,
            radius: 2.1,
            count: 6,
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
            damage: 12.5,
            length: 15.0,
            width: 1.0,
            windup: 18,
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
        name: "avalanche",
        cue: CUE_AVALANCHE,
        pattern: Pattern::Nova(NovaSpec {
            damage: 13.0,
            radius: 7.8,
            windup: 38,
            warn: 8,
            pulses: 1,
            pulse_every: 0,
            kind: Kind::Physical,
            particle: P::Snowflake,
            display: Some("block:minecraft:snow_block"),
            display_scale: 1.2,
            glow: 0xddeeff,
        }),
    },
    Ability {
        name: "snowbound_sentinels",
        cue: CUE_SENTINELS,
        pattern: Pattern::Construct(ConstructSpec {
            damage: 9.5,
            radius: 3.1,
            ring: 5.0,
            count: 3,
            windup: 20,
            lock: 8,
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
    fn prelude(&self) -> Option<Box<dyn crate::common::phases::Prelude>> {
        Some(Box::new(rise::EverWinterWarden::new()))
    }

    fn rite(&self, at: [f64; 3]) -> Option<Box<dyn crate::common::kit::RiteShow>> {
        Some(rite::ever_winter(at))
    }

    fn count(&self) -> usize {
        5
    }

    fn config(&self) -> String {
        [
            whiteout::CONFIG,
            volley::CONFIG,
            lance::CONFIG,
            avalanche::CONFIG,
            sentinels::CONFIG,
        ]
        .join("\n")
    }

    fn start(&self, index: usize, cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Box<dyn Attack>> {
        match index {
            0 => Some(Box::new(whiteout::Whiteout::start(cx, rng, focus, enraged)?)),
            1 => Some(Box::new(volley::Volley::start(cx, rng, focus, enraged)?)),
            2 => Some(Box::new(lance::IceLance::start(cx, rng, focus, enraged)?)),
            3 => Some(Box::new(avalanche::Avalanche::start(cx, rng, enraged)?)),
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
    phases: &PHASES,
    reach: 38.0,
    first_cooldown: 50,
    marker: "just_another_bosses.snowbound_sentinel",
    rite: RiteDef {
        altar: &ALTAR,
        display: "minecraft:snowball",
        particle: P::Snowflake,
        sound: "minecraft:entity.snow_golem.ambient",
    },
    base_armor: 3.0,
    base_toughness: 2.0,
    melee_damage: 8.5,
    knockback: 0.3,
    health_scale: 100.0,
    armor_below: 0.5,
    armor_bonus: 5.0,
    toughness_bonus: 2.0,
    no_weathering: false,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 0.0,
    // No fire resistance: fire is its weakness (fire aspect swords, buckets of lava).
    effects: &[],
    defuse: false,
    abilities: &ABILITIES,
    // Phase 1 (The Snow Guardian): Snowball Volley, Ice Lance. The Ever-Winter Warden adds
    // Whiteout and Avalanche above half; Snowbound Sentinels join below half health.
    half_pool: &[0, 1, 2, 3],
    phase1_pool: &[1, 2],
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
