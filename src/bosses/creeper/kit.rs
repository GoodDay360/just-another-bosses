//! The Fuse Creeper's kit: a crown of TNT circling its head, sparks crackling off a fuse that
//! never burns down, smoke curling off it. Its moves, its turn (struck by lightning, charged),
//! its death (at last it chooses: it goes off), and the rite where the fuse is lit.
//!
//! Its dangers are creeper green while it aims and flash white once they can't move, the way a
//! creeper flashes before it goes.
use mod_api::{LevelRef, ServerHost};

use crate::common::boss::{Attack, Ctx};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Beam, Column, Debris, Keyframed, Shockwave};
use crate::common::cine::tell::Palette;
use crate::common::kit::{Kit, Mood, Presence, RiteShow};
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::fuse;
use super::moves;

pub const GREEN: u32 = 0x5FCB3A;
pub const FLASH: u32 = 0xFFFFFF;
pub const CHARGE: u32 = 0x7FD4FF;
pub const PALETTE: Palette = Palette::new(Look::dust(GREEN, 1.5), Look::dust(FLASH, 1.9), 8);

pub const BOOM: Blast = Blast {
    radius: 3.0,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:large_smoke", 3), ("minecraft:smoke", 2), ("minecraft:flame", 1)],
    sound: "minecraft:entity.generic.explode",
};
pub const BIG_BOOM: Blast = Blast {
    radius: 6.0,
    centre: "minecraft:explosion_emitter",
    ..BOOM
};

pub struct CreeperKit;
pub static KIT: CreeperKit = CreeperKit;

impl Kit for CreeperKit {
    fn prelude(&self) -> Option<Box<dyn crate::common::phases::Prelude>> {
        Some(Box::new(super::rise::FuseRelit::new()))
    }

    fn count(&self) -> usize {
        4
    }

    fn config(&self) -> String {
        moves::CONFIG.to_owned()
    }

