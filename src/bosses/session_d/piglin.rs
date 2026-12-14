//! The Gilded: the Piglin's boss version. Gold given a crown. It owes nothing to anyone
//! living, and takes what it is owed: rings of gold, a rain of coins, a pull of greed, and the
//! axe it never puts down.
use mod_api::EquipmentSlot;

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use super::profile::{
    Ability, Aura, DeathFx, GearPiece, LineSpec, MarkSpec, NovaSpec, P, Pattern, Profile, PullSpec,
    RiteDef,
};

pub const KIND: &str = "minecraft:piglin";
pub const NAME: &str = "piglin";
const TITLE: &str = "The Gilded";

const GOLD_BLOCK: &str = "minecraft:gilded_blackstone";
const GOLD: &str = "minecraft:gold_ingot";

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "piglin",
    title: "The Gilded Debt",
    description: "Break the hand that hoards the gold",
    icon: "minecraft:gold_block",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Rite {
        grid: [[Some(GOLD_BLOCK); 3], [Some(GOLD_BLOCK), None, Some(GOLD_BLOCK)], [Some(GOLD_BLOCK); 3]],
        note: &["Lay it flat on the ground", "Drop 8 gold ingots in the middle"],
        offering: Some((GOLD, 8)),
    },
};

const PHASE: PhaseSpec = PhaseSpec {
    key: "phase_1",
    name: TITLE,
    bar_color: "yellow",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "I kept it all. It kept nothing.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "The hoard takes what it is owed.",
    text_color: "gold",
    size: 1.7,
};

const CUE_TOLL: Cue = &[
    cue::layer(0, "item.goat_horn.sound.7", 0.6, 5.0),
    cue::layer(0, "block.bell.use", 0.7, 3.0),
    cue::layer(8, "block.anvil.use", 0.6, 2.5),
];
const CUE_RAIN: Cue = &[
    cue::layer(0, "entity.piglin.celebrate", 0.6, 4.0),
    cue::layer(0, "block.amethyst_block.chime", 0.5, 3.0),
    cue::layer(10, "entity.experience_orb.pickup", 0.5, 3.0),
];
const CUE_PULL: Cue = &[
    cue::layer(0, "entity.warden.sonic_charge", 0.8, 3.0),
    cue::layer(0, "entity.breeze.charge", 0.5, 3.0),
    cue::layer(12, "block.beacon.activate", 0.4, 3.0),
];
const CUE_CLEAVE: Cue = &[
    cue::layer(0, "entity.piglin.angry", 0.7, 4.0),
    cue::layer(4, "entity.player.attack.sweep", 0.6, 2.5),
    cue::layer(8, "block.anvil.use", 0.5, 2.0),
];
const CUE_CHARGE: Cue = &[
    cue::layer(0, "entity.hoglin.attack", 0.7, 4.0),
    cue::layer(0, "item.goat_horn.sound.1", 0.8, 4.0),
    cue::layer(6, "entity.ravager.roar", 0.6, 3.0),
];

