//! The Fearless Zoglin's own half: its arrival, its second-wind swell, its death — and the
//! choice between Fearless Charge, Wall Bounce, Tusks and Trample.
//!
//! Phase 1 (the first 25% of the fight) is still mostly the beast: its own teeth, now and then
//! a Fearless Charge. Phase 2 is the whole beast, Wall Bounce unlocked, and at half health it
//! turns again: faster, longer Trample, quicker charge.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Pt};
use crate::common::cine::shape;
use crate::common::cine::sound::{Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Sound as StageSound};
use crate::common::rng::Rng;
use crate::common::variant::Brain;

use super::hit;
use super::{REACH, bounce, charge, trample, tusks};

const ARRIVE: Score = &[
    hit(0, "entity.zoglin.ambient", 0.5, 4.0),
    hit(0, "entity.zoglin.angry", 0.55, 3.5),
    roll(3, "entity.zoglin.step", 0.55, 3.0, 3, 4, 0.05),
    hit(12, "item.goat_horn.sound.6", 0.55, 4.0),
];
const TURN: Score = &[
    hit(0, "entity.zoglin.hurt", 0.5, 4.0),
    hit(0, "item.goat_horn.sound.6", 0.55, 4.5),
    roll(3, "entity.zoglin.angry", 0.5, 3.5, 4, 6, 0.05),
    hit(38, "entity.zoglin.attack", 0.55, 4.0),
];
const DEATH: Score = &[
    hit(0, "entity.zoglin.death", 0.55, 4.0),
    hit(0, "entity.hoglin.death", 0.55, 3.5),
    roll(4, "block.netherrack.break", 0.6, 2.5, 4, 4, -0.04),
    hit(18, "item.goat_horn.sound.6", 0.55, 3.5),
];

pub struct Rampager {
    last: Option<u32>,
    last_move: Option<usize>,
    frame: i32,
    enraged: bool,
}

impl Rampager {
    pub fn new() -> Self {
        Self {
            last: None,
            last_move: None,
            frame: 0,
            enraged: false,
        }
    }

    fn pick_weighted(&mut self, rng: &mut Rng, low: bool) -> usize {
        let mut options: Vec<(usize, f64)> = vec![
            (0, 1.1),                             // Fearless Charge
            (1, if low { 1.0 } else { 0.0 }),     // Wall Bounce (phase 2 second wind only)
            (2, 1.0),                             // Tusks
            (3, 0.95),                            // Trample
        ];
        if let Some(last) = self.last_move {
            for (index, weight) in options.iter_mut() {
                if *index == last && *weight > 0.0 {
                    *weight *= 0.35;
                }
            }
        }
        let total: f64 = options.iter().map(|(_, w)| *w).sum();
        if total <= 0.0 {
            return 0;
        }
        let mut roll = rng.unit() * total;
        for (index, weight) in &options {
            if *weight <= 0.0 {
                continue;
            }
            roll -= *weight;
            if roll < 0.0 {
                return *index;
            }
        }
        options
            .iter()
            .rev()
            .find(|(_, w)| *w > 0.0)
            .map(|(index, _)| *index)
            .unwrap_or(0)
    }
}

impl Brain for Rampager {
    fn transition(
        &mut self,
        _from: usize,
    ) -> Option<Box<dyn crate::common::phases::Prelude>> {
        Some(Box::new(super::rite::ChargeReturns::new()))
    }

    fn pick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, phase: usize) -> Option<Box<dyn Attack>> {
        let target = cx.pick_target(rng, REACH, self.last)?;
        self.last = Some(target.id());
        // Phase 2 fights with the full kit from the very start.
        let low = phase > 0;
        if phase == 0 {
            // Still a beast first: its own teeth, now and then a Fearless Charge.
            if rng.unit() < 0.55 {
                return None;
            }
            return charge::FearlessCharge::start(cx, rng, Some(target.id()), false)
                .map(|m| Box::new(m) as Box<dyn Attack>);
        }
        let choice = self.pick_weighted(rng, low);
        let attack: Option<Box<dyn Attack>> = match choice {
            0 => charge::FearlessCharge::start(cx, rng, Some(target.id()), low)
                .map(|m| Box::new(m) as Box<dyn Attack>),
            1 => bounce::WallBounce::start(cx, rng, Some(target.id()))
                .map(|m| Box::new(m) as Box<dyn Attack>),
            2 => tusks::ZoglinTusks::start(cx, rng, Some(target.id()), low)
                .map(|m| Box::new(m) as Box<dyn Attack>),
            3 => trample::Trample::start(cx, rng, Some(target.id()), low)
                .map(|m| Box::new(m) as Box<dyn Attack>),
            _ => None,
        };
        if attack.is_some() {
            self.last_move = Some(choice);
        }
        attack
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng, _phase: usize) {
        self.frame = self.frame.wrapping_add(1);
        if self.frame % 6 == 0
            && let Some(feet) = cx.position()
        {
            let k = hit::bulk(cx);
            look::puff(
                cx.host,
                cx.level,
                &look::Look::of(Pt::LargeSmoke).spread(0.5 * k, 0.3, 0.5 * k).speed(0.03).count(2),
                shape::up(feet, 0.5 * k),
                Tier::Ambient,
            );
        }
        if !self.enraged && cx.health_fraction() <= 0.5 && self.frame > 1 {
            self.enraged = true;
            if let Some(feet) = cx.position() {
                let k = hit::bulk(cx);
                let chest = shape::up(feet, 1.6 * k);
                stage::play(cx.host, cx.dimension, StageSound::new(chest, TURN));
                stage::play(cx.host, cx.dimension, Shockwave::new(feet, 8.0, 14, hit::AIM));
                look::puff(
                    cx.host,
                    cx.level,
                    &look::Look::of(Pt::SmallFlame).spread(0.9 * k, 0.8 * k, 0.9 * k).speed(0.05).count(18),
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
        stage::play(cx.host, cx.dimension, Shockwave::new(feet, 7.0, 14, hit::AIM));
        look::puff(
            cx.host,
            cx.level,
            &look::Look::of(Pt::LargeSmoke).spread(0.8 * k, 0.6, 0.8 * k).speed(0.05).count(16),
            chest,
            Tier::Show,
        );
    }

    fn rate(&self, phase: usize, health: f32) -> f64 {
        if phase == 0 {
            0.75
        } else if health > 0.5 {
            1.05
        } else {
            1.55
        }
    }

    fn death(&mut self, cx: &mut Ctx<'_>) {
        if let Some(feet) = cx.position() {
            let k = hit::bulk(cx);
            let chest = shape::up(feet, 1.3 * k);
            stage::play(cx.host, cx.dimension, StageSound::new(chest, DEATH));
            look::puff(
                cx.host,
                cx.level,
                &look::Look::of(Pt::LargeSmoke).spread(0.8 * k, 0.8, 0.8 * k).speed(0.05).count(20),
                chest,
                Tier::Show,
            );
            look::puff(
                cx.host,
                cx.level,
                &look::Look::of(Pt::SmallFlame).spread(0.6 * k, 0.6, 0.6 * k).speed(0.05).count(14),
                chest,
                Tier::Show,
            );
        }
    }

    fn clean(&mut self, _host: &mut dyn ServerHost) {}
}
