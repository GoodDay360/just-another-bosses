//! Shared visual and sound helpers. Everything here is vanilla, so vanilla clients render it.
use std::collections::HashSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

use mod_api::{
    Compound, LevelRef, ParticleKey, ParticleOptions, Registrar, ServerHost, SoundSource, Tag,
};

use crate::FX_TAG;

/// Vanilla particle keys, requested once at startup.
pub struct Particles {
    pub soul_fire_flame: ParticleKey,
    pub soul: ParticleKey,
    pub sculk_soul: ParticleKey,
    pub large_smoke: ParticleKey,
    pub explosion: ParticleKey,
    pub flame: ParticleKey,
    pub smoke: ParticleKey,
    pub reverse_portal: ParticleKey,
    pub sonic_boom: ParticleKey,
    pub electric_spark: ParticleKey,
    // the common::neutral brain's sets: coloured dust, venom, ender light and water.
    pub dust: ParticleKey,
    pub witch: ParticleKey,
    pub crit: ParticleKey,
}

static PARTICLES: OnceLock<Particles> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let _ = PARTICLES.set(Particles {
        soul_fire_flame: r.particle_key("minecraft:soul_fire_flame"),
        soul: r.particle_key("minecraft:soul"),
        sculk_soul: r.particle_key("minecraft:sculk_soul"),
        large_smoke: r.particle_key("minecraft:large_smoke"),
        explosion: r.particle_key("minecraft:explosion"),
        flame: r.particle_key("minecraft:flame"),
        smoke: r.particle_key("minecraft:smoke"),
        reverse_portal: r.particle_key("minecraft:reverse_portal"),
        sonic_boom: r.particle_key("minecraft:sonic_boom"),
        electric_spark: r.particle_key("minecraft:electric_spark"),
        dust: r.particle_key("minecraft:dust"),
        witch: r.particle_key("minecraft:witch"),
        crit: r.particle_key("minecraft:crit"),
    });
}

pub fn particles() -> Option<&'static Particles> {
    PARTICLES.get()
}

/// `count` particles of `kind` around `at`, each offset by a Gaussian times `spread`.
pub fn burst(
    host: &mut dyn ServerHost,
    level: LevelRef,
    kind: ParticleKey,
    at: [f64; 3],
    spread: [f64; 3],
    speed: f64,
    count: i32,
) {
    let options = ParticleOptions::simple(kind);
    level.send_particles(host, &options, None, at, spread, speed, count);
}

/// One particle of `kind` at each of `points`.
pub fn points(host: &mut dyn ServerHost, level: LevelRef, kind: ParticleKey, points: &[[f64; 3]]) {
    let options = ParticleOptions::simple(kind);
    for at in points {
        level.send_particles(host, &options, None, *at, [0.0; 3], 0.0, 1);
    }
}

/// `n` evenly spaced points on a horizontal circle of `radius` around `center`, turned by `phase`.
pub fn ring(center: [f64; 3], radius: f64, n: usize, phase: f64) -> Vec<[f64; 3]> {
    (0..n)
        .map(|i| {
            let a = phase + i as f64 / n as f64 * std::f64::consts::TAU;
            [
                center[0] + radius * a.cos(),
                center[1],
                center[2] + radius * a.sin(),
            ]
        })
        .collect()
}

/// `n` points on the line from `from` to `to`, ends included.
pub fn line(from: [f64; 3], to: [f64; 3], n: usize) -> Vec<[f64; 3]> {
    let steps = n.max(2) - 1;
    (0..=steps)
        .map(|i| {
            let t = i as f64 / steps as f64;
            [
                from[0] + (to[0] - from[0]) * t,
                from[1] + (to[1] - from[1]) * t,
                from[2] + (to[2] - from[2]) * t,
            ]
        })
        .collect()
}

pub fn sound(
    host: &mut dyn ServerHost,
    level: LevelRef,
    sound: &str,
    at: [f64; 3],
    volume: f32,
    pitch: f32,
) {
    level.play_sound(host, sound, at, SoundSource::Hostile, volume, pitch);
}

// Helper entities: display-entity skulls and anything else an attack summons. Each one is
// tagged `FX_TAG` and kept in `HELPERS` from summon to discard, so that:
// - the server stopping removes them all before the world's last save (`discard_all`);
// - one saved anyway (its chunk unloaded, a crash or quit after an autosave) is removed by
//   `sweep` once it's back: the whole world at the server's start and stop, and around the
//   players every few seconds (`sweep_near_players`: its chunk may load any time). Displays never reach `entity_join_level` (Horizon doesn't tell
//   joins of entities it doesn't simulate), so the sweep is what catches them.
// Never hold `HELPERS` across a host call: a summon fires `entity_join_level` inside it.

