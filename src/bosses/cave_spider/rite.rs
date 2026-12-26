//! The Deep Stalker's rite: **The Nest Wakes**. Oak fence and plank frames lock together
//! around the altar, venom charges hang in the air as green motes and fermented eyes circle
//! the middle until the nest bursts teal.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::P;
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::kit::RiteShow;
use crate::common::rng::Rng;

const VENOM: u32 = 0x3FA890;
const ACID: u32 = 0x8CFF4A;

const TICKS: i32 = 100;
const OPEN: Score = &[
    hit(0, "entity.spider.ambient", 0.6, 4.5),
    roll(2, "block.wood.place", 0.6, 3.5, 4, 7, 0.05),
    hit(20, "entity.spider.hiss", 0.6, 4.0),
];
const HATCH: Score = &[
    roll(0, "block.nether_wart.break", 0.6, 3.5, 4, 6, 0.05),
    hit(16, "entity.spider.hurt", 0.6, 5.0),
    hit(28, "entity.cave_spider.ambient", 0.65, 5.0),
];

pub struct NestWakes {
    at: P,
    frames: Vec<Prop>,
    eyes: Vec<Prop>,
    sound: Option<Playing>,
}

impl NestWakes {
    pub fn new(at: P) -> Self {
        Self { at: [at[0], at[1] - 0.6, at[2]], frames: Vec::new(), eyes: Vec::new(), sound: None }
    }
}

impl RiteShow for NestWakes {
    fn length(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, dimension: &str, t: i32, _rng: &mut Rng) {
        let at = self.at;
        if t == 0 {
            self.sound = Some(Playing::new(OPEN));
            for i in 0..4 {
                let a = i as f64 / 4.0 * std::f64::consts::TAU + 0.4;
                let foot = [at[0] + a.cos() * 3.0, at[1] - 1.4, at[2] + a.sin() * 3.0];
                let body = if i % 2 == 0 { Body::Block("minecraft:oak_fence") } else { Body::Block("minecraft:oak_planks") };
                if let Some(pos) = Prop::spawn(
                    host, dimension, body, foot, [0.0, 0.0],
                    Pose::block([0.45, 2.2, 0.45]), Style::glowing(VENOM as i32).glide(8),
                ) {
                    pos.glide(host, [foot[0], at[1] + 1.1, foot[2]], None);
                    self.frames.push(pos);
                }
            }
        }
        if t == 18 {
            for i in 0..5 {
                let a = i as f64 / 5.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 4.0, at[1] + 2.2, at[2] + a.sin() * 4.0];
                if let Some(eye) = Prop::spawn(
                    host, dimension, Body::Item("minecraft:fermented_spider_eye"), spot, [0.0, 0.0],
                    Pose::sized(0.85), Style::glowing(ACID as i32).glide(5),
                ) {
                    self.eyes.push(eye);
                }
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 2.0, at[2]], radius: 4.8, height: 4.0, ticks: 64, arms: 5, inward: true, look: Look::tinted(Pt::Spore, VENOM), t: 0 },
            );
        }
        if t >= 20 && t % 2 == 0 && t < 84 {
            let k = ((t - 20) as f64 / 64.0).clamp(0.0, 1.0);
            for (i, eye) in self.eyes.iter().enumerate() {
                let a = i as f64 / 5.0 * std::f64::consts::TAU - t as f64 * 0.12;
                let r = 4.0 - k * 3.2;
                eye.glide(host, [at[0] + a.cos() * r, at[1] + 2.0 + k * 0.5, at[2] + a.sin() * r], Some([t as f32 * 28.0 + i as f32 * 50.0, 0.0]));
            }
            if t % 8 == 0 {
                look::puff(host, level, &Look::tinted(Pt::Spore, VENOM).spread(0.7, 0.5, 0.7).speed(0.05).count(5), [at[0], at[1] + 2.0, at[2]], Tier::Ambient);
            }
        }
        if t == 84 {
            self.sound = Some(Playing::new(HATCH));
            let core = [at[0], at[1] + 2.0, at[2]];
            look::puff(host, level, &Look::tinted(Pt::Spore, VENOM).spread(1.4, 1.2, 1.4).speed(0.14).count(34), core, Tier::Show);
            look::puff(host, level, &Look::dust(ACID, 1.5).spread(1.3, 1.2, 1.3).count(28), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 7.0, 22, Look::tinted(Pt::Spore, VENOM)));
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, at)
        {
            self.sound = None;
        }
    }

    fn finale(&mut self, host: &mut dyn ServerHost, level: LevelRef, _dimension: &str, _boss: Option<u32>, _rng: &mut Rng) {
        let at = [self.at[0], self.at[1] + 1.4, self.at[2]];
        look::puff(host, level, &Look::tinted(Pt::Spore, VENOM).spread(1.2, 1.0, 1.2).speed(0.1).count(24), at, Tier::Show);
        sound::play(host, level, "entity.spider.ambient", at, 5.0, 0.7, Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for f in self.frames.drain(..) {
            f.remove(host);
        }
        for e in self.eyes.drain(..) {
            e.remove(host);
        }
    }
}

/// The Nest Wakes, as a `Kit::rite` constructor.
pub fn nest_wakes(at: P) -> Box<dyn RiteShow> {
    Box::new(NestWakes::new(at))
}
