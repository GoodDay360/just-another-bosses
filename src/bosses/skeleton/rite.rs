//! The Bonewright's rites: **The Quiver Fills** (summoning) and **The Bonewright Ascendant**
//! (the second phase rising).
//!
//! The Quiver Fills: bone-block pillars drive up around the altar, spectral arrows fan out in a
//! ring around a great bow hanging over the middle, bone dust pours in and snaps white.
//! The Bonewright Ascendant: the bow turns upright while arrows wheel around it like a wheel
//! of spokes and the dust bursts.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::kit::RiteShow;
use crate::common::phases::Prelude;
use crate::common::rng::Rng;

const BONE: u32 = 0xE8E4D8;
const STEEL: u32 = 0xC8D4E0;
const WHITE: u32 = 0xFFFFFF;

const TICKS: i32 = 100;
const OPEN: Score = &[
    hit(0, "entity.skeleton.ambient", 0.6, 4.5),
    roll(2, "block.bone_block.place", 0.6, 3.5, 4, 7, 0.05),
    hit(18, "item.crossbow.loading_middle", 0.6, 4.0),
];
const DRAW: Score = &[
    roll(0, "entity.skeleton.step", 0.65, 3.5, 6, 4, 0.04),
    hit(16, "entity.skeleton.hurt", 0.6, 4.5),
    hit(28, "item.crossbow.shoot", 0.6, 5.0),
];

pub struct QuiverFills {
    at: P,
    posts: Vec<Prop>,
    arrows: Vec<Prop>,
    bow: Option<Prop>,
    sound: Option<Playing>,
}

impl QuiverFills {
    pub fn new(at: P) -> Self {
        Self { at: [at[0], at[1] - 0.6, at[2]], posts: Vec::new(), arrows: Vec::new(), bow: None, sound: None }
    }
    fn arrow_at(&self, i: usize, t: i32) -> P {
        let a = i as f64 / 8.0 * std::f64::consts::TAU + t as f64 * 0.1;
        let k = ((t - 18) as f64 / 62.0).clamp(0.0, 1.0);
        let r = 4.2 - k * 3.4;
        [self.at[0] + a.cos() * r, self.at[1] + 2.8 + (i % 2) as f64 * 0.5, self.at[2] + a.sin() * r]
    }
}

impl RiteShow for QuiverFills {
    fn length(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, dimension: &str, t: i32, _rng: &mut Rng) {
        let at = self.at;
        if t == 0 {
            self.sound = Some(Playing::new(OPEN));
            for i in 0..4 {
                let a = i as f64 / 4.0 * std::f64::consts::TAU + 0.4;
                let foot = [at[0] + a.cos() * 3.1, at[1] - 1.5, at[2] + a.sin() * 3.1];
                if let Some(p) = Prop::spawn(
                    host, dimension, Body::Block("minecraft:bone_block"), foot, [0.0, 0.0],
                    Pose::block([0.5, 2.4, 0.5]), Style::glowing(BONE as i32).glide(8),
                ) {
                    p.glide(host, [foot[0], at[1] + 1.2, foot[2]], None);
                    self.posts.push(p);
                }
            }
        }
        if t == 18 {
            for i in 0..8 {
                let a = i as f64 / 8.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 4.2, at[1] + 2.8, at[2] + a.sin() * 4.2];
                let pose = Pose::sized(0.85).turned(shape::quat([1.0, 0.0, 0.0], 0.5));
                if let Some(arrow) = Prop::spawn(
                    host, dimension, Body::Item("minecraft:spectral_arrow"), spot, [0.0, 0.0],
                    pose, Style::glowing(STEEL as i32).glide(5),
                ) {
                    self.arrows.push(arrow);
                }
            }
            if let Some(bow) = Prop::spawn(
                host, dimension, Body::Item("minecraft:bow"),
                [at[0], at[1] + 6.0, at[2]], [0.0, 0.0],
                Pose::sized(1.9).turned(shape::quat([0.0, 0.0, 1.0], 0.5)),
                Style::glowing(STEEL as i32).glide(12),
            ) {
                bow.glide(host, [at[0], at[1] + 2.4, at[2]], None);
                self.bow = Some(bow);
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 2.2, at[2]], radius: 5.0, height: 4.5, ticks: 64, arms: 6, inward: true, look: Look::block("minecraft:bone_block"), t: 0 },
            );
        }
        if t >= 20 && t % 2 == 0 && t < 84 {
            let k = ((t - 20) as f64 / 64.0).clamp(0.0, 1.0);
            for (i, a) in self.arrows.iter().enumerate() {
                a.glide(host, self.arrow_at(i, t), Some([t as f32 * 30.0 + i as f32 * 45.0, 0.0]));
            }
            if t % 8 == 0 {
                look::puff(host, level, &Look::dust(BONE, 1.4).spread(0.7, 0.5, 0.7).speed(0.05).count(5), [at[0], at[1] + 2.4, at[2]], Tier::Ambient);
            }
            if t % 12 == 0
                && let Some(bow) = &mut self.bow
            {
                bow.pose(host, Pose::sized(1.9 + k as f32 * 0.4).turned(shape::quat([0.0, 0.0, 1.0], 0.5)), 6, Tier::Show);
            }
        }
        if t == 84 {
            self.sound = Some(Playing::new(DRAW));
            let core = [at[0], at[1] + 2.4, at[2]];
            look::puff(host, level, &Look::block("minecraft:bone_block").spread(1.4, 1.2, 1.4).speed(0.14).count(34), core, Tier::Show);
            look::puff(host, level, &Look::dust(STEEL, 1.7).spread(1.4, 1.3, 1.4).count(32), core, Tier::Show);
            look::puff(host, level, &Look::dust(WHITE, 1.4).spread(1.2, 1.2, 1.2).count(24), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 7.0, 22, Look::block("minecraft:bone_block")));
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, at)
        {
            self.sound = None;
        }
    }

    fn finale(&mut self, host: &mut dyn ServerHost, level: LevelRef, _dimension: &str, _boss: Option<u32>, _rng: &mut Rng) {
        let at = [self.at[0], self.at[1] + 1.8, self.at[2]];
        look::puff(host, level, &Look::block("minecraft:bone_block").spread(1.0, 1.1, 1.0).speed(0.1).count(24), at, Tier::Show);
        sound::play(host, level, "entity.skeleton.ambient", at, 5.0, 0.6, Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for p in self.posts.drain(..) {
            p.remove(host);
        }
        for a in self.arrows.drain(..) {
            a.remove(host);
        }
        if let Some(bow) = self.bow.take() {
            bow.remove(host);
        }
    }
}

