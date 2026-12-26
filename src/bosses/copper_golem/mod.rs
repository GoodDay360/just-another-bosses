//! The Copper Timekeeper: the Copper Golem's boss version, a two-phase boss. A small body that
//! still keeps the hours of a city long gone, held together by power from the Rift.
//!
//! Its fight is **Clockwork Storm**: the fight runs on a bell's beat; every beat lightning
//! strikes at a marked ring on each fighter's spot half a beat ahead, so move off the beat.
//! **Rod Grid** plants copper lightning rods that conduct the storm: every standing rod carries
//! its own lightning mark each beat (break the rods to pull the grid's teeth). **Bell Toll**
//! rings three rings of force out from its body and hastens the next beats; **Arc Discharge**
//! lashes a ring around itself twice; **Magnet Pull** drags everything in its ring toward it;
//! and below half health **Hour Hand** swings a clock hand across a half-disc of clock face.
//! Phase 1 (The Copper Timekeeper) uses Bell Toll and Rod Grid; when the Rift opens, The Final
//! Hour adds Arc Discharge and Magnet Pull, and Hour Hand joins below half health.
mod aim;
mod arc_discharge;
mod bell_toll;
mod hour_hand;
mod magnet_pull;
mod presence;
mod rod_grid;
mod storm;
mod rite;
mod rise;

use crate::common::altar::{Altar, Trigger};
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::boss::{Attack, Ctx};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::kit::{Kit, Presence};
use crate::common::phases::PhaseSpec;
use crate::common::rng::Rng;

use crate::common::passive::profile::{
    Ability, ClockSpec, ConstructSpec, DeathFx, NovaSpec, P, Pattern, Profile, PullSpec,
    RiteDef, SweepSpec,
};

pub const KIND: &str = "minecraft:copper_golem";
pub const NAME: &str = "copper_golem";
const TITLE: &str = "The Copper Timekeeper";

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["GCG", "C@C", "GCG"],
    key: &[('G', "minecraft:waxed_copper_grate"), ('C', "minecraft:waxed_cut_copper")],
    trigger: Trigger::Keystone("minecraft:bell"),
};

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "copper_golem",
    title: TITLE,
    description: "Stop the clock that will not end",
    icon: "minecraft:lightning_rod",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Altar(&ALTAR),
};

const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: TITLE,
        bar_color: "yellow",
        health_percent: 35.0,
        delay_seconds: None,
        death_line: "The hour is not finished. Listen — the bell rings again.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "The city that built me is gone. I still keep its hours.",
        text_color: "gold",
        size: 2.6,
    },
    PhaseSpec {
        key: "phase_2",
        name: "The Final Hour",
        bar_color: "white",
        health_percent: 65.0,
        delay_seconds: Some(7.0),
        death_line: "The last hour has struck. I can stop counting now.",
        rise_title: "The Rift Opens",
        rise_subtitle: "The Final Hour",
        rise_line: "The Rift opens between the hours. This is the last bell the city will ever hear.",
        text_color: "gold",
        size: 2.6,
    },
];

const CUE_BELL: Cue = &[
    cue::layer(0, "block.bell.use", 0.55, 4.0),
    cue::layer(0, "block.copper_bulb.turn_on", 0.6, 3.5),
    cue::layer(6, "block.bell.resonate", 0.6, 3.5),
    cue::layer(12, "item.goat_horn.sound.1", 0.55, 3.5),
];
const CUE_RODS: Cue = &[
    cue::layer(0, "block.copper_bulb.turn_on", 0.6, 4.0),
    cue::layer(0, "entity.lightning_bolt.thunder", 0.6, 3.5),
    cue::layer(3, "block.copper_grate.place", 0.65, 3.0),
    cue::layer(12, "item.goat_horn.sound.4", 0.55, 3.5),
];
const CUE_ARC: Cue = &[
    cue::layer(0, "block.copper_bulb.turn_on", 0.5, 4.0),
    cue::layer(0, "entity.lightning_bolt.impact", 0.7, 3.5),
    cue::layer(3, "block.copper_grate.break", 0.6, 3.0),
    cue::layer(10, "item.goat_horn.sound.3", 0.55, 3.5),
];
const CUE_PULL: Cue = &[
    cue::layer(0, "block.beacon.activate", 0.45, 4.0),
    cue::layer(0, "entity.warden.sonic_charge", 0.65, 3.5),
    cue::layer(4, "block.copper_bulb.turn_on", 0.6, 3.0),
    cue::layer(12, "item.goat_horn.sound.0", 0.55, 3.5),
];
const CUE_HAND: Cue = &[
    cue::layer(0, "block.bell.resonate", 0.6, 4.0),
    cue::layer(0, "block.copper_bulb.turn_on", 0.6, 3.5),
    cue::layer(3, "block.copper_grate.place", 0.65, 3.0),
    cue::layer(12, "item.goat_horn.sound.5", 0.55, 3.5),
];

