//! The Wrathful Dead: the Zombified Piglin's boss version. Killed in a fight it only remembers
//! as anger, kept walking by power from the Rift — 4.0 blocks tall (shared scale 2.05).
//!
//! Its **Wrath Meter** (`kit`, `wrath`): every hit a player lands on it builds its rage (a ring
//! of embers around it and an action bar meter); at full it erupts as **Wrath Unbound**
//! (`unbound`) and the meter drains. Around that its own moves (`arc`, `leap`, `miasma`):
//! Reaping Arc, Frenzy Leap and Grave Miasma. Stop hitting before the meter fills; burst when
//! it has just erupted.
mod arc;
mod hit;
mod kit;
mod leap;
mod miasma;
mod unbound;
mod wrath;

use crate::common::altar::{Altar, Trigger};
use mod_api::EquipmentSlot;

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use crate::common::passive::profile::{
    Ability, Aura, BladesSpec, ConeSpec, DeathFx, DebuffSpec, GearPiece, LeapSpec, P, Pattern,
    Profile, PullSpec, RiteDef,
};

pub const KIND: &str = "minecraft:zombified_piglin";
pub const NAME: &str = "zombified_piglin";
const TITLE: &str = "The Wrathful Dead";
/// The fight reach the profile and the moves share.
pub(crate) const REACH: f64 = 40.0;


/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["..N..", ".N.N.", "N.@.N", ".N.N.", "..N.."],
    key: &[('N', "minecraft:red_nether_bricks")],
    trigger: Trigger::Offering("minecraft:golden_sword", 1),
};

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "zombified_piglin",
    title: TITLE,
    description: "Lay the rage to rest",
    icon: "minecraft:golden_sword",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Altar(&ALTAR),
};

const PHASE: PhaseSpec = PhaseSpec {
    key: "phase_1",
    name: TITLE,
    bar_color: "red",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "I have carried this anger long enough. Let it end with me.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "I died here long ago. I rose again, and the anger stayed.",
    text_color: "dark_red",
    size: 2.05,
};

const CUE_REAP: Cue = &[
    cue::layer(0, "entity.zombified_piglin.angry", 0.7, 4.0),
    cue::layer(2, "entity.player.attack.sweep", 0.6, 2.5),
    cue::layer(8, "block.anvil.use", 0.5, 2.0),
];
const CUE_LEAP: Cue = &[
    cue::layer(0, "entity.ravager.roar", 0.6, 4.0),
    cue::layer(0, "entity.zombie.hurt", 0.5, 3.0),
    cue::layer(8, "entity.hoglin.attack", 0.7, 3.0),
];
const CUE_ROT: Cue = &[
    cue::layer(0, "entity.zombified_piglin.ambient", 0.7, 4.0),
    cue::layer(0, "entity.warden.heartbeat", 0.6, 4.0),
    cue::layer(12, "block.soul_sand.place", 0.5, 3.0),
];
const CUE_HAUNT: Cue = &[
    cue::layer(0, "entity.zombified_piglin.ambient", 0.7, 4.0),
    cue::layer(0, "block.soul_sand.place", 0.6, 3.5),
    cue::layer(6, "entity.player.attack.sweep", 0.5, 2.0),
    cue::layer(12, "entity.player.attack.sweep", 0.7, 2.4),
];
const CUE_ROAR: Cue = &[
    cue::layer(0, "entity.zombified_piglin.angry", 0.8, 5.0),
    cue::layer(0, "entity.warden.roar", 0.5, 4.0),
    cue::layer(10, "entity.generic.explode", 0.5, 2.0),
];

