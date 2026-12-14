//! The Hollow: an undead lord the size of a giant, in old diamond armor.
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
use std::sync::{Arc, Mutex};

use mod_api::{
    ActiveEffect, Compound, EntityRef, EquipmentSlot, Host, Identifier, ItemStack, LevelRef,
    ServerHost, Tag,
};

use crate::common::advancements::{self, BossAdvancement};
use crate::common::armor::{self, Armor};
use crate::common::boss::{Attack, Boss, Ctx, Progress, distance, lift};
use crate::common::cadence::{self, Cadence};
use crate::common::config;
use crate::common::fx;
use crate::common::health;
use crate::common::phases::{self, Bar, Phase, PhaseSpec};
use crate::common::rng::Rng;
use crate::common::souls;
use crate::common::speech;

mod dash;
mod meteor;
mod stomp;
mod sword_throw;

pub const KIND: &str = "minecraft:zombie";
/// Its config file's name: `config/just_another_bosses/zombie.toml`.
pub const NAME: &str = "zombie";

const OWN_NAME: &str = "The Hollow Lord";
const REACH: f64 = 40.0;
/// Ticks before its first sword throw.
const FIRST_COOLDOWN: i32 = 60;
/// The fight's health, in times vanilla's: 25 x a zombie's 20 HP = 500 effective HP for one
/// player. It has a single phase (100% of that).
const FIGHT_SCALE: f64 = 25.0;
/// A vanilla zombie's attack damage base, put back in `clean_up`.
const VANILLA_MELEE: f64 = 3.0;
const VANILLA_ARMOR: f64 = 2.0;
const VANILLA_TOUGHNESS: f64 = 0.0;
const VANILLA_KNOCKBACK: f64 = 0.0;
/// The tag the rite puts on the summoned zombie: only these are the boss, never a natural
/// zombie.
pub const MARKER_TAG: &str = "just_another_bosses.hollow_king";
/// The sun shield: a slowly swirling ring of dark smoke above its head.
const SHIELD_Y: f64 = 12.5;
const SHIELD_RADIUS: f64 = 2.0;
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

/// A single phase, at the giant's size (the giant zombie is a zombie at 6x).
const PHASES: [PhaseSpec; 1] = [PhaseSpec {
    key: "phase_1",
    name: OWN_NAME,
    bar_color: "red",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "The Rift is quiet|I can rest now. Let no one wake me again.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "",
    text_color: "dark_red",
    size: 6.0,
}];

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
    text.push_str(Tuning::ATTACK_TEXT);
    text
}

/// Whether `id` is the rite's zombie (the marker tag), not a natural one.
pub fn is_marked(host: &dyn Host, id: u32) -> bool {
    host.entity(id)
        .and_then(|entity| entity.tags(host))
        .is_some_and(|tags| tags.iter().any(|tag| tag == MARKER_TAG))
}

/// Rites whose offering landed, waking the lord.
static PENDING: Mutex<Vec<(String, [i32; 3])>> = Mutex::new(Vec::new());

/// How long the lord's arrival plays, and how many flesh pieces reconstruct it.
const SPAWN_TICKS: i32 = 100;
const SPAWN_FLESH: usize = 18;
/// The body points the flesh pieces pull into, relative to the altar's middle.
const BODY: [[f64; 3]; 6] = [
    [0.0, 10.8, 0.0], // head
    [0.0, 6.8, 0.0],  // chest
    [-2.2, 6.6, 0.0], // left arm
    [2.2, 6.6, 0.0],  // right arm
    [-0.8, 2.6, 0.0], // left leg
    [0.8, 2.6, 0.0],  // right leg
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
    let radius = 2.6 + (index % 4) as f64 * 0.5;
    [
        center[0] + angle.cos() * radius,
        center[1] - 2.0 + (index % 5) as f64 * 0.4,
        center[2] + angle.sin() * radius,
    ]
}

