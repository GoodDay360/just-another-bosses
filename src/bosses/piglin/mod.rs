//! The Hoardkeeper: the Piglin's boss version, a two-phase boss. The last guardian of a fallen
//! bastion's vault, kept alive by power from the Rift: it takes the gold of anyone who enters
//! and never puts down its axe. **The Toll** (`kit`, `toll`): its moves scatter gold; he
//! reabsorbs it to stack golden armor, while players who step on the coins first deny it and
//! gain Speed. Phase 1 (The Hoardkeeper) uses Coin Toll (`coin_toll`) and Gilded Cage (`cage`);
//! when the Rift opens, The Gilded Sovereign rises with Golden Lanes (`lanes`) and, below half
//! health, Debt Chain (`chain`).
mod cage;
mod chain;
mod coin_toll;
mod hit;
mod kit;
mod lanes;
mod toll;
mod rite;
mod rise;

use crate::common::altar::{Altar, Trigger};
use mod_api::EquipmentSlot;

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use crate::common::passive::profile::{
    Ability, Aura, CageSpec, DeathFx, GearPiece, LineSpec, MarkSpec, P, Pattern, Profile,
    RiteDef, TetherSpec,
};

pub const KIND: &str = "minecraft:piglin";
pub const NAME: &str = "piglin";
const TITLE: &str = "The Hoardkeeper";
/// The fight reach the profile and the moves share.
pub(crate) const REACH: f64 = 40.0;


/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["RBR", "B@B", "RBR"],
    key: &[('R', "minecraft:nether_gold_ore"), ('B', "minecraft:polished_blackstone_bricks")],
    trigger: Trigger::Keystone("minecraft:gold_block"),
};

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "piglin",
    title: TITLE,
    description: "Break the piglin that guards the vault",
    icon: "minecraft:gold_block",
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
        death_line: "You have taken my gold. Take my crown too — the Rift will forge another.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "The bastion fell, but I kept this vault. You will not take it.",
        text_color: "gold",
        size: 1.64,
    },
    PhaseSpec {
        key: "phase_2",
        name: "The Gilded Sovereign",
        bar_color: "red",
        health_percent: 65.0,
        delay_seconds: Some(7.0),
        death_line: "I guarded this gold for centuries, and it never brought me peace. Take it.",
        rise_title: "The Rift Opens",
        rise_subtitle: "The Gilded Sovereign",
        rise_line: "The Rift opens at my back. I am no keeper now — I am its sovereign.",
        text_color: "gold",
        size: 1.64,
    },
];

const CUE_TOLL: Cue = &[
    cue::layer(0, "item.goat_horn.sound.7", 0.6, 5.0),
    cue::layer(0, "block.bell.use", 0.7, 3.0),
    cue::layer(8, "block.anvil.use", 0.6, 2.5),
];
const CUE_LANES: Cue = &[
    cue::layer(0, "entity.piglin.celebrate", 0.6, 4.0),
    cue::layer(0, "block.amethyst_block.chime", 0.5, 3.0),
    cue::layer(10, "entity.experience_orb.pickup", 0.5, 3.0),
];
const CUE_CHAIN: Cue = &[
    cue::layer(0, "entity.warden.sonic_charge", 0.8, 3.0),
    cue::layer(0, "entity.piglin.celebrate", 0.5, 3.0),
    cue::layer(6, "block.chain.place", 0.7, 3.0),
    cue::layer(12, "block.beacon.activate", 0.4, 3.0),
];
const CUE_CAGE: Cue = &[
    cue::layer(0, "entity.piglin.angry", 0.7, 4.0),
    cue::layer(0, "block.anvil.land", 0.6, 4.0),
    cue::layer(8, "block.iron_trapdoor.close", 0.6, 3.0),
    cue::layer(12, "block.chain.place", 0.6, 3.0),
];

