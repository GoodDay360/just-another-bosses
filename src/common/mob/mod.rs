//! The shared mob-boss brain: a boss described by a [`profile::Profile`] (its phases, rite,
//! spawn chance, body) and its own kit (`common::kit`), run by [`boss::MobBoss`]. Its rite
//! ([`rite`]) and its promotion from world spawns ([`promote`]). [`attacks`] and [`specials`]
//! are the old shared patterns, still used by bosses not yet given a kit. The registry is
//! `bosses::mobs`.
pub mod attacks;
pub mod boss;
pub mod effects;
pub mod profile;
pub mod promote;
pub mod rite;
pub mod specials;