    fn start(&self, index: usize, cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Box<dyn Attack>> {
        match index {
            0 => Some(Box::new(moves::FuseBlast::start(cx, rng)?)),
            1 => Some(Box::new(moves::ChainBlast::start(cx, rng, focus, enraged)?)),
            2 => Some(Box::new(moves::ShrapnelBloom::start(cx, rng, focus, enraged)?)),
            3 => Some(Box::new(moves::LastFuse::start(cx, rng, focus)?)),
            _ => None,
        }
    }

    fn presence(&self) -> Box<dyn Presence> {
        Box::new(UnlitFuse::default())
    }

    fn rite(&self, at: P) -> Option<Box<dyn RiteShow>> {
        Some(Box::new(FuseIsLit::new(at)))
    }
}

const ARRIVE: Score = &[
    hit(0, "entity.creeper.primed", 0.5, 4.0),
    hit(0, "entity.tnt.primed", 0.5, 3.0),
    hit(10, "block.fire.extinguish", 0.5, 3.0),
    hit(12, "item.goat_horn.sound.0", 0.5, 3.0),
];
const TURN: Score = &[
    hit(0, "entity.creeper.primed", 0.5, 4.0),
    roll(0, "entity.tnt.primed", 0.5, 3.0, 4, 10, 0.12),
    hit(20, "entity.lightning_bolt.thunder", 0.6, 4.0),
    roll(24, "block.beacon.power_select", 0.5, 2.0, 3, 6, 0.2),
    hit(45, "item.goat_horn.sound.0", 0.5, 5.0),
];
const DEATH: Score = &[
    hit(0, "entity.creeper.primed", 0.5, 4.0),
    hit(0, "entity.creeper.death", 0.5, 4.0),
    roll(4, "entity.tnt.primed", 0.6, 3.0, 3, 6, 0.15),
    hit(24, "entity.generic.explode", 0.5, 6.0),
    hit(25, "entity.lightning_bolt.thunder", 0.5, 3.0),
];

#[derive(Default)]
struct UnlitFuse {
    tnt: Vec<Prop>,
    tick: i32,
    charged: bool,
    sound: Option<Playing>,
    owner: Option<u32>,
}

/// The ground under `at`.
fn spot(cx: &Ctx<'_>, at: P) -> P {
    cx.ground_below(shape::up(at, 1.0), 2.0, 6.0).unwrap_or(at)
}

impl UnlitFuse {
    fn ensure(&mut self, cx: &mut Ctx<'_>) {
        if !self.tnt.is_empty() || self.tick % 20 != 0 {
            return;
        }
        let Some(eyes) = cx.eyes() else { return };
        for _ in 0..4 {
            if let Some(p) = Prop::spawn(cx.host, cx.dimension, Body::Block("minecraft:tnt"), eyes, [0.0, 0.0], Pose::block_centred([0.38; 3]), Style::lit().glide(2)) {
                self.tnt.push(p);
            }
        }
    }
}

impl Presence for UnlitFuse {
    fn arrive(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let owner = cx.entity.id();
        self.owner = Some(owner);
        fuse::ensure(owner);
        let Some(at) = cx.position() else { return };
        stage::play(cx.host, cx.dimension, stage::Sound::new(at, ARRIVE));
        impact::flash(cx.host, cx.level, shape::up(at, 1.5), FLASH, Tier::Show);
        impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 0.5), &BOOM, Tier::Show);
        stage::play(cx.host, cx.dimension, Shockwave::new(at, 8.0, 12, Look::of(Pt::LargeSmoke).speed(0.02)).trail(Look::of(Pt::Smoke)));
        Debris::burst(cx.host, cx.dimension, "minecraft:mossy_cobblestone", at, 5, 0.5, 0.4, rng);
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, mood: Mood, rng: &mut Rng) {
        self.ensure(cx);
        self.tick += 1;
        let owner = cx.entity.id();
        self.owner = Some(owner);
        fuse::ensure(owner);
        // The Fuse: a knockback reset, or the countdown running out.
        match fuse::tick(cx, owner) {
            fuse::Event::Reset => {
                if let Some(at) = cx.position() {
                    let ground = spot(cx, at);
                    let snap = shape::ring(shape::up(ground, 0.12), fuse::blast_radius(), 44, 0.0);
                    look::draw(cx.host, cx.level, &Look::dust(FLASH, 1.6), &snap, Tier::Show);
                    look::puff(cx.host, cx.level, &Look::of(Pt::LargeSmoke).spread(0.5, 0.5, 0.5).count(10), shape::up(ground, 1.0), Tier::Show);
                    crate::common::cine::sound::play(cx.host, cx.level, "block.fire.extinguish", shape::up(ground, 1.0), 2.6, 0.8, Tier::Danger);
                }
            }
            fuse::Event::Detonated => self.detonate(cx, rng),
            fuse::Event::None => {}
        }
        let left = fuse::remaining(owner);
        let total = fuse::total_ticks().max(1);
        if let Some(at) = cx.position() {
            let ground = spot(cx, at);
            let radius = fuse::blast_radius();
            let grow: f64 = 1.0 - (left - 1).max(0) as f64 / total as f64;
            let mut pts = shape::ring(shape::up(ground, 0.12), radius, 44, 0.0);
            pts.extend(shape::ring(shape::up(ground, 0.12), (radius * grow).max(0.25), 24, left as f64 * 0.1));
            PALETTE.draw(cx, &pts, left);
            if fuse::flash(owner) > 0 {
                look::puff(cx.host, cx.level, &Look::dust(FLASH, 2.4).spread(0.6, 0.9, 0.6).count(8), shape::up(ground, 1.0), Tier::Show);
            }
            // The hiss: quicker and higher as the fuse runs down.
            let every = if left < 40 { 5 } else if left < 90 { 8 } else { 12 };
            if self.tick % every == 0 {
                let progress = 1.0 - (left as f64 / total as f64).clamp(0.0, 1.0);
                let pitch = (0.55 + 0.95 * progress) as f32;
                let from = cx.eyes().unwrap_or(at);
                crate::common::cine::sound::play(cx.host, cx.level, "entity.creeper.primed", from, 1.6, pitch, Tier::Danger);
            }
        }
        let Some(eyes) = cx.eyes() else { return };
        if self.tick % 2 == 0 && self.sound.is_none() {
            let n = self.tnt.len().max(1);
            for (i, p) in self.tnt.iter().enumerate() {
                let a = self.tick as f64 * if mood.enraged { 0.16 } else { 0.09 } + i as f64 / n as f64 * std::f64::consts::TAU;
                let r = 0.75 * mood.size;
                p.glide(cx.host, [eyes[0] + r * a.cos(), eyes[1] + 0.65 * mood.size, eyes[2] + r * a.sin()], Some([(a.to_degrees() * 2.0) as f32, 0.0]));
            }
        }
        // The fuse that never burns down: sparks crackling, smoke curling.
        if self.tick % 3 == 0 {
            for p in &self.tnt {
                if rng.unit() < 0.35
                    && let Some(at) = p.position(&*cx.host)
                {
                    look::puff(cx.host, cx.level, &Look::of(Pt::SmallFlame).spread(0.05, 0.05, 0.05), shape::up(at, 0.25), Tier::Ambient);
                    look::puff(cx.host, cx.level, &Look::of(Pt::Smoke).spread(0.05, 0.1, 0.05).speed(0.02), shape::up(at, 0.35), Tier::Ambient);
                }
            }
        }
        if mood.enraged {
            if !self.charged {
                self.charged = true;
            }
            if self.tick % 4 == 0 {
                let a = rng.unit() * std::f64::consts::TAU;
                let to = [eyes[0] + 2.2 * a.cos(), eyes[1] - rng.unit() * 2.0, eyes[2] + 2.2 * a.sin()];
                stage::play(cx.host, cx.dimension, Beam { from: shape::up(eyes, -0.3), to, ticks: 2, look: Look::of(Pt::ElectricSpark), density: 3.0, t: 0 });
                look::puff(cx.host, cx.level, &Look::dust(CHARGE, 1.3).spread(0.7, 1.0, 0.7).count(6), shape::up(eyes, -0.6), Tier::Ambient);
            }
        }
    }

    fn enrage_ticks(&self) -> i32 {
        60
    }

    fn enrage(&mut self, cx: &mut Ctx<'_>, t: i32, rng: &mut Rng) {
        let Some(at) = cx.position() else { return };
        if t == 0 {
            self.sound = Some(Playing::new(TURN));
        }
        if let Some(s) = &mut self.sound
            && !s.tick(cx.host, cx.level, at)
        {
            self.sound = None;
        }
        // It swells and hisses, flashing; lightning finds it; it comes out charged.
        if t % 6 < 3 {
            look::puff(cx.host, cx.level, &Look::dust(FLASH, 2.5).spread(0.6, 1.0, 0.6).count(12), shape::up(at, 1.2), Tier::Show);
        }
        if t == 20 {
            cx.level.strike_lightning(cx.host, at, true);
            impact::flash(cx.host, cx.level, shape::up(at, 1.5), CHARGE, Tier::Show);
        }
        if t > 20 && t % 2 == 0 {
            for _ in 0..2 {
                let a = rng.unit() * std::f64::consts::TAU;
                let to = [at[0] + 4.0 * a.cos(), at[1] + rng.unit() * 3.0, at[2] + 4.0 * a.sin()];
                stage::play(cx.host, cx.dimension, Beam { from: shape::up(at, 1.4), to, ticks: 2, look: Look::of(Pt::ElectricSpark), density: 3.0, t: 0 });
            }
        }
        if t == 45 {
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 1.0), &BIG_BOOM, Tier::Show);
            stage::play(cx.host, cx.dimension, Shockwave::new(at, 13.0, 14, Look::of(Pt::ElectricSpark).count(2)).trail(Look::of(Pt::LargeSmoke)));
            stage::play(cx.host, cx.dimension, Shockwave::new(at, 9.0, 10, Look::dust(CHARGE, 2.0)));
            Debris::burst(cx.host, cx.dimension, "minecraft:mossy_cobblestone", at, 7, 0.65, 0.45, rng);
        }
    }

    fn death(&mut self, cx: &mut Ctx<'_>, _last: bool, rng: &mut Rng) {
        let Some(at) = cx.position() else { return };
        // At last it chooses: the crown lights, flashes, and the whole of it goes off.
        for p in self.tnt.drain(..) {
            stage::play(cx.host, cx.dimension, Keyframed::new(p, vec![(12, Pose::block_centred([0.6; 3])), (10, Pose::block_centred([0.01; 3]))], 0));
        }
        stage::play(cx.host, cx.dimension, stage::Sound::new(at, DEATH));
        for k in 0..4 {
            stage::play(cx.host, cx.dimension, stage::Delayed { left: k * 6, effect: Box::new(Shockwave::new(at, 1.5, 3, Look::dust(FLASH, 3.0))) });
        }
        stage::play(cx.host, cx.dimension, stage::Delayed { left: 24, effect: Box::new(Shockwave::new(at, 12.0, 16, Look::of(Pt::LargeSmoke).speed(0.03))) });
        stage::play(cx.host, cx.dimension, stage::Delayed { left: 24, effect: Box::new(Column::new(at, 14.0, 1.2, 8, 30, Look::of(Pt::LargeSmoke).spread(0.4, 0.6, 0.4).speed(0.03))) });
        impact::blast(cx.host, cx.level, None, shape::up(at, 1.0), &BIG_BOOM, Tier::Show);
        Debris::burst(cx.host, cx.dimension, "minecraft:mossy_cobblestone", at, 8, 0.7, 0.45, rng);
        Debris::burst(cx.host, cx.dimension, "minecraft:tnt", at, 3, 0.8, 0.35, rng);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for p in self.tnt.drain(..) {
            p.remove(host);
        }
        if let Some(owner) = self.owner.take() {
            fuse::remove(owner);
        }
    }
}

