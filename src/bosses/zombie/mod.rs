//! The Hollow Lord: an undead lord in old diamond armor (4.5 blocks tall at the shared size
//! table's 2.31 scale), the first lord to take from the Rift.
//!
//! It has no rite of the Wither's kind. Build a 3x3 altar flat on the ground: soul sand at the
//! four corners, gold blocks between them, and drop 64 rotten flesh in the middle (one full
//! stack or one at a time). The offering wakes it, and the altar is consumed as it rises.
//!
//! Only the summoned zombie is a boss: the rite tags it with [`MARKER_TAG`], so ordinary
//! zombies are left alone. It wears a full diamond set (Protection V, Unbreaking I) at 5–15%
//! durability — random per piece, as if he died in it — and a diamond sword at 20%. Each piece
//! that breaks says a line in chat. When the helmet breaks, the zombie head beneath it keeps the
//! sun off; the fire ward keeps fire and lava from hurting it.
//!
//! Its fight is a court duel in two phases:
//! - **The Hollow Lord** (35% of the fight): **Court of Echoes** — his spectral courtiers
//!   (`court`) mimic his next blows a beat later — told through `Hollow Cleave` (`cleave`,
//!   a wide blade arc in front of him), `Hollow Scepter` (`scepter`, an expanding ring of
//!   force) and `Audience` (`audience`, the interruptible call that raises the court).
//! - **The Lord of Echoes** (65%, rising out of a rift in the floor): the full court — `Soul
//!   Pull` (`pull`) joins the moveset, his Audience calls one courtier more, and at half health
//!   of each phase he tears the Rift open over a player's head with `Sovereign's Fall` (`fall`).
//! Its moves, shapes and palette are its own (`hit`).
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use mod_api::{
    ActiveEffect, Compound, EntityRef, EquipmentSlot, Host, Identifier, ItemStack, LevelRef,
    ServerHost, Tag,
};

use crate::common::advancements::{self, BossAdvancement};
use crate::common::armor::{self, Armor};
use crate::common::boss::{Attack, Boss, Ctx, Progress, lift};
use crate::common::cadence::{self, Cadence};
use crate::common::config;
use crate::common::fx;
use crate::common::health;
use crate::common::phases::{self, Bar, Phase, PhaseSpec, Rise};
use crate::common::rng::Rng;
use crate::common::souls;
use crate::common::speech;

mod audience;
mod cleave;
mod court;
mod fall;
mod hit;
mod pull;
mod rise;
mod scepter;

pub const KIND: &str = "minecraft:zombie";
/// Its config file's name: `config/just_another_bosses/zombie.toml`.
pub const NAME: &str = "zombie";

const OWN_NAME: &str = "The Hollow Lord";
const REACH: f64 = 40.0;
/// Ticks before its first move.
const FIRST_COOLDOWN: i32 = 60;
/// How close a player must be for him to start a move; further away the vanilla AI closes in.
const ATTACK_RANGE: f64 = 8.0;
/// The sound its rift arrival plays (the voice of the dead).
const VOICE: &str = "minecraft:entity.zombie.ambient";
/// The fight's health, in times vanilla's: 25 x a zombie's 20 HP = 500 effective HP for one
/// player, split over two phases (35% / 65%).
const FIGHT_SCALE: f64 = 25.0;
/// A vanilla zombie's attack damage base, put back in `clean_up`.
const VANILLA_MELEE: f64 = 3.0;
const VANILLA_ARMOR: f64 = 2.0;
const VANILLA_TOUGHNESS: f64 = 0.0;
const VANILLA_KNOCKBACK: f64 = 0.0;
/// The tag the rite puts on the summoned zombie: only these are the boss, never a natural
/// zombie.
pub const MARKER_TAG: &str = "just_another_bosses.hollow_king";
/// The sun shield: a slowly swirling ring of dark smoke above its head (the lord is 4.5 blocks
/// tall at the shared size table's 2.31 scale).
const SHIELD_Y: f64 = 4.9;
const SHIELD_RADIUS: f64 = 1.1;
const SHIELD_EVERY: i32 = 3;
/// The diamond set it wears, with Protection V and Unbreaking I on every piece.
const ARMOR: [(&str, EquipmentSlot); 4] = [
    ("minecraft:diamond_helmet", EquipmentSlot::Head),
    ("minecraft:diamond_chestplate", EquipmentSlot::Chest),
    ("minecraft:diamond_leggings", EquipmentSlot::Legs),
    ("minecraft:diamond_boots", EquipmentSlot::Feet),
];
/// How long its armor lasts: 5–15% of a fresh piece, random per piece (the rest is gone with
/// the lord). The sword is fixed at 20%.
const ARMOR_REMAINING_MIN: f64 = 0.05;
const ARMOR_REMAINING_MAX: f64 = 0.15;
const SWORD_REMAINING: f64 = 0.20;
/// Durability the sword loses each second it spends in melee with a target.
const SWORD_WEAR: u32 = 4;
/// Durability every worn armor piece loses when it is hurt.
const ARMOR_WEAR: u32 = 4;
/// What each breaking piece says in chat.
const BREAK_LINES: [&str; 4] = [
    "The helm is gone. A dead man's face looks back at you.",
    "The chestplate breaks. There is no heart beneath it.",
    "The greaves split. It keeps standing.",
    "The boots crumble. It has stood in this tomb for centuries.",
];
const SWORD_LINE: &str = "The blade is breaking. It only has to last a little longer.";

/// The altar's blocks, and the full stack of rotten flesh offered in its middle.
const SOUL_SAND: &str = "minecraft:soul_sand";
const GOLD_BLOCK: &str = "minecraft:gold_block";
const ROTTEN_FLESH: &str = "minecraft:rotten_flesh";
const OFFERING_COUNT: u32 = 64;

/// Two phases, both at the giant's size (the giant zombie is a zombie at 6x).
const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: OWN_NAME,
        bar_color: "red",
        health_percent: 35.0,
        delay_seconds: None,
        death_line: "The Rift is quiet|I can rest now. Let no one wake me again.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "",
        text_color: "dark_red",
        size: 2.31,
    },
    PhaseSpec {
        key: "phase_2",
        name: "The Lord of Echoes",
        bar_color: "purple",
        health_percent: 65.0,
        delay_seconds: Some(7.0),
        death_line: "The court falls silent|Then let the Rift keep what is left of me.",
        rise_title: "The Rift Opens",
        rise_subtitle: "The Lord of Echoes",
        rise_line: "The Rift tears wider for its lord. Every voice he ever kept answers it now.",
        text_color: "dark_red",
        size: 2.31,
    },
];

/// The altar, top-down (north first): soul sand at the corners, gold between, and the full
/// stack of rotten flesh offered in the middle (dropped, never placed). Both the `/boss` page
/// and the rite's check read this grid; the middle is the offering, not a block.
const RITE: [[Option<&'static str>; 3]; 3] = [
    [Some(SOUL_SAND), Some(GOLD_BLOCK), Some(SOUL_SAND)],
    [Some(GOLD_BLOCK), None, Some(GOLD_BLOCK)],
    [Some(SOUL_SAND), Some(GOLD_BLOCK), Some(SOUL_SAND)],
];

/// Its entry in the mod's advancement tab (`common::advancements`).
pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "zombie",
    title: "Undead Lord",
    description: "Prove to the undead lord that you are worthy",
    icon: "minecraft:zombie_head",
    head: Some("minecraft:zombie_head"),
    tier: advancements::Tier::MobBoss,
    encounter: advancements::Encounter::Rite {
        grid: RITE,
        note: &[
            "Lay it flat on the ground",
            "Drop 64 at the center (one by one is fine)",
        ],
        offering: Some((ROTTEN_FLESH, OFFERING_COUNT)),
    },
};