const ABILITIES: [Ability; 5] = [
    Ability {
        name: "golden_toll",
        cue: CUE_TOLL,
        pattern: Pattern::Nova(NovaSpec {
            damage: 9.0,
            radius: 5.5,
            windup: 30,
            warn: 10,
            pulses: 2,
            pulse_every: 18,
            kind: Kind::Physical,
            particle: P::Crit,
            display: Some("minecraft:gold_block"),
            display_scale: 1.3,
            glow: 0xffcc33,
        }),
    },
    Ability {
        name: "coin_rain",
        cue: CUE_RAIN,
        pattern: Pattern::Mark(MarkSpec {
            damage: 7.0,
            radius: 2.2,
            count: 3,
            aim: 24,
            lock: 8,
            fall: 16,
            height: 22.0,
            spacing: 14,
            kind: Kind::Physical,
            particle: P::Enchanted,
            display: Some("minecraft:gold_nugget"),
            display_scale: 1.6,
            glow: 0xffdd55,
        }),
    },
    Ability {
        name: "greed_pull",
        cue: CUE_PULL,
        pattern: Pattern::Pull(PullSpec {
            radius: 8.0,
            windup: 24,
            strength: 1.1,
            upward: 0.35,
            damage: 4.0,
            kind: Kind::Soul,
            particle: P::Glow,
            toward: true,
        }),
    },
    Ability {
        name: "axe_cleave",
        cue: CUE_CLEAVE,
        pattern: Pattern::Line(LineSpec {
            damage: 12.0,
            length: 6.5,
            width: 1.7,
            windup: 22,
            lock: 8,
            kind: Kind::Physical,
            particle: P::Crit,
            display: Some("minecraft:golden_axe"),
            display_scale: 2.2,
            glow: 0xffb300,
            dash: false,
            dash_speed: 0.0,
            crash_damage: 0.0,
            crash_radius: 1.0,
            blockable: true,
        }),
    },
    Ability {
        name: "midas_charge",
        cue: CUE_CHARGE,
        pattern: Pattern::Line(LineSpec {
            damage: 8.0,
            length: 14.0,
            width: 1.1,
            windup: 26,
            lock: 8,
            kind: Kind::Physical,
            particle: P::Enchanted,
            display: Some("minecraft:gold_block"),
            display_scale: 1.0,
            glow: 0xffcc33,
            dash: true,
            dash_speed: 0.95,
            crash_damage: 10.0,
            crash_radius: 3.2,
            blockable: true,
        }),
    },
];

const GEAR: [GearPiece; 3] = [
    GearPiece {
        slot: EquipmentSlot::Head,
        item: "minecraft:golden_helmet",
        name: "Crown of the Hoard",
        lore: &["Gold, worn until it meant nothing."],
        enchants: &[("minecraft:protection", 4), ("minecraft:unbreaking", 3)],
        color: None,
    },
    GearPiece {
        slot: EquipmentSlot::Chest,
        item: "minecraft:golden_chestplate",
        name: "Gilded Plate",
        lore: &["Every coin it took, it wore."],
        enchants: &[("minecraft:protection", 4), ("minecraft:unbreaking", 3)],
        color: None,
    },
    GearPiece {
        slot: EquipmentSlot::MainHand,
        item: "minecraft:golden_axe",
        name: "The Gilded Edge",
        lore: &["A debt collected in one stroke."],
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
    reach: 40.0,
    first_cooldown: 80,
    marker: "just_another_bosses.the_gilded",
    rite: RiteDef {
        grid: [[Some(GOLD_BLOCK); 3], [Some(GOLD_BLOCK), None, Some(GOLD_BLOCK)], [Some(GOLD_BLOCK); 3]],
        offering: GOLD,
        count: 8,
        note: &["Lay it flat on the ground", "Drop 8 gold ingots in the middle"],
        display: "minecraft:gold_ingot",
        particle: P::Enchanted,
        sound: "minecraft:entity.piglin.celebrate",
    },
    base_armor: 1.0,
    base_toughness: 2.0,
    melee_damage: 7.0,
    knockback: 0.4,
    health_scale: 25.0,
    armor_below: 0.5,
    armor_bonus: 8.0,
    toughness_bonus: 4.0,
    no_weathering: false,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 5.0,
    effects: &[],
    defuse: false,
    abilities: &ABILITIES,
    half_pool: &[0, 1],
    phase1_pool: &[],
    gear: &GEAR,
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::Enchanted,
        radius: 1.4,
        height: 1.0,
        every: 5,
    }),
    spawn_sound: "minecraft:entity.piglin.celebrate",
    enrage_sound: "minecraft:entity.piglin.angry",
    enrage_particle: P::Crit,
    death: DeathFx {
        particle: P::Enchanted,
        burst: P::Explosion,
        display: Some("minecraft:gold_ingot"),
        pieces: 20,
        sound: "minecraft:entity.piglin.death",
        glow: 0xffcc33,
    },
};
