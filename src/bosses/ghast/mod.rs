//! Wailing Ghast: the Ghast's boss version. It never stops crying: fire, tears, a scream that
//! rolls over the ground, and a grasp that lifts the fight into its reach.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use crate::common::mob::profile::*;

pub const KIND: &str = "minecraft:ghast";
pub const NAME: &str = "ghast";
const TITLE: &str = "Wailing Ghast";

const RITE_BLOCK: &str = "minecraft:nether_bricks";
const OFFERING: &str = "minecraft:ghast_tear";
const OFFERING_COUNT: u32 = 4;
const RITE: [[Option<&'static str>; 3]; 3] = crate::common::mob::profile::rite_grid(RITE_BLOCK);

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "ghast",
    title: "Wailing Ghast",
    description: "End the grief that haunts the Nether.",
    icon: "minecraft:ghast_tear",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Rite {
        grid: RITE,
        note: crate::common::mob::profile::RITE_NOTE,
        offering: Some((OFFERING, OFFERING_COUNT)),
    },
};

const PHASE: PhaseSpec = PhaseSpec {
    key: "phase_1",
    name: TITLE,
    bar_color: "white",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "My grief is quiet now, and I can finally rest.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "I have mourned the same loss since before the Rift was sealed.",
    text_color: "gray",
    size: 1.4,
};

const CUE_ORBIT: Cue = &[
    cue::layer(0, "entity.ghast.ambient", 0.5, 3.0),
    cue::layer(4, "entity.ghast.shoot", 0.6, 2.0),
    cue::layer(12, "entity.ghast.scream", 0.7, 1.5),
];
const CUE_TEARS: Cue = &[
    cue::layer(0, "entity.ghast.ambient", 0.5, 3.0),
    cue::layer(6, "entity.ghast.shoot", 0.6, 2.0),
    cue::layer(18, "block.glass.break", 0.7, 1.5),
];
const CUE_CAGE: Cue = &[
    cue::layer(0, "entity.ghast.scream", 0.5, 3.5),
    cue::layer(4, "block.soul_sand.break", 0.6, 2.0),
    cue::layer(14, "entity.ghast.hurt", 0.7, 1.5),
];
const CUE_WALL: Cue = &[
    cue::layer(0, "entity.ghast.scream", 0.6, 4.0),
    cue::layer(4, "entity.ghast.shoot", 0.7, 2.5),
    cue::layer(20, "entity.generic.explode", 0.8, 1.5),
];
const CUE_BARRAGE: Cue = &[
    cue::layer(0, "entity.ghast.shoot", 0.5, 3.0),
    cue::layer(0, "entity.ghast.ambient", 0.6, 2.0),
    cue::layer(8, "entity.ghast.shoot", 0.7, 1.5),
];

const ABILITIES: [Ability; 5] = [
    Ability {
        name: "tear_orbit",
        cue: CUE_ORBIT,
        pattern: Pattern::Orbit(crate::common::mob::profile::OrbitSpec {
            damage: 8.0,
            radius: 5.0,
            width: 1.1,
            height: 1.8,
            orbit_y: 2.0,
            blades: 4,
            windup: 30,
            lock: 10,
            spin_ticks: 40,
            kind: Kind::Soul,
            particle: P::Soul,
            display: Some("minecraft:ghast_tear"),
            display_scale: 1.5,
            glow: 0xffffff,
        }),
    },
    Ability {
        name: "tear_rain",
        cue: CUE_TEARS,
        pattern: Pattern::Mark(crate::common::mob::profile::MarkSpec {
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
        name: "soul_cage",
        cue: CUE_CAGE,
        pattern: Pattern::Cage(crate::common::mob::profile::CageSpec {
            damage: 7.0,
            radius: 8.0,
            inner: 3.0,
            width: 0.9,
            height: 3.5,
            pillars: 8,
            windup: 32,
            lock: 10,
            shrink_ticks: 36,
            kind: Kind::Soul,
            particle: P::Soul,
            display: Some("block:minecraft:nether_bricks"),
            display_scale: 0.5,
            glow: 0xaa55ff,
        }),
    },
    Ability {
        name: "soul_wall",
        cue: CUE_WALL,
        pattern: Pattern::Wall(crate::common::mob::profile::WallSpec {
            damage: 9.0,
            width: 3.0,
            length: 14.0,
            height: 3.5,
            columns: 6,
            windup: 30,
            lock: 10,
            travel_ticks: 26,
            kind: Kind::Soul,
            particle: P::Soul,
            display: Some("minecraft:fire_charge"),
            display_scale: 1.8,
            glow: 0xaa55ff,
        }),
    },
    Ability {
        name: "fireball_barrage",
        cue: CUE_BARRAGE,
        pattern: Pattern::Volley(crate::common::mob::profile::VolleySpec {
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
    rite: Some(RiteDef {
        block: RITE_BLOCK,
        offering: OFFERING,
        count: OFFERING_COUNT,
    }),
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
    half_pool: &[4, 1],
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
    showpiece: crate::common::mob::profile::Showpiece {

        display: "minecraft:ghast_tear",
        count: 3,
        radius: 2.8,
        height: 2.4,
        scale: 1.4,
        glow: 0xffffff,
        enrage_glow: 0xaa55ff,
        spin: 0.08,
    },
    kit: None,
};