/// Its config file's default text.
pub fn config_text() -> String {
    let mut text = String::from(
        "# The Hollow Lord, an undead lord in old diamond armor.\n\
         # Saved changes apply within a second.\n\n[boss]\n",
    );
    text.push_str(&health::config(FIGHT_SCALE));
    text.push_str(&cadence::CONFIG);
    text.push_str(armor::CONFIG);
    text.push_str(Tuning::BOSS_TEXT);
    for phase in &PHASES {
        text.push('\n');
        text.push_str(&phase.config());
    }
    for section in [
        cleave::CONFIG,
        scepter::CONFIG,
        pull::CONFIG,
        audience::CONFIG,
        fall::CONFIG,
    ] {
        text.push('\n');
        text.push_str(section);
    }
    text
}

/// Whether `id` is the rite's zombie (the marker tag), not a natural one.
pub fn is_marked(host: &dyn Host, id: u32) -> bool {
    crate::common::phases::is_marked(host, id, MARKER_TAG)
}

/// Rites whose offering landed, waking the lord.
static PENDING: Mutex<Vec<(String, [i32; 3])>> = Mutex::new(Vec::new());

/// How long the lord's arrival plays, and how many flesh pieces reconstruct it.
const SPAWN_TICKS: i32 = 100;
const SPAWN_FLESH: usize = 18;
/// The body points the flesh pieces pull into, relative to the altar's middle.
const BODY: [[f64; 3]; 6] = [
    [0.0, 4.0, 0.0],  // head
    [0.0, 2.6, 0.0],  // chest
    [-0.9, 2.5, 0.0], // left arm
    [0.9, 2.5, 0.0],  // right arm
    [-0.35, 1.0, 0.0], // left leg
    [0.35, 1.0, 0.0],  // right leg
];

/// An arrival playing: the flesh pulling the body together, then the lord.
struct Spawning {
    dimension: String,
    at: [i32; 3],
    tick: i32,
    pieces: Vec<u32>,
}

static SPAWNING: Mutex<Vec<Spawning>> = Mutex::new(Vec::new());

/// The death burst: the body implodes, then the flesh scatters.
const DEATH_IMPLODE: i32 = 15;
const DEATH_EXPLODE: i32 = 35;
const DEATH_FLESH: usize = 24;

struct DeathBurst {
    dimension: String,
    center: [f64; 3],
    tick: i32,
    pieces: Vec<u32>,
}

static DEATHS: Mutex<Vec<DeathBurst>> = Mutex::new(Vec::new());

/// Lords at or below half health: arrows and throwables no longer reach them.
static IMMUNE: Mutex<Vec<u32>> = Mutex::new(Vec::new());

/// Whether the lord is in its half-health state and shrugs off projectiles.
pub fn arrow_immune(id: u32) -> bool {
    IMMUNE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .contains(&id)
}

fn set_immune(id: u32, on: bool) {
    let mut immune = IMMUNE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if on {
        if !immune.contains(&id) {
            immune.push(id);
        }
    } else {
        immune.retain(|other| *other != id);
    }
}

/// A dropped rotten flesh offering, still falling or resting, and ticks left to find its altar.
struct Offering {
    entity: u32,
    dimension: String,
    ticks: i32,
}

static OFFERINGS: Mutex<Vec<Offering>> = Mutex::new(Vec::new());

/// A piece of the offering joined a level: watch it fall, in case it lands on an altar.
pub fn on_item(host: &mut dyn ServerHost, entity: EntityRef, dimension: &str) {
    let Some(item) = host.item_entity(entity) else {
        return;
    };
    let Some(stack) = item.stack(&*host) else {
        return;
    };
    if stack.item().id(&*host) != ROTTEN_FLESH {
        return;
    }
    OFFERINGS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .push(Offering {
            entity: entity.id(),
            dimension: dimension.to_owned(),
            ticks: 600,
        });
}

/// The server tick: let a dropped offering find its altar, then summon what it woke.
pub fn tick_offerings(host: &mut dyn ServerHost) {
    let offerings = {
        let mut offerings = OFFERINGS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        std::mem::take(&mut *offerings)
    };
    let mut keep = Vec::new();
    for mut offering in offerings {
        offering.ticks -= 1;
        if offering.ticks <= 0 {
            continue;
        }
        let Some(entity) = host.entity(offering.entity) else {
            continue;
        };
        let Some(at) = entity.position(&*host) else {
            continue;
        };
        let pos = [
            at[0].floor() as i32,
            at[1].floor() as i32,
            at[2].floor() as i32,
        ];
        let Some(level) = host.level(&offering.dimension) else {
            continue;
        };
        if altar_at(&*host, level, pos) {
            let (total, flesh) = altar_flesh(host, level, pos);
            if total >= OFFERING_COUNT {
                for entity in flesh {
                    entity.discard(host);
                }
                PENDING
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .push((offering.dimension, pos));
                continue;
            }
        }
        keep.push(offering);
    }
    OFFERINGS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .extend(keep);
}

/// Whether the eight blocks of the altar are around `at` (the middle holds the offering).
fn altar_at(host: &dyn Host, level: LevelRef, at: [i32; 3]) -> bool {
    let block_at = |dx: i32, dz: i32| {
        level
            .block(host, [at[0] + dx, at[1], at[2] + dz])
            .map(|block| block.id(host))
    };
    let sides = [
        (1, 0, RITE[1][2]),
        (-1, 0, RITE[1][0]),
        (0, 1, RITE[2][1]),
        (0, -1, RITE[0][1]),
        (1, 1, RITE[2][2]),
        (1, -1, RITE[0][2]),
        (-1, 1, RITE[2][0]),
        (-1, -1, RITE[0][0]),
    ];
    sides.iter().all(|&(dx, dz, expected)| {
        let Some(expected) = expected else {
            return false;
        };
        block_at(dx, dz).is_some_and(|id| id == expected)
    })
}

/// The rotten flesh items resting in the altar's middle, and how many they hold together.
fn altar_flesh(host: &mut dyn ServerHost, level: LevelRef, at: [i32; 3]) -> (u32, Vec<EntityRef>) {
    let min = [
        f64::from(at[0]) - 0.5,
        f64::from(at[1]) - 0.5,
        f64::from(at[2]) - 0.5,
    ];
    let max = [
        f64::from(at[0]) + 1.5,
        f64::from(at[1]) + 1.5,
        f64::from(at[2]) + 1.5,
    ];
    let mut total = 0;
    let mut flesh = Vec::new();
    for entity in level.entities_in(&*host, min, max).unwrap_or_default() {
        let Some(item) = host.item_entity(entity) else {
            continue;
        };
        let Some(stack) = item.stack(&*host) else {
            continue;
        };
        if stack.item().id(&*host) == ROTTEN_FLESH {
            total += stack.count();
            flesh.push(entity);
        }
    }
    (total, flesh)
}

