//! One-shot impacts: the beat where a blow lands.
//!
//! [`blast`] is a vanilla explosion that harms and pushes nothing and breaks nothing: what it
//! gives is the explosion packet itself, its centre particle (any option-less particle: a
//! sonic boom, a gust, a flash), its scatter (embers, ash, soul fire flung out) and its sound,
//! seen and heard further than plain particles. Damage is always the attack's own.
use mod_api::{
    EntityRef, ExplosionBlockParticle, ExplosionCalculator, ExplosionInteraction,
    ExplosionSettings, LevelRef, ServerHost,
};

use super::budget::{self, Tier};
use super::look::{self, Look, Pt};
use super::shape::P;

/// What a [`blast`] looks and sounds like.
#[derive(Clone, Copy, Debug)]
pub struct Blast {
    /// Its size: how far the scatter flies (1 to 8).
    pub radius: f32,
    /// The centre particle (`minecraft:explosion_emitter`).
    pub centre: &'static str,
    /// What it flings through the air, each with a weight.
    pub scatter: &'static [(&'static str, u32)],
    /// Its sound (`minecraft:entity.generic.explode`).
    pub sound: &'static str,
}

/// A harmless explosion at `at`: see [`Blast`].
pub fn blast(host: &mut dyn ServerHost, level: LevelRef, source: Option<EntityRef>, at: P, b: &Blast, tier: Tier) {
    if !budget::spend(tier, 0) {
        return;
    }
    let calculator = ExplosionCalculator {
        explodes_blocks: false,
        damages_entities: false,
        knockback_multiplier: Some(0.0),
        immune_blocks: None,
    };
    let scatter = b
        .scatter
        .iter()
        .map(|(particle, weight)| ExplosionBlockParticle {
            particle: (*particle).into(),
            scaling: 0.6,
            speed: 1.0,
            weight: (*weight).max(1),
        })
        .collect();
    let settings = ExplosionSettings {
        calculator: Some(calculator),
        small_particle: Some(b.centre.into()),
        large_particle: Some(b.centre.into()),
        block_particles: Some(scatter),
        sound: Some(b.sound.into()),
        ..ExplosionSettings::default()
    };
    let _ = level.explode(host, source, at, b.radius.clamp(0.5, 8.0), false, ExplosionInteraction::None, settings);
}

/// A flash of light at `at` in `rgb`.
pub fn flash(host: &mut dyn ServerHost, level: LevelRef, at: P, rgb: u32, tier: Tier) {
    look::puff(host, level, &Look::tinted(Pt::Flash, rgb), at, tier);
}