static HELPERS: Mutex<Vec<u32>> = Mutex::new(Vec::new());
/// Every dimension a helper was summoned in, beyond the vanilla ones: where `sweep` looks.
static DIMENSIONS: Mutex<Vec<String>> = Mutex::new(Vec::new());
const VANILLA_DIMENSIONS: [&str; 3] = [
    "minecraft:overworld",
    "minecraft:the_nether",
    "minecraft:the_end",
];

fn helpers() -> std::sync::MutexGuard<'static, Vec<u32>> {
    HELPERS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Summons helper entity `kind` (its `nbt` from a builder below, tagged `FX_TAG`) and tracks
/// it: its id, or None when the game refused it.
pub fn summon_helper(
    host: &mut dyn ServerHost,
    dimension: &str,
    kind: &str,
    at: [f64; 3],
    nbt: Compound,
) -> Option<u32> {
    let id = host.summon(dimension, kind, at, nbt)?;
    helpers().push(id);
    let mut dimensions = DIMENSIONS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if !VANILLA_DIMENSIONS.contains(&dimension) && !dimensions.iter().any(|d| d == dimension) {
        dimensions.push(dimension.to_owned());
    }
    Some(id)
}

/// Whether entity `id` is a helper the mod is using (a summoned skeleton drops nothing).
pub fn is_helper(id: u32) -> bool {
    helpers().contains(&id)
}

/// Removes helper `id` and stops tracking it.
pub fn discard_helper(host: &mut dyn ServerHost, id: u32) {
    helpers().retain(|&tracked| tracked != id);
    if let Some(entity) = host.entity(id) {
        entity.discard(host);
    }
}

/// Removes every tracked helper: the server is stopping.
pub fn discard_all(host: &mut dyn ServerHost) {
    let ids = std::mem::take(&mut *helpers());
    for id in ids {
        if let Some(entity) = host.entity(id) {
            entity.discard(host);
        }
    }
}

/// Removes every helper of the mod's in the loaded world that nothing is using: ones saved by
/// a crash, a quit mid-attack or an unloaded chunk. Live ones (in `HELPERS`) are kept. Reads
/// every entity: for the server's start and stop; [`sweep_near_players`] for the rest.
pub fn sweep(host: &mut dyn ServerHost) {
    for dimension in sweep_dimensions() {
        let Some(level) = host.level(&dimension) else {
            continue;
        };
        let entities = level.all_entities(&*host).unwrap_or_default();
        discard_unused(host, entities);
    }
}

/// [`sweep`] around the players only (a leftover is only seen, and only loads, near one): a
/// box `SWEEP_RANGE` blocks around each of them. Cheap enough to run every few seconds.
pub fn sweep_near_players(host: &mut dyn ServerHost) {
    for dimension in sweep_dimensions() {
        let Some(level) = host.level(&dimension) else {
            continue;
        };
        let players = level.online_players(&*host).unwrap_or_default();
        let mut seen = HashSet::new();
        let mut entities = Vec::new();
        for player in players {
            let Some([x, y, z]) = player.entity().position(&*host) else {
                continue;
            };
            let r = SWEEP_RANGE;
            let near = level
                .entities_in(&*host, [x - r, y - r, z - r], [x + r, y + r, z + r])
                .unwrap_or_default();
            entities.extend(near.into_iter().filter(|entity| seen.insert(entity.id())));
        }
        discard_unused_some(host, entities);
    }
}

/// How far around each player [`sweep_near_players`] looks.
const SWEEP_RANGE: f64 = 96.0;

/// How many entities [`sweep_near_players`] reads per call: every one is a host call, and a
/// big crowd or a mob farm around a player must not run past the host's per-call budget. The
/// next call starts where this one stopped, so the whole box is covered over a few sweeps.
const SWEEP_BUDGET: usize = 256;

/// Where the next budgeted sweep starts.
static SWEEP_CURSOR: AtomicUsize = AtomicUsize::new(0);

fn sweep_dimensions() -> Vec<String> {
    let mut dimensions: Vec<String> = VANILLA_DIMENSIONS.iter().map(|d| (*d).to_owned()).collect();
    dimensions.extend(
        DIMENSIONS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .iter()
            .cloned(),
    );
    dimensions
}