/// The server tick: begin the arrival of every lord whose rite completed.
pub fn tick_rites(host: &mut dyn ServerHost) {
    let pending = {
        let mut pending = PENDING
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        std::mem::take(&mut *pending)
    };
    for (dimension, at) in pending {
        start_spawning(host, &dimension, at);
    }
}

/// The altar's flesh rises and pulls a giant body together, then the lord tears in.
fn start_spawning(host: &mut dyn ServerHost, dimension: &str, at: [i32; 3]) {
    // The altar is spent before the arrival begins; the flesh rises from the bare ground.
    consume_altar(host, dimension, at);
    let center = [
        f64::from(at[0]) + 0.5,
        f64::from(at[1]) + 0.5,
        f64::from(at[2]) + 0.5,
    ];
    let mut pieces = Vec::new();
    for index in 0..SPAWN_FLESH {
        let here = flesh_start(center, index);
        let mut nbt = fx::item_display("minecraft:rotten_flesh", 1.2, 0, 0);
        nbt.insert("Glowing".into(), Tag::Byte(0));
        if let Some(id) = fx::summon_helper(host, dimension, "minecraft:item_display", here, nbt) {
            pieces.push(id);
        }
    }
    if let Some(level) = host.level(dimension) {
        fx::sound(
            host,
            level,
            "minecraft:entity.warden.heartbeat",
            center,
            3.0,
            0.5,
        );
        fx::sound(
            host,
            level,
            "minecraft:block.slime_block.place",
            center,
            2.0,
            0.5,
        );
    }
    SPAWNING
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .push(Spawning {
            dimension: dimension.to_owned(),
            at,
            tick: 0,
            pieces,
        });
}

/// Where a flesh piece first tears out of the ground.
fn flesh_start(center: [f64; 3], index: usize) -> [f64; 3] {
    let angle = index as f64 / SPAWN_FLESH as f64 * std::f64::consts::TAU + 0.7;
    let radius = 1.3 + (index % 4) as f64 * 0.28;
    [
        center[0] + angle.cos() * radius,
        center[1] - 1.3 + (index % 5) as f64 * 0.22,
        center[2] + angle.sin() * radius,
    ]
}

/// Where it belongs in the reconstructed body.
fn flesh_target(center: [f64; 3], index: usize) -> [f64; 3] {
    let body = BODY[index % BODY.len()];
    let jitter =
        |salt: usize, modulus: usize| ((index * salt) % modulus) as f64 / modulus as f64 - 0.5;
    [
        center[0] + body[0] + jitter(37, 7) * 0.4,
        center[1] + body[1] + jitter(53, 5) * 0.4,
        center[2] + body[2] + jitter(71, 7) * 0.4,
    ]
}

/// A cosmetic lightning strike: electric sparks from above and a thunder crack. It never
/// touches blocks or health — the rite must not kill the one who built it.
fn ritual_lightning(
    host: &mut dyn ServerHost,
    level: LevelRef,
    center: [f64; 3],
    angle: f64,
    final_strike: bool,
) {
    let radius = if final_strike { 0.0 } else { 5.0 };
    let at = [
        center[0] + angle.cos() * radius,
        center[1],
        center[2] + angle.sin() * radius,
    ];
    if let Some(particles) = fx::particles() {
        let top = [at[0], at[1] + 16.0, at[2]];
        let bottom = [at[0], at[1] + 0.3, at[2]];
        let column = fx::line(top, bottom, 28);
        fx::points(host, level, particles.electric_spark, &column);
        fx::burst(
            host,
            level,
            particles.large_smoke,
            bottom,
            [0.8; 3],
            0.05,
            25,
        );
        fx::burst(host, level, particles.explosion, bottom, [0.5; 3], 0.0, 2);
    }
    fx::sound(
        host,
        level,
        "minecraft:entity.lightning_bolt.thunder",
        at,
        4.5,
        0.7,
    );
    fx::sound(
        host,
        level,
        "minecraft:entity.lightning_bolt.impact",
        at,
        2.5,
        0.6,
    );
}

/// Tick the arrivals: the flesh pulls the body together, then the lord tears out.
pub fn tick_spawning(host: &mut dyn ServerHost) {
    let spawning = {
        let mut spawning = SPAWNING
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        std::mem::take(&mut *spawning)
    };
    let mut keep = Vec::new();
    for mut spawn in spawning {
        spawn.tick += 1;
        let center = [
            f64::from(spawn.at[0]) + 0.5,
            f64::from(spawn.at[1]) + 0.5,
            f64::from(spawn.at[2]) + 0.5,
        ];
        let p = (spawn.tick as f64 / SPAWN_TICKS as f64).min(1.0);
        let pull = p * p;
        for (index, id) in spawn.pieces.iter().enumerate() {
            let start = flesh_start(center, index);
            let target = flesh_target(center, index);
            let wobble = (1.0 - pull) * 0.6;
            let angle = index as f64 / SPAWN_FLESH as f64 * std::f64::consts::TAU
                + spawn.tick as f64 * 0.22;
            let at = [
                start[0] + (target[0] - start[0]) * pull + angle.cos() * wobble,
                start[1] + (target[1] - start[1]) * pull,
                start[2] + (target[2] - start[2]) * pull + angle.sin() * wobble,
            ];
            if let Some(display) = host.entity(*id) {
                display.teleport_to(
                    host,
                    at,
                    Some([spawn.tick as f32 * 20.0 + index as f32 * 40.0, 0.0]),
                );
            }
        }
        if let Some(level) = host.level(&spawn.dimension) {
            if let Some(particles) = fx::particles() {
                if spawn.tick % 3 == 0 {
                    fx::burst(
                        host,
                        level,
                        particles.soul,
                        center,
                        [1.8, 1.0, 1.8],
                        0.03,
                        6,
                    );
                }
                if spawn.tick % 10 == 0 {
                    let points: Vec<[f64; 3]> = BODY
                        .iter()
                        .map(|body| {
                            [
                                center[0] + body[0],
                                center[1] + body[1],
                                center[2] + body[2],
                            ]
                        })
                        .collect();
                    fx::points(host, level, particles.soul, &points);
                }
            }
            if spawn.tick % 15 == 0 && spawn.tick < SPAWN_TICKS {
                let angle = spawn.tick as f64 / 15.0 * 2.4 + 0.6;
                ritual_lightning(host, level, center, angle, false);
            }
            if spawn.tick % 20 == 0 {
                fx::sound(
                    host,
                    level,
                    "minecraft:entity.warden.heartbeat",
                    center,
                    2.5,
                    0.5 + p as f32 * 0.4,
                );
                fx::sound(
                    host,
                    level,
                    "minecraft:block.slime_block.place",
                    center,
                    1.8,
                    0.6,
                );
            }
            if spawn.tick >= SPAWN_TICKS {
                let feet = [center[0], f64::from(spawn.at[1]) + 1.0, center[2]];
                let _ = host.summon(&spawn.dimension, KIND, feet, summon_nbt());
                for id in spawn.pieces.drain(..) {
                    fx::discard_helper(host, id);
                }
                ritual_lightning(host, level, center, 0.0, true);
                if let Some(particles) = fx::particles() {
                    fx::burst(
                        host,
                        level,
                        particles.large_smoke,
                        center,
                        [2.2; 3],
                        0.1,
                        80,
                    );
                    fx::burst(host, level, particles.soul, center, [1.8; 3], 0.1, 50);
                    fx::burst(host, level, particles.explosion, center, [1.0; 3], 0.0, 3);
                }
                continue;
            }
        }
        keep.push(spawn);
    }
    SPAWNING
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .extend(keep);
}

