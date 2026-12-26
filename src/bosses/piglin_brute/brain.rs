//! The Gilded Warden's own half: **Gilded Crown** — the crown of gold blocks that soaks hits
//! and the Reforge that rebuilds it.
//!
//! `crown_blocks` gold-block props ring his head. Each hit he takes while the crown is whole
//! knocks one block off (flying debris) and is soaked for `soak_share` of its damage (healed
//! back). Hits during **Crown Guard** are soaked whole and break nothing. When the last block
//! falls the crown is broken and he reels (`stagger_ticks` -> the `Reel` move, stood still and
//! open) until `Reforge` restores it.
//!
//! Everything lives on the brain: the crown props are `Prop`s removed in `clean`.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use mod_api::{EquipmentSlot, ServerHost};

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape;
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Debris, Shockwave, Sound as StageSound};
use crate::common::config;
use crate::common::rng::Rng;
use crate::common::variant::{self, Brain};

use super::hit::{self, GLOW};
use super::{GOLDEN_AXE, REACH, cyclone, guard, hook, reforge};

/// The crown's own config, written into the profile's file before the moves' sections.
pub const CONFIG: &str = "\
[gilded_crown]
# The Gilded Crown: `crown_blocks` gold blocks ring the Warden's head. Each hit knocks one off
# and is soaked for `soak_share` of its damage (healed back); hits during Crown Guard are soaked
# whole and break nothing. When the last block falls the crown is broken and he reels
# (`stagger_ticks`) until he Reforges it.
crown_blocks = 5
soak_share = 0.5
stagger_ticks = 40
";

struct CrownSettings {
    blocks: usize,
    soak: f64,
    stagger: i32,
}

impl CrownSettings {
    fn load() -> Self {
        let v = config::current(super::NAME);
        Self {
            blocks: v.ranged("gilded_crown.crown_blocks", 5.0, 1.0, 9.0) as usize,
            soak: v.ranged("gilded_crown.soak_share", 0.5, 0.0, 1.0),
            stagger: v.ranged("gilded_crown.stagger_ticks", 40.0, 5.0, 200.0) as i32,
        }
    }
}

const ARRIVE: Score = &[
    hit(0, "entity.piglin_brute.angry", 0.55, 4.0),
    hit(0, "item.armor.equip_gold", 0.6, 3.0),
    roll(3, "block.amethyst_block.chime", 0.65, 2.5, 3, 5, 0.06),
    hit(12, "item.goat_horn.sound.1", 0.55, 4.0),
];
const TURN: Score = &[
    hit(0, "entity.piglin_brute.angry", 0.5, 4.0),
    hit(0, "item.goat_horn.sound.7", 0.55, 4.5),
    roll(3, "item.armor.equip_gold", 0.6, 2.5, 4, 4, 0.05),
    hit(38, "block.anvil.land", 0.55, 3.5),
];
const DEATH: Score = &[
    hit(0, "entity.piglin_brute.death", 0.55, 4.0),
    hit(0, "block.netherite_block.break", 0.55, 3.5),
    roll(4, "item.armor.equip_gold", 0.6, 2.0, 4, 5, -0.05),
    hit(18, "block.bell.resonate", 0.55, 3.0),
];

pub struct Warden {
    last: Option<u32>,
    last_move: Option<usize>,
    crown: Vec<Prop>,
    crown_broken: bool,
    stagger: i32,
    last_health: f32,
    frame: i32,
    spin: f64,
    started: bool,
    enraged: bool,
    guard_active: Arc<AtomicBool>,
    forged: Arc<AtomicBool>,
}

impl Warden {
    pub fn new() -> Self {
        Self {
            last: None,
            last_move: None,
            crown: Vec::new(),
            crown_broken: false,
            stagger: 0,
            last_health: 0.0,
            frame: 0,
            spin: 0.0,
            started: false,
            enraged: false,
            guard_active: Arc::new(AtomicBool::new(false)),
            forged: Arc::new(AtomicBool::new(false)),
        }
    }

    fn spawn_crown(&mut self, cx: &mut Ctx<'_>) {
        let k = hit::bulk(cx);
        let count = CrownSettings::load().blocks.max(1);
        let Some(feet) = cx.position() else { return };
        for _ in 0..count {
            let pose = Pose::block_centred([0.3 * k as f32; 3]);
            if let Some(prop) = Prop::spawn(
                cx.host,
                cx.dimension,
                Body::Block("minecraft:gold_block"),
                shape::up(feet, 2.35 * k),
                [0.0, 0.0],
                pose,
                Style::glowing(GLOW).glide(2),
            ) {
                self.crown.push(prop);
            }
        }
    }

    fn place_crown(&mut self, cx: &mut Ctx<'_>) {
        if self.crown.is_empty() {
            return;
        }
        let Some(feet) = cx.position() else { return };
        let k = hit::bulk(cx);
        let n = self.crown.len();
        self.spin += 0.06;
        for (i, prop) in self.crown.iter().enumerate() {
            let a = self.spin + i as f64 / n as f64 * std::f64::consts::TAU;
            let bob = ((self.frame as f64 * 0.16) + i as f64).sin() * 0.05;
            let at = [
                feet[0] + 0.95 * k * a.cos(),
                feet[1] + 2.35 * k + bob,
                feet[2] + 0.95 * k * a.sin(),
            ];
            prop.glide(cx.host, at, None);
        }
    }

