//! The End's own look: the particles every ability draws with, the shapes of its danger zones,
//! and the dragon's health (the living API refuses the dragon, so it goes through NBT).
//!
//! All of it is vanilla: particle types, vanilla items/blocks on display entities, vanilla
//! sounds. Nothing is registered but particle keys (vanilla providers, requested at startup so
//! a vanilla client renders them).
use std::sync::OnceLock;

use mod_api::{
    Compound, EntityRef, LevelRef, ParticleKey, ParticleOptions, Registrar, ServerHost,
};

use crate::common::fx;
use crate::FX_TAG;

/// The vanilla particles the dragon draws with.
pub struct Sparks {
    pub end_rod: ParticleKey,
    pub dragon_breath: ParticleKey,
    pub portal: ParticleKey,
    pub dust: ParticleKey,
    pub reverse_portal: ParticleKey,
    pub electric_spark: ParticleKey,
    pub soul_fire_flame: ParticleKey,
    pub explosion: ParticleKey,
    pub large_smoke: ParticleKey,
    pub flame: ParticleKey,
}

static SPARKS: OnceLock<Sparks> = OnceLock::new();

/// Requests its particle keys; called from `src/lib.rs`'s `register`.
pub fn register(r: &mut dyn Registrar) {
    let _ = SPARKS.set(Sparks {
        end_rod: r.particle_key("minecraft:end_rod"),
        dragon_breath: r.particle_key("minecraft:dragon_breath"),
        portal: r.particle_key("minecraft:portal"),
        dust: r.particle_key("minecraft:dust"),
        reverse_portal: r.particle_key("minecraft:reverse_portal"),
        electric_spark: r.particle_key("minecraft:electric_spark"),
        soul_fire_flame: r.particle_key("minecraft:soul_fire_flame"),
        explosion: r.particle_key("minecraft:explosion"),
        large_smoke: r.particle_key("minecraft:large_smoke"),
        flame: r.particle_key("minecraft:flame"),
    });
}

pub fn sparks() -> Option<&'static Sparks> {
    SPARKS.get()
}

/// The End's palette: pale violet light, void purple, and the cold white of end rods.
pub const LIGHT: [f32; 4] = [0.78, 0.66, 1.0, 1.0];
pub const VOID: [f32; 4] = [0.42, 0.16, 0.72, 1.0];
pub const PALE: [f32; 4] = [0.92, 0.88, 1.0, 1.0];

pub fn burst(
    host: &mut dyn ServerHost,
    level: LevelRef,
    kind: ParticleKey,
    at: [f64; 3],
    spread: [f64; 3],
    speed: f64,
    count: i32,
) {
    fx::burst(host, level, kind, at, spread, speed, count);
}

pub fn points(host: &mut dyn ServerHost, level: LevelRef, kind: ParticleKey, at: &[[f64; 3]]) {
    fx::points(host, level, kind, at);
}

/// `count` tinted dust motes: the coloured light the dragon's magic is drawn with.
pub fn dust(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [f64; 3],
    spread: [f64; 3],
    speed: f64,
    count: i32,
    color: [f32; 4],
    scale: f32,
) {
    let Some(sparks) = sparks() else {
        return;
    };
    let options = ParticleOptions {
        color,
        scale,
        ..ParticleOptions::simple(sparks.dust)
    };
    level.send_particles(host, &options, None, at, spread, speed, count);
}

/// A beam of end-rod light from `from` to `to`, `n` motes long.
pub fn beam(
    host: &mut dyn ServerHost,
    level: LevelRef,
    from: [f64; 3],
    to: [f64; 3],
    n: usize,
) {
    let Some(sparks) = sparks() else {
        return;
    };
    points(host, level, sparks.end_rod, &fx::line(from, to, n));
}

/// `entity`'s health set through its NBT (`LivingEntity.setHealth` via `/data merge`): the
/// `living` API's `set_health` and `heal` answer false for the dragon, so this is how a phase
/// refills and how the crystals feed it.
pub fn set_health(host: &mut dyn ServerHost, entity: EntityRef, health: f32) -> bool {
    let mut nbt = Compound::new();
    nbt.insert("Health".into(), fx::float(health));
    entity.merge_nbt(host, nbt)
}

/// The compound of a helper entity tagged as the mod's `FX_TAG` (so the sweep can find it if it
/// is ever saved), built here for the kinds `common::fx` has no builder for.
pub fn tagged() -> Compound {
    let mut nbt = Compound::new();
    nbt.insert(
        "Tags".into(),
        mod_api::Tag::List(vec![fx::string(FX_TAG)]),
    );
    nbt
}