/// The lord dies: the body collapses inward, then bursts into rotten flesh.
fn start_death(cx: &mut Ctx<'_>) {
    let Some(at) = cx.position() else {
        return;
    };
    let center = [at[0], at[1] + 2.0, at[2]];
    let mut pieces = Vec::new();
    for index in 0..DEATH_FLESH {
        let angle = index as f64 / DEATH_FLESH as f64 * std::f64::consts::TAU;
        let here = [
            center[0] + angle.cos() * 1.7,
            center[1] + (index % 5) as f64 * 0.42,
            center[2] + angle.sin() * 1.7,
        ];
        let mut nbt = fx::item_display("minecraft:rotten_flesh", 0.9, 0, 0);
        nbt.insert("Glowing".into(), Tag::Byte(0));
        if let Some(id) =
            fx::summon_helper(cx.host, cx.dimension, "minecraft:item_display", here, nbt)
        {
            pieces.push(id);
        }
    }
    if let Some(particles) = fx::particles() {
        fx::burst(cx.host, cx.level, particles.soul, center, [1.4; 3], 0.1, 50);
    }
    fx::sound(
        cx.host,
        cx.level,
        "minecraft:entity.warden.heartbeat",
        center,
        3.0,
        0.5,
    );
    DEATHS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .push(DeathBurst {
            dimension: cx.dimension.to_owned(),
            center,
            tick: 0,
            pieces,
        });
}

/// Tick the death bursts: the flesh pulls in, then scatters and is cleaned away.
pub fn tick_deaths(host: &mut dyn ServerHost) {
    let deaths = {
        let mut deaths = DEATHS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        std::mem::take(&mut *deaths)
    };
    let mut keep = Vec::new();
    for mut death in deaths {
        death.tick += 1;
        let t = death.tick;
        for (index, id) in death.pieces.iter().enumerate() {
            let angle = index as f64 / DEATH_FLESH as f64 * std::f64::consts::TAU;
            let at = if t <= DEATH_IMPLODE {
                let p = t as f64 / DEATH_IMPLODE as f64;
                [
                    death.center[0] + angle.cos() * 1.7 * (1.0 - p),
                    death.center[1] + (index % 5) as f64 * 0.42 * (1.0 - p),
                    death.center[2] + angle.sin() * 1.7 * (1.0 - p),
                ]
            } else {
                let e = (t - DEATH_IMPLODE) as f64;
                let speed = 0.25 + (index % 4) as f64 * 0.12;
                let up = 0.15 + (index % 3) as f64 * 0.1;
                [
                    death.center[0] + angle.cos() * speed * e,
                    death.center[1] + up * e - 0.015 * e * e,
                    death.center[2] + angle.sin() * speed * e,
                ]
            };
            if let Some(display) = host.entity(*id) {
                display.teleport_to(host, at, Some([t as f32 * 30.0 + index as f32 * 17.0, 0.0]));
            }
        }
        if death.tick >= DEATH_IMPLODE + DEATH_EXPLODE {
            // The burst is over: clean its flesh away even if its dimension has unloaded.
            for id in death.pieces.drain(..) {
                fx::discard_helper(host, id);
            }
            if let Some(level) = host.level(&death.dimension)
                && let Some(particles) = fx::particles()
            {
                fx::burst(
                    host,
                    level,
                    particles.large_smoke,
                    death.center,
                    [1.5; 3],
                    0.05,
                    40,
                );
            }
            continue;
        }
        if let Some(level) = host.level(&death.dimension) {
            if death.tick == DEATH_IMPLODE {
                if let Some(particles) = fx::particles() {
                    fx::burst(
                        host,
                        level,
                        particles.large_smoke,
                        death.center,
                        [1.3; 3],
                        0.1,
                        60,
                    );
                    fx::burst(host, level, particles.soul, death.center, [1.5; 3], 0.1, 50);
                }
                fx::sound(
                    host,
                    level,
                    "minecraft:entity.generic.explode",
                    death.center,
                    4.0,
                    0.6,
                );
                fx::sound(
                    host,
                    level,
                    "minecraft:entity.zombie.death",
                    death.center,
                    2.5,
                    0.5,
                );
            }
        }
        keep.push(death);
    }
    DEATHS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .extend(keep);
}

/// Take every altar block that is still part of the rite.
fn consume_altar(host: &mut dyn ServerHost, dimension: &str, [x, y, z]: [i32; 3]) {
    let Some(level) = host.level(dimension) else {
        return;
    };
    for (row, cells) in RITE.iter().enumerate() {
        for (col, expected) in cells.iter().enumerate() {
            let Some(expected) = expected else {
                continue;
            };
            let pos = [x + col as i32 - 1, y, z + row as i32 - 1];
            let current = level.block(&*host, pos).map(|block| block.id(&*host));
            if current.as_deref() == Some(*expected) {
                level.remove_block(host, pos, false);
            }
        }
    }
}

/// The server is stopping: a rite not yet summoned goes with the world it was built in, and
/// an arrival or a death burst still playing has its flesh removed (a crash's leftovers are
/// swept on the next start).
pub fn forget_rites(host: &mut dyn ServerHost) {
    // Take the pieces out under the locks, then discard them after: a host call can fire
    // another hook, and a lock held across one would be taken twice.
    let (mut spawning, mut deaths) = {
        let mut spawning = SPAWNING
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut deaths = DEATHS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        (std::mem::take(&mut *spawning), std::mem::take(&mut *deaths))
    };
    for burst in &mut spawning {
        for id in burst.pieces.drain(..) {
            fx::discard_helper(host, id);
        }
    }
    for burst in &mut deaths {
        for id in burst.pieces.drain(..) {
            fx::discard_helper(host, id);
        }
    }
    PENDING
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clear();
    OFFERINGS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clear();
    IMMUNE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clear();
}

/// The summoned zombie, kept out of the level's natural despawns and tagged as the lord.
fn summon_nbt() -> Compound {
    let Tag::Compound(nbt) = fx::compound(vec![
        ("PersistenceRequired", Tag::Byte(1)),
        ("Tags", Tag::List(vec![fx::string(MARKER_TAG)])),
    ]) else {
        unreachable!()
    };
    nbt
}

/// A piece of the diamond set, with Protection V and Unbreaking I, worn down to `remaining`.
fn armored(host: &mut dyn ServerHost, id: &str, remaining: f64) -> Option<ItemStack> {
    let id = Identifier::parse(id).ok()?;
    let mut piece = ItemStack::of(host.item_key(&id)?);
    let enchantments = fx::compound(vec![
        ("minecraft:protection", Tag::Int(5)),
        ("minecraft:unbreaking", Tag::Int(1)),
    ]);
    let Tag::Compound(patch) = fx::compound(vec![("minecraft:enchantments", enchantments)]) else {
        unreachable!()
    };
    let _ = piece.set_components(patch);
    worn_down(host, &mut piece, remaining);
    Some(piece)
}

