//! The Rotting Villager's own half: the emerald trades lying on the ground, its dress, arrival,
//! second wind and death.
//!
//! **The Bad Trade**: `Emerald Toss` hands trades to [`board`](super::trade); the brain lays out
//! one glowing emerald display per trade and keeps it turning over its spot. A trade is **good**
//! (a living bright green, spitting totem sparks and chimes) or **bad** (a dull moss-green, its
//! witch smoke and a low villager grunt), and its ring shrinks as its time runs out. Step onto
//! one to take it:
//! - good: healing (instant health + Regeneration) and a cure — Poison, Wither, Slowness and
//!   Hunger are lifted;
//! - bad: Poison and Slowness, and the rot feeds him (he heals a little).
//! Let it close and it puffs out. The colours and the ring are the whole tell: decide fast, and
//! refuse the bad trades.
use mod_api::{ActiveEffect, EntityRef, EquipmentSlot, ServerHost};

use crate::common::boss::{Attack, Ctx};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Sound as StageSound};
use crate::common::config;
use crate::common::rng::Rng;
use crate::common::variant::{self, Brain};

use super::hit::{self, BAD, GOOD};
use super::trade::{self, Pending};
use super::{EMERALD, NAME, REACH, bargain, drain, plague, toss};

pub const CONFIG: &str = "\
[the_bad_trade]
# A good trade cures Poison, Wither, Slowness and Hunger, and grants instant health plus
# Regeneration for `good_regen_seconds`. A bad trade hexes with Poison and Slowness for
# `bad_hex_seconds` and heals the Villager by `bad_heal` (vanilla health points).
good_regen_seconds = 3.0
bad_hex_seconds = 5.0
bad_heal = 0.5
";

struct TradeSettings {
    regen: i32,
    hex: i32,
    heal: f32,
}

impl TradeSettings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            regen: (v.ranged("the_bad_trade.good_regen_seconds", 3.0, 0.0, 30.0) * 20.0).round() as i32,
            hex: (v.ranged("the_bad_trade.bad_hex_seconds", 5.0, 0.0, 30.0) * 20.0).round() as i32,
            heal: v.ranged("the_bad_trade.bad_heal", 0.5, 0.0, 20.0) as f32,
        }
    }
}

const ARRIVE: Score = &[
    hit(0, "entity.zombie_villager.ambient", 0.55, 4.0),
    hit(0, "block.gravel.break", 0.6, 2.5),
    roll(3, "entity.zombie.step", 0.6, 2.5, 3, 5, 0.05),
    hit(10, "block.amethyst_block.chime", 0.6, 3.0),
];
const TURN: Score = &[
    hit(0, "entity.zombie_villager.hurt", 0.5, 4.0),
    roll(0, "block.brewing_stand.brew", 0.55, 3.0, 3, 7, 0.06),
    roll(4, "entity.villager.trade", 0.6, 3.0, 3, 8, -0.04),
    hit(36, "entity.zombie_villager.ambient", 0.5, 4.0),
];
const DEATH: Score = &[
    hit(0, "entity.zombie_villager.death", 0.55, 4.0),
    hit(0, "block.gravel.break", 0.55, 3.0),
    roll(4, "block.sand.break", 0.6, 2.0, 3, 5, -0.03),
    hit(14, "block.amethyst_block.chime", 0.6, 2.5),
];

struct Live {
    at: P,
    good: bool,
    left: i32,
    total: i32,
    prop: Option<Prop>,
}

pub struct Rotting {
    board: Pending,
    live: Vec<Live>,
    last: Option<u32>,
    last_move: Option<usize>,
    frame: i32,
    enraged: bool,
}

impl Rotting {
    pub fn new() -> Self {
        Self {
            board: trade::new_pending(),
            live: Vec::new(),
            last: None,
            last_move: None,
            frame: 0,
            enraged: false,
        }
    }