/// Removes those of `entities` that are the mod's helpers and nothing is using.
fn discard_unused(host: &mut dyn ServerHost, entities: Vec<mod_api::EntityRef>) {
    let live: HashSet<u32> = helpers().iter().copied().collect();
    for entity in entities {
        discard_if_unused(host, &live, entity);
    }
}

/// [`discard_unused`], but at most [`SWEEP_BUDGET`] entities, starting where the last call
/// stopped.
fn discard_unused_some(host: &mut dyn ServerHost, entities: Vec<mod_api::EntityRef>) {
    if entities.is_empty() {
        return;
    }
    let live: HashSet<u32> = helpers().iter().copied().collect();
    let len = entities.len();
    let count = len.min(SWEEP_BUDGET);
    let start = SWEEP_CURSOR.fetch_add(count, Ordering::Relaxed) % len;
    for offset in 0..count {
        discard_if_unused(host, &live, entities[(start + offset) % len]);
    }
}

/// Removes `entity` when it is one of the mod's helpers and nothing is using it.
fn discard_if_unused(host: &mut dyn ServerHost, live: &HashSet<u32>, entity: mod_api::EntityRef) {
    if live.contains(&entity.id()) {
        return;
    }
    let ours = entity
        .tags(&*host)
        .is_some_and(|tags| tags.iter().any(|tag| tag == FX_TAG));
    if ours {
        entity.discard(host);
    }
}

/// Whether entity `id` is one of the mod's helper entities.
pub fn is_fx(host: &mut dyn ServerHost, id: u32) -> bool {
    host.entity(id)
        .and_then(|entity| entity.tags(host))
        .is_some_and(|tags| tags.iter().any(|tag| tag == FX_TAG))
}

// NBT builders for `/summon`-style compounds.

/// The compound of a block display showing `block` (a block id) as a full block centred on its
/// position, glowing in `glow` (0xRRGGBB), fully lit, gliding between teleports over
/// `teleport_ticks`, and tagged as the mod's.
pub fn block_display(block: &str, glow: i32, teleport_ticks: i32) -> Compound {
    let Tag::Compound(nbt) = compound(vec![
        ("block_state", compound(vec![("Name", string(block))])),
        (
            "transformation",
            compound(vec![
                ("left_rotation", floats(&[0.0, 0.0, 0.0, 1.0])),
                ("right_rotation", floats(&[0.0, 0.0, 0.0, 1.0])),
                ("translation", floats(&[-0.5, 0.0, -0.5])),
                ("scale", floats(&[1.0, 1.0, 1.0])),
            ]),
        ),
        ("teleport_duration", Tag::Int(teleport_ticks)),
        (
            "brightness",
            compound(vec![("sky", Tag::Int(15)), ("block", Tag::Int(15))]),
        ),
        ("Glowing", Tag::Byte(1)),
        ("glow_color_override", Tag::Int(glow)),
        ("Tags", Tag::List(vec![string(FX_TAG)])),
    ]) else {
        unreachable!()
    };
    nbt
}

/// The NBT that keeps a mob from calming away (`PersistenceRequired`): the Warden's calm dig,
/// or a hostile mob despawning.
pub fn persistent() -> Compound {
    let Tag::Compound(nbt) = compound(vec![("PersistenceRequired", Tag::Byte(1))]) else {
        unreachable!()
    };
    nbt
}

/// A Warden's brain memory that keeps it from digging down for 1200 ticks. A Warden summoned
/// with NBT skips `Warden.finalizeSpawn`, which is what normally creates this memory, so it
/// would dig at once; persistence only refreshes one that exists.
pub fn warden_dig_cooldown() -> Tag {
    Tag::compound([(
        "memories",
        Tag::compound([(
            "minecraft:dig_cooldown",
            Tag::compound([
                ("value", Tag::Compound(Compound::new())),
                ("ttl", Tag::Long(1200)),
            ]),
        )]),
    )])
}

/// The compound of an invisible helper (an empty text display), tagged as the mod's.
pub fn marker() -> Compound {
    let Tag::Compound(nbt) = compound(vec![("Tags", Tag::List(vec![string(FX_TAG)]))]) else {
        unreachable!()
    };
    nbt
}

pub fn float(v: f32) -> Tag {
    Tag::Float(v.to_bits())
}

