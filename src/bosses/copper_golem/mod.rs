//! The Copper Timekeeper: the Copper Golem's boss version. A small body that still keeps the
//! hours of a city long gone, held together by power from the Rift. It pulls with the magnet of
//! its core, strikes with copper and lightning, and turns its own body into a clock.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use crate::common::passive::profile::{
    Ability, Aura, ClockSpec, ConstructSpec, DeathFx, NovaSpec, P, Pattern, Profile, PullSpec,
    RiteDef, SweepSpec,
};

pub const KIND: &str = "minecraft:copper_golem";
pub const NAME: &str = "copper_golem";
const TITLE: &str = "The Copper Timekeeper";

const CUT_COPPER: &str = "minecraft:cut_copper";
const LIGHTNING_ROD: &str = "minecraft:lightning_rod";

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "copper_golem",
    title: TITLE,
    description: "Stop the clock that will not end",
    icon: "minecraft:lightning_rod",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Rite {
        grid: [
            [Some(CUT_COPPER); 3],
            [Some(CUT_COPPER), None, Some(CUT_COPPER)],
            [Some(CUT_COPPER); 3],
        ],
        note: &["Lay it flat on the ground", "Drop 1 lightning rod in the middle"],
        offering: Some((LIGHTNING_ROD, 1)),
    },
};

const PHASE: PhaseSpec = PhaseSpec {
    key: "phase_1",
    name: TITLE,
    bar_color: "yellow",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "The last hour has struck. I can stop counting now.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "The city that built me is gone. I still keep its hours.",
    text_color: "gold",
    size: 1.35,
};

const CUE_ARC: Cue = &[
    cue::layer(0, "block.copper_bulb.turn_on", 0.7, 4.0),
    cue::layer(0, "entity.lightning_bolt.impact", 0.6, 3.0),
    cue::layer(10, "block.copper_grate.break", 0.5, 2.5),
];
const CUE_PULL: Cue = &[
    cue::layer(0, "block.beacon.activate", 0.4, 3.0),
    cue::layer(0, "entity.warden.sonic_charge", 0.6, 3.0),
    cue::layer(12, "block.copper_bulb.turn_off", 0.5, 2.0),
];
const CUE_HAND: Cue = &[
    cue::layer(0, "block.copper_bulb.turn_on", 0.6, 4.0),
    cue::layer(0, "entity.breeze.charge", 0.5, 3.0),
    cue::layer(12, "block.bell.use", 0.5, 2.0),
];
const CUE_STRIKES: Cue = &[
    cue::layer(0, "block.bell.use", 0.7, 4.0),
    cue::layer(0, "block.copper_bulb.turn_on", 0.6, 4.0),
    cue::layer(6, "entity.lightning_bolt.impact", 0.5, 3.0),
    cue::layer(12, "block.bell.resonate", 0.6, 3.0),
];
const CUE_RODS: Cue = &[
    cue::layer(0, "entity.lightning_bolt.thunder", 0.5, 4.0),
    cue::layer(4, "block.copper_bulb.turn_on", 0.6, 3.0),
    cue::layer(10, "entity.lightning_bolt.impact", 0.6, 3.0),
];

const ABILITIES: [Ability; 5] = [
    Ability {
        name: "arc_discharge",
        cue: CUE_ARC,
        pattern: Pattern::Nova(NovaSpec {
            damage: 7.0,
            radius: 5.0,
            windup: 26,
            warn: 8,
            pulses: 2,
            pulse_every: 14,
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
            radius: 8.0,
            windup: 22,
            strength: 1.1,
            upward: 0.4,
            damage: 3.0,
            kind: Kind::Soul,
            particle: P::Electric,
            toward: true,
        }),
    },
    Ability {
        name: "hour_hand",
        cue: CUE_HAND,
        pattern: Pattern::Sweep(SweepSpec {
            damage: 8.0,
            radius: 7.0,
            width: 0.7,
            windup: 28,
            lock: 8,
            sweep: 34,
            arc: 180.0,
            kind: Kind::Physical,
            particle: P::Electric,
            blockable: true,
        }),
    },
    Ability {
        name: "twelve_strokes",
        cue: CUE_STRIKES,
        pattern: Pattern::Clock(ClockSpec {
            damage: 6.0,
            radius: 2.4,
            count: 4,
            windup: 24,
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
        name: "lightning_rods",
        cue: CUE_RODS,
        pattern: Pattern::Construct(ConstructSpec {
            damage: 6.0,
            radius: 2.4,
            ring: 4.6,
            count: 3,
            windup: 26,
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
];

pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    title: TITLE,
    advancement: ADVANCEMENT,
    phases: &[PHASE],
    reach: 38.0,
    first_cooldown: 70,
    marker: "just_another_bosses.the_hourkeeper",
    rite: RiteDef {
        grid: [
            [Some(CUT_COPPER); 3],
            [Some(CUT_COPPER), None, Some(CUT_COPPER)],
            [Some(CUT_COPPER); 3],
        ],
        offering: LIGHTNING_ROD,
        count: 1,
        note: &["Lay it flat on the ground", "Drop 1 lightning rod in the middle"],
        display: "minecraft:copper_ingot",
        particle: P::Electric,
        sound: "minecraft:block.copper_bulb.turn_on",
    },
    base_armor: 6.0,
    base_toughness: 3.0,
    melee_damage: 6.0,
    knockback: 0.5,
    health_scale: 35.0,
    armor_below: 0.5,
    armor_bonus: 6.0,
    toughness_bonus: 3.0,
    no_weathering: true,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 0.0,
    effects: &[],
    defuse: false,
    abilities: &ABILITIES,
    half_pool: &[0, 1],
    phase1_pool: &[],
    gear: &[],
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::Electric,
        radius: 1.2,
        height: 0.8,
        every: 4,
    }),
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
};
