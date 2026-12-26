//! The Cinder Knight's own half: **Gate Oath** — the blighted line it plants and keeps.
//!
//! The line lives here on the brain: `Oath Line` hands it over through a one-slot board, and
//! every tick the brain draws it, pulses its soul damage to players standing on it, and checks
//! whether the Knight himself has stepped across his own oath. If he has (walking after you, or
//! knocked over it), the blight burns him, the line collapses, and `stagger` is set: the next
//! `pick` becomes a `Stagger` move — he reels for the configured ticks, wide open.
//!
//! Around that it chooses between Oath Line (only when no line stands), Cinder Wave, Black
//! Flame and Gate Slam, with its own arrival, second-wind swell, cadence and death.
use mod_api::{EquipmentSlot, ServerHost};

use crate::common::boss::{Attack, Ctx};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Pt};
use crate::common::cine::shape;
use crate::common::cine::sound::{Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Sound as StageSound};
use crate::common::rng::Rng;
use crate::common::variant::{self, Brain};

use super::hit::{self, SOUL_FLAME};
use super::oath::{self, Oath, PendingOath, Stagger};
use super::{REACH, SWORD, flame, oath_line, slam, wave};

const ARRIVE: Score = &[
    hit(0, "entity.wither_skeleton.ambient", 0.55, 4.0),
    hit(0, "block.soul_sand.break", 0.6, 3.0),
    roll(4, "block.fire.ambient", 0.6, 2.5, 3, 5, 0.05),
    hit(12, "item.goat_horn.sound.1", 0.55, 4.0),
];
const TURN: Score = &[
    hit(0, "entity.wither_skeleton.hurt", 0.55, 4.0),
    hit(0, "item.goat_horn.sound.7", 0.55, 4.0),
    roll(3, "block.fire.ambient", 0.55, 3.0, 4, 5, 0.04),
    roll(10, "entity.wither_skeleton.ambient", 0.5, 3.0, 3, 7, -0.04),
];
const DEATH: Score = &[
    hit(0, "entity.wither_skeleton.death", 0.6, 4.0),
    hit(0, "block.fire.extinguish", 0.55, 3.5),
    roll(3, "block.soul_sand.break", 0.6, 2.5, 3, 5, -0.04),
    hit(16, "block.bell.resonate", 0.5, 3.0),
];

pub struct Knight {
    oath: PendingOath,
    active: Option<Oath>,
    stagger: i32,
    last: Option<u32>,
    last_move: Option<usize>,
    frame: i32,
    enraged: bool,
}

impl Knight {
    pub fn new() -> Self {
        Self {
            oath: oath::new_pending(),
            active: None,
            stagger: 0,
            last: None,
            last_move: None,
            frame: 0,
            enraged: false,
        }
    }

    fn pick_weighted(&mut self, rng: &mut Rng, has_oath: bool, low: bool, phase: usize) -> usize {
        let mut options: Vec<(usize, f64)> = vec![
            (0, if has_oath { 0.0 } else { 1.3 }), // Oath Line
            (1, 1.0),                              // Cinder Wave
            (2, if phase == 0 { 0.0 } else if low { 1.1 } else { 0.9 }), // Black Flame
            (3, 1.0),                              // Gate Slam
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
            return 1;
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
            .unwrap_or(1)
    }
}

impl Brain for Knight {
    fn transition(
        &mut self,
        _from: usize,
    ) -> Option<Box<dyn crate::common::phases::Prelude>> {
        Some(Box::new(super::rite::OathUnbroken::new()))
    }

    fn dress(&mut self, cx: &mut Ctx<'_>) {
        let gear = [
            ("minecraft:chainmail_helmet", EquipmentSlot::Head, "Blighted Helm"),
            ("minecraft:chainmail_chestplate", EquipmentSlot::Chest, "Blighted Hauberk"),
            ("minecraft:chainmail_leggings", EquipmentSlot::Legs, "Blighted Greaves"),
            ("minecraft:chainmail_boots", EquipmentSlot::Feet, "Blighted Boots"),
            (SWORD, EquipmentSlot::MainHand, "The Blight"),
        ];
        for (id, slot, name) in gear {
            if let Some(item) = variant::gear(cx.host, id, name, true) {
                let _ = cx.living.set_equipment(cx.host, slot, Some(item));
            }
        }
    }