impl UnlitFuse {
    /// The fuse ran out: one wide Physical blast, then it re-lights.
    fn detonate(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let Some(at) = cx.position() else { return };
        let ground = spot(cx, at);
        let radius = fuse::blast_radius();
        let blow = Blow::new(fuse::blast_damage(), Kind::Physical).push(1.6, 0.6);
        strike::disc(cx, ground, radius, 4.5, blow, 0.5, None);
        impact::flash(cx.host, cx.level, shape::up(ground, 1.2), FLASH, Tier::Show);
        impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(ground, 0.6), &BIG_BOOM, Tier::Show);
        stage::play(cx.host, cx.dimension, Shockwave::new(ground, radius + 4.0, 14, Look::of(Pt::LargeSmoke).speed(0.03)).trail(Look::block("minecraft:coarse_dirt").count(2)));
        stage::play(cx.host, cx.dimension, Shockwave::new(ground, radius + 1.5, 9, Look::dust(GREEN, 2.4)));
        stage::play(cx.host, cx.dimension, Column::new(ground, 12.0, 1.2, 6, 20, Look::of(Pt::LargeSmoke).spread(0.4, 0.6, 0.4).speed(0.03)));
        Debris::burst(cx.host, cx.dimension, "minecraft:mossy_cobblestone", shape::up(ground, 0.5), 8, 0.8, 0.48, rng);
        crate::common::cine::sound::play(cx.host, cx.level, "entity.generic.explode", shape::up(ground, 0.5), 4.5, 0.55, Tier::Danger);
        crate::common::cine::sound::play(cx.host, cx.level, "item.mace.smash_ground_heavy", shape::up(ground, 0.4), 3.5, 0.6, Tier::Danger);
    }
}