/// The Quiver Fills, as a `RiteSpec::show` constructor.
pub fn quiver_fills(at: P) -> Box<dyn RiteShow> {
    Box::new(QuiverFills::new(at))
}

// --- The Bonewright Ascendant -----------------------------------------------------------------

const RISE_TICKS: i32 = 70;
const RISE_OPEN: Score = &[
    hit(0, "entity.skeleton.ambient", 0.6, 4.5),
    roll(2, "entity.skeleton.step", 0.65, 3.5, 6, 5, 0.05),
    hit(30, "item.crossbow.loading_middle", 0.6, 4.5),
];
const RISE_BURST: Score = &[
    hit(0, "item.crossbow.shoot", 0.6, 5.0),
    hit(0, "entity.skeleton.hurt", 0.6, 5.0),
    roll(2, "entity.arrow.shoot", 0.65, 4.5, 4, 2, 0.08),
];

pub struct BonewrightAscendant {
    at: [f64; 3],
    bow: Option<Prop>,
    spokes: Vec<Prop>,
    sound: Option<Playing>,
}

impl BonewrightAscendant {
    pub fn new() -> Self {
        Self { at: [0.0; 3], bow: None, spokes: Vec::new(), sound: None }
    }
    fn spoke_at(&self, i: usize, t: i32) -> P {
        let a = i as f64 / 8.0 * std::f64::consts::TAU + t as f64 * 0.09;
        let k = (t as f64 / RISE_TICKS as f64).clamp(0.0, 1.0);
        let r = 4.4 - k * 2.4;
        [self.at[0] + a.cos() * r, self.at[1] + 2.2, self.at[2] + a.sin() * r]
    }
}

impl Prelude for BonewrightAscendant {
    fn ticks(&self) -> i32 {
        RISE_TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, dimension: &str, level: LevelRef, at: [f64; 3], t: i32) {
        if t == 0 {
            self.at = [at[0], at[1] - 0.2, at[2]];
            self.sound = Some(Playing::new(RISE_OPEN));
            if let Some(bow) = Prop::spawn(
                host, dimension, Body::Item("minecraft:bow"),
                [at[0], at[1] - 1.6, at[2]], [0.0, 0.0],
                Pose::sized(2.1).turned(shape::quat([0.0, 0.0, 1.0], 0.4)),
                Style::glowing(STEEL as i32).glide(12),
            ) {
                bow.glide(host, [at[0], at[1] + 2.2, at[2]], None);
                self.bow = Some(bow);
            }
            for i in 0..8 {
                let a = i as f64 / 8.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 4.4, at[1] + 2.2, at[2] + a.sin() * 4.4];
                let pose = Pose::sized(0.85).turned(shape::quat([1.0, 0.0, 0.0], 0.5));
                if let Some(s) = Prop::spawn(
                    host, dimension, Body::Item("minecraft:spectral_arrow"), spot, [0.0, 0.0],
                    pose, Style::glowing(BONE as i32).glide(5),
                ) {
                    self.spokes.push(s);
                }
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 2.0, at[2]], radius: 5.0, height: 4.0, ticks: 62, arms: 8, inward: true, look: Look::block("minecraft:bone_block"), t: 0 },
            );
        }
        if t >= 2 && t % 2 == 0 && t < 62 {
            let k = (t as f64 / RISE_TICKS as f64).clamp(0.0, 1.0);
            for (i, s) in self.spokes.iter().enumerate() {
                s.glide(host, self.spoke_at(i, t), Some([t as f32 * 32.0 + i as f32 * 45.0, 0.0]));
            }
            if t % 8 == 0 {
                look::puff(host, level, &Look::dust(BONE, 1.4).spread(0.7, 0.5, 0.7).speed(0.05).count(5), [at[0], at[1] + 2.2, at[2]], Tier::Ambient);
            }
            if t % 10 == 0
                && let Some(bow) = &mut self.bow
            {
                bow.pose(host, Pose::sized(2.1 + k as f32 * 0.4).turned(shape::quat([0.0, 0.0, 1.0], 0.4 + t as f32 * 0.03)), 6, Tier::Show);
            }
        }
        if t == 62 {
            self.sound = Some(Playing::new(RISE_BURST));
            let core = [at[0], at[1] + 2.2, at[2]];
            look::puff(host, level, &Look::block("minecraft:bone_block").spread(1.4, 1.3, 1.4).speed(0.15).count(34), core, Tier::Show);
            look::puff(host, level, &Look::dust(STEEL, 1.7).spread(1.4, 1.3, 1.4).count(32), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 6.5, 22, Look::dust(WHITE, 1.3)));
            sound::play(host, level, "entity.skeleton.ambient", core, 5.0, 0.6, Tier::Show);
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 1.6, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(bow) = self.bow.take() {
            bow.remove(host);
        }
        for s in self.spokes.drain(..) {
            s.remove(host);
        }
    }
}