    fn remove_live(&mut self, host: &mut dyn ServerHost) {
        for live in self.live.drain(..) {
            if let Some(prop) = live.prop {
                prop.remove(host);
            }
        }
    }

    fn lay_out(&mut self, cx: &mut Ctx<'_>, k: f64) {
        let pending = {
            let mut pending = trade::lock(&self.board);
            std::mem::take(&mut *pending)
        };
        for t in pending {
            let pose = Pose::sized(0.85 * k as f32)
                .turned(shape::quat([0.0, 1.0, 0.0], self.frame as f32 * 0.08));
            let style = Style::glowing(if t.good { GOOD as i32 } else { BAD as i32 }).glide(2);
            let prop = Prop::spawn(
                cx.host,
                cx.dimension,
                Body::Item(EMERALD),
                t.at,
                [0.0, 0.0],
                pose,
                style,
            );
            let look = Look::dust(if t.good { GOOD } else { BAD }, 1.2)
                .spread(0.3, 0.3, 0.3)
                .count(6);
            look::puff(cx.host, cx.level, &look, t.at, Tier::Show);
            if t.good {
                sound::play(
                    cx.host,
                    cx.level,
                    "block.amethyst_block.chime",
                    t.at,
                    1.4,
                    1.15,
                    Tier::Show,
                );
            } else {
                sound::play(
                    cx.host,
                    cx.level,
                    "entity.villager.trade",
                    t.at,
                    1.5,
                    0.55,
                    Tier::Show,
                );
            }
            self.live.push(Live {
                at: t.at,
                good: t.good,
                left: t.left,
                total: t.total,
                prop,
            });
        }
    }

    fn buy(&mut self, cx: &mut Ctx<'_>, buyer: EntityRef, at: P, good: bool, settings: &TradeSettings) {
        let chest = shape::up(at, 0.9);
        if good {
            if let Some(living) = cx.host.living(buyer) {
                for effect in [
                    "minecraft:poison",
                    "minecraft:wither",
                    "minecraft:slowness",
                    "minecraft:hunger",
                ] {
                    if let Some(key) = cx.host.effect_key(effect) {
                        living.remove_effect(cx.host, key);
                    }
                }
                if let Some(key) = cx.host.effect_key("minecraft:instant_health") {
                    living.add_effect(cx.host, &ActiveEffect::new(key, 1, 0, false, true, true));
                }
                if let Some(key) = cx.host.effect_key("minecraft:regeneration") {
                    living.add_effect(
                        cx.host,
                        &ActiveEffect::new(key, settings.regen.max(1), 0, false, true, true),
                    );
                }
            }
            let totem = Look::of(Pt::Totem).spread(0.4, 0.6, 0.4).speed(0.06).count(14);
            look::puff(cx.host, cx.level, &totem, chest, Tier::Show);
            let dust = Look::dust(GOOD, 1.3).spread(0.4, 0.6, 0.4).count(10);
            look::puff(cx.host, cx.level, &dust, chest, Tier::Show);
            sound::play(cx.host, cx.level, "entity.villager.celebrate", at, 1.6, 1.1, Tier::Show);
            sound::play(cx.host, cx.level, "entity.experience_orb.pickup", at, 1.4, 1.0, Tier::Show);
        } else {
            if let Some(living) = cx.host.living(buyer) {
                if let Some(key) = cx.host.effect_key("minecraft:poison") {
                    living.add_effect(
                        cx.host,
                        &ActiveEffect::new(key, settings.hex.max(1), 0, false, true, true),
                    );
                }
                if let Some(key) = cx.host.effect_key("minecraft:slowness") {
                    living.add_effect(
                        cx.host,
                        &ActiveEffect::new(key, settings.hex.max(1), 0, false, true, true),
                    );
                }
            }
            if settings.heal > 0.0 {
                cx.living.heal(cx.host, settings.heal);
            }
            let witch = Look::of(Pt::Witch).spread(0.4, 0.6, 0.4).speed(0.06).count(16);
            look::puff(cx.host, cx.level, &witch, chest, Tier::Show);
            let soul = Look::of(Pt::Soul).spread(0.35, 0.5, 0.35).speed(0.05).count(10);
            look::puff(cx.host, cx.level, &soul, chest, Tier::Show);
            sound::play(cx.host, cx.level, "entity.villager.trade", at, 1.6, 0.55, Tier::Show);
            sound::play(cx.host, cx.level, "block.brewing_stand.brew", at, 1.4, 0.7, Tier::Show);
        }
    }

