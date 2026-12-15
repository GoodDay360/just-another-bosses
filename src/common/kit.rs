//! A boss's own kit: everything no two bosses share. The brain a boss runs on (when, how
//! often, phases, health) may be shared; its moves, its look, its turn into its second wind,
//! its death and the rite that calls it are its own.
//!
//! - [`Kit::start`]: its abilities, each its own [`Attack`] with its own shapes and sound.
//! - [`Presence`]: what it looks like while it lives (its props, its ambience), how it turns
//!   below half health, and how it dies.
//! - [`RiteShow`]: the rite's cinematic, from the offering to the boss stepping out.
//!
//! Build them from `common::cine`. Every prop is a helper and is removed in `clean_up`.
use mod_api::{LevelRef, ServerHost};

use crate::common::boss::{Attack, Ctx};
use crate::common::rng::Rng;

/// What the brain tells a boss's presence each tick.
#[derive(Clone, Copy, Debug)]
pub struct Mood {
    /// Its second wind (below half health).
    pub enraged: bool,
    /// An ability is running.
    #[allow(dead_code)] // for presences to come
    pub attacking: bool,
    /// Health, 0 to 1.
    #[allow(dead_code)] // for presences to come
    pub health: f32,
    /// Its phase's size (1.0 vanilla).
    pub size: f64,
    /// Its phase, from 0.
    pub phase: usize,
}

/// A boss's moves and presence.
pub trait Kit: Sync {
    /// How many abilities it has (the brain numbers them 0 up).
    fn count(&self) -> usize;

    /// Its abilities' config sections (`[section]` and its keys, with defaults), appended to
    /// its config file. Each ability reads them back with a code default.
    fn config(&self) -> String;

    /// Starts ability `index` (the brain's numbering, from the boss's profile). `focus`: who
    /// the last ability went after (pick another when there is one). None when it can't start.
    fn start(
        &self,
        index: usize,
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
    ) -> Option<Box<dyn Attack>>;

    /// A fresh presence for one fight.
    fn presence(&self) -> Box<dyn Presence>;

    /// For a boss with several phases: the show at the spot where its next phase rises, in the
    /// last ticks of the silence (`common::phases::Prelude`). None for the shared one.
    fn prelude(&self) -> Option<Box<dyn crate::common::phases::Prelude>> {
        None
    }

    /// The rite's show at `at` (the offering's spot), or None for the shared one.
    fn rite(&self, _at: [f64; 3]) -> Option<Box<dyn RiteShow>> {
        None
    }
}

/// How a boss looks and sounds while it lives, turns and dies.
pub trait Presence: Send {
    /// It has just been summoned or risen: its entrance (sound, burst, props appearing).
    fn arrive(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng);

    /// One tick, while alive (attacking or not).
    fn tick(&mut self, cx: &mut Ctx<'_>, mood: Mood, rng: &mut Rng);

    /// How long its turn below half health lasts, in ticks (it stands still meanwhile).
    fn enrage_ticks(&self) -> i32 {
        50
    }

    /// Tick `t` of its turn (0 first).
    fn enrage(&mut self, cx: &mut Ctx<'_>, t: i32, rng: &mut Rng);

    /// It dies (`last`: for good; false when a phase falls and the next will rise). Set off its death on the stage: its
    /// entity is about to go.
    fn death(&mut self, cx: &mut Ctx<'_>, last: bool, rng: &mut Rng);

    /// Removes its props.
    fn clean_up(&mut self, host: &mut dyn ServerHost);
}

/// A rite's cinematic: it plays at the altar for [`RiteShow::length`] ticks, then the boss is
/// summoned and [`RiteShow::finale`] plays.
pub trait RiteShow: Send {
    fn length(&self) -> i32;

    /// Tick `t` (0 first) of the show.
    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, dimension: &str, t: i32, rng: &mut Rng);

    /// The boss has just been summoned (its id, when the game allowed it).
    fn finale(&mut self, host: &mut dyn ServerHost, level: LevelRef, dimension: &str, boss: Option<u32>, rng: &mut Rng);

    /// Removes its props (the show ended or was cut short).
    fn clean_up(&mut self, host: &mut dyn ServerHost);
}
