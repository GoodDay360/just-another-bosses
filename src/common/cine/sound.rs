//! Sound for the cinematic layer: a [`Score`] is a short piece of layered vanilla sounds on a
//! tick timeline (a boss's ability signature, a rite's swell, an impact), with rolls (one sound
//! repeated, its pitch climbing or sinking) for drums, rumbles and rising dread.
//!
//! EPIC, never a jingle: low pitches, horns, roars, thunder, stone and steel. No note blocks.
//! Every play is paid for from the tick's [`budget`]: a score's first layer and every
//! `Tier::Danger` one are never refused unless the danger pool itself is dry.
use mod_api::{LevelRef, ServerHost, SoundSource};

use super::budget::{self, Tier};
use super::shape::P;

/// One layer: `sound` (without `minecraft:`) on tick `at`, then again `times - 1` more times
/// every `every` ticks, its pitch moving by `step` each time.
#[derive(Clone, Copy, Debug)]
pub struct Note {
    pub at: i32,
    pub sound: &'static str,
    pub pitch: f32,
    pub volume: f32,
    pub times: u8,
    pub every: u8,
    pub step: f32,
}

/// A single hit of `sound`.
pub const fn hit(at: i32, sound: &'static str, pitch: f32, volume: f32) -> Note {
    Note {
        at,
        sound,
        pitch,
        volume,
        times: 1,
        every: 1,
        step: 0.0,
    }
}

/// `sound` `times` times, every `every` ticks, its pitch moving by `step` each time.
pub const fn roll(
    at: i32,
    sound: &'static str,
    pitch: f32,
    volume: f32,
    times: u8,
    every: u8,
    step: f32,
) -> Note {
    Note {
        at,
        sound,
        pitch,
        volume,
        times,
        every,
        step,
    }
}

pub type Score = &'static [Note];

/// How long `score` runs, in ticks.
pub fn length(score: Score) -> i32 {
    score
        .iter()
        .map(|n| n.at + (n.times.max(1) as i32 - 1) * n.every as i32)
        .max()
        .unwrap_or(0)
        + 1
}

/// One sound, now, if the tick's pool covers it.
pub fn play(
    host: &mut dyn ServerHost,
    level: LevelRef,
    sound: &str,
    at: P,
    volume: f32,
    pitch: f32,
    tier: Tier,
) {
    if !budget::spend(tier, 0) {
        return;
    }
    let id = if sound.contains(':') {
        sound.to_owned()
    } else {
        format!("minecraft:{sound}")
    };
    level.play_sound(host, &id, at, SoundSource::Hostile, volume, pitch.clamp(0.5, 2.0));
}

/// A score being played.
pub struct Playing {
    score: Score,
    tick: i32,
    tier: Tier,
}

impl Playing {
    pub fn new(score: Score) -> Self {
        Self::at_tier(score, Tier::Show)
    }

    /// A score whose every layer is a warning: drawn from the danger pool.
    pub fn danger(score: Score) -> Self {
        Self::at_tier(score, Tier::Danger)
    }

    fn at_tier(score: Score, tier: Tier) -> Self {
        Self {
            score,
            tick: 0,
            tier,
        }
    }

    /// Plays this tick's layers at `at`; false once it's over.
    pub fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, at: P) -> bool {
        let tick = self.tick;
        self.tick += 1;
        for note in self.score {
            let since = tick - note.at;
            if since < 0 {
                continue;
            }
            let every = note.every.max(1) as i32;
            let k = since / every;
            if since % every != 0 || k >= note.times.max(1) as i32 {
                continue;
            }
            // The opening beat is the signature itself: it always speaks.
            let tier = if note.at == 0 && k == 0 { Tier::Danger } else { self.tier };
            play(
                host,
                level,
                note.sound,
                at,
                note.volume,
                note.pitch + note.step * k as f32,
                tier,
            );
        }
        self.tick < length(self.score)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: Score = &[hit(0, "a", 1.0, 1.0), roll(4, "b", 0.6, 1.0, 5, 3, 0.1)];

    #[test]
    fn a_score_lasts_to_its_last_roll() {
        assert_eq!(length(S), 4 + 4 * 3 + 1);
        assert_eq!(length(&[]), 1);
    }
}