    /// One block is knocked off by a hit: it flies away as debris.
    fn knock_block(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let Some(prop) = self.crown.pop() else { return };
        let Some(feet) = cx.position() else {
            prop.remove(cx.host);
            return;
        };
        let from = prop.position(&*cx.host).unwrap_or(shape::up(feet, 2.3));
        let v = [rng.range(-0.18, 0.18), 0.28, rng.range(-0.18, 0.18)];
        Debris::fling(
            cx.host,
            cx.dimension,
            "minecraft:gold_block",
            from,
            v,
            feet[1],
            0.28,
            rng,
        );
        prop.remove(cx.host);
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::EnchantedHit).spread(0.4, 0.4, 0.4).speed(0.08).count(12),
            from,
            Tier::Show,
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Glow).spread(0.35, 0.35, 0.35).count(8),
            from,
            Tier::Show,
        );
        sound::play(cx.host, cx.level, "block.anvil.land", from, 1.4, 1.3, Tier::Show);
        sound::play(cx.host, cx.level, "item.armor.equip_gold", from, 1.2, 1.2, Tier::Show);
    }

    /// The hit was swallowed by the crown: only a clang.
    fn clang(&self, cx: &mut Ctx<'_>) {
        let Some(feet) = cx.position() else { return };
        let k = hit::bulk(cx);
        let at = shape::up(feet, 1.8 * k);
        sound::play(cx.host, cx.level, "item.shield.block", at, 1.6, 1.1, Tier::Show);
        sound::play(cx.host, cx.level, "block.amethyst_block.chime", at, 1.2, 0.8, Tier::Show);
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::EnchantedHit).spread(0.5, 0.6, 0.5).speed(0.06).count(8),
            at,
            Tier::Show,
        );
    }

    fn pick_weighted(&mut self, rng: &mut Rng, has_crown: bool, low: bool) -> usize {
        let mut options: Vec<(usize, f64)> = vec![
            (0, if low { 1.1 } else { 0.95 }), // Axe Cyclone
            (1, 1.1),                          // Golden Hook
            (2, if has_crown { 1.0 } else { 0.0 }), // Crown Guard
            (3, if has_crown { 0.0 } else { 2.8 }), // Reforge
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

impl Brain for Warden {
    fn transition(
        &mut self,
        _from: usize,
    ) -> Option<Box<dyn crate::common::phases::Prelude>> {
        Some(Box::new(super::rite::CrownReforges::new()))
    }

    fn dress(&mut self, cx: &mut Ctx<'_>) {
        let gear = [
            ("minecraft:golden_helmet", EquipmentSlot::Head, "Crown of the Hall"),
            ("minecraft:golden_chestplate", EquipmentSlot::Chest, "Gilded Plate"),
            ("minecraft:golden_leggings", EquipmentSlot::Legs, "Gilded Greaves"),
            ("minecraft:golden_boots", EquipmentSlot::Feet, "Gilded Sabatons"),
            (GOLDEN_AXE, EquipmentSlot::MainHand, "Goldtooth"),
        ];
        for (id, slot, name) in gear {
            if let Some(item) = variant::gear(cx.host, id, name, true) {
                let _ = cx.living.set_equipment(cx.host, slot, Some(item));
            }
        }
    }

    fn pick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, phase: usize) -> Option<Box<dyn Attack>> {
        // Reeling from a broken crown: the opening.
        if self.stagger > 0 {
            let ticks = std::mem::take(&mut self.stagger);
            return Some(Box::new(Reel::new(ticks)));
        }
        let target = cx.pick_target(rng, REACH, self.last)?;
        self.last = Some(target.id());
        // Phase 2 fights with the full kit from the very start.
        let low = phase > 0;
        if phase == 0 {
            // Phase 1: still mostly the beast; one golden move now and then.
            if rng.unit() < 0.45 {
                return None;
            }
            let move_ = if rng.unit() < 0.5 {
                hook::GoldenHook::start(cx, rng, Some(target.id()), false)
                    .map(|m| Box::new(m) as Box<dyn Attack>)
            } else {
                cyclone::AxeCyclone::start(cx, rng, Some(target.id()), false)
                    .map(|m| Box::new(m) as Box<dyn Attack>)
            };
            if move_.is_some() {
                self.last_move = Some(0);
            }
            return move_;
        }
        let has_crown = !self.crown_broken;
        let choice = self.pick_weighted(rng, has_crown, low);
        let attack: Option<Box<dyn Attack>> = match choice {
            0 => cyclone::AxeCyclone::start(cx, rng, Some(target.id()), low)
                .map(|m| Box::new(m) as Box<dyn Attack>),
            1 => hook::GoldenHook::start(cx, rng, Some(target.id()), low)
                .map(|m| Box::new(m) as Box<dyn Attack>),
            2 => guard::CrownGuard::start(cx, rng, self.guard_active.clone(), low)
                .map(|m| Box::new(m) as Box<dyn Attack>),
            3 => reforge::Reforge::start(cx, rng, self.forged.clone())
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
        let health = cx.living.health(&*cx.host).unwrap_or(0.0);
        if !self.started {
            self.started = true;
            self.last_health = health;
        }
        if self.last_health > 0.0 && health < self.last_health - 1e-3 {
            let damage = self.last_health - health;
            if self.guard_active.load(Ordering::Relaxed) {
                // Crown Guard: the shell swallows the whole hit.
                cx.living.heal(cx.host, damage);
                self.clang(cx);
            } else if !self.crown_broken && !self.crown.is_empty() {
                let settings = CrownSettings::load();
                if settings.soak > 0.0 {
                    cx.living.heal(cx.host, damage * settings.soak as f32);
                }
                self.knock_block(cx, rng);
                if self.crown.is_empty() {
                    self.crown_broken = true;
                    self.stagger = settings.stagger.max(5);
                    if let Some(at) = cx.position() {
                        let k = hit::bulk(cx);
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::LargeSmoke).spread(0.6, 0.6, 0.6).speed(0.05).count(10),
                            shape::up(at, 1.8 * k),
                            Tier::Show,
                        );
                        sound::play(
                            cx.host,
                            cx.level,
                            "block.bell.resonate",
                            shape::up(at, 1.6 * k),
                            2.0,
                            0.6,
                            Tier::Show,
                        );
                    }
                }
            }
            self.last_health = cx.living.health(&*cx.host).unwrap_or(health);
        } else {
            self.last_health = health;
        }
        // Reforge finished: the crown is whole again.
        if self.forged.swap(false, Ordering::Relaxed) {
            self.crown_broken = false;
            self.stagger = 0;
        }
        if !self.crown_broken && self.crown.is_empty() {
            self.spawn_crown(cx);
        }
        self.place_crown(cx);
        // Second wind swell, once.
        if !self.enraged && cx.health_fraction() <= 0.5 && self.started {
            self.enraged = true;
            if let Some(at) = cx.position() {
                let k = hit::bulk(cx);
                let chest = shape::up(at, 1.5 * k);
                stage::play(cx.host, cx.dimension, StageSound::new(chest, TURN));
                stage::play(cx.host, cx.dimension, Shockwave::new(at, 8.0, 14, hit::AIM));
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Glow).spread(0.9, 0.9, 0.9).speed(0.05).count(24),
                    chest,
                    Tier::Show,
                );
            }
        }
    }

    fn enter(&mut self, cx: &mut Ctx<'_>, _phase: usize) {
        let Some(at) = cx.position() else { return };
        let k = hit::bulk(cx);
        let chest = shape::up(at, 1.5 * k);
        stage::play(cx.host, cx.dimension, StageSound::new(chest, ARRIVE));
        stage::play(cx.host, cx.dimension, Shockwave::new(at, 7.0, 14, hit::AIM));
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Glow).spread(0.9, 0.9, 0.9).speed(0.05).count(20),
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
            1.35
        }
    }

    fn death(&mut self, cx: &mut Ctx<'_>) {
        for prop in self.crown.drain(..) {
            if let Some(at) = prop.position(&*cx.host) {
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::EnchantedHit).spread(0.25, 0.25, 0.25).count(4),
                    at,
                    Tier::Show,
                );
            }
            prop.remove(cx.host);
        }
        if let Some(at) = cx.position() {
            let k = hit::bulk(cx);
            let chest = shape::up(at, 1.5 * k);
            stage::play(cx.host, cx.dimension, StageSound::new(chest, DEATH));
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::Glow).spread(1.0, 1.0, 1.0).speed(0.06).count(26),
                chest,
                Tier::Show,
            );
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::LargeSmoke).spread(0.8, 0.8, 0.8).speed(0.04).count(18),
                chest,
                Tier::Show,
            );
        }
    }

    fn clean(&mut self, host: &mut dyn ServerHost) {
        for prop in self.crown.drain(..) {
            prop.remove(host);
        }
        self.guard_active.store(false, Ordering::Relaxed);
        self.forged.store(false, Ordering::Relaxed);
    }
}

/// The Warden reeling when his crown is broken: he stands still and open for `left` ticks.
pub struct Reel {
    left: i32,
}

impl Reel {
    pub fn new(ticks: i32) -> Self {
        Self { left: ticks.max(1) }
    }
}

impl Attack for Reel {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        if self.left % 5 == 0
            && let Some(me) = cx.position()
        {
            let k = hit::bulk(cx);
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::Smoke).spread(0.6, 0.3, 0.6).speed(0.02).count(3),
                shape::up(me, 1.6 * k),
                Tier::Ambient,
            );
            let ring = shape::ring(shape::up(me, 2.0 * k), 0.8 * k, 8, self.left as f64 * 0.4);
            look::draw(cx.host, cx.level, &Look::of(Pt::Crit), &ring, Tier::Ambient);
        }
        if self.left <= 1 {
            return Progress::Done;
        }
        self.left -= 1;
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
