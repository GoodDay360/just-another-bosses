//! The Rootkeeper: the Sniffer's boss version. A sniffer that roots up what was buried before
//! the surface had a name, and keeps the buried things down.
//!
//! Its fight is **Buried Things**: **Burrow Dig** plows a lane through the earth and turns up
//! two relics (old seeds that pop free; grab one for a shield and a burst of speed) and a root
//! pod that bursts a beat later. Around it: Root Eruption (a cluster of root bursts around the
//! mark), Ancient Stomp (a heavy stomp around its body, then a slow turn to punish), Seed Pods
//! (lobbed pods that burst where they land) and, below half health, Primordial Wave (a ring of
//! old magic that rolls out to its edge; solid cover stops it).
mod aim;
mod burrow_dig;
mod presence;
mod root_eruption;
mod seed_pods;
mod stomp;
mod wave;

use crate::common::altar::{Altar, Trigger};
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::boss::{Attack, Ctx};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::kit::{Kit, Presence};
use crate::common::phases::PhaseSpec;
use crate::common::rng::Rng;

use crate::common::passive::profile::{
    Ability, BurrowSpec, ConeSpec, DeathFx, NovaSpec, P, Pattern, Profile, RiteDef, SweepSpec,
    VolleySpec,
};

pub const KIND: &str = "minecraft:sniffer";
pub const NAME: &str = "sniffer";
const TITLE: &str = "The Rootkeeper";

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["M.R.M", "..R..", "RR@RR", "..R..", "M.R.M"],
    key: &[('R', "minecraft:rooted_dirt"), ('M', "minecraft:moss_block")],
    trigger: Trigger::Offering("minecraft:sniffer_egg", 1),
};

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "sniffer",
    title: TITLE,
    description: "Put the buried keeper back to sleep",
    icon: "minecraft:sniffer_egg",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Altar(&ALTAR),
};

const PHASE: PhaseSpec = PhaseSpec {
    key: "phase_1",
    name: TITLE,
    bar_color: "green",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "What I kept buried will sleep again. My watch is over.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "The things buried here are older than the Dragon's seal. I keep them buried.",
    text_color: "dark_green",
    size: 6.5,
};

const CUE_ERUPTION: Cue = &[
    cue::layer(0, "entity.sniffer.ambient", 0.55, 4.0),
    cue::layer(0, "block.rooted_dirt.place", 0.6, 3.5),
    cue::layer(3, "block.mangrove_roots.place", 0.65, 3.0),
    cue::layer(12, "item.goat_horn.sound.1", 0.55, 3.5),
];
const CUE_STOMP: Cue = &[
    cue::layer(0, "entity.sniffer.ambient", 0.5, 4.5),
    cue::layer(0, "entity.ravager.step", 0.55, 4.0),
    cue::layer(3, "block.rooted_dirt.step", 0.6, 3.0),
    cue::layer(12, "item.goat_horn.sound.0", 0.55, 3.5),
];
const CUE_DIG: Cue = &[
    cue::layer(0, "entity.sniffer.digging", 0.6, 4.0),
    cue::layer(0, "block.rooted_dirt.place", 0.6, 3.5),
    cue::layer(3, "block.gravel.break", 0.6, 3.0),
    cue::layer(12, "item.goat_horn.sound.4", 0.55, 3.5),
];
const CUE_PODS: Cue = &[
    cue::layer(0, "entity.sniffer.happy", 0.6, 4.0),
    cue::layer(0, "block.mangrove_roots.place", 0.55, 3.5),
    cue::layer(3, "block.pitcher_crop.place", 0.7, 3.0),
    cue::layer(12, "item.goat_horn.sound.5", 0.55, 3.5),
];
const CUE_WAVE: Cue = &[
    cue::layer(0, "entity.sniffer.ambient", 0.5, 5.0),
    cue::layer(0, "block.rooted_dirt.place", 0.6, 4.0),
    cue::layer(0, "block.mangrove_roots.place", 0.65, 3.5),
    cue::layer(12, "entity.warden.sonic_boom", 0.5, 2.5),
];