/// The diamond sword, worn down to 20%.
fn weapon(host: &mut dyn ServerHost) -> Option<ItemStack> {
    let id = Identifier::parse("minecraft:diamond_sword").ok()?;
    let mut sword = ItemStack::of(host.item_key(&id)?);
    worn_down(host, &mut sword, SWORD_REMAINING);
    Some(sword)
}

/// The face beneath the helm: a zombie head, which the sun's burn sees as a head slot item it
/// cannot damage, so it never catches fire once the helmet is gone.
fn face(host: &mut dyn ServerHost) -> Option<ItemStack> {
    let id = Identifier::parse("minecraft:zombie_head").ok()?;
    Some(ItemStack::of(host.item_key(&id)?))
}

/// Sets `stack`'s damage so `remaining` of its maximum durability is left.
fn worn_down(host: &mut dyn ServerHost, stack: &mut ItemStack, remaining: f64) {
    let Some(max) = host.max_damage(stack.item()) else {
        return;
    };
    if max == 0 {
        return;
    }
    let damage = ((1.0 - remaining.clamp(0.0, 1.0)) * f64::from(max)).round() as u32;
    stack.set_damage(damage.min(max - 1));
}


/// The `[boss]` values its rhythm needs.
struct Settings {
    cadence: cadence::Settings,
    armor: armor::Settings,
    tuning: Tuning,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(NAME);
        Self {
            cadence: cadence::Settings::load(&values),
            armor: armor::Settings::load(&values),
            tuning: Tuning::load(&values),
        }
    }
}

/// Every number that shapes the fight, loaded from the boss file so it can be retuned without a
/// rebuild. Particle counts and colours stay in code: they are the look, not the fight.
#[derive(Clone)]
pub struct Tuning {
    pub melee_damage: f64,
    pub base_armor: f64,
    pub base_toughness: f64,
    pub knockback: f64,
    pub enrage_below: f32,
    pub recovery_seconds: f64,
}

impl Tuning {
    const BOSS_TEXT: &str = "# The lord's own tuning.
melee_damage = 18
base_armor = 10
base_toughness = 4
knockback_resistance = 1.0
enrage_below_health = 0.5
# Seconds he stands open after a move: the window to punish him.
recovery_seconds = 1.2
";

    fn load(values: &config::Values) -> Self {
        Self {
            melee_damage: values.ranged("boss.melee_damage", 18.0, 0.0, 100.0),
            base_armor: values.ranged("boss.base_armor", 10.0, 0.0, 30.0),
            base_toughness: values.ranged("boss.base_toughness", 4.0, 0.0, 20.0),
            knockback: values.ranged("boss.knockback_resistance", 1.0, 0.0, 1.0),
            enrage_below: values.ranged("boss.enrage_below_health", 0.5, 0.1, 1.0) as f32,
            recovery_seconds: values.ranged("boss.recovery_seconds", 1.2, 0.0, 30.0),
        }
    }

    fn recovery_ticks(&self) -> i32 {
        (self.recovery_seconds * 20.0).round().max(1.0) as i32
    }
}

enum State {
    /// Vanilla zombie AI, waiting to act.
    Idle { cooldown: i32 },
    /// A signature move is running; he stands still and commands it.
    Attacking(Box<dyn Attack>),
    /// The opening after a move: he stands open.
    Recovering { left: i32 },
    /// Arriving into the second phase out of the rift: invulnerable, no attacks.
    Rising { tick: i32 },
    Dead,
}

pub struct Zombie {
    id: u32,
    /// The first tick is still to come: make it persistent and mark its phase.
    loaded: bool,
    /// It died; its bar and armor are gone, and no more ticking is needed.
    dead: bool,
    /// Which phase the fight is in (0: The Hollow Lord, 1: The Lord of Echoes).
    phase: usize,
    /// The arrival roar has played.
    roared: bool,
    /// Its phase, read from the config again every so often so edits apply.
    cached: Option<(usize, Arc<Phase>)>,
    cache_in: i32,
    bar: Bar,
    /// Its damage scale, from the phase and the players in the fight (`common::health`).
    scaling: health::Scaling,
    /// Ticks to setting its size and name again.
    size_in: i32,
    /// Ticks to the sun shield's next ring, and the ring's turn.
    shield_in: i32,
    shield_phase: f64,
    /// Which armor slots were still worn at the last check.
    worn: [bool; 4],
    /// Its health last tick, to see a hit land and wear the armor.
    last_health: f32,
    /// The gear's own randomness (the initial wear and Unbreaking).
    rng: Rng,
    state: State,
    /// Ticks the current ability has run (watchdog).
    attack_ticks: i32,
    settings: Settings,
    cadence: Cadence,
    /// Whether we paused its AI (the signature moves).
    paused: bool,
    /// The last player it went for, less likely next time.
    last_target: Option<u32>,
    /// The last signature move's index, less likely to repeat.
    last_ability: Option<usize>,
    /// Sovereign's Fall (the half-health transition) has happened in this phase.
    fallen: bool,
    /// Below half health: extra armor, an aura, and no projectiles.
    armor: Armor,
    immune: bool,
    aura_in: i32,
    aura_phase: f64,
    /// Set the tick he loses health, read by Audience (an interrupt) and others.
    taken_hit: Arc<AtomicBool>,
}

impl Zombie {
    pub fn new(id: u32) -> Self {
        Self {
            id,
            loaded: false,
            dead: false,
            phase: 0,
            roared: false,
            cached: None,
            cache_in: 0,
            bar: Bar::default(),
            scaling: health::Scaling::with_scale(NAME, REACH, FIGHT_SCALE),
            size_in: 0,
            shield_in: 0,
            shield_phase: 0.0,
            worn: [false; 4],
            last_health: 0.0,
            rng: Rng::new(u64::from(id)),
            attack_ticks: 0,
            state: State::Idle {
                cooldown: FIRST_COOLDOWN,
            },
            settings: Settings::load(),
            cadence: Cadence::default(),
            paused: false,
            last_target: None,
            last_ability: None,
            fallen: false,
            armor: Armor::default(),
            immune: false,
            aura_in: 0,
            aura_phase: 0.0,
            taken_hit: Arc::new(AtomicBool::new(false)),
        }
    }

    fn current_phase(&mut self) -> Arc<Phase> {
        self.cache_in -= 1;
        match &self.cached {
            Some((index, phase)) if *index == self.phase && self.cache_in > 0 => phase.clone(),
            _ => {
                let index = self.phase.min(PHASES.len() - 1);
                let phase = Arc::new(phases::load_all(&PHASES, NAME).swap_remove(index));
                self.cached = Some((self.phase, phase.clone()));
                self.cache_in = 20;
                phase
            }
        }
    }

