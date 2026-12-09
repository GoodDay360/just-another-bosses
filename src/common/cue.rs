//! An ability's signature: a short, cinematic layering of vanilla sounds (horns, roars,
//! thunder, steel) the boss plays as the ability starts, so a player knows what's coming by
//! ear alone, each ability its own. EPIC, never a jingle: no note-block tunes. Not a warning of
//! where: the ground markings are that.
//!
//! A boss starts a [`Playing`] with the ability's [`Cue`] and ticks it while the ability runs.
//! Nothing is summoned: only sounds, at the boss.
use crate::common::fx;
use mod_api::{LevelRef, ServerHost};

/// One sound of a cue: on tick `at`, vanilla sound `sound` (without `minecraft:`), at
/// `pitch` (0.5 to 2.0; low is bigger) and `volume` (16 blocks of range per 1.0).
pub struct Layer {
    pub at: i32,
    pub sound: &'static str,
    pub pitch: f32,
    pub volume: f32,
}

pub const fn layer(at: i32, sound: &'static str, pitch: f32, volume: f32) -> Layer {
    Layer {
        at,
        sound,
        pitch,
        volume,
    }
}

/// An ability's cue.
pub type Cue = &'static [Layer];

/// A cue being played.
pub struct Playing {
    cue: Cue,
    tick: i32,
}

impl Playing {
    pub fn new(cue: Cue) -> Self {
        Self { cue, tick: 0 }
    }

    /// Plays this tick's layers at `at`; false once it's over.
    pub fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3]) -> bool {
        let tick = self.tick;
        self.tick += 1;
        for layer in self.cue.iter().filter(|layer| layer.at == tick) {
            let sound = format!("minecraft:{}", layer.sound);
            fx::sound(
                host,
                level,
                &sound,
                at,
                layer.volume,
                layer.pitch.clamp(0.5, 2.0),
            );
        }
        self.cue.iter().any(|layer| layer.at >= self.tick)
    }
}
