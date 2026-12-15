//! The Rootkeeper: the Sniffer's boss version. A sniffer that found something older than the
//! Dragon's seal and became its keeper. It wakes the ground under you, stomps, and drags up
//! what should have stayed buried.
use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

use crate::common::passive::profile::{
    Ability, Aura, BurrowSpec, ConstructSpec, DeathFx, FissureSpec, P, Pattern, PodSpec,
    Profile, RiteDef, WaveSpec,
};

pub const KIND: &str = "minecraft:sniffer";
pub const NAME: &str = "sniffer";
const TITLE: &str = "The Rootkeeper";

const MUD_BRICK: &str = "minecraft:mud_bricks";
const ROOTED_DIRT: &str = "minecraft:rooted_dirt";

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "sniffer",
    title: TITLE,
    description: "Put the buried keeper back to sleep",
    icon: "minecraft:sniffer_egg",
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Rite {
        grid: [
            [Some(MUD_BRICK); 3],
            [Some(MUD_BRICK), None, Some(MUD_BRICK)],
            [Some(MUD_BRICK); 3],
        ],
        note: &["Lay it flat on the ground", "Drop 8 rooted dirt in the middle"],
        offering: Some((ROOTED_DIRT, 8)),
    },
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
    size: 2.2,
};

const CUE_ERUPTION: Cue = &[
    cue::layer(0, "entity.sniffer.scenting", 0.6, 4.0),
    cue::layer(0, "block.rooted_dirt.break", 0.6, 3.0),
    cue::layer(10, "entity.warden.heartbeat", 0.6, 3.0),
];
const CUE_STOMP: Cue = &[
    cue::layer(0, "entity.sniffer.ambient", 0.8, 4.0),
    cue::layer(0, "entity.ravager.step", 0.7, 3.0),
    cue::layer(8, "entity.generic.explode", 0.7, 2.0),
];
const CUE_SEEDS: Cue = &[
    cue::layer(0, "entity.sniffer.happy", 0.6, 4.0),
    cue::layer(0, "block.mangrove_roots.break", 0.5, 3.0),
    cue::layer(10, "entity.sniffer.sniffing", 0.5, 2.0),
];
const CUE_BURROW: Cue = &[
    cue::layer(0, "entity.sniffer.digging", 0.7, 4.0),
    cue::layer(0, "block.mud.break", 0.6, 3.0),
    cue::layer(10, "entity.ravager.roar", 0.5, 2.0),
];
const CUE_WAVE: Cue = &[
    cue::layer(0, "entity.sniffer.ambient", 0.8, 5.0),
    cue::layer(0, "block.rooted_dirt.place", 0.7, 4.0),
    cue::layer(12, "entity.warden.sonic_boom", 0.5, 2.0),
];

const ABILITIES: [Ability; 5] = [
    Ability {
        name: "root_eruption",
        cue: CUE_ERUPTION,
        pattern: Pattern::Construct(ConstructSpec {
            damage: 9.0,
            radius: 2.6,
            ring: 4.4,
            count: 3,
            windup: 30,
            lock: 8,
            kind: Kind::Physical,
            particle: P::Mycelium,
            display: "block:minecraft:mud",
            top: Some("minecraft:mangrove_roots"),
            pieces: 2,
            stack: 0.7,
            display_scale: 0.95,
            glow: 0x88aa55,
        }),
    },
    Ability {
        name: "ancient_stomp",
        cue: CUE_STOMP,
        pattern: Pattern::Fissure(FissureSpec {
            damage: 10.0,
            length: 12.0,
            width: 1.4,
            windup: 34,
            lock: 10,
            travel: 10,
            kind: Kind::Physical,
            particle: P::Poof,
            display: Some("block:minecraft:mud"),
            display_scale: 0.9,
            glow: 0xaa8855,
        }),
    },
    Ability {
        name: "seed_pods",
        cue: CUE_SEEDS,
        pattern: Pattern::Pod(PodSpec {
            damage: 6.0,
            radius: 2.2,
            count: 3,
            aim: 20,
            lock: 8,
            travel: 10,
            grow: 16,
            spacing: 8,
            kind: Kind::Physical,
            particle: P::Spore,
            display: "minecraft:torchflower_seeds",
            display_scale: 1.2,
            glow: 0xffaa33,
        }),
    },
    Ability {
        name: "burrow_charge",
        cue: CUE_BURROW,
        pattern: Pattern::Burrow(BurrowSpec {
            damage: 8.0,
            crash_damage: 11.0,
            radius: 4.0,
            length: 14.0,
            width: 1.5,
            windup: 30,
            lock: 8,
            travel: 16,
            kind: Kind::Physical,
            particle: P::Mycelium,
            display: "block:minecraft:mud",
            display_scale: 1.0,
            glow: 0x886644,
            blockable: true,
        }),
    },
    Ability {
        name: "primordial_wave",
        cue: CUE_WAVE,
        pattern: Pattern::Wave(WaveSpec {
            damage: 6.0,
            radius: 8.0,
            speed: 0.55,
            band: 0.9,
            height: 1.2,
            charge: 32,
            lock: 12,
            kind: Kind::Soul,
            particle: P::Mycelium,
            inner_particle: P::Soul,
        }),
    },
];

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
        grid: [
            [Some(MUD_BRICK); 3],
            [Some(MUD_BRICK), None, Some(MUD_BRICK)],
            [Some(MUD_BRICK); 3],
        ],
        offering: ROOTED_DIRT,
        count: 8,
        note: &["Lay it flat on the ground", "Drop 8 rooted dirt in the middle"],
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
    half_pool: &[0, 1],
    phase1_pool: &[],
    gear: &[],
    offhand: None,
    offhand_name: None,
    aura: Some(Aura {
        particle: P::Mycelium,
        radius: 1.8,
        height: 1.0,
        every: 5,
    }),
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
};