    /// The first tick: persistence, the saved phase a reload resumes (or phase 0 and its
    /// arrival), fresh gear for a phase that rose out of the rift, and the ward.
    fn load(&mut self, cx: &mut Ctx<'_>) {
        self.loaded = true;
        let rising = phases::take_rising(cx.host, cx.entity);
        cx.entity.merge_nbt(cx.host, fx::persistent());
        let saved = phases::saved_phase(&*cx.host, cx.entity);
        match saved {
            Some(index) => self.phase = index.min(PHASES.len() - 1),
            None => {
                self.phase = 0;
                phases::mark_phase(cx.host, cx.entity, 0);
            }
        }
        // A phase entity summoned by the false end is fresh: its gear must go on again.
        if rising || saved.is_none() {
            self.dress(cx);
        } else {
            self.adopt_gear(cx);
        }
        self.resistance(cx);
        cx.living.set_attribute_base(
            cx.host,
            "minecraft:attack_damage",
            self.settings.tuning.melee_damage,
        );
        // A helm that broke before the reload leaves the face bare; keep the sun off it.
        if !self.worn[0] {
            self.show_face(cx);
        }
        let phase = self.current_phase();
        phases::apply_name(cx.host, cx.entity, &phase);
        phases::apply_size(cx.host, cx.living, &phase);
        if rising {
            // No greeting: the rift's arrival plays instead.
            self.roared = true;
            self.state = State::Rising { tick: 0 };
            self.set_paused(cx.host, true);
        } else if saved.is_none() {
            // Just summoned: its arrival roar plays on the first tick.
            self.roared = false;
        } else {
            // A reload mid-fight: no greeting again.
            self.roared = true;
        }
        self.last_health = cx.living.health(&*cx.host).unwrap_or(0.0);
    }

    /// A fresh lord: the armor he died in, each piece at its own low durability (5–15%),
    /// and his sword at 20%.
    fn dress(&mut self, cx: &mut Ctx<'_>) {
        for (index, &(id, slot)) in ARMOR.iter().enumerate() {
            let remaining =
                ARMOR_REMAINING_MIN + self.rng.unit() * (ARMOR_REMAINING_MAX - ARMOR_REMAINING_MIN);
            if let Some(piece) = armored(cx.host, id, remaining) {
                let _ = cx.living.set_equipment(cx.host, slot, Some(piece));
                self.worn[index] = true;
            }
        }
        if let Some(sword) = weapon(cx.host) {
            let _ = cx
                .living
                .set_equipment(cx.host, EquipmentSlot::MainHand, Some(sword));
        }
    }

    /// A reload: whatever survived the fight is still worn; nothing is re-fitted.
    fn adopt_gear(&mut self, cx: &mut Ctx<'_>) {
        for (index, &(id, slot)) in ARMOR.iter().enumerate() {
            self.worn[index] = cx
                .living
                .equipment(&*cx.host, slot)
                .is_some_and(|item| item.item().id(&*cx.host) == id);
        }
    }

    /// The face under the helm: a zombie head, a non-damageable head slot item, so the sun
    /// cannot set it alight once the helmet is gone.
    fn show_face(&mut self, cx: &mut Ctx<'_>) {
        if cx
            .living
            .equipment(&*cx.host, EquipmentSlot::Head)
            .is_some()
        {
            return;
        }
        if let Some(face) = face(cx.host) {
            let _ = cx
                .living
                .set_equipment(cx.host, EquipmentSlot::Head, Some(face));
        }
    }

    /// The fire ward: fire resistance, so neither fire nor lava can hurt it.
    fn resistance(&mut self, cx: &mut Ctx<'_>) {
        // The hide beneath the plates: armor that survives every broken piece.
        let (armor, toughness) = crate::common::health::boss_hide(
            NAME,
            self.settings.tuning.base_armor,
            self.settings.tuning.base_toughness,
        );
        cx.living
            .set_attribute_base(cx.host, "minecraft:armor", armor);
        cx.living.set_attribute_base(
            cx.host,
            "minecraft:armor_toughness",
            toughness,
        );
        cx.living.set_attribute_base(
            cx.host,
            "minecraft:knockback_resistance",
            self.settings.tuning.knockback,
        );
        let Some(effect) = cx.host.effect_key("minecraft:fire_resistance") else {
            return;
        };
        let resistance = ActiveEffect::new(effect, -1, 0, true, false, false);
        cx.living.add_effect(cx.host, &resistance);
    }

    /// An armor piece that was worn and is now gone broke; say its line.
    fn check_breaks(&mut self, cx: &mut Ctx<'_>) {
        for (index, &(_, slot)) in ARMOR.iter().enumerate() {
            if !self.worn[index] {
                continue;
            }
            if cx.living.equipment(&*cx.host, slot).is_none() {
                self.worn[index] = false;
                self.say(cx, BREAK_LINES[index]);
                if index == 0 {
                    self.show_face(cx);
                }
            }
        }
    }

    /// A hit landed: every worn armor piece loses some of what little durability it has left.
    fn wear_armor(&mut self, cx: &mut Ctx<'_>) {
        for (index, &(_, slot)) in ARMOR.iter().enumerate() {
            if !self.worn[index] {
                continue;
            }
            let Some(mut piece) = cx.living.equipment(&*cx.host, slot) else {
                self.worn[index] = false;
                self.say(cx, BREAK_LINES[index]);
                if index == 0 {
                    self.show_face(cx);
                }
                continue;
            };
            // Unbreaking I turns aside half of the wear.
            if self.rng.unit() < 0.5 {
                continue;
            }
            let Some(max) = cx.host.max_damage(piece.item()) else {
                continue;
            };
            let damage = piece.damage().saturating_add(ARMOR_WEAR);
            if damage >= max {
                let _ = cx.living.set_equipment(cx.host, slot, None);
                self.worn[index] = false;
                self.say(cx, BREAK_LINES[index]);
                if index == 0 {
                    self.show_face(cx);
                }
            } else {
                piece.set_damage(damage);
                let _ = cx.living.set_equipment(cx.host, slot, Some(piece));
            }
        }
    }

    /// The sword wears as he fights; at 0 it shatters.
    fn wear_sword(&mut self, cx: &mut Ctx<'_>) {
        if cx.target_position(5.5).is_none() {
            return;
        }
        let Some(mut sword) = cx.living.equipment(&*cx.host, EquipmentSlot::MainHand) else {
            return;
        };
        if sword.item().id(&*cx.host) != "minecraft:diamond_sword" {
            return;
        }
        let Some(max) = cx.host.max_damage(sword.item()) else {
            return;
        };
        let damage = sword.damage().saturating_add(SWORD_WEAR);
        if damage >= max {
            let _ = cx
                .living
                .set_equipment(cx.host, EquipmentSlot::MainHand, None);
            self.say(cx, SWORD_LINE);
        } else {
            sword.set_damage(damage);
            let _ = cx
                .living
                .set_equipment(cx.host, EquipmentSlot::MainHand, Some(sword));
        }
    }

    fn say(&self, cx: &mut Ctx<'_>, line: &str) {
        speech::say(cx.host, cx.entity, REACH, OWN_NAME, line, "dark_red");
    }

