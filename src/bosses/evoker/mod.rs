//! Rift Evoker: the Evoker's boss version, a two-phase mini-boss.
//!
//! Phase 1 is the voice of the rite, with fangs and its vanilla casting. At 25% the totem in its
//! offhand burns out; the icon pieces pull together and the full rite rises: fang lines, a fang
//! cage, vexes, rift bolts, a wololo pulse and a storm of fangs.
use mod_api::EquipmentSlot;

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use crate::common::mob::profile::*;

pub const KIND: &str = "minecraft:evoker";
pub const NAME: &str = "evoker";
const TITLE: &str = "Rift Evoker";

const RITE_BLOCK: &str = "minecraft:dark_oak_log";
const OFFERING: &str = "minecraft:emerald";
const OFFERING_COUNT: u32 = 8;
const RITE: [[Option<&'static str>; 3]; 3] = crate::common::mob::profile::rite_grid(RITE_BLOCK);

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "evoker",
    title: "Rift Evoker",
    description: "Silence the voice that speaks for the Rift.",
    icon: "minecraft:totem_of_undying",
    head: None,
    tier: Tier::MiniBoss,
    encounter: Encounter::Rite {
        grid: RITE,
        note: crate::common::mob::profile::RITE_NOTE,
        offering: Some((OFFERING, OFFERING_COUNT)),
    },
};

const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: TITLE,
        bar_color: "gray",
        health_percent: 25.0,
        delay_seconds: None,
        death_line: "The word goes on|You have silenced me, but the word still speaks through my totem.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "I spoke a word the Rift answered, and I have not stopped.",
        text_color: "dark_purple",
        size: 1.9,
    },
    PhaseSpec {
        key: "phase_2",
        name: TITLE,
        bar_color: "purple",
        health_percent: 75.0,
        delay_seconds: Some(5.0),
        death_line: "The rite is over, and the silence is mine at last.",
        rise_title: "The Rite Continues",
        rise_subtitle: "The totem holds the word",
        rise_line: "The Rift is still listening, and I will finish what I began.",
        text_color: "dark_red",
        size: 2.0,
    },
];

const CUE_CHAIN: Cue = &[
    cue::layer(0, "entity.evoker.prepare_attack", 0.5, 3.0),
    cue::layer(0, "entity.evoker.cast_spell", 0.6, 2.0),
    cue::layer(10, "entity.evoker_fangs.attack", 0.7, 1.5),
];
const CUE_PILLARS: Cue = &[
    cue::layer(0, "entity.evoker.prepare_summon", 0.5, 2.5),
    cue::layer(4, "entity.evoker.cast_spell", 0.6, 2.0),
    cue::layer(14, "entity.evoker_fangs.attack", 0.8, 1.5),
];
const CUE_ORBIT: Cue = &[
    cue::layer(0, "entity.evoker.prepare_wololo", 0.5, 3.5),
    cue::layer(4, "entity.vex.ambient", 0.5, 2.0),
    cue::layer(12, "entity.evoker_fangs.attack", 0.6, 1.5),
];
const CUE_VEXES: Cue = &[
    cue::layer(0, "entity.evoker.prepare_summon", 0.6, 3.0),
    cue::layer(4, "entity.vex.ambient", 0.5, 2.0),
    cue::layer(14, "entity.vex.charge", 0.7, 1.5),
];
const CUE_BOLT: Cue = &[
    cue::layer(0, "entity.evoker.cast_spell", 0.5, 3.0),
    cue::layer(2, "entity.illusioner.cast_spell", 0.6, 2.0),
    cue::layer(10, "entity.ender_eye.launch", 0.7, 1.5),
];
const CUE_SWEEP: Cue = &[
    cue::layer(0, "entity.evoker.prepare_wololo", 0.5, 4.0),
    cue::layer(4, "entity.evoker.cast_spell", 0.6, 2.5),
    cue::layer(18, "entity.warden.sonic_boom", 0.8, 1.5),
];

