//! The gap between a boss's attacks: never a fixed beat. Mostly a random wait between a least
//! and a most (the middle likelier than the ends), and sometimes a follow-up almost at once
//! (a chain), but never more than `max_chain` of those in a row: pressure, not spam.
//!
//! Short and restless, as an Elden Ring boss: it keeps the pressure on, and its big moves keep
//! their own longer rest (a boss's choice, e.g. the Wither's barrage `min_interval_seconds`),
//! so a short gap never means a wall of its biggest attack.
//!
//! A boss keeps a [`Cadence`], puts [`CONFIG`] in its `[boss]` section, and calls
//! [`Cadence::next`] when its recovery ends. The recovery itself (the opening after an
//! attack) is the boss's own and always comes first, chain or not.
use crate::common::config::Values;
use crate::common::rng::Rng;

/// The `[boss]` lines, with defaults; a boss may use its own defaults in the same keys.
pub const CONFIG: &str = "\
# Seconds between signature attacks (after its recovery): any length in this range, most
# often near the middle.
min_cooldown_seconds = 1.5
max_cooldown_seconds = 6
# Chance (0 to 1) it follows an attack with another almost at once (this many seconds after
# its recovery, at most), and how many of those it strings together before a full cooldown.
chain_chance = 0.35
chain_max_seconds = 1
max_chain = 2
";

/// The values `CONFIG` holds, in ticks.
pub struct Settings {
    pub min_cooldown: i32,
    pub max_cooldown: i32,
    pub chain_chance: f64,
    pub chain_max: i32,
    pub max_chain: i32,
}

impl Settings {
    /// Reads them from a boss's `[boss]` section.
    pub fn load(values: &Values) -> Self {
        let ticks = |name: &str, default: f64| {
            (values.ranged(&format!("boss.{name}"), default, 0.0, 600.0) * 20.0).round() as i32
        };
        Self {
            min_cooldown: ticks("min_cooldown_seconds", 1.5),
            max_cooldown: ticks("max_cooldown_seconds", 6.0),
            chain_chance: values.ranged("boss.chain_chance", 0.35, 0.0, 1.0),
            chain_max: ticks("chain_max_seconds", 1.0),
            max_chain: values.ranged("boss.max_chain", 2.0, 0.0, 10.0) as i32,
        }
    }
}

/// A boss's place in its rhythm: how many attacks it has chained.
#[derive(Default)]
pub struct Cadence {
    chained: i32,
}

impl Cadence {
    /// Ticks to the next attack. `rate` speeds up the full waits (1.0: as set; a later phase
    /// may pass more); chains stay as quick as they are.
    pub fn next(&mut self, rng: &mut Rng, settings: &Settings, rate: f64) -> i32 {
        if self.chained < settings.max_chain && rng.unit() < settings.chain_chance {
            self.chained += 1;
            return (rng.unit() * settings.chain_max as f64).round() as i32 + 5;
        }
        self.chained = 0;
        let lo = settings.min_cooldown.min(settings.max_cooldown) as f64;
        let hi = settings.max_cooldown.max(settings.min_cooldown) as f64;
        // The mean of two draws: any length in the range, the extremes rarer.
        let p = (rng.unit() + rng.unit()) / 2.0;
        (((lo + (hi - lo) * p) / rate.max(0.01)).round() as i32).max(20)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> Settings {
        Settings {
            min_cooldown: 60,
            max_cooldown: 120,
            chain_chance: 0.5,
            chain_max: 40,
            max_chain: 2,
        }
    }

    #[test]
    fn never_more_chains_in_a_row_than_allowed() {
        let (mut cadence, mut rng, s) = (Cadence::default(), Rng::new(7), settings());
        let mut run = 0;
        for _ in 0..10_000 {
            let gap = cadence.next(&mut rng, &s, 1.0);
            if gap < s.min_cooldown {
                run += 1;
                assert!(run <= s.max_chain);
                assert!(gap <= s.chain_max + 5);
            } else {
                run = 0;
                assert!(gap <= s.max_cooldown);
            }
        }
    }
}
