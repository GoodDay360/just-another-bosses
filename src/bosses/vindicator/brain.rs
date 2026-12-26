//! The Vindicator's own half: the List it keeps, its dress, its arrival, its second wind and
//! its death. It tracks the one name written on the List, brands that player (a glowing name-tag
//! over their head and a crimson ring at their feet) and sends the next Verdict Cleave as the
//! execution; it also notices the moment someone strikes it so the Executioner's Stance can
//! answer.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use mod_api::{EquipmentSlot, ServerHost};

use crate::common::boss::{Attack, Ctx, distance};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape;
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Sound as StageSound, Vortex};
use crate::common::rng::Rng;
use crate::common::variant::{self, Brain};

use super::shared::{self, GLOW};
use super::{AXE, REACH, axe, cleave, mark, sentence, stance};

/// The List: at most one name, and the ticks left on it.
#[derive(Default)]
pub struct List {
    pub target: Option<(u32, i32)>,
}

fn lock(list: &Arc<Mutex<List>>) -> std::sync::MutexGuard<'_, List> {
    list.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

const ARRIVE: Score = &[
    hit(0, "entity.vindicator.ambient", 0.6, 4.0),
    hit(2, "block.bell.resonate", 0.55, 4.0),
    roll(6, "item.armor.equip_iron", 0.65, 2.0, 3, 4, 0.05),
];
const TURN: Score = &[
    hit(0, "entity.vindicator.celebrate", 0.55, 4.0),
    hit(0, "item.goat_horn.sound.0", 0.55, 4.0),
    roll(3, "block.anvil.land", 0.6, 2.5, 3, 7, 0.07),
    roll(14, "entity.vindicator.ambient", 0.6, 3.0, 3, 8, -0.04),
];
const DEATH: Score = &[
    hit(0, "entity.vindicator.death", 0.6, 4.0),
    hit(1, "block.anvil.land", 0.5, 3.0),
    roll(4, "item.armor.equip_iron", 0.6, 2.0, 3, 6, -0.06),
];

pub struct Vindicator {
    list: Arc<Mutex<List>>,
    taken_hit: Arc<AtomicBool>,
    last: Option<u32>,
    last_move: Option<usize>,
    last_health: f32,
    brand: Option<Prop>,
    frame: i32,
    enraged: bool,
    /// The Sentence is due in this phase (its health is low enough and it hasn't been read).
    sentence_due: bool,
    sentence_phase: Option<usize>,
}

impl Vindicator {
    pub fn new() -> Self {
        Self {
            list: Arc::new(Mutex::new(List::default())),
            taken_hit: Arc::new(AtomicBool::new(false)),
            last: None,
            last_move: None,
            last_health: 0.0,
            brand: None,
            frame: 0,
            enraged: false,
            sentence_due: false,
            sentence_phase: None,
        }
    }