/// Picker metadata (weights and pools for the shared passive brain); the moves live in the kit.
/// The indices are the kit's: 0 Bell Toll, 1 Rod Grid, 2 Arc Discharge, 3 Magnet Pull,
/// 4 Hour Hand.
const ABILITIES: [Ability; 5] = [
    Ability {
        name: "bell_toll",
        cue: CUE_BELL,
        pattern: Pattern::Clock(ClockSpec {
            damage: 12.5,
            radius: 7.8,
            count: 3,
            windup: 18,
            lock: 8,
            interval: 10,
            kind: Kind::Physical,
            particle: P::Electric,
            display: "block:minecraft:copper_block",
            display_scale: 0.5,
            glow: 0xffaa55,
        }),
    },
    Ability {
        name: "rod_grid",
        cue: CUE_RODS,
        pattern: Pattern::Construct(ConstructSpec {
            damage: 8.5,
            radius: 2.0,
            ring: 4.4,
            count: 4,
            windup: 18,
            lock: 8,
            kind: Kind::Soul,
            particle: P::Electric,
            display: "minecraft:lightning_rod",
            top: None,
            pieces: 1,
            stack: 0.0,
            display_scale: 1.8,
            glow: 0xffaa55,
        }),
    },
    Ability {
        name: "arc_discharge",
        cue: CUE_ARC,
        pattern: Pattern::Nova(NovaSpec {
            damage: 10.5,
            radius: 6.2,
            windup: 16,
            warn: 8,
            pulses: 2,
            pulse_every: 12,
            kind: Kind::Soul,
            particle: P::Electric,
            display: Some("minecraft:lightning_rod"),
            display_scale: 1.4,
            glow: 0xffdd55,
        }),
    },
    Ability {
        name: "magnet_pull",
        cue: CUE_PULL,
        pattern: Pattern::Pull(PullSpec {
            radius: 9.5,
            windup: 18,
            strength: 0.32,
            upward: 0.4,
            damage: 0.0,
            kind: Kind::Soul,
            particle: P::Electric,
            toward: true,
        }),
    },
    Ability {
        name: "hour_hand",
        cue: CUE_HAND,
        pattern: Pattern::Sweep(SweepSpec {
            damage: 12.5,
            radius: 8.0,
            width: 0.9,
            windup: 18,
            lock: 8,
            sweep: 23,
            arc: 180.0,
            kind: Kind::Physical,
            particle: P::Electric,
            blockable: true,
        }),
    },
];

pub struct CopperKit;
static KIT: CopperKit = CopperKit;

impl Kit for CopperKit {
    fn prelude(&self) -> Option<Box<dyn crate::common::phases::Prelude>> {
        Some(Box::new(rise::FinalHour::new()))
    }

    fn rite(&self, at: [f64; 3]) -> Option<Box<dyn crate::common::kit::RiteShow>> {
        Some(rite::clock_wakes(at))
    }

    fn count(&self) -> usize {
        5
    }

    fn config(&self) -> String {
        let mut text = String::from(
            "\n[storm]\n\
             # Clockwork Storm: every beat the bell tolls and lightning strikes marks placed half\n\
             # a beat ahead on each fighter and on every standing rod.\n\
             beat_seconds = 1.75\n\
             beat_radius = 2.75\n\
             beat_damage = 8.5\n\
             # Seconds a planted rod stands, and the radius of the lightning it conducts.\n\
             rod_seconds = 10.0\n\
             rod_radius = 2.95\n",
        );
        text.push_str(bell_toll::CONFIG);
        text.push_str(rod_grid::CONFIG);
        text.push_str(arc_discharge::CONFIG);
        text.push_str(magnet_pull::CONFIG);
        text.push_str(hour_hand::CONFIG);
        text
    }

    fn start(&self, index: usize, cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Box<dyn Attack>> {
        match index {
            0 => Some(Box::new(bell_toll::BellToll::start(cx, rng)?)),
            1 => Some(Box::new(rod_grid::RodGrid::start(cx, rng, focus)?)),
            2 => Some(Box::new(arc_discharge::ArcDischarge::start(cx, rng, enraged)?)),
            3 => Some(Box::new(magnet_pull::MagnetPull::start(cx, rng)?)),
            4 => Some(Box::new(hour_hand::HourHand::start(cx, rng, focus)?)),
            _ => None,
        }
    }

    fn presence(&self) -> Box<dyn Presence> {
        Box::new(presence::Clock::default())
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
    marker: "just_another_bosses.the_hourkeeper",
    rite: RiteDef {
        altar: &ALTAR,
        display: "minecraft:copper_ingot",
        particle: P::Electric,
        sound: "minecraft:block.copper_bulb.turn_on",
    },
    base_armor: 7.0,
    base_toughness: 4.0,
    melee_damage: 9.5,
    knockback: 0.5,
    health_scale: 35.0,
    armor_below: 0.5,
    armor_bonus: 7.0,
    toughness_bonus: 4.0,
    no_weathering: true,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 0.0,
    effects: &[],
    defuse: false,
    abilities: &ABILITIES,
    // Phase 1 (The Copper Timekeeper): Bell Toll, Rod Grid. The Final Hour adds Arc Discharge
    // and Magnet Pull above half; Hour Hand joins below half health.
    half_pool: &[0, 1, 2, 3],
    phase1_pool: &[0, 1],
    gear: &[],
    offhand: None,
    offhand_name: None,
    aura: None,
    spawn_sound: "minecraft:block.copper_bulb.turn_on",
    enrage_sound: "minecraft:entity.lightning_bolt.thunder",
    enrage_particle: P::Electric,
    death: DeathFx {
        particle: P::CopperFire,
        burst: P::Explosion,
        display: Some("minecraft:copper_ingot"),
        pieces: 18,
        sound: "minecraft:block.copper_bulb.break",
        glow: 0xffaa55,
    },
    kit: Some(&KIT),
};