// --- The rite: the fuse is lit -------------------------------------------------------------

const RITE_TICKS: i32 = 120;
const RITE_OPEN: Score = &[
    hit(0, "entity.tnt.primed", 0.5, 3.0),
    roll(0, "block.fire.ambient", 0.6, 2.5, 14, 6, 0.05),
    roll(40, "entity.creeper.primed", 0.5, 3.0, 4, 16, 0.12),
    hit(60, "item.goat_horn.sound.0", 0.6, 3.5),
    roll(90, "entity.tnt.primed", 0.8, 3.0, 6, 4, 0.1),
];
const RITE_FINALE: Score = &[
    hit(0, "entity.generic.explode", 0.5, 6.0),
    hit(0, "entity.lightning_bolt.thunder", 0.6, 5.0),
    hit(2, "item.goat_horn.sound.0", 0.5, 5.0),
    roll(6, "entity.creeper.hurt", 0.5, 3.0, 2, 8, 0.0),
];

struct FuseIsLit {
    at: P,
    tnt: Vec<Prop>,
    sound: Option<Playing>,
}

impl FuseIsLit {
    fn new(at: P) -> Self {
        Self { at: [at[0], at[1] - 0.6, at[2]], tnt: Vec::new(), sound: None }
    }
}

impl RiteShow for FuseIsLit {
    fn length(&self) -> i32 {
        RITE_TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, dimension: &str, t: i32, _rng: &mut Rng) {
        let at = self.at;
        if t == 0 {
            self.sound = Some(Playing::new(RITE_OPEN));
        }
        // A spark runs round the altar, faster each lap, a trail of smoke behind it.
        let lap = shape::ease_in((t as f64 / RITE_TICKS as f64).min(1.0)) * 5.0 * std::f64::consts::TAU;
        let spark = [at[0] + 2.2 * lap.cos(), at[1] + 0.15, at[2] + 2.2 * lap.sin()];
        look::puff(host, level, &Look::of(Pt::Flame).spread(0.05, 0.05, 0.05).count(3), spark, Tier::Show);
        look::puff(host, level, &Look::of(Pt::Smoke).spread(0.1, 0.1, 0.1).speed(0.02).count(2), spark, Tier::Show);
        look::puff(host, level, &Look::of(Pt::ElectricSpark).spread(0.1, 0.1, 0.1).count(1), spark, Tier::Ambient);
        // TNT rises around it, ring on ring.
        if t == 30 || t == 60 {
            let r = if t == 30 { 4.0 } else { 6.0 };
            for p in shape::ring(at, r, 6, t as f64) {
                if let Some(prop) = Prop::spawn(host, dimension, Body::Block("minecraft:tnt"), shape::up(p, -0.9), [0.0, 0.0], Pose::block([0.9; 3]), Style::lit().glide(10)) {
                    self.tnt.push(prop);
                }
            }
        }
        if t == 32 || t == 62 {
            for p in self.tnt.iter() {
                if let Some(now) = p.position(&*host)
                    && now[1] < at[1] - 0.5
                {
                    p.glide(host, shape::up(now, 1.0), None);
                }
            }
        }
        // Every block of it flashes as the end nears.
        if t > 80 && t % (8 - (t - 80) / 8).max(2) == 0 {
            for p in self.tnt.iter() {
                if let Some(now) = p.position(&*host) {
                    look::puff(host, level, &Look::dust(FLASH, 2.2).spread(0.3, 0.3, 0.3).count(4), shape::up(now, 0.5), Tier::Show);
                }
            }
            impact::flash(host, level, shape::up(at, 1.0), FLASH, Tier::Show);
        }
        if let Some(s) = &mut self.sound
            && !s.tick(host, level, at)
        {
            self.sound = None;
        }
    }