    /// The arrival: a deep roar and a burst of dead-air.
    fn roar(&mut self, cx: &mut Ctx<'_>) {
        let Some(at) = cx.eyes() else {
            return;
        };
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.wither.spawn",
            at,
            4.0,
            0.6,
        );
        if let Some(particles) = fx::particles() {
            fx::burst(
                cx.host,
                cx.level,
                particles.large_smoke,
                at,
                [1.6; 3],
                0.1,
                50,
            );
            fx::burst(cx.host, cx.level, particles.soul, at, [1.2; 3], 0.1, 34);
        }
    }

    /// The sun shield: a dark canopy of smoke over its head. Sunlight can't hurt it
    /// (`living_incoming_damage` refuses `on_fire`), and this is what keeps it off.
    fn tick_shield(&mut self, cx: &mut Ctx<'_>) {
        self.shield_in -= 1;
        if self.shield_in > 0 {
            return;
        }
        self.shield_in = SHIELD_EVERY;
        let Some(feet) = cx.position() else {
            return;
        };
        let Some(particles) = fx::particles() else {
            return;
        };
        self.shield_phase += 0.22;
        let center = [feet[0], feet[1] + SHIELD_Y, feet[2]];
        let outer = fx::ring(center, SHIELD_RADIUS, 12, self.shield_phase);
        let inner = fx::ring(center, SHIELD_RADIUS * 0.55, 6, -self.shield_phase);
        fx::points(cx.host, cx.level, particles.large_smoke, &outer);
        fx::points(cx.host, cx.level, particles.smoke, &inner);
    }

    /// The half-health aura: slow soul-fire and sculk rings turning around the body.
    fn aura(&mut self, cx: &mut Ctx<'_>) {
        self.aura_in -= 1;
        if self.aura_in > 0 {
            return;
        }
        self.aura_in = 3;
        self.aura_phase += 0.28;
        let Some(particles) = fx::particles() else {
            return;
        };
        let Some(feet) = cx.position() else {
            return;
        };
        let chest = lift(feet, 2.2);
        let low = fx::ring(lift(chest, -1.2), 1.6, 24, self.aura_phase);
        fx::points(cx.host, cx.level, particles.soul_fire_flame, &low);
        let high = fx::ring(lift(chest, 0.8), 1.1, 16, -self.aura_phase);
        fx::points(cx.host, cx.level, particles.sculk_soul, &high);
    }

    /// Pauses or resumes its vanilla AI (the signature moves).
    fn set_paused(&mut self, host: &mut dyn ServerHost, paused: bool) {
        if self.paused == paused {
            return;
        }
        if let Some(mob) = host.entity(self.id).and_then(|entity| host.mob(entity)) {
            let _ = mob.set_ai_paused(host, paused);
        }
        self.paused = paused;
    }

    fn next_cooldown(&mut self, fraction: f32) -> i32 {
        let rate = if fraction <= self.settings.tuning.enrage_below {
            1.3
        } else if self.phase > 0 {
            1.12
        } else {
            1.0
        };
        self.cadence
            .next(&mut self.rng, &self.settings.cadence, rate)
    }

    /// Picks the next signature move. Phase 1 (The Hollow Lord): Hollow Cleave, Hollow Scepter
    /// and Audience while no court is up; phase 2 (The Lord of Echoes): the full court, with
    /// Soul Pull joining in. Weighted, never the same move twice in a row if it can help it.
    /// With nobody close he holds back and lets his vanilla AI close in.
    fn start_attack(&mut self, cx: &mut Ctx<'_>) -> Option<Box<dyn Attack>> {
        if cx.victims(ATTACK_RANGE).is_empty() {
            return None;
        }
        let target = cx.pick_target(&mut self.rng, REACH, self.last_target)?;
        self.last_target = Some(target.id());
        let low = cx.health_fraction() <= self.settings.tuning.enrage_below;
        let court_live = court::active(cx);
        let mut options: Vec<(usize, f64)> = vec![(0, 1.0), (1, 1.0)];
        if self.phase > 0 {
            options.push((2, 0.85));
        }
        if !court_live {
            options.push((3, 1.0));
        }
        if low {
            for (index, weight) in options.iter_mut() {
                if *index == 0 || *index == 1 {
                    *weight *= 1.15;
                }
            }
        }
        if let Some(last) = self.last_ability {
            for (index, weight) in options.iter_mut() {
                if *index == last {
                    *weight *= 0.35;
                }
            }
        }
        let total: f64 = options.iter().map(|(_, w)| *w).sum();
        let mut roll = self.rng.unit() * total;
        let mut pick = options.last().map(|(index, _)| *index).unwrap_or(0);
        for (index, weight) in &options {
            roll -= *weight;
            if roll < 0.0 {
                pick = *index;
                break;
            }
        }
        let attack: Option<Box<dyn Attack>> = match pick {
            0 => cleave::HollowCleave::start(cx, &mut self.rng, Some(target.id()), low)
                .map(|m| Box::new(m) as Box<dyn Attack>),
            1 => scepter::HollowScepter::start(cx, &mut self.rng, Some(target.id()), low)
                .map(|m| Box::new(m) as Box<dyn Attack>),
            2 => pull::SoulPull::start(cx, &mut self.rng, Some(target.id()))
                .map(|m| Box::new(m) as Box<dyn Attack>),
            3 => audience::Audience::start(
                cx,
                &mut self.rng,
                self.taken_hit.clone(),
                self.phase,
            )
            .map(|m| Box::new(m) as Box<dyn Attack>),
            _ => None,
        };
        if attack.is_some() {
            self.last_ability = Some(pick);
        }
        attack
    }

    /// Schedules the next phase's rise out of a rift at the spot he fell.
    fn schedule_next(&mut self, cx: &mut Ctx<'_>) {
        let Some(at) = cx.position() else { return };
        let next = self.phase + 1;
        let all = phases::load_all(&PHASES, NAME);
        let Some(next_phase) = all.get(next) else {
            return;
        };
        // The silence is never the same length twice: 80% to 120% of its configured delay.
        let jitter = (next_phase.delay as f64 * self.rng.range(0.8, 1.2)).round() as i32;
        phases::schedule(Rise {
            dimension: cx.dimension.to_owned(),
            kind: KIND,
            at,
            phase: next,
            delay: jitter.max(40),
            title: next_phase.rise_title.clone(),
            subtitle: next_phase.rise_subtitle.clone(),
            color: next_phase.text_color.clone(),
            reach: REACH,
            titled: false,
            speaker: next_phase.speaker(OWN_NAME).to_owned(),
            line: next_phase.rise_line.clone(),
            spoke: false,
            prelude: Some(Box::new(rise::LordOfEchoes::new())),
        });
    }

    /// It died: its last words, its bar and armor, its court. In phase 1 the false end spends
    /// the fair death and summons the next phase after the rift's silence; in the last phase
    /// it grants its advancement when the kill was fair.
    fn die(&mut self, cx: &mut Ctx<'_>, rises: bool) {
        self.dead = true;
        if let State::Attacking(mut attack) = std::mem::replace(&mut self.state, State::Dead) {
            attack.clean_up(cx.host);
        }
        self.set_paused(cx.host, false);
        self.bar.remove(cx.host);
        health::clear(self.id);
        self.armor.clear(cx.host, self.id);
        set_immune(self.id, false);
        court::clear(cx.host, self.id);
        self.taken_hit.store(false, Ordering::Relaxed);
        start_death(cx);
        let phase = self.current_phase();
        speech::say(
            cx.host,
            cx.entity,
            REACH,
            phase.speaker(OWN_NAME),
            &phase.death_line,
            &phase.text_color,
        );
        let next = self.phase + 1 < PHASES.len() && rises;
        let fair = phases::take_fair(self.id);
        if next {
            // A false end: the fair death is spent here; the Rift opens and its lord rises.
            let _ = fair;
            self.schedule_next(cx);
        } else if fair {
            let earned = advancements::grant(cx.host, cx.entity, REACH, &ADVANCEMENT);
            crate::common::souls_power::granted(cx.host, &earned, crate::bosses::ADVANCEMENTS);
            crate::common::souls_power::announce(cx.host, &earned, &ADVANCEMENT);
        } else {
            advancements::forget(ADVANCEMENT.key);
        }
    }
}