const ABILITIES: [Ability; 5] = [
    Ability {
        name: "reaping_arc",
        cue: CUE_REAP,
        pattern: Pattern::Cone(ConeSpec {
            damage: 12.0,
            radius: 5.2,
            half_angle: 48.0,
            windup: 20,
            lock: 8,
            kind: Kind::Physical,
            particle: P::Witch,
            blockable: true,
        }),
    },
    Ability {
        name: "frenzy_leap",
        cue: CUE_LEAP,
        pattern: Pattern::Leap(LeapSpec {
            damage: 10.0,
            radius: 3.5,
            windup: 24,
            lock: 8,
            flight: 10,
            height: 4.5,
            kind: Kind::Physical,
            particle: P::Sculk,
        }),
    },
    Ability {
        name: "grave_miasma",
        cue: CUE_ROT,
        pattern: Pattern::Debuff(DebuffSpec {
            effect: "minecraft:wither",
            duration: 50,
            amplifier: 1,
            radius: 3.2,
            windup: 30,
            damage: 5.0,
            kind: Kind::Soul,
            particle: P::Witch,
        }),
    },
    Ability {
        name: "butchers_haunt",
        cue: CUE_HAUNT,
        pattern: Pattern::Blades(BladesSpec {
            damage: 6.0,
            radius: 2.4,
            count: 3,
            aim: 22,
            lock: 8,
            fall: 8,
            spacing: 8,
            kind: Kind::Physical,
            particle: P::Witch,
            display: "minecraft:golden_sword",
            display_scale: 2.2,
            glow: 0xaa3355,
        }),
    },
    Ability {
        name: "dread_bellow",
        cue: CUE_ROAR,
        pattern: Pattern::Pull(PullSpec {
            radius: 7.0,
            windup: 22,
            strength: 1.4,
            upward: 0.5,
            damage: 3.0,
            kind: Kind::Soul,
            particle: P::Sculk,
            toward: false,
        }),
    },
];

const GEAR: [GearPiece; 3] = [
    GearPiece {
        slot: EquipmentSlot::Head,
        item: "minecraft:golden_helmet",
        name: "Rusted Crown",
        lore: &["It wore this crown when it died here."],
        enchants: &[("minecraft:protection", 4), ("minecraft:unbreaking", 3)],
        color: None,
    },
    GearPiece {
        slot: EquipmentSlot::Chest,
        item: "minecraft:golden_chestplate",
        name: "Corroded Plate",
        lore: &["This armor failed to save the piglin who wore it."],
        enchants: &[("minecraft:protection", 4), ("minecraft:unbreaking", 3)],
        color: None,
    },
    GearPiece {
        slot: EquipmentSlot::MainHand,
        item: "minecraft:golden_sword",
        name: "The Fallen Blade",
        lore: &["It was killed with this sword. It still carries it."],
        enchants: &[
            ("minecraft:sharpness", 5),
            ("minecraft:fire_aspect", 2),
            ("minecraft:unbreaking", 3),
        ],
        color: None,
    },
];

pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    title: TITLE,
    advancement: ADVANCEMENT,
    phases: &[PHASE],
    reach: REACH,
    first_cooldown: 80,
    marker: "just_another_bosses.the_unquiet",
    rite: RiteDef {
        altar: &ALTAR,
        display: "minecraft:rotten_flesh",
        particle: P::Witch,
        sound: "minecraft:entity.zombified_piglin.ambient",
    },
    base_armor: 2.0,
    base_toughness: 2.0,
    melee_damage: 8.0,
    knockback: 0.6,
    health_scale: 25.0,
    armor_below: 0.5,
    armor_bonus: 10.0,
    toughness_bonus: 5.0,
    no_weathering: false,
    vanilla_armor: 2.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 5.0,
    effects: &[],
    defuse: false,
    // The pool indices are the kit's: 0 Reaping Arc, 1 Frenzy Leap, 2 Grave Miasma. The fourth
    // (Wrath Unbound, index 3) only fires when the Wrath Meter is full. (The shared entries
    // below only keep the profile tests' counts; the kit replaces them at runtime.)
    abilities: &ABILITIES,
    half_pool: &[0, 1, 2],
    phase1_pool: &[],
    gear: &GEAR,
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::Witch,
        radius: 1.5,
        height: 1.1,
        every: 5,
    }),
    spawn_sound: "minecraft:entity.zombified_piglin.ambient",
    enrage_sound: "minecraft:entity.zombified_piglin.angry",
    enrage_particle: P::Witch,
    death: DeathFx {
        particle: P::Sculk,
        burst: P::Explosion,
        display: Some("minecraft:rotten_flesh"),
        pieces: 22,
        sound: "minecraft:entity.zombified_piglin.death",
        glow: 0x7a3355,
    },
    kit: Some(&kit::KIT),
};
