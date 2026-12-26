//! The Unyoked Ravager's own half: **Shatterfloor** — the broken floor tiles of the arena.
//!
//! Attacks that stomp or land hand shattered tiles to the brain (`Pending`). The brain lays
//! each out as a dark, level block-display plate sunk into the ground, outlined in pale road
//! tones, and keeps it as a **hazard pit** for `pit_seconds`: every `pulse_ticks` anyone
//! standing on the tile takes `pulse_damage` **soul** damage (armor and shields don't help:
//! stay on intact floor). When its time runs out the tile crumbles away.
//!
//! The brain also chooses between Rampage Stomp, Gore, Roar and Horn Sweep, and plays the arrival,
//! second-wind swell and death. All tiles are `Prop`s removed on expiry, death and `clean`.
use std::sync::{Arc, Mutex};

use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape;
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Debris, Shockwave, Sound as StageSound};
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;
use crate::common::variant::Brain;

use super::hit::{self, PIT};
use super::{REACH, charge, gore, roar, stomp, sweep};

pub const CONFIG: &str = "\
[shatterfloor]
# Shatterfloor: a shattered floor tile is a hazard pit for `pit_seconds`; standing on one pulses
# `pulse_damage` soul damage every `pulse_ticks`.
pit_seconds = 10.0
pulse_ticks = 10
pulse_damage = 3.0
";

struct PitSettings {
    ticks: i32,
    pulse: i32,
    damage: f32,
}