impl Boss for Zombie {
    fn tick(&mut self, cx: &mut Ctx<'_>) {
        if !self.loaded {
            self.load(cx);
        }
        let rises = phases::take_died(self.id);
        let dead = cx
            .living
            .health(&*cx.host)
            .is_some_and(|health| health <= 0.0);
        if (rises || dead) && !self.dead {
            self.die(cx, rises);
        }
        if self.dead {
            return;
        }
        // While a next phase is left, its death brings it.
        phases::guard(self.id, self.phase + 1 < PHASES.len());
        let phase = self.current_phase();
        // Arriving out of the rift as the Lord of Echoes: invulnerable, no attacks, no wear.
        if let State::Rising { tick } = self.state {
            self.set_paused(cx.host, true);
            health::set_invulnerable(self.id);
            self.scaling.refresh();
            crate::common::rise::play_rise(cx, tick, &phase, VOICE, NAME);
            if tick + 1 >= crate::common::rise::RISE_TICKS {
                self.set_paused(cx.host, false);
                self.state = State::Idle {
                    cooldown: FIRST_COOLDOWN / 2,
                };
                self.scaling.refresh();
                phases::apply_size(cx.host, cx.living, &phase);
            } else {
                self.state = State::Rising { tick: tick + 1 };
            }
            self.bar.tick(cx, &phase);
            return;
        }
        // A hit landed: the old armor takes its share of the wear, and the Audience hears it.
        let health = cx.living.health(&*cx.host).unwrap_or(0.0);
        if health < self.last_health - 1e-4 {
            self.wear_armor(cx);
            self.taken_hit.store(true, Ordering::Relaxed);
        }
        self.last_health = health;
        self.bar.tick(cx, &phase);
        // A gimmick attack that shields the boss (its `Attack::shields`): untouchable until it ends.
        if matches!(&self.state, State::Attacking(attack) if attack.shields()) {
            health::set_invulnerable(self.id);
            self.scaling.refresh();
        } else {
            self.scaling.tick(cx, phase.health_share);
        }
        // The court's echoes and courtiers.
        court::tick(cx, &mut self.rng);
        // Its size and name are transient/derived: set them again every second.
        self.size_in -= 1;
        if self.size_in <= 0 {
            self.size_in = 20;
            // Saved config edits apply within a second, like every other boss.
            self.settings = Settings::load();
            // A zombie left in water would become a Drowned; keep its conversion clock at 0.
            // (Before the size: loading the merged data may drop transient modifiers.)
            cx.entity.merge_nbt(cx.host, drowned_reset());
            phases::apply_name(cx.host, cx.entity, &phase);
            phases::apply_size(cx.host, cx.living, &phase);
            self.wear_sword(cx);
        }
        self.check_breaks(cx);
        // The sun never burns through the ward.
        cx.entity.extinguish_fire(cx.host);
        self.tick_shield(cx);
        if !self.roared {
            self.roared = true;
            self.roar(cx);
        }
        // At half health its hide hardens: extra armor, an aura, and no projectiles.
        self.armor.tick(cx, &self.settings.armor);
        let worn = self.armor.worn();
        if worn != self.immune {
            self.immune = worn;
            set_immune(self.id, worn);
        }
        if worn {
            self.aura(cx);
        }
        let state = std::mem::replace(&mut self.state, State::Dead);
        self.state = match state {
            State::Attacking(mut attack) => {
                self.set_paused(cx.host, true);
                self.attack_ticks = self.attack_ticks.saturating_add(1);
                let stuck = self.attack_ticks > crate::common::boss::ATTACK_WATCHDOG;
                if stuck || attack.tick(cx, &mut self.rng) == Progress::Done {
                    self.attack_ticks = 0;
                    if stuck {
                        attack.clean_up(cx.host);
                    }
                    attack.clean_up(cx.host);
                    self.set_paused(cx.host, false);
                    State::Recovering {
                        left: self.settings.tuning.recovery_ticks(),
                    }
                } else {
                    State::Attacking(attack)
                }
            }
            State::Recovering { left } => {
                self.set_paused(cx.host, true);
                if left <= 1 {
                    self.set_paused(cx.host, false);
                    let fraction = cx.health_fraction();
                    State::Idle {
                        cooldown: self.next_cooldown(fraction),
                    }
                } else {
                    State::Recovering { left: left - 1 }
                }
            }
            State::Idle { cooldown } => {
                self.set_paused(cx.host, false);
                if !self.fallen
                    && cx.health_fraction() <= self.settings.tuning.enrage_below
                    && let Some(attack) = fall::SovereignsFall::start(cx, &mut self.rng)
                        .map(|m| Box::new(m) as Box<dyn Attack>)
                {
                    self.fallen = true;
                    self.set_paused(cx.host, true);
                    State::Attacking(attack)
                } else if cooldown > 1 {
                    State::Idle {
                        cooldown: cooldown - 1,
                    }
                } else if let Some(attack) = self.start_attack(cx) {
                    self.set_paused(cx.host, true);
                    State::Attacking(attack)
                } else {
                    // Nobody close: he lets his vanilla AI carry the fight and close in.
                    State::Idle { cooldown: 20 }
                }
            }
            State::Rising { .. } | State::Dead => State::Dead,
        };
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let State::Attacking(mut attack) = std::mem::replace(&mut self.state, State::Dead) {
            attack.clean_up(host);
        }
        self.set_paused(host, false);
        self.bar.remove(host);
        health::clear(self.id);
        self.armor.clear(host, self.id);
        set_immune(self.id, false);
        court::clear(host, self.id);
        self.taken_hit.store(false, Ordering::Relaxed);
        phases::forget(self.id);
        phases::clear_size(host, self.id);
        souls::forget(self.id);
        // The armor and sword stay with it: they are its, and what is left of them is
        // part of the fight across a reload. Only the transient fire resistance is undone.
        if let Some(living) = host.entity(self.id).and_then(|entity| host.living(entity)) {
            if let Some(effect) = host.effect_key("minecraft:fire_resistance") {
                living.remove_effect(host, effect);
            }
            living.set_attribute_base(host, "minecraft:attack_damage", VANILLA_MELEE);
            living.set_attribute_base(host, "minecraft:armor", VANILLA_ARMOR);
            living.set_attribute_base(host, "minecraft:armor_toughness", VANILLA_TOUGHNESS);
            living.set_attribute_base(host, "minecraft:knockback_resistance", VANILLA_KNOCKBACK);
        }
    }
}

/// The conversion tracker's saved counters, reset so a submerged lord never turns Drowned.
fn drowned_reset() -> Compound {
    let Tag::Compound(nbt) = fx::compound(vec![
        ("InWaterTime", Tag::Int(0)),
        ("DrownedConversionTime", Tag::Int(0)),
    ]) else {
        unreachable!()
    };
    nbt
}