    fn finale(&mut self, host: &mut dyn ServerHost, level: LevelRef, dimension: &str, _boss: Option<u32>, rng: &mut Rng) {
        let at = self.at;
        for p in self.tnt.drain(..) {
            if let Some(from) = p.position(&*host) {
                impact::blast(host, level, None, shape::up(from, 0.5), &BOOM, Tier::Show);
            }
            p.remove(host);
        }
        level.strike_lightning(host, at, true);
        impact::flash(host, level, shape::up(at, 1.0), FLASH, Tier::Show);
        impact::blast(host, level, None, shape::up(at, 1.0), &BIG_BOOM, Tier::Show);
        stage::play(host, dimension, stage::Sound::new(at, RITE_FINALE));
        stage::play(host, dimension, Shockwave::new(at, 13.0, 16, Look::of(Pt::LargeSmoke).speed(0.03)).trail(Look::of(Pt::Flame)));
        stage::play(host, dimension, Column::new(at, 16.0, 1.4, 8, 30, Look::of(Pt::LargeSmoke).spread(0.4, 0.6, 0.4).speed(0.03)));
        Debris::burst(host, dimension, "minecraft:mossy_cobblestone", at, 10, 0.8, 0.5, rng);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for p in self.tnt.drain(..) {
            p.remove(host);
        }
    }
}
