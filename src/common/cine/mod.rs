//! The cinematic toolkit every boss builds its show from: a per-tick effect [`budget`], shape
//! geometry ([`shape`]), a wide palette of vanilla particles ([`look`]), layered sound scores
//! ([`sound`]), display props animated by client-side keyframes ([`prop`]), harmless blasts
//! ([`impact`]) and fire-and-forget effects that play out over ticks ([`stage`]).
//!
//! These are ingredients, not attacks: each boss composes its own moves and its own look from
//! them, and no two bosses should share an ability's shape, colour or sound.
pub mod budget;
pub mod impact;
pub mod look;
pub mod prop;
pub mod shape;
pub mod sound;
pub mod stage;
pub mod tell;