    /// Below half health: the house's verdict is read out once — a short, sharp swell.
    fn turn(&mut self, cx: &mut Ctx<'_>) {
        let Some(at) = cx.position() else { return };
        stage::play(cx.host, cx.dimension, StageSound::new(at, TURN));
        stage::play(
            cx.host,
            cx.dimension,
            Vortex {
                center: shape::up(at, 0.8),
                radius: 5.0,
                height: 4.0,
                ticks: 34,
                arms: 6,
                inward: true,
                look: shared::AIM,
                t: 0,
            },
        );
        stage::play(cx.host, cx.dimension, Shockwave::new(at, 8.0, 16, shared::LOCKED));
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Crit).spread(0.8, 1.2, 0.8).speed(0.1).count(26),
            shape::up(at, 1.6),
            Tier::Show,
        );
    }

    /// Keeps the named player's brand on them: a glowing name-tag over their head and a crimson
    /// ring at their feet, until the name is crossed off or lapses.
    fn brand_tick(&mut self, cx: &mut Ctx<'_>, id: u32) {
        let Some(entity) = cx.host.entity(id) else {
            return;
        };
        let Some(at) = entity.position(&*cx.host) else {
            return;
        };
        let height = entity.dimensions(&*cx.host).map(|d| d[1]).unwrap_or(1.8);
        let head = [at[0], at[1] + height + 0.35, at[2]];
        if self.brand.is_none() {
            let pose = Pose::sized(1.4).turned(shape::quat([0.0, 1.0, 0.0], self.frame as f32 * 0.1));
            self.brand = Prop::spawn(
                cx.host,
                cx.dimension,
                Body::Item("minecraft:name_tag"),
                head,
                [0.0, 0.0],
                pose,
                Style::glowing(GLOW).glide(3),
            );
        }
        if self.frame % 2 == 0 {
            if let Some(prop) = &self.brand {
                let bob = (self.frame as f64 * 0.14).sin() * 0.08;
                prop.glide(cx.host, shape::up(head, bob), None);
            }
            let ring = shape::ring(shape::up(at, 0.12), 1.1, 14, self.frame as f64 * 0.08);
            look::draw(cx.host, cx.level, &shared::AIM, &ring, Tier::Danger);
        }
    }

    fn pick_weighted(&mut self, rng: &mut Rng, low: bool, phase: usize) -> usize {
        let mut options: Vec<(usize, f64)> = vec![(0, 1.0), (1, 1.35), (2, 0.9)];
        if phase > 0 && low {
            options.push((3, 1.15));
        }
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

impl Brain for Vindicator {
    fn transition(
        &mut self,
        _from: usize,
    ) -> Option<Box<dyn crate::common::phases::Prelude>> {
        Some(Box::new(super::rite::FinalVerdict::new()))
    }

    fn dress(&mut self, cx: &mut Ctx<'_>) {
        let gear = [
            ("minecraft:iron_helmet", EquipmentSlot::Head, "Household Helm"),
            ("minecraft:iron_chestplate", EquipmentSlot::Chest, "Household Plate"),
            ("minecraft:iron_leggings", EquipmentSlot::Legs, "Household Greaves"),
            ("minecraft:iron_boots", EquipmentSlot::Feet, "Household Boots"),
            (AXE, EquipmentSlot::MainHand, "The Verdict"),
        ];
        for (id, slot, name) in gear {
            if let Some(item) = variant::gear(cx.host, id, name, true) {
                let _ = cx.living.set_equipment(cx.host, slot, Some(item));
            }
        }
    }

    fn pick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, phase: usize) -> Option<Box<dyn Attack>> {
        if self.sentence_due {
            self.sentence_due = false;
            self.sentence_phase = Some(phase);
            self.last_move = Some(5);
            if let Some(attack) = sentence::Sentence::start(cx, rng) {
                return Some(Box::new(attack));
            }
        }
        let target = cx.pick_target(rng, REACH, self.last)?;
        self.last = Some(target.id());
        // A living name on the List, in reach, calls for the execution.
        let named = {
            let mut list = lock(&self.list);
            let valid = list.target.and_then(|(id, _)| {
                let entity = cx.host.entity(id)?;
                let health = cx.host.living(entity)?.health(&*cx.host)?;
                let at = entity.position(&*cx.host)?;
                let me = cx.position()?;
                (health > 0.0 && distance(at, me) <= REACH).then_some(id)
            });
            if valid.is_none() {
                list.target = None;
            }
            valid
        };
        if let Some(named) = named {
            self.last_move = Some(0);
            return cleave::VerdictCleave::start(cx, rng, Some(named), true, self.list.clone())
                .map(|move_| Box::new(move_) as Box<dyn Attack>);
        }
        // Phase 2 fights with the full kit from the very start.
        let low = phase > 0;
        let mut choice = self.pick_weighted(rng, low, phase);
        let mut attack: Option<Box<dyn Attack>> = match choice {
            1 => mark::NamedMark::start(cx, rng, target.id(), self.list.clone())
                .map(|move_| Box::new(move_) as Box<dyn Attack>),
            2 => axe::AxeThrow::start(cx, rng, Some(target.id()))
                .map(|move_| Box::new(move_) as Box<dyn Attack>),
            3 => stance::Executioner::start(cx, rng, Some(target.id()), self.taken_hit.clone())
                .map(|move_| Box::new(move_) as Box<dyn Attack>),
            _ => cleave::VerdictCleave::start(cx, rng, Some(target.id()), false, self.list.clone())
                .map(|move_| Box::new(move_) as Box<dyn Attack>),
        };
        if attack.is_none() && choice == 1 {
            choice = 0;
            attack = cleave::VerdictCleave::start(cx, rng, Some(target.id()), false, self.list.clone())
                .map(|move_| Box::new(move_) as Box<dyn Attack>);
        }
        if attack.is_some() {
            self.last_move = Some(choice);
        }
        attack
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng, phase: usize) {
        self.frame = self.frame.wrapping_add(1);
        if let Some(health) = cx.living.health(&*cx.host) {
            if self.last_health > 0.0 && health < self.last_health - 1e-3 {
                self.taken_hit.store(true, Ordering::Relaxed);
            }
            self.last_health = health;
        }
        if !self.enraged && phase > 0 {
            self.enraged = true;
            self.turn(cx);
        }
        if self.sentence_phase != Some(phase) && cx.health_fraction() <= 0.62 {
            self.sentence_due = true;
        }
        let mut shown: Option<u32> = None;
        let alive = |cx: &Ctx<'_>, id: u32| -> bool {
            let Some(entity) = cx.host.entity(id) else {
                return false;
            };
            let health = cx
                .host
                .living(entity)
                .and_then(|living| living.health(&*cx.host));
            let Some(at) = entity.position(&*cx.host) else {
                return false;
            };
            let near = cx
                .position()
                .is_some_and(|me| distance(at, me) <= REACH * 1.6);
            health.is_some_and(|h| h > 0.0) && near
        };
        {
            let mut list = lock(&self.list);
            if let Some((id, left)) = list.target {
                if left <= 1 || !alive(cx, id) {
                    list.target = None;
                } else {
                    list.target = Some((id, left - 1));
                    shown = Some(id);
                }
            }
        }
        match shown {
            Some(id) => self.brand_tick(cx, id),
            None => {
                if let Some(prop) = self.brand.take() {
                    prop.remove(cx.host);
                }
            }
        }
    }

    fn enter(&mut self, cx: &mut Ctx<'_>, _phase: usize) {
        let Some(at) = cx.position() else { return };
        let some_eyes = cx.eyes().unwrap_or(shape::up(at, 2.0));
        stage::play(cx.host, cx.dimension, StageSound::new(some_eyes, ARRIVE));
        stage::play(cx.host, cx.dimension, Shockwave::new(at, 6.5, 14, shared::AIM));
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Crit).spread(1.0, 1.4, 1.0).speed(0.1).count(24),
            some_eyes,
            Tier::Show,
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Soul).spread(0.8, 1.2, 0.8).speed(0.05).count(14),
            some_eyes,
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
        let Some(at) = cx.position() else { return };
        let center = shape::up(at, 1.8);
        stage::play(cx.host, cx.dimension, StageSound::new(center, DEATH));
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Crit).spread(1.2, 1.4, 1.2).speed(0.12).count(30),
            center,
            Tier::Show,
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Soul).spread(1.0, 1.2, 1.0).speed(0.06).count(18),
            center,
            Tier::Show,
        );
        let _ = sound::length(DEATH);
    }

    fn clean(&mut self, host: &mut dyn ServerHost) {
        if let Some(prop) = self.brand.take() {
            prop.remove(host);
        }
        lock(&self.list).target = None;
        self.taken_hit.store(false, Ordering::Relaxed);
    }
}