/// Picker metadata (weights and pools for the shared passive brain); the moves live in the kit.
const ABILITIES: [Ability; 5] = [
    Ability {
        name: "root_eruption",
        cue: CUE_ERUPTION,
        pattern: Pattern::Volley(VolleySpec {
            damage: 8.0,
            radius: 2.4,
            count: 3,
            interval: 7,
            speed: 1.0,
            kind: Kind::Physical,
            particle: P::Mycelium,
            display: Some("minecraft:mangrove_roots"),
            display_scale: 1.2,
            glow: 0xffaa33,
        }),
    },
    Ability {
        name: "ancient_stomp",
        cue: CUE_STOMP,
        pattern: Pattern::Nova(NovaSpec {
            damage: 10.0,
            radius: 5.5,
            windup: 28,
            warn: 8,
            pulses: 1,
            pulse_every: 0,
            kind: Kind::Physical,
            particle: P::Mycelium,
            display: None,
            display_scale: 1.0,
            glow: 0xffaa33,
        }),
    },
    Ability {
        name: "burrow_dig",
        cue: CUE_DIG,
        pattern: Pattern::Burrow(BurrowSpec {
            damage: 7.0,
            crash_damage: 7.0,
            radius: 2.6,
            length: 11.0,
            width: 3.2,
            windup: 28,
            lock: 8,
            travel: 16,
            kind: Kind::Physical,
            particle: P::Mycelium,
            display: "block:minecraft:rooted_dirt",
            display_scale: 1.0,
            glow: 0x886644,
            blockable: true,
        }),
    },
    Ability {
        name: "seed_pods",
        cue: CUE_PODS,
        pattern: Pattern::Cone(ConeSpec {
            damage: 6.0,
            radius: 8.0,
            half_angle: 45.0,
            windup: 28,
            lock: 9,
            kind: Kind::Soul,
            particle: P::Spore,
            blockable: false,
        }),
    },
    Ability {
        name: "primordial_wave",
        cue: CUE_WAVE,
        pattern: Pattern::Sweep(SweepSpec {
            damage: 6.0,
            radius: 8.0,
            width: 1.0,
            windup: 26,
            lock: 8,
            sweep: 20,
            arc: 360.0,
            kind: Kind::Soul,
            particle: P::Mycelium,
            blockable: false,
        }),
    },
];

pub struct SnifferKit;
static KIT: SnifferKit = SnifferKit;

impl Kit for SnifferKit {
    fn count(&self) -> usize {
        5
    }

    fn config(&self) -> String {
        [
            root_eruption::CONFIG,
            stomp::CONFIG,
            burrow_dig::CONFIG,
            seed_pods::CONFIG,
            wave::CONFIG,
        ]
        .join("\n")
    }

    fn start(&self, index: usize, cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Box<dyn Attack>> {
        match index {
            0 => Some(Box::new(root_eruption::RootEruption::start(cx, rng, focus, enraged)?)),
            1 => Some(Box::new(stomp::AncientStomp::start(cx, rng, enraged)?)),
            2 => Some(Box::new(burrow_dig::BurrowDig::start(cx, rng, focus)?)),
            3 => Some(Box::new(seed_pods::SeedPods::start(cx, rng, focus, enraged)?)),
            4 => Some(Box::new(wave::PrimordialWave::start(cx, rng, enraged)?)),
            _ => None,
        }
    }

    fn presence(&self) -> Box<dyn Presence> {
        Box::new(presence::Rootkeeper::default())
    }
}

pub static PROFILE: Profile = Profile {
    kind: KIND,
    name: NAME,
    title: TITLE,
    advancement: ADVANCEMENT,
    phases: &[PHASE],
    reach: 42.0,
    first_cooldown: 80,
    marker: "just_another_bosses.the_first_root",
    rite: RiteDef {
        altar: &ALTAR,
        display: "minecraft:rooted_dirt",
        particle: P::Mycelium,
        sound: "minecraft:entity.sniffer.ambient",
    },
    base_armor: 5.0,
    base_toughness: 3.0,
    melee_damage: 9.0,
    knockback: 0.8,
    health_scale: 32.0,
    armor_below: 0.5,
    armor_bonus: 6.0,
    toughness_bonus: 4.0,
    no_weathering: false,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    vanilla_melee: 0.0,
    effects: &[],
    defuse: false,
    abilities: &ABILITIES,
    half_pool: &[0, 1, 2],
    phase1_pool: &[],
    gear: &[],
    offhand: None,
    offhand_name: None,
    aura: None,
    spawn_sound: "minecraft:entity.sniffer.ambient",
    enrage_sound: "minecraft:entity.sniffer.ambient",
    enrage_particle: P::Mycelium,
    death: DeathFx {
        particle: P::Mycelium,
        burst: P::Explosion,
        display: Some("minecraft:sniffer_egg"),
        pieces: 20,
        sound: "minecraft:entity.sniffer.death",
        glow: 0x88aa55,
    },
    kit: Some(&KIT),
};
