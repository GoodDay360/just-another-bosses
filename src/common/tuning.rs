//! Global difficulty tuning for the overhauled bosses.
//!
//! The Wither and the Warden are the reference fights: their numbers are left exactly as they
//! are. Every other boss's blows are scaled here so the roster hits as hard as the reference
//! fights do, without touching each attack's own readable numbers.
use mod_api::{EntityRef, Host};

/// Every boss attack's damage is multiplied by this (except the reference bosses and a boss
/// hurting itself).
pub const DAMAGE_SCALE: f32 = 1.35;

/// Every non-reference boss's attack cadence runs this much faster (1.0: as configured).
pub const CADENCE_RATE: f64 = 1.2;

/// Kinds that keep their original numbers.
pub const REFERENCE_KINDS: &[&str] = &["minecraft:wither", "minecraft:warden"];

/// Whether `entity` is one of the reference fights.
pub fn is_reference(host: &dyn Host, entity: EntityRef) -> bool {
    entity.kind(host).is_some_and(|kind| {
        let id = kind.id(host);
        REFERENCE_KINDS.contains(&id.as_str())
    })
}

/// The damage a boss's blow deals after the global scale. A boss hurting itself (the Parched's
/// reflected arrow, a self-burn) is never scaled.
pub fn scale_damage(
    host: &dyn Host,
    boss: Option<EntityRef>,
    target: EntityRef,
    amount: f32,
) -> f32 {
    match boss {
        Some(boss) if boss.id() != target.id() && !is_reference(host, boss) => {
            amount * DAMAGE_SCALE
        }
        _ => amount,
    }
}
