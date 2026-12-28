//! Building blocks shared by every boss: the [`boss::Boss`] and [`boss::Attack`] traits,
//! vanilla visual and sound helpers, and a random source.
pub mod advancements;
pub mod altar;
pub mod armor;
pub mod boss;
// A toolkit: not every piece is used by every boss yet.
#[allow(dead_code)]
pub mod cine;
pub mod cadence;
pub mod compendium;
pub mod config;
pub mod cue;
pub mod damage;
pub mod fx;
pub mod gate;
pub mod health;
pub mod kit;
pub mod magic;
pub mod kills;
pub mod minis;
pub mod mob;
pub mod neutral;
pub mod passive;
pub mod summoned;
pub mod phases;
pub mod rise;
pub mod rite;
pub mod rng;
pub mod sizes;
pub mod souls;
pub mod souls_power;
pub mod strike;
pub mod speech;
pub mod strikes;
pub mod tuning;
pub mod undead;
pub mod variant;
pub mod vigil;