/// Where it belongs in the reconstructed body.
fn flesh_target(center: [f64; 3], index: usize) -> [f64; 3] {
    let body = BODY[index % BODY.len()];
    let jitter =
        |salt: usize, modulus: usize| ((index * salt) % modulus) as f64 / modulus as f64 - 0.5;
    [
        center[0] + body[0] + jitter(37, 7) * 0.8,
        center[1] + body[1] + jitter(53, 5) * 0.8,
        center[2] + body[2] + jitter(71, 7) * 0.8,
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
    let center = [at[0], at[1] + 5.5, at[2]];
    let mut pieces = Vec::new();
    for index in 0..DEATH_FLESH {
        let angle = index as f64 / DEATH_FLESH as f64 * std::f64::consts::TAU;
        let here = [
            center[0] + angle.cos() * 3.5,
            center[1] + (index % 5) as f64,
            center[2] + angle.sin() * 3.5,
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
        fx::burst(cx.host, cx.level, particles.soul, center, [2.0; 3], 0.1, 50);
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
                    death.center[0] + angle.cos() * 3.5 * (1.0 - p),
                    death.center[1] + (index % 5) as f64 * (1.0 - p),
                    death.center[2] + angle.sin() * 3.5 * (1.0 - p),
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
                    [2.5; 3],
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
                        [2.0; 3],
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

/// Every number that shapes the fight, loaded from the boss file so it can be retuned without
/// a rebuild. Particle counts and colours stay in code: they are the look, not the fight.
#[derive(Clone)]
pub struct Tuning {
    pub melee_damage: f64,
    pub base_armor: f64,
    pub base_toughness: f64,
    pub knockback: f64,
    pub stuck_radius: f64,
    pub stuck_ticks: i32,
    pub chase_gap: f64,
    pub chase_ticks: i32,
    pub enrage_below: f32,
    pub throw_damage: f32,
    pub throw_radius: f64,
    pub throw_aim: i32,
    pub throw_lock: i32,
    pub throw_fall: i32,
    pub throw_height: f64,
    pub throw_return: i32,
    pub throw_drops_min: i32,
    pub throw_drops_max: i32,
    pub throw_range: f64,
    pub dash_damage: f32,
    pub dash_crash: f32,
    pub dash_edge: f32,
    pub dash_wind_up: i32,
    pub dash_wind_up_jitter: i32,
    pub dash_lock: i32,
    pub dash_ticks: i32,
    pub dash_max_ticks: i32,
    pub dash_speed: f64,
    pub dash_overshoot: f64,
    pub dash_max_lunge: f64,
    pub dash_path: f64,
    pub dash_crash_radius: f64,
    pub dash_range: f64,
    pub stomp_damage: f32,
    pub stomp_radius: f64,
    pub stomp_crouch: i32,
    pub stomp_crouch_jitter: i32,
    pub stomp_jump: i32,
    pub stomp_fall: i32,
    pub stomp_height: f64,
    pub stomp_ground: f64,
    pub stomp_warn: i32,
    pub meteor_damage: f32,
    pub meteor_radius: f64,
    pub meteor_range: f64,
    pub meteor_height: f64,
    pub meteor_hover: i32,
    pub meteor_fall: i32,
    pub meteor_warn: i32,
    pub meteor_crater: i32,
    pub meteor_scale: f32,
}

impl Tuning {
    const BOSS_TEXT: &str = "# The lord's own tuning.
melee_damage = 18
base_armor = 10
base_toughness = 4
knockback_resistance = 1.0
stuck_radius = 0.75
stuck_ticks = 60
chase_gap = 6
chase_ticks = 80
enrage_below_health = 0.5
";

    const ATTACK_TEXT: &str = "
[sword_throw]
damage = 18
radius = 6
aim_ticks = 20
lock_ticks = 8
fall_ticks = 30
drop_height = 24
return_ticks = 20
drops_min = 2
drops_max = 3
range = 40

[dash]
damage = 18
crash_damage = 18
crash_edge_damage = 9
wind_up_ticks = 24
wind_up_jitter = 12
lock_ticks = 8
lunge_ticks = 7
lunge_max_ticks = 12
speed = 3.0
overshoot = 3.0
max_lunge = 20
path_half_width = 1.6
crash_radius = 3.5
range = 40

[stomp]
damage = 18
radius = 10
crouch_ticks = 40
crouch_jitter = 10
jump_ticks = 12
fall_ticks = 10
jump_height = 6
ground_height = 0.9
warn_ticks = 12

[meteor]
damage = 40
radius = 8
range = 40
height = 120
hover_ticks = 20
fall_ticks = 120
warn_ticks = 12
crater = 6
scale = 8
";

    fn load(values: &config::Values) -> Self {
        Self {
            melee_damage: values.ranged("boss.melee_damage", 18.0, 0.0, 100.0),
            base_armor: values.ranged("boss.base_armor", 10.0, 0.0, 30.0),
            base_toughness: values.ranged("boss.base_toughness", 4.0, 0.0, 20.0),
            knockback: values.ranged("boss.knockback_resistance", 1.0, 0.0, 1.0),
            stuck_radius: values.ranged("boss.stuck_radius", 0.75, 0.1, 5.0),
            stuck_ticks: values.ranged("boss.stuck_ticks", 60.0, 1.0, 600.0) as i32,
            chase_gap: values.ranged("boss.chase_gap", 6.0, 1.0, 40.0),
            chase_ticks: values.ranged("boss.chase_ticks", 80.0, 1.0, 600.0) as i32,
            enrage_below: values.ranged("boss.enrage_below_health", 0.5, 0.1, 1.0) as f32,
            throw_damage: values.ranged("sword_throw.damage", 18.0, 0.0, 200.0) as f32,
            throw_radius: values.ranged("sword_throw.radius", 6.0, 0.5, 30.0),
            throw_aim: values.ranged("sword_throw.aim_ticks", 20.0, 1.0, 200.0) as i32,
            throw_lock: values.ranged("sword_throw.lock_ticks", 8.0, 0.0, 100.0) as i32,
            throw_fall: values.ranged("sword_throw.fall_ticks", 30.0, 1.0, 200.0) as i32,
            throw_height: values.ranged("sword_throw.drop_height", 24.0, 1.0, 100.0),
            throw_return: values.ranged("sword_throw.return_ticks", 20.0, 1.0, 200.0) as i32,
            throw_drops_min: values.ranged("sword_throw.drops_min", 2.0, 1.0, 10.0) as i32,
            throw_drops_max: values.ranged("sword_throw.drops_max", 3.0, 1.0, 10.0) as i32,
            throw_range: values.ranged("sword_throw.range", 40.0, 1.0, 100.0),
            dash_damage: values.ranged("dash.damage", 18.0, 0.0, 200.0) as f32,
            dash_crash: values.ranged("dash.crash_damage", 18.0, 0.0, 200.0) as f32,
            dash_edge: values.ranged("dash.crash_edge_damage", 9.0, 0.0, 200.0) as f32,
            dash_wind_up: values.ranged("dash.wind_up_ticks", 24.0, 1.0, 200.0) as i32,
            dash_wind_up_jitter: values.ranged("dash.wind_up_jitter", 12.0, 0.0, 100.0) as i32,
            dash_lock: values.ranged("dash.lock_ticks", 8.0, 0.0, 100.0) as i32,
            dash_ticks: values.ranged("dash.lunge_ticks", 7.0, 1.0, 60.0) as i32,
            dash_max_ticks: values.ranged("dash.lunge_max_ticks", 12.0, 1.0, 60.0) as i32,
            dash_speed: values.ranged("dash.speed", 3.0, 0.1, 20.0),
            dash_overshoot: values.ranged("dash.overshoot", 3.0, 0.0, 20.0),
            dash_max_lunge: values.ranged("dash.max_lunge", 20.0, 1.0, 60.0),
            dash_path: values.ranged("dash.path_half_width", 1.6, 0.1, 10.0),
            dash_crash_radius: values.ranged("dash.crash_radius", 3.5, 0.5, 20.0),
            dash_range: values.ranged("dash.range", 40.0, 1.0, 100.0),
            stomp_damage: values.ranged("stomp.damage", 18.0, 0.0, 200.0) as f32,
            stomp_radius: values.ranged("stomp.radius", 10.0, 0.5, 40.0),
            stomp_crouch: values.ranged("stomp.crouch_ticks", 40.0, 1.0, 400.0) as i32,
            stomp_crouch_jitter: values.ranged("stomp.crouch_jitter", 10.0, 0.0, 100.0) as i32,
            stomp_jump: values.ranged("stomp.jump_ticks", 12.0, 1.0, 100.0) as i32,
            stomp_fall: values.ranged("stomp.fall_ticks", 10.0, 1.0, 100.0) as i32,
            stomp_height: values.ranged("stomp.jump_height", 6.0, 0.1, 30.0),
            stomp_ground: values.ranged("stomp.ground_height", 0.9, 0.0, 10.0),
            stomp_warn: values.ranged("stomp.warn_ticks", 12.0, 0.0, 200.0) as i32,
            meteor_damage: values.ranged("meteor.damage", 40.0, 0.0, 500.0) as f32,
            meteor_radius: values.ranged("meteor.radius", 8.0, 0.5, 40.0),
            meteor_range: values.ranged("meteor.range", 40.0, 1.0, 100.0),
            meteor_height: values.ranged("meteor.height", 120.0, 1.0, 500.0),
            meteor_hover: values.ranged("meteor.hover_ticks", 20.0, 0.0, 400.0) as i32,
            meteor_fall: values.ranged("meteor.fall_ticks", 120.0, 1.0, 600.0) as i32,
            meteor_warn: values.ranged("meteor.warn_ticks", 12.0, 0.0, 200.0) as i32,
            meteor_crater: values.ranged("meteor.crater", 6.0, 0.0, 20.0) as i32,
            meteor_scale: values.ranged("meteor.scale", 8.0, 1.0, 30.0) as f32,
        }
    }
}

enum State {
    /// Vanilla zombie AI, waiting to hurl the sword.
    Idle {
        cooldown: i32,
    },
    /// The blade is out; the lord stands still.
    Attacking(Box<dyn Attack>),
    Dead,
}

pub struct Zombie {
    id: u32,
    /// The first tick is still to come: make it persistent and mark its phase.
    loaded: bool,
    /// It died; its bar and armor are gone, and no more ticking is needed.
    dead: bool,
    /// The arrival roar has played.
    roared: bool,
    /// Its phase, read from the config again every so often so edits apply.
    cached: Option<Arc<Phase>>,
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
    settings: Settings,
    cadence: Cadence,
    /// Whether we paused its AI (the sword throw).
    paused: bool,
    /// The last player the throw went for, less likely next time.
    last_target: Option<u32>,
    /// Where it last stood and for how many ticks, to notice being stuck.
    anchor: Option<[f64; 3]>,
    still: i32,
    /// How long its target has stayed out of reach while it tried to close.
    chase: i32,
    /// The meteor transformation at half health has happened.
    transformed: bool,
    /// The half-health hide: extra armor, an aura, and no projectiles.
    armor: Armor,
    immune: bool,
    aura_in: i32,
    aura_phase: f64,
}

impl Zombie {
    pub fn new(id: u32) -> Self {
        Self {
            id,
            loaded: false,
            dead: false,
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
            state: State::Idle {
                cooldown: FIRST_COOLDOWN,
            },
            settings: Settings::load(),
            cadence: Cadence::default(),
            paused: false,
            last_target: None,
            anchor: None,
            still: 0,
            chase: 0,
            transformed: false,
            armor: Armor::default(),
            immune: false,
            aura_in: 0,
            aura_phase: 0.0,
        }
    }

    fn current_phase(&mut self) -> Arc<Phase> {
        self.cache_in -= 1;
        match &self.cached {
            Some(phase) if self.cache_in > 0 => phase.clone(),
            _ => {
                let phase = Arc::new(phases::load_all(&PHASES, NAME).swap_remove(0));
                self.cached = Some(phase.clone());
                self.cache_in = 20;
                phase
            }
        }
    }

    /// The first tick: persistence, the phase tag a reload resumes, the gear, and the ward.
    fn load(&mut self, cx: &mut Ctx<'_>) {
        self.loaded = true;
        cx.entity.merge_nbt(cx.host, fx::persistent());
        if phases::saved_phase(&*cx.host, cx.entity).is_none() {
            phases::mark_phase(cx.host, cx.entity, 0);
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
        cx.living
            .set_attribute_base(cx.host, "minecraft:armor", self.settings.tuning.base_armor);
        cx.living.set_attribute_base(
            cx.host,
            "minecraft:armor_toughness",
            self.settings.tuning.base_toughness,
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
        if cx.target_position(4.5).is_none() {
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
                [2.0; 3],
                0.1,
                60,
            );
            fx::burst(cx.host, cx.level, particles.soul, at, [1.5; 3], 0.1, 40);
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
        let chest = lift(feet, 5.0);
        let low = fx::ring(lift(chest, -2.5), 3.2, 32, self.aura_phase);
        fx::points(cx.host, cx.level, particles.soul_fire_flame, &low);
        let high = fx::ring(lift(chest, 1.5), 2.2, 24, -self.aura_phase);
        fx::points(cx.host, cx.level, particles.sculk_soul, &high);
    }

    /// Pauses or resumes its vanilla AI (the sword throw).
    fn set_paused(&mut self, host: &mut dyn ServerHost, paused: bool) {
        if self.paused == paused {
            return;
        }
        if let Some(mob) = host.entity(self.id).and_then(|entity| host.mob(entity)) {
            let _ = mob.set_ai_paused(host, paused);
        }
        self.paused = paused;
    }

    /// Stuck (a hole, a wall the vanilla AI won't leave): force the dash to tear itself free.
    fn start_dash(&mut self, cx: &mut Ctx<'_>) -> Option<Box<dyn Attack>> {
        let dash = dash::Dash::start(cx, &mut self.rng, None, self.settings.tuning.clone())?;
        Some(Box::new(dash) as Box<dyn Attack>)
    }

    fn next_cooldown(&mut self) -> i32 {
        self.cadence
            .next(&mut self.rng, &self.settings.cadence, 1.0)
    }

    /// Hurls the sword at a player: the real blade leaves its hand for the flight, and the mark
    /// is where the target is standing.
    fn start_attack(&mut self, cx: &mut Ctx<'_>) -> Option<Box<dyn Attack>> {
        let target = cx.pick_target(&mut self.rng, REACH, self.last_target)?;
        self.last_target = Some(target.id());
        let tuning = self.settings.tuning.clone();
        let sword = cx
            .living
            .equipment(&*cx.host, EquipmentSlot::MainHand)
            .filter(|item| item.item().id(&*cx.host) == "minecraft:diamond_sword");
        let roll = self.rng.unit();
        if sword.is_some() && roll < 0.34 {
            let at = target.position(&*cx.host)?;
            let spot = cx.ground_below(at, 3.0, 10.0).unwrap_or(at);
            if let Some(sword) = sword {
                let _ = cx
                    .living
                    .set_equipment(cx.host, EquipmentSlot::MainHand, None);
                let min = tuning.throw_drops_min;
                let max = tuning.throw_drops_max.max(min);
                let drops = min + (self.rng.unit() * (max - min + 1) as f64) as i32;
                return Some(Box::new(sword_throw::SwordThrow::new(
                    cx.entity.id(),
                    sword,
                    spot,
                    Some(target.id()),
                    drops,
                    tuning,
                )));
            }
        }
        if roll < 0.67
            && let Some(dash) =
                dash::Dash::start(cx, &mut self.rng, Some(target.id()), tuning.clone())
        {
            return Some(Box::new(dash));
        }
        Some(Box::new(stomp::Stomp::start(cx, &mut self.rng, tuning)?))
    }

    /// It died: its last words, its bar and armor, and its advancement when the kill was fair.
    fn die(&mut self, cx: &mut Ctx<'_>) {
        self.dead = true;
        if let State::Attacking(mut attack) = std::mem::replace(&mut self.state, State::Dead) {
            attack.clean_up(cx.host);
        }
        self.set_paused(cx.host, false);
        self.bar.remove(cx.host);
        health::clear(self.id);
        self.armor.clear(cx.host, self.id);
        set_immune(self.id, false);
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
        if phases::take_fair(self.id) {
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
        let dead = cx
            .living
            .health(&*cx.host)
            .is_some_and(|health| health <= 0.0);
        if dead && !self.dead {
            self.die(cx);
        }
        if self.dead {
            return;
        }
        // A hit landed: the old armor takes its share of the wear.
        let health = cx.living.health(&*cx.host).unwrap_or(0.0);
        if health < self.last_health - 1e-4 {
            self.wear_armor(cx);
        }
        self.last_health = health;
        let phase = self.current_phase();
        self.bar.tick(cx, &phase);
        self.scaling.tick(cx, phase.health_share);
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
        // Notice being stuck: idle in one spot for too long (a hole, a wall) means a dash.
        if matches!(self.state, State::Idle { .. }) {
            if let Some(at) = cx.position() {
                match self.anchor {
                    Some(anchor) if distance(at, anchor) < self.settings.tuning.stuck_radius => {
                        self.still += 1;
                    }
                    _ => {
                        self.anchor = Some(at);
                        self.still = 0;
                    }
                }
            }
        } else {
            self.anchor = None;
            self.still = 0;
        }
        // A target that keeps running out of reach: after a while, a dash closes the gap.
        if matches!(self.state, State::Idle { .. }) {
            let far = cx
                .target()
                .and_then(|target| target.entity().position(&*cx.host))
                .zip(cx.position())
                .is_some_and(|(target, at)| distance(target, at) > self.settings.tuning.chase_gap);
            if far {
                self.chase += 1;
            } else {
                self.chase = 0;
            }
        } else {
            self.chase = 0;
        }
        // The sword throw: mostly idle on its vanilla AI, then still while the blade is out.
        let state = std::mem::replace(&mut self.state, State::Dead);
        self.state = match state {
            State::Attacking(mut attack) => {
                self.set_paused(cx.host, true);
                if attack.tick(cx, &mut self.rng) == Progress::Done {
                    self.set_paused(cx.host, false);
                    State::Idle {
                        cooldown: self.next_cooldown(),
                    }
                } else {
                    State::Attacking(attack)
                }
            }
            State::Idle { cooldown } => {
                if !self.transformed
                    && cx.health_fraction() <= self.settings.tuning.enrage_below
                    && let Some(attack) =
                        meteor::Meteor::start(cx, &mut self.rng, self.settings.tuning.clone())
                            .map(|meteor| Box::new(meteor) as Box<dyn Attack>)
                {
                    self.transformed = true;
                    self.set_paused(cx.host, true);
                    self.still = 0;
                    self.chase = 0;
                    self.anchor = None;
                    State::Attacking(attack)
                } else if (self.still >= self.settings.tuning.stuck_ticks
                    || self.chase >= self.settings.tuning.chase_ticks)
                    && let Some(attack) = self.start_dash(cx)
                {
                    self.set_paused(cx.host, true);
                    self.still = 0;
                    self.chase = 0;
                    self.anchor = None;
                    State::Attacking(attack)
                } else {
                    let cooldown = cooldown - 1;
                    if cooldown > 0 {
                        State::Idle { cooldown }
                    } else if let Some(attack) = self.start_attack(cx) {
                        self.set_paused(cx.host, true);
                        State::Attacking(attack)
                    } else {
                        State::Idle { cooldown: 20 }
                    }
                }
            }
            State::Dead => State::Dead,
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
