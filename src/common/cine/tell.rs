//! Telegraph helpers: a boss's own [`Palette`] (how its dangers look while aimed and once
//! locked), wind-up lengths that never keep a beat, and [`Voices`], the scores an attack has
//! playing at fixed spots.
use mod_api::{LevelRef, ServerHost};

use super::budget::Tier;
use super::look::{self, Look};
use super::shape::P;
use super::sound::{Playing, Score};
use crate::common::boss::Ctx;
use crate::common::rng::Rng;

/// How a boss draws danger: `aim` while it can still move, `locked` once it can't (the last
/// `lock` ticks). Each boss has its own colours; the rule (it lands where it's drawn) is shared.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub aim: Look,
    pub locked: Look,
    pub lock: i32,
}

impl Palette {
    pub const fn new(aim: Look, locked: Look, lock: i32) -> Self {
        Self { aim, locked, lock }
    }

    /// Draws `points` as a danger, `left` ticks before it lands.
    pub fn draw(&self, cx: &mut Ctx<'_>, points: &[P], left: i32) {
        let look = if left <= self.lock { &self.locked } else { &self.aim };
        look::draw(cx.host, cx.level, look, points, Tier::Danger);
    }

    /// The same, outside an attack (a rite, a stage effect).
    pub fn draw_at(&self, host: &mut dyn ServerHost, level: LevelRef, points: &[P], left: i32) {
        let look = if left <= self.lock { &self.locked } else { &self.aim };
        look::draw(host, level, look, points, Tier::Danger);
    }
}

/// A wind-up: `least` plus up to `jitter` ticks, sometimes (`hold_chance`) held 10 to 20
/// ticks longer to catch an early dodge.
pub fn windup(rng: &mut Rng, least: i32, jitter: i32, hold_chance: f64) -> i32 {
    let base = least + (rng.unit() * jitter.max(0) as f64) as i32;
    if rng.unit() < hold_chance {
        base + 10 + (rng.unit() * 10.0) as i32
    } else {
        base
    }
}

/// Scores playing at fixed spots, for an attack to tick.
#[derive(Default)]
pub struct Voices(Vec<(P, Playing)>);

impl Voices {
    pub fn play(&mut self, at: P, score: Score) {
        self.0.push((at, Playing::new(score)));
    }

    pub fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef) {
        self.0.retain_mut(|(at, playing)| playing.tick(host, level, *at));
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// A marked spot on the ground counting down to its blow: a ring of `radius`, with an inner ring
/// growing to meet it as `left` runs out (the last `Palette::lock` ticks in the locked look).
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub at: P,
    pub radius: f64,
    pub left: i32,
    pub total: i32,
    /// The attack's own note on it (which wave, which kind of blow).
    pub tag: u8,
}

impl Mark {
    pub fn new(at: P, radius: f64, ticks: i32, tag: u8) -> Self {
        Self {
            at,
            radius,
            left: ticks.max(1),
            total: ticks.max(1),
            tag,
        }
    }

    /// Its outline now: the ring and the growing inner ring.
    pub fn points(&self) -> Vec<P> {
        let ground = super::shape::up(self.at, 0.12);
        let n = ((self.radius * 7.0) as usize).clamp(10, 56);
        let mut points = super::shape::ring(ground, self.radius, n, 0.0);
        let grow = 1.0 - (self.left - 1).max(0) as f64 / self.total as f64;
        let inner = (self.radius * grow).max(0.25);
        points.extend(super::shape::ring(ground, inner, ((n as f64) * grow) as usize + 4, self.left as f64 * 0.15));
        points
    }
}

/// Ticks `marks`: draws each in `palette`, counts it down, and returns those whose time came
/// (removed from the list).
pub fn tick_marks(cx: &mut Ctx<'_>, palette: &Palette, marks: &mut Vec<Mark>) -> Vec<Mark> {
    let mut landed = Vec::new();
    marks.retain_mut(|mark| {
        let points = mark.points();
        palette.draw(cx, &points, mark.left);
        mark.left -= 1;
        if mark.left <= 0 {
            landed.push(*mark);
            false
        } else {
            true
        }
    });
    landed
}