    fn pick_weighted(&mut self, rng: &mut Rng, has_live: bool, phase: usize) -> usize {
        let mut options: Vec<(usize, f64)> = vec![
            (0, if has_live { 0.6 } else { 1.6 }), // Emerald Toss
            (1, 1.0),                              // Rot Bargain
            (2, if phase == 0 { 0.0 } else { 1.05 }), // Rot Feast
            (3, 0.85),                             // Plague Cloud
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
            if *weight <= 0.0 {
                continue;
            }
            roll -= *weight;
            if roll < 0.0 {
                return *index;
            }
        }
        options.last().map(|(index, _)| *index).unwrap_or(0)
    }
}

impl Brain for Rotting {
    fn dress(&mut self, cx: &mut Ctx<'_>) {
        // The talisman it never let go of: a display only, no armour in it.
        if let Some(item) = variant::gear(cx.host, EMERALD, "Emerald Talisman", false) {
            let _ = cx
                .living
                .set_equipment(cx.host, EquipmentSlot::OffHand, Some(item));
        }
    }

    fn pick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, phase: usize) -> Option<Box<dyn Attack>> {
        let target = cx.pick_target(rng, REACH, self.last)?;
        self.last = Some(target.id());
        let low = phase > 0 && cx.health_fraction() <= 0.5;
        let choice = self.pick_weighted(rng, !self.live.is_empty(), phase);
        let attack: Option<Box<dyn Attack>> = match choice {
            0 => toss::EmeraldToss::start(cx, rng, Some(target.id()), self.board.clone(), low)
                .map(|m| Box::new(m) as Box<dyn Attack>),
            1 => bargain::RotBargain::start(cx, rng, Some(target.id()))
                .map(|m| Box::new(m) as Box<dyn Attack>),
            2 => drain::RotFeast::start(cx, rng, Some(target.id()))
                .map(|m| Box::new(m) as Box<dyn Attack>),
            3 => plague::PlagueCloud::start(cx, rng, Some(target.id()))
                .map(|m| Box::new(m) as Box<dyn Attack>),
            _ => None,
        };
        if attack.is_some() {
            self.last_move = Some(choice);
        }
        attack
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng, phase: usize) {
        self.frame = self.frame.wrapping_add(1);
        let k = hit::bulk(cx);
        self.lay_out(cx, k);
        if !self.enraged && phase > 0 && cx.health_fraction() <= 0.5 {
            self.enraged = true;
            self.turn(cx);
        }
        if self.live.is_empty() {
            return;
        }
        let fighters = cx.fighter_entities(REACH);
        let settings = TradeSettings::load();
        let mut i = 0;
        while i < self.live.len() {
            let (at, good, left, total) = {
                let live = &self.live[i];
                (live.at, live.good, live.left, live.total)
            };
            if self.frame % 2 == 0 {
                if let Some(prop) = &self.live[i].prop {
                    let bob = (self.frame as f64 * 0.18 + i as f64).sin() * 0.09;
                    prop.glide(cx.host, shape::up(at, bob), None);
                }
                let frac = (left as f64 / total.max(1) as f64).clamp(0.25, 1.0);
                let look = if good {
                    Look::dust(GOOD, 1.1)
                } else {
                    Look::dust(BAD, 1.1)
                };
                let ring = shape::ring(
                    shape::up(at, -0.42),
                    1.05 * frac,
                    14,
                    self.frame as f64 * 0.05,
                );
                look::draw(cx.host, cx.level, &look, &ring, Tier::Danger);
                let spark = if good { Pt::Totem } else { Pt::Witch };
                let smoke = Look::of(spark).spread(0.2, 0.25, 0.2).speed(0.02).count(1);
                look::puff(cx.host, cx.level, &smoke, shape::up(at, 0.5), Tier::Ambient);
            }
            let mut buyer: Option<EntityRef> = None;
            for entity in &fighters {
                let Some(pos) = entity.position(&*cx.host) else {
                    continue;
                };
                if shape::flat_distance(pos, at) <= toss::PICK_RADIUS
                    && (pos[1] - at[1]).abs() <= 2.0
                {
                    buyer = Some(*entity);
                    break;
                }
            }
            if let Some(entity) = buyer {
                let live = self.live.remove(i);
                if let Some(prop) = live.prop {
                    prop.remove(cx.host);
                }
                self.buy(cx, entity, at, good, &settings);
                continue;
            }
            if left <= 1 {
                let live = self.live.remove(i);
                if let Some(prop) = live.prop {
                    prop.remove(cx.host);
                }
                let puff = Look::of(Pt::Poof).spread(0.2, 0.25, 0.2).count(5);
                look::puff(cx.host, cx.level, &puff, shape::up(at, 0.2), Tier::Show);
                continue;
            }
            self.live[i].left -= 1;
            i += 1;
        }
    }

    fn enter(&mut self, cx: &mut Ctx<'_>, _phase: usize) {
        if let Some(at) = cx.position() {
            let k = hit::bulk(cx);
            let center = shape::up(at, 1.2 * k);
            stage_sound(cx, center, ARRIVE);
            let ring = shape::ring(shape::up(at, 0.12), 1.8 * k, 20, 0.0);
            look::draw(cx.host, cx.level, &hit::AIM, &ring, Tier::Show);
            let smoke = Look::of(Pt::Witch).spread(0.5, 0.7, 0.5).speed(0.05).count(14);
            look::puff(cx.host, cx.level, &smoke, center, Tier::Show);
        }
    }

    fn rate(&self, phase: usize, health: f32) -> f64 {
        if phase == 0 {
            0.75
        } else if health > 0.5 {
            1.0
        } else {
            1.4
        }
    }

    fn death(&mut self, cx: &mut Ctx<'_>) {
        if let Some(at) = cx.position() {
            let center = shape::up(at, 1.0);
            stage_sound(cx, center, DEATH);
            let soul = Look::of(Pt::Soul).spread(0.6, 0.8, 0.6).speed(0.06).count(20);
            look::puff(cx.host, cx.level, &soul, center, Tier::Show);
            let bunch = shape::ring(shape::up(at, 0.15), 2.2, 22, 0.0);
            look::draw(cx.host, cx.level, &hit::LOCKED, &bunch, Tier::Show);
        }
        self.remove_live(cx.host);
    }

    fn clean(&mut self, host: &mut dyn ServerHost) {
        self.remove_live(host);
        trade::lock(&self.board).clear();
    }
}

/// Plays a short score at `at` on the stage (a cinematic one-shot).
fn stage_sound(cx: &mut Ctx<'_>, at: P, score: Score) {
    stage::play(cx.host, cx.dimension, StageSound::new(at, score));
}

/// The turn swell is fired from the brain when it first drops below half health.
impl Rotting {
    fn turn(&mut self, cx: &mut Ctx<'_>) {
        if let Some(at) = cx.position() {
            let k = hit::bulk(cx);
            let center = shape::up(at, 1.2 * k);
            stage_sound(cx, center, TURN);
            let smoke = Look::of(Pt::Witch).spread(0.8, 1.0, 0.8).speed(0.06).count(24);
            look::puff(cx.host, cx.level, &smoke, center, Tier::Show);
        }
    }
}