const ABILITIES: [Ability; 6] = [
    Ability {
        name: "fang_cascade",
        cue: CUE_CHAIN,
        pattern: Pattern::Chain(crate::common::mob::profile::ChainSpec {
            damage: 9.0,
            radius: 2.0,
            count: 4,
            step_ticks: 6,
            warn: 4,
            kind: Kind::Physical,
            particle: P::Soul,
            display: Some("minecraft:bone"),
            display_scale: 1.6,
            glow: 0xdddddd,
        }),
    },
    Ability {
        name: "fang_pillars",
        cue: CUE_PILLARS,
        pattern: Pattern::Pillar(crate::common::mob::profile::PillarSpec {
            damage: 10.0,
            radius: 2.6,
            rise: 2.5,
            height: 3.0,
            count: 3,
            aim: 22,
            lock: 8,
            rise_ticks: 14,
            spacing: 12,
            kind: Kind::Physical,
            particle: P::Soul,
            display: Some("minecraft:bone"),
            display_scale: 1.8,
            glow: 0xdddddd,
        }),
    },
    Ability {
        name: "totem_orbit",
        cue: CUE_ORBIT,
        pattern: Pattern::Orbit(crate::common::mob::profile::OrbitSpec {
            damage: 8.0,
            radius: 4.5,
            width: 1.0,
            height: 1.6,
            orbit_y: 1.6,
            blades: 1,
            windup: 26,
            lock: 8,
            spin_ticks: 34,
            kind: Kind::Soul,
            particle: P::SoulFire,
            display: Some("minecraft:totem_of_undying"),
            display_scale: 1.5,
            glow: 0x55ff88,
        }),
    },
    Ability {
        name: "vex_swarm",
        cue: CUE_VEXES,
        pattern: Pattern::Summon(crate::common::mob::profile::SummonSpec {
            kind: "minecraft:vex",
            count: 3,
            lifetime: 240,
            ring: 2.5,
        }),
    },
    Ability {
        name: "rift_bolt",
        cue: CUE_BOLT,
        pattern: Pattern::Volley(crate::common::mob::profile::VolleySpec {
            damage: 9.0,
            radius: 2.5,
            count: 3,
            interval: 8,
            speed: 1.2,
            kind: Kind::Soul,
            particle: P::SoulFire,
            display: Some("minecraft:ender_eye"),
            display_scale: 1.2,
            glow: 0xaa55ff,
            blockable: false,
        }),
    },
    Ability {
        name: "wololo_sweep",
        cue: CUE_SWEEP,
        pattern: Pattern::Sweep(crate::common::mob::profile::SweepSpec {
            damage: 8.0,
            length: 10.0,
            width: 1.5,
            arc_degrees: 180.0,
            height: 2.0,
            windup: 26,
            lock: 8,
            sweep_ticks: 32,
            kind: Kind::Soul,
            particle: P::SoulFire,
            display: Some("minecraft:emerald"),
            display_scale: 1.4,
            glow: 0x55ff88,
        }),
    },
];

const GEAR: [GearPiece; 2] = [
    GearPiece {
        slot: EquipmentSlot::MainHand,
        item: "minecraft:blaze_rod",
        name: "Riftwood Staff",
        lore: &["The words are older than the wood."],
        enchants: &[("minecraft:unbreaking", 3)],
        color: None,
    },
    GearPiece {
        slot: EquipmentSlot::OffHand,
        item: "minecraft:totem_of_undying",
        name: "The Rite's Promise",
        lore: &["It has one word left."],
        enchants: &[],
        color: None,
    },
];

pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    title: TITLE,
    advancement: ADVANCEMENT,
    phases: &PHASES,
    reach: 40.0,
    first_cooldown: 55,
    spawn_chance: 0.4,
    natural_only: false,
    marker: "just_another_bosses.rite_unspoken",
    rite: Some(RiteDef {
        block: RITE_BLOCK,
        offering: OFFERING,
        count: OFFERING_COUNT,
    }),
    base_armor: 8.0,
    base_toughness: 4.0,
    melee_damage: 4.0,
    knockback: 0.5,
    health_scale: 40.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 3.0,
    effects: &[],
    defuse: false,
    abilities: &ABILITIES,
    half_pool: &[0, 2],
    phase1_pool: &[0],
    gear: &GEAR,
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::SoulFire,
        radius: 1.0,
        height: 1.0,
        every: 5,
    }),
    spawn_sound: "minecraft:entity.evoker.ambient",
    enrage_sound: "minecraft:entity.evoker.prepare_wololo",
    enrage_particle: P::SoulFire,
    death: DeathFx {
        particle: P::SoulFire,
        burst: P::Soul,
        display: Some("minecraft:totem_of_undying"),
        pieces: 18,
        sound: "minecraft:entity.evoker.death",
        glow: 0x55ff88,
    },
    showpiece: crate::common::mob::profile::Showpiece {

        display: "minecraft:totem_of_undying",
        count: 1,
        radius: 1.6,
        height: 1.8,
        scale: 1.1,
        glow: 0x55ff88,
        enrage_glow: 0xffaa00,
        spin: 0.10,
    },
    kit: None,
};
