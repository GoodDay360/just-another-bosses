//! the common::passive brain's vanilla particle keys: the common set, plus the ones its themes need (gold,
//! frost, rot, copper and earth). Everything is a vanilla particle, so a vanilla client renders
//! it. Registered once at startup by [`crate::bosses::passives::register`].
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use mod_api::{LevelRef, ParticleKey, ParticleOptions, Registrar, ServerHost};

pub struct Particles {
    pub flame: ParticleKey,
    pub soul: ParticleKey,
    pub soul_fire_flame: ParticleKey,
    pub sculk_soul: ParticleKey,
    pub smoke: ParticleKey,
    pub large_smoke: ParticleKey,
    pub explosion: ParticleKey,
    pub sonic_boom: ParticleKey,
    pub electric_spark: ParticleKey,
    pub reverse_portal: ParticleKey,
    pub crit: ParticleKey,
    pub enchanted_hit: ParticleKey,
    pub glow: ParticleKey,
    pub snowflake: ParticleKey,
    pub snowball: ParticleKey,
    pub witch: ParticleKey,
    pub poof: ParticleKey,
    pub mycelium: ParticleKey,
    pub composter: ParticleKey,
    pub wax_on: ParticleKey,
    pub wax_off: ParticleKey,
    pub dust_plume: ParticleKey,
    pub copper_fire_flame: ParticleKey,
    pub spore: ParticleKey,
}

static PARTICLES: OnceLock<Particles> = OnceLock::new();

/// How many single-point particle calls the common::passive brain's attack telegraphs may make in one server
/// tick, across every boss: each point is a host call, and a hook has a time budget.
const POINTS_PER_TICK: usize = 64;
/// The same for the cosmetic auras, kept apart so an aura never clips a danger ring.
const AURA_POINTS_PER_TICK: usize = 24;
static POINTS_LEFT: AtomicUsize = AtomicUsize::new(POINTS_PER_TICK);
static AURA_LEFT: AtomicUsize = AtomicUsize::new(AURA_POINTS_PER_TICK);

/// Starts a new server tick's particle-point budgets (before the bosses tick).
pub fn reset_points() {
    POINTS_LEFT.store(POINTS_PER_TICK, Ordering::Relaxed);
    AURA_LEFT.store(AURA_POINTS_PER_TICK, Ordering::Relaxed);
}

fn spend(counter: &AtomicUsize) -> bool {
    counter
        .try_update(Ordering::Relaxed, Ordering::Relaxed, |left| left.checked_sub(1))
        .is_ok()
}

fn send(
    host: &mut dyn ServerHost,
    level: LevelRef,
    kind: ParticleKey,
    at: &[[f64; 3]],
    counter: &AtomicUsize,
) {
    let options = ParticleOptions::simple(kind);
    for pos in at {
        if !spend(counter) {
            break;
        }
        level.send_particles(host, &options, None, *pos, [0.0; 3], 0.0, 1);
    }
}

/// Sends attack telegraph points as individual particles while this tick's budget lasts. Under
/// heavy load a telegraph may lose its far side rather than overrun the hook.
pub fn points(host: &mut dyn ServerHost, level: LevelRef, kind: ParticleKey, at: &[[f64; 3]]) {
    send(host, level, kind, at, &POINTS_LEFT);
}

/// Sends aura points, from the separate aura budget.
pub fn aura_points(host: &mut dyn ServerHost, level: LevelRef, kind: ParticleKey, at: &[[f64; 3]]) {
    send(host, level, kind, at, &AURA_LEFT);
}

pub fn register(r: &mut dyn Registrar) {
    let _ = PARTICLES.set(Particles {
        flame: r.particle_key("minecraft:flame"),
        soul: r.particle_key("minecraft:soul"),
        soul_fire_flame: r.particle_key("minecraft:soul_fire_flame"),
        sculk_soul: r.particle_key("minecraft:sculk_soul"),
        smoke: r.particle_key("minecraft:smoke"),
        large_smoke: r.particle_key("minecraft:large_smoke"),
        explosion: r.particle_key("minecraft:explosion"),
        sonic_boom: r.particle_key("minecraft:sonic_boom"),
        electric_spark: r.particle_key("minecraft:electric_spark"),
        reverse_portal: r.particle_key("minecraft:reverse_portal"),
        crit: r.particle_key("minecraft:crit"),
        enchanted_hit: r.particle_key("minecraft:enchanted_hit"),
        glow: r.particle_key("minecraft:glow"),
        snowflake: r.particle_key("minecraft:snowflake"),
        snowball: r.particle_key("minecraft:item_snowball"),
        witch: r.particle_key("minecraft:witch"),
        poof: r.particle_key("minecraft:poof"),
        mycelium: r.particle_key("minecraft:mycelium"),
        composter: r.particle_key("minecraft:composter"),
        wax_on: r.particle_key("minecraft:wax_on"),
        wax_off: r.particle_key("minecraft:wax_off"),
        dust_plume: r.particle_key("minecraft:dust_plume"),
        copper_fire_flame: r.particle_key("minecraft:copper_fire_flame"),
        spore: r.particle_key("minecraft:falling_spore_blossom"),
    });
}

pub fn particles() -> Option<&'static Particles> {
    PARTICLES.get()
}
