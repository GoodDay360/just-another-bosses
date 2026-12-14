//! The Weeping Sky: the Ghast's boss version. It never stops crying: fire, tears, a scream that
//! rolls over the ground, and a grasp that lifts the fight into its reach.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use super::profile::{
    Ability, Aura, DeathFx, MarkSpec, NovaSpec, P, Pattern, Profile, PullSpec, RiteDef,
    VolleySpec, WaveSpec,
};

pub const KIND: &str = "minecraft:ghast";
pub const NAME: &str = "ghast";
const TITLE: &str = "The Weeping Sky";

const RITE_BLOCK: &str = "minecraft:nether_bricks";
const OFFERING: &str = "minecraft:ghast_tear";
const OFFERING_COUNT: u32 = 4;
const RITE: [[Option<&'static str>; 3]; 3] = super::profile::rite_grid(RITE_BLOCK);

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "ghast",
    title: "The Weeping Sky",
    description: "Bring down the grief that haunts the Nether",
    icon: "minecraft:ghast_tear",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Rite {
        grid: RITE,
        note: super::profile::RITE_NOTE,
        offering: Some((OFFERING, OFFERING_COUNT)),
    },
};

const PHASE: PhaseSpec = PhaseSpec {
    key: "phase_1",
    name: TITLE,
    bar_color: "white",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "Let the tears fall where they may.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "No one came.",
    text_color: "gray",
    size: 1.4,
};

const CUE_BARRAGE: Cue = &[
    cue::layer(0, "entity.ghast.shoot", 0.5, 3.0),
    cue::layer(0, "entity.ghast.ambient", 0.6, 2.0),
    cue::layer(8, "entity.ghast.shoot", 0.7, 1.5),
];

const CUE_SCREAM: Cue = &[
    cue::layer(0, "entity.ghast.scream", 0.5, 4.0),
    cue::layer(2, "entity.warden.sonic_boom", 0.6, 2.0),
    cue::layer(18, "entity.ghast.hurt", 0.7, 1.5),
];

const CUE_TEARS: Cue = &[
    cue::layer(0, "entity.ghast.ambient", 0.5, 3.0),
    cue::layer(6, "entity.ghast.shoot", 0.6, 2.0),
    cue::layer(18, "block.glass.break", 0.7, 1.5),
];

const CUE_GRASP: Cue = &[
    cue::layer(0, "entity.ghast.scream", 0.4, 3.0),
    cue::layer(10, "block.soul_sand.break", 0.6, 2.0),
    cue::layer(20, "entity.ghast.ambient", 0.7, 1.5),
];

const CUE_STORM: Cue = &[
    cue::layer(0, "entity.ghast.scream", 0.6, 4.0),
    cue::layer(4, "entity.ghast.shoot", 0.7, 2.5),
    cue::layer(20, "entity.generic.explode", 0.8, 1.5),
];

const ABILITIES: [Ability; 5] = [
    Ability {
        name: "fireball_barrage",
        cue: CUE_BARRAGE,
        pattern: Pattern::Volley(VolleySpec {
            damage: 9.0,
            radius: 3.5,
            count: 4,
            interval: 10,
            speed: 0.8,
            kind: Kind::Soul,
            particle: P::Flame,
            display: Some("minecraft:fire_charge"),
            display_scale: 2.0,
            glow: 0xff8800,
            blockable: false,
        }),
    },
    Ability {
        name: "soul_scream",
        cue: CUE_SCREAM,
        pattern: Pattern::Wave(WaveSpec {
            damage: 8.0,
            radius: 12.0,
            speed: 0.8,
            band: 0.8,
            height: 2.0,
            charge: 30,
            lock: 10,
            kind: Kind::Soul,
            particle: P::Soul,
            inner_particle: P::Sonic,
        }),
    },
    Ability {
        name: "tear_rain",
        cue: CUE_TEARS,
        pattern: Pattern::Mark(MarkSpec {
            damage: 8.0,
            radius: 3.0,
            count: 4,
            aim: 26,
            lock: 8,
            fall: 26,
            height: 40.0,
            spacing: 12,
            kind: Kind::Soul,
            particle: P::Soul,
            display: Some("minecraft:ghast_tear"),
            display_scale: 1.6,
            glow: 0xffffff,
        }),
    },
    Ability {
        name: "grasp",
        cue: CUE_GRASP,
        pattern: Pattern::Pull(PullSpec {
            radius: 10.0,
            windup: 26,
            strength: 0.7,
            upward: 1.2,
            damage: 3.0,
            kind: Kind::Soul,
            particle: P::Soul,
            toward: true,
        }),
    },
    Ability {
        name: "nether_storm",
        cue: CUE_STORM,
        pattern: Pattern::Nova(NovaSpec {
            damage: 12.0,
            radius: 8.0,
            windup: 34,
            warn: 10,
            pulses: 2,
            pulse_every: 20,
            kind: Kind::Soul,
            particle: P::Flame,
            display: Some("minecraft:fire_charge"),
            display_scale: 2.5,
            glow: 0xff5500,
        }),
    },
];

pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    title: TITLE,
    advancement: ADVANCEMENT,
    phases: &[PHASE],
    reach: 48.0,
    first_cooldown: 65,
    spawn_chance: 0.05,
    natural_only: true,
    marker: "just_another_bosses.weeping_sky",
    rite: RiteDef {
        block: RITE_BLOCK,
        offering: OFFERING,
        count: OFFERING_COUNT,
    },
    base_armor: 0.0,
    base_toughness: 0.0,
    melee_damage: 0.0,
    knockback: 0.0,
    health_scale: 50.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 0.0,
    effects: &["minecraft:fire_resistance"],
    defuse: false,
    abilities: &ABILITIES,
    half_pool: &[0, 1],
    phase1_pool: &[],
    gear: &[],
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::Soul,
        radius: 1.5,
        height: 2.0,
        every: 5,
    }),
    spawn_sound: "minecraft:entity.ghast.ambient",
    enrage_sound: "minecraft:entity.ghast.scream",
    enrage_particle: P::Soul,
    death: DeathFx {
        particle: P::Soul,
        burst: P::LargeSmoke,
        display: Some("minecraft:ghast_tear"),
        pieces: 18,
        sound: "minecraft:entity.ghast.death",
        glow: 0xffffff,
    },
};