pub fn floats(v: &[f32]) -> Tag {
    Tag::List(v.iter().copied().map(float).collect())
}

pub fn string(v: &str) -> Tag {
    Tag::String(v.into())
}

pub fn compound(entries: Vec<(&str, Tag)>) -> Tag {
    Tag::compound(entries)
}

/// Sets a display's transformation in `nbt`: turned by `left_rotation` (a quaternion), at
/// `scale`, then moved by `translation`.
pub fn set_transformation(
    nbt: &mut Compound,
    left_rotation: [f32; 4],
    translation: [f32; 3],
    scale: f32,
) {
    nbt.insert(
        "transformation".into(),
        compound(vec![
            ("left_rotation", floats(&left_rotation)),
            ("right_rotation", floats(&[0.0, 0.0, 0.0, 1.0])),
            ("translation", floats(&translation)),
            ("scale", floats(&[scale, scale, scale])),
        ]),
    );
}

/// The compound of an item display showing `item` at `scale`, glowing in `glow` (0xRRGGBB),
/// fully lit, gliding between teleports over `teleport_ticks`, and tagged as the mod's.
pub fn item_display(item: &str, scale: f32, glow: i32, teleport_ticks: i32) -> Compound {
    item_display_of(
        compound(vec![("id", string(item)), ("count", Tag::Int(1))]),
        scale,
        glow,
        teleport_ticks,
    )
}

/// [`item_display`] of a whole item stack compound (`{id, count, components}`): a shield with
/// a banner on it, say.
pub fn item_display_of(stack: Tag, scale: f32, glow: i32, teleport_ticks: i32) -> Compound {
    let Tag::Compound(nbt) = compound(vec![
        ("item", stack),
        (
            "transformation",
            compound(vec![
                ("left_rotation", floats(&[0.0, 0.0, 0.0, 1.0])),
                ("right_rotation", floats(&[0.0, 0.0, 0.0, 1.0])),
                ("translation", floats(&[0.0, 0.0, 0.0])),
                ("scale", floats(&[scale, scale, scale])),
            ]),
        ),
        ("teleport_duration", Tag::Int(teleport_ticks)),
        (
            "brightness",
            compound(vec![("sky", Tag::Int(15)), ("block", Tag::Int(15))]),
        ),
        ("Glowing", Tag::Byte(1)),
        ("glow_color_override", Tag::Int(glow)),
        ("view_range", float(2.0)),
        ("Tags", Tag::List(vec![string(FX_TAG)])),
    ]) else {
        unreachable!()
    };
    nbt
}

// the common::neutral brain's additions: coloured dust (a fly's trail, a rune), and the NBT of a helper mob.

/// `count` dust particles of `rgb` (0 to 1 per channel), each offset by a Gaussian times
/// `spread`: a boss's colour, at `scale` (1 is a normal dust mote; 2 a big one).
#[allow(clippy::too_many_arguments)]
pub fn dust(
    host: &mut dyn ServerHost,
    level: LevelRef,
    rgb: [f32; 3],
    scale: f32,
    at: [f64; 3],
    spread: [f64; 3],
    speed: f64,
    count: i32,
) {
    let Some(particles) = particles() else {
        return;
    };
    let options = ParticleOptions {
        color: [rgb[0], rgb[1], rgb[2], 1.0],
        scale,
        ..ParticleOptions::simple(particles.dust)
    };
    level.send_particles(host, &options, None, at, spread, speed, count);
}

/// One dust mote of `rgb` at each of `points`.
pub fn dust_points(
    host: &mut dyn ServerHost,
    level: LevelRef,
    rgb: [f32; 3],
    scale: f32,
    points: &[[f64; 3]],
) {
    let Some(particles) = particles() else {
        return;
    };
    let options = ParticleOptions {
        color: [rgb[0], rgb[1], rgb[2], 1.0],
        scale,
        ..ParticleOptions::simple(particles.dust)
    };
    for at in points {
        level.send_particles(host, &options, None, *at, [0.0; 3], 0.0, 1);
    }
}

/// The NBT of a helper mob an ability calls: persistent (it must not despawn mid-move) and
/// tagged as the mod's, so it is swept if a crash saves it.
pub fn helper_mob() -> Compound {
    let Tag::Compound(nbt) = compound(vec![
        ("PersistenceRequired", Tag::Byte(1)),
        ("Tags", Tag::List(vec![string(FX_TAG)])),
    ]) else {
        unreachable!()
    };
    nbt
}