impl PitSettings {
    fn load() -> Self {
        let v = config::current(super::NAME);
        Self {
            ticks: (v.ranged("shatterfloor.pit_seconds", 10.0, 1.0, 60.0) * 20.0).round() as i32,
            pulse: v.ranged("shatterfloor.pulse_ticks", 10.0, 4.0, 80.0) as i32,
            damage: v.ranged("shatterfloor.pulse_damage", 3.0, 0.0, 200.0) as f32,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PitRequest {
    pub at: [f64; 3],
    pub half: f64,
}

pub type Pending = Arc<Mutex<Vec<PitRequest>>>;

pub fn new_pending() -> Pending {
    Arc::new(Mutex::new(Vec::new()))
}

pub fn lock(pending: &Pending) -> std::sync::MutexGuard<'_, Vec<PitRequest>> {
    pending.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

struct Pit {
    at: [f64; 3],
    half: f64,
    left: i32,
    total: i32,
    prop: Option<Prop>,
}

const ARRIVE: Score = &[
    hit(0, "entity.ravager.roar", 0.5, 4.5),
    hit(0, "entity.ravager.ambient", 0.55, 3.5),
    roll(3, "entity.ravager.step", 0.55, 3.0, 3, 4, 0.05),
    hit(12, "item.goat_horn.sound.1", 0.55, 4.0),
];
const TURN: Score = &[
    hit(0, "entity.ravager.roar", 0.5, 4.5),
    hit(0, "item.goat_horn.sound.1", 0.55, 4.5),
    roll(3, "block.stone.break", 0.55, 3.0, 4, 5, 0.04),
    hit(38, "item.mace.smash_ground_heavy", 0.55, 4.0),
];
const DEATH: Score = &[
    hit(0, "entity.ravager.death", 0.55, 4.5),
    hit(0, "block.stone.break", 0.55, 3.5),
    roll(4, "block.gravel.break", 0.6, 2.5, 4, 5, -0.04),
    hit(18, "item.goat_horn.sound.1", 0.55, 3.5),
];

pub struct Unyoked {
    last: Option<u32>,
    last_move: Option<usize>,
    pending: Pending,
    pits: Vec<Pit>,
    frame: i32,
    enraged: bool,
}

impl Unyoked {
    pub fn new() -> Self {
        Self {
            last: None,
            last_move: None,
            pending: new_pending(),
            pits: Vec::new(),
            frame: 0,
            enraged: false,
        }
    }

    fn lay_out(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let settings = PitSettings::load();
        let k = hit::bulk(cx);
        let incoming = {
            let mut pending = lock(&self.pending);
            std::mem::take(&mut *pending)
        };
        for req in incoming {
            // Never twice on the same tile: refresh the pit instead.
            if let Some(pit) = self
                .pits
                .iter_mut()
                .find(|p| shape::flat_distance(p.at, req.at) < p.half.min(req.half) * 0.6)
            {
                pit.left = settings.ticks;
                continue;
            }
            let pose = Pose::block([req.half as f32 * 2.0, 0.08, req.half as f32 * 2.0]);
            let prop = Prop::spawn(
                cx.host,
                cx.dimension,
                Body::Block("minecraft:blackstone"),
                shape::up(req.at, 0.03),
                [0.0, 0.0],
                pose,
                Style::glowing(PIT as i32).glide(2),
            );
            Debris::burst(
                cx.host,
                cx.dimension,
                "minecraft:cobblestone",
                shape::up(req.at, 0.2),
                4,
                0.45,
                0.22,
                rng,
            );
            look::puff(
                cx.host,
                cx.level,
                &Look::block("minecraft:cobblestone")
                    .spread(req.half * 0.6, 0.15, req.half * 0.6)
                    .speed(0.1)
                    .count(14),
                shape::up(req.at, 0.25),
                Tier::Show,
            );
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::LargeSmoke)
                    .spread(req.half * 0.5, 0.3, req.half * 0.5)
                    .speed(0.04)
                    .count(8),
                shape::up(req.at, 0.4),
                Tier::Show,
            );
            sound::play(
                cx.host,
                cx.level,
                "block.stone.break",
                req.at,
                2.2,
                0.65,
                Tier::Show,
            );
            self.pits.push(Pit {
                at: req.at,
                half: req.half,
                left: settings.ticks,
                total: settings.ticks.max(1),
                prop,
            });
        }
        let _ = k;
    }

    fn tick_pits(&mut self, cx: &mut Ctx<'_>) {
        let settings = PitSettings::load();
        let k = hit::bulk(cx);
        let pulse = settings.pulse.max(4);
        let mut i = 0;
        while i < self.pits.len() {
            let at = self.pits[i].at;
            let half = self.pits[i].half;
            let total = self.pits[i].total;
            self.pits[i].left -= 1;
            let left = self.pits[i].left;
            let age = total - left;
            // The outline of the pit, pale and steady: it is still a hazard.
            if self.frame % 2 == 0 {
                let pts = hit::square_points(at, half * 0.92);
                look::draw(
                    cx.host,
                    cx.level,
                    &Look::dust(0xE8C9A0, 1.2),
                    &pts,
                    Tier::Ambient,
                );
                if self.frame % 4 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Smoke).spread(half * 0.5, 0.1, half * 0.5).speed(0.02).count(2),
                        shape::up(at, 0.2),
                        Tier::Ambient,
                    );
                }
            }
            if age > 0 && age % pulse == 0 {
                let blow = Blow::new(settings.damage, Kind::Soul);
                for (entity, pos) in hit::around(cx, at, half * 1.5, 2.0 * k) {
                    let dx = (pos[0] - at[0]).abs();
                    let dz = (pos[2] - at[2]).abs();
                    if dx <= half && dz <= half && pos[1] >= at[1] - 1.0 && pos[1] <= at[1] + 2.0 * k {
                        if crate::common::strike::land(cx, entity, at, blow, None) {
                            hit::hit_sparks(cx, pos);
                        }
                    }
                }
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::dust(0xE8C9A0, 1.5).spread(half * 0.7, 0.2, half * 0.7).count(6),
                    shape::up(at, 0.25),
                    Tier::Show,
                );
            }
            if left <= 0 {
                let pit = self.pits.remove(i);
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Poof).spread(pit.half * 0.6, 0.2, pit.half * 0.6).count(8),
                    shape::up(pit.at, 0.2),
                    Tier::Show,
                );
                if let Some(prop) = pit.prop {
                    prop.remove(cx.host);
                }
                continue;
            }
            i += 1;
        }
    }

    fn pick_weighted(&mut self, rng: &mut Rng, low: bool) -> usize {
        let mut options: Vec<(usize, f64)> = vec![
            (0, if low { 1.35 } else { 1.15 }), // Rampage Stomp
            (1, 1.0),                           // Gore
            (2, 0.9),                           // Roar
            (3, if low { 1.1 } else { 1.0 }),   // Horn Sweep
            (4, 1.35),                          // Unstoppable Charge (phase 2 only)
        ];
        if let Some(last) = self.last_move {
            for (index, weight) in options.iter_mut() {
                if *index == last {
                    *weight *= 0.35;
                }
            }
        }
        let total: f64 = options.iter().map(|(_, w)| *w).sum();
        let mut roll = rng.unit() * total;
        for (index, weight) in &options {
            roll -= *weight;
            if roll < 0.0 {
                return *index;
            }
        }
        options.last().map(|(index, _)| *index).unwrap_or(0)
    }
}