    fn pick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, phase: usize) -> Option<Box<dyn Attack>> {
        // Reeling from his own blight: the opening.
        if self.stagger > 0 {
            let ticks = std::mem::take(&mut self.stagger);
            return Some(Box::new(Stagger::new(ticks)));
        }
        let target = cx.pick_target(rng, REACH, self.last)?;
        self.last = Some(target.id());
        // Phase 2 fights with the full kit from the very start.
        let low = phase > 0;
        let has_oath = self.active.is_some();
        let choice = self.pick_weighted(rng, has_oath, low, phase);
        let attack: Option<Box<dyn Attack>> = match choice {
            0 => oath_line::OathLine::start(cx, rng, Some(target.id()), self.oath.clone())
                .map(|m| Box::new(m) as Box<dyn Attack>),
            1 => wave::CinderWave::start(cx, rng, Some(target.id()), low)
                .map(|m| Box::new(m) as Box<dyn Attack>),
            2 => flame::BlackFlame::start(cx, rng, Some(target.id()), low)
                .map(|m| Box::new(m) as Box<dyn Attack>),
            3 => slam::GateSlam::start(cx, rng).map(|m| Box::new(m) as Box<dyn Attack>),
            _ => None,
        };
        if attack.is_some() {
            self.last_move = Some(choice);
        }
        attack
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng, phase: usize) {
        self.frame = self.frame.wrapping_add(1);
        // A line planted this tick.
        if let Some(line) = oath::lock(&self.oath).take() {
            self.active = Some(line);
        }
        // The blight's pulses and its judgement on the Knight himself.
        oath::tick(cx, &mut self.active, &mut self.stagger, self.frame);
        // A few blight motes always drift off him.
        if self.frame % 5 == 0
            && let Some(me) = cx.position()
        {
            let k = hit::bulk(cx);
            look::puff(
                cx.host,
                cx.level,
                &SOUL_FLAME,
                shape::up(me, 0.6 + 1.2 * k),
                Tier::Ambient,
            );
        }
        if !self.enraged && phase > 0 {
            self.enraged = true;
            if let Some(at) = cx.position() {
                let k = hit::bulk(cx);
                let chest = shape::up(at, 1.4 * k);
                stage::play(cx.host, cx.dimension, StageSound::new(chest, TURN));
                stage::play(cx.host, cx.dimension, Shockwave::new(at, 7.0, 14, hit::AIM));
                look::puff(
                    cx.host,
                    cx.level,
                    &crate::common::cine::look::Look::of(Pt::SoulFlame)
                        .spread(0.8, 1.0, 0.8)
                        .speed(0.06)
                        .count(22),
                    chest,
                    Tier::Show,
                );
            }
        }
    }

    fn enter(&mut self, cx: &mut Ctx<'_>, _phase: usize) {
        let Some(at) = cx.position() else { return };
        let k = hit::bulk(cx);
        let chest = shape::up(at, 1.4 * k);
        stage::play(cx.host, cx.dimension, StageSound::new(chest, ARRIVE));
        stage::play(cx.host, cx.dimension, Shockwave::new(at, 6.5, 14, hit::AIM));
        look::puff(
            cx.host,
            cx.level,
            &crate::common::cine::look::Look::of(Pt::SoulFlame)
                .spread(0.8, 1.0, 0.8)
                .speed(0.05)
                .count(20),
            chest,
            Tier::Show,
        );
    }

    fn rate(&self, phase: usize, health: f32) -> f64 {
        if phase == 0 {
            0.75
        } else if health > 0.5 {
            1.0
        } else {
            1.35
        }
    }

    fn death(&mut self, cx: &mut Ctx<'_>) {
        self.active = None;
        oath::lock(&self.oath).take();
        if let Some(at) = cx.position() {
            let k = hit::bulk(cx);
            let chest = shape::up(at, 1.2 * k);
            stage::play(cx.host, cx.dimension, StageSound::new(chest, DEATH));
            look::puff(
                cx.host,
                cx.level,
                &crate::common::cine::look::Look::of(Pt::SoulFlame)
                    .spread(0.8, 1.0, 0.8)
                    .speed(0.07)
                    .count(24),
                chest,
                Tier::Show,
            );
            look::puff(
                cx.host,
                cx.level,
                &crate::common::cine::look::Look::of(Pt::LargeSmoke)
                    .spread(0.7, 0.8, 0.7)
                    .speed(0.04)
                    .count(16),
                chest,
                Tier::Show,
            );
        }
    }

    fn clean(&mut self, _host: &mut dyn ServerHost) {
        self.active = None;
        oath::lock(&self.oath).take();
        self.stagger = 0;
    }
}