/// Picker metadata for the profile tests; the moves live in the kit. The indices are the kit's:
/// 0 Coin Toll, 1 Golden Lanes, 2 Gilded Cage, 3 Debt Chain.
const ABILITIES: [Ability; 4] = [
    Ability {
        name: "coin_toll",
        cue: CUE_TOLL,
        pattern: Pattern::Mark(MarkSpec {
            damage: 13.0,
            radius: 2.6,
            count: 1,
            aim: 24,
            lock: 7,
            fall: 4,
            height: 6.0,
            spacing: 0,
            kind: Kind::Physical,
            particle: P::Enchanted,
            display: Some("minecraft:golden_axe"),
            display_scale: 2.2,
            glow: 0xffcc33,
        }),
    },
    Ability {
        name: "golden_lanes",
        cue: CUE_LANES,
        pattern: Pattern::Line(LineSpec {
            damage: 14.0,
            length: 6.0,
            width: 0.6,
            windup: 20,
            lock: 7,
            kind: Kind::Physical,
            particle: P::WaxOn,
            display: Some("minecraft:gold_ingot"),
            display_scale: 0.8,
            glow: 0xffcc33,
            dash: false,
            dash_speed: 0.0,
            crash_damage: 0.0,
            crash_radius: 1.0,
            blockable: true,
        }),
    },
    Ability {
        name: "gilded_cage",
        cue: CUE_CAGE,
        pattern: Pattern::Cage(CageSpec {
            damage: 13.0,
            radius: 2.9,
            windup: 21,
            lock: 7,
            bars: 12,
            kind: Kind::Physical,
            particle: P::Enchanted,
            display: "minecraft:gold_ingot",
            glow: 0xffcc33,
        }),
    },
    Ability {
        name: "debt_chain",
        cue: CUE_CHAIN,
        pattern: Pattern::Tether(TetherSpec {
            damage: 13.0,
            windup: 16,
            lock: 7,
            range: 14.0,
            strength: 2.4,
            upward: 0.3,
            kind: Kind::Physical,
            particle: P::Enchanted,
            display: "minecraft:chain",
            links: 8,
            glow: 0xffcc33,
        }),
    },
];

const GEAR: [GearPiece; 3] = [
    GearPiece {
        slot: EquipmentSlot::Head,
        item: "minecraft:golden_helmet",
        name: "Crown of the Hoard",
        lore: &["It wore this crown while the bastion fell."],
        enchants: &[("minecraft:protection", 4), ("minecraft:unbreaking", 3)],
        color: None,
    },
    GearPiece {
        slot: EquipmentSlot::Chest,
        item: "minecraft:golden_chestplate",
        name: "Gilded Plate",
        lore: &["It wears every ingot it has taken."],
        enchants: &[("minecraft:protection", 4), ("minecraft:unbreaking", 3)],
        color: None,
    },
    GearPiece {
        slot: EquipmentSlot::MainHand,
        item: "minecraft:golden_axe",
        name: "The Hoardkeeper's Axe",
        lore: &["It has guarded the vault since the bastion fell."],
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
    phases: &PHASES,
    reach: REACH,
    first_cooldown: 50,
    marker: "just_another_bosses.the_gilded",
    rite: RiteDef {
        altar: &ALTAR,
        display: "minecraft:gold_ingot",
        particle: P::Enchanted,
        sound: "minecraft:entity.piglin.celebrate",
    },
    base_armor: 3.0,
    base_toughness: 3.0,
    melee_damage: 11.0,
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
    // The pool indices are the kit's: 0 Coin Toll, 1 Golden Lanes, 2 Gilded Cage, 3 Debt Chain.
    // Phase 1 (The Hoardkeeper) uses Coin Toll and Gilded Cage; the Gilded Sovereign adds Golden
    // Lanes, and Debt Chain joins below half health.
    abilities: &ABILITIES,
    half_pool: &[0, 1, 2],
    phase1_pool: &[0, 2],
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
    kit: Some(&kit::KIT),
};