impl Brain for Unyoked {
    fn transition(
        &mut self,
        _from: usize,
    ) -> Option<Box<dyn crate::common::phases::Prelude>> {
        Some(Box::new(super::rite::HoovesReturn::new()))
    }

    fn pick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, phase: usize) -> Option<Box<dyn Attack>> {
        let target = cx.pick_target(rng, REACH, self.last)?;
        self.last = Some(target.id());
        if phase == 0 {
            // Phase 1: the beast, with gore and stomp (no sitting idle).
            let attack = if rng.unit() < 0.55 {
                gore::Gore::start(cx, rng, Some(target.id()))
                    .map(|m| Box::new(m) as Box<dyn Attack>)
            } else {
                stomp::RampageStomp::start(cx, rng, self.pending.clone(), false)
                    .map(|m| Box::new(m) as Box<dyn Attack>)
            };
            if attack.is_some() {
                self.last_move = Some(0);
            }
            return attack;
        }
        // Phase 2 fights with everything turned up from the start (the extra tiles, wider
        // arcs, and the Unstoppable Charge).
        let low = phase > 0 || cx.health_fraction() <= 0.5;
        let choice = self.pick_weighted(rng, low);
        let attack: Option<Box<dyn Attack>> = match choice {
            0 => stomp::RampageStomp::start(cx, rng, self.pending.clone(), low)
                .map(|m| Box::new(m) as Box<dyn Attack>),
            1 => gore::Gore::start(cx, rng, Some(target.id()))
                .map(|m| Box::new(m) as Box<dyn Attack>),
            2 => roar::Roar::start(cx, rng, low).map(|m| Box::new(m) as Box<dyn Attack>),
            3 => sweep::HornSweep::start(cx, rng, Some(target.id()), self.pending.clone(), low)
                .map(|m| Box::new(m) as Box<dyn Attack>),
            4 => charge::Charge::start(cx, rng, Some(target.id()))
                .map(|m| Box::new(m) as Box<dyn Attack>),
            _ => None,
        };
        if attack.is_some() {
            self.last_move = Some(choice);
        }
        attack
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, _phase: usize) {
        self.frame = self.frame.wrapping_add(1);
        self.lay_out(cx, rng);
        self.tick_pits(cx);
        if !self.enraged && cx.health_fraction() <= 0.5 {
            self.enraged = true;
            if let Some(feet) = cx.position() {
                let k = hit::bulk(cx);
                let chest = shape::up(feet, 1.6 * k);
                stage::play(cx.host, cx.dimension, StageSound::new(chest, TURN));
                stage::play(cx.host, cx.dimension, Shockwave::new(feet, 9.0, 14, hit::AIM));
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::LargeSmoke).spread(0.9 * k, 0.7, 0.9 * k).speed(0.05).count(18),
                    chest,
                    Tier::Show,
                );
            }
        }
    }

    fn enter(&mut self, cx: &mut Ctx<'_>, _phase: usize) {
        let Some(feet) = cx.position() else { return };
        let k = hit::bulk(cx);
        let chest = shape::up(feet, 1.5 * k);
        stage::play(cx.host, cx.dimension, StageSound::new(chest, ARRIVE));
        stage::play(cx.host, cx.dimension, Shockwave::new(feet, 8.0, 14, hit::AIM));
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::LargeSmoke).spread(0.9 * k, 0.6, 0.9 * k).speed(0.05).count(16),
            chest,
            Tier::Show,
        );
    }

    fn rate(&self, phase: usize, health: f32) -> f64 {
        if phase == 0 {
            0.6
        } else if health > 0.5 {
            1.0
        } else {
            1.3
        }
    }

    fn death(&mut self, cx: &mut Ctx<'_>) {
        for pit in self.pits.drain(..) {
            if let Some(prop) = pit.prop {
                prop.remove(cx.host);
            }
        }
        lock(&self.pending).clear();
        if let Some(feet) = cx.position() {
            let k = hit::bulk(cx);
            let chest = shape::up(feet, 1.4 * k);
            stage::play(cx.host, cx.dimension, StageSound::new(chest, DEATH));
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::LargeSmoke).spread(0.9 * k, 0.8, 0.9 * k).speed(0.05).count(20),
                chest,
                Tier::Show,
            );
        }
    }

    fn clean(&mut self, host: &mut dyn ServerHost) {
        for pit in self.pits.drain(..) {
            if let Some(prop) = pit.prop {
                prop.remove(host);
            }
        }
        lock(&self.pending).clear();
    }
}
