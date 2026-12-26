//! The Pearl Endermite's second wind: ender pearls whirl back in around two opening eyes over
//! the mark while a rift of portal light spirals shut, and the whole pearl-storm bursts mint.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::P;
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::phases::Prelude;

const TEAL: u32 = 0x3FE0C0;
const MINT: u32 = 0xA8FFE0;

const TICKS: i32 = 70;
const OPEN: Score = &[
    hit(0, "entity.endermite.ambient", 0.7, 4.5),
    roll(2, "block.end_portal_frame.fill", 0.5, 3.5, 3, 8, 0.05),
    hit(28, "entity.enderman.teleport", 0.5, 4.5),
];
const BURST: Score = &[
    hit(0, "block.amethyst_block.resonate", 0.55, 5.0),
    hit(0, "entity.endermite.hurt", 0.7, 5.0),
    roll(2, "entity.enderman.teleport", 0.5, 4.5, 3, 3, 0.08),
];

pub struct OpenedDoor {
    at: [f64; 3],
    pearls: Vec<Prop>,
    eyes: Vec<Prop>,
    sound: Option<Playing>,
}

impl OpenedDoor {
    pub fn new() -> Self {
        Self { at: [0.0; 3], pearls: Vec::new(), eyes: Vec::new(), sound: None }
    }

    fn pearl_at(&self, i: usize, t: i32) -> P {
        let a = i as f64 / 6.0 * std::f64::consts::TAU - t as f64 * 0.12;
        let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
        let r = 4.4 - k * 3.6;
        [self.at[0] + a.cos() * r, self.at[1] + 1.4 + k * 1.2, self.at[2] + a.sin() * r]
    }
}

impl Prelude for OpenedDoor {
    fn ticks(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, dimension: &str, level: LevelRef, at: [f64; 3], t: i32) {
        if t == 0 {
            self.at = [at[0], at[1] - 0.2, at[2]];
            self.sound = Some(Playing::new(OPEN));
            for i in 0..6 {
                let a = i as f64 / 6.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 4.4, at[1] + 1.4, at[2] + a.sin() * 4.4];
                if let Some(pearl) = Prop::spawn(
                    host, dimension, Body::Item("minecraft:ender_pearl"), spot, [0.0, 0.0],
                    Pose::sized(0.8), Style::glowing(TEAL as i32).glide(5),
                ) {
                    self.pearls.push(pearl);
                }
            }
            for i in 0..2 {
                let side = if i == 0 { -0.7 } else { 0.7 };
                if let Some(eye) = Prop::spawn(
                    host, dimension, Body::Item("minecraft:ender_eye"),
                    [at[0] + side, at[1] + 3.0, at[2]], [0.0, 0.0],
                    Pose::sized(1.1), Style::glowing(MINT as i32).glide(5),
                ) {
                    self.eyes.push(eye);
                }
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 2.0, at[2]], radius: 5.0, height: 4.5, ticks: 62, arms: 4, inward: true, look: Look::of(Pt::Portal), t: 0 },
            );
        }
        if t >= 2 && t % 2 == 0 && t < 62 {
            let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
            for (i, pearl) in self.pearls.iter().enumerate() {
                pearl.glide(host, self.pearl_at(i, t), Some([t as f32 * 30.0 + i as f32 * 55.0, 0.0]));
            }
            // The two eyes drift open around the rift.
            let offset = 0.7 + k * 2.4;
            for (i, eye) in self.eyes.iter().enumerate() {
                let side = if i == 0 { -1.0 } else { 1.0 };
                eye.glide(host, [at[0] + side * offset, at[1] + 3.0 + k * 0.8, at[2]], None);
            }
            if t % 8 == 0 {
                look::puff(host, level, &Look::of(Pt::ReversePortal).spread(0.6, 0.6, 0.6).speed(0.05).count(6), [at[0], at[1] + 2.0, at[2]], Tier::Ambient);
                look::puff(host, level, &Look::dust(TEAL, 1.3).spread(0.6, 0.4, 0.6).speed(0.04).count(5), [at[0], at[1] + 2.0, at[2]], Tier::Ambient);
            }
        }
        if t == 62 {
            self.sound = Some(Playing::new(BURST));
            let core = [at[0], at[1] + 2.0, at[2]];
            look::puff(host, level, &Look::of(Pt::Portal).spread(1.2, 1.2, 1.2).speed(0.14).count(30), core, Tier::Show);
            look::puff(host, level, &Look::dust(MINT, 1.6).spread(1.2, 1.2, 1.2).count(26), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 6.5, 22, Look::dust(TEAL, 1.4)));
            sound::play(host, level, "entity.endermite.ambient", core, 5.0, 0.7, Tier::Show);
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 1.8, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for pearl in self.pearls.drain(..) {
            pearl.remove(host);
        }
        for eye in self.eyes.drain(..) {
            eye.remove(host);
        }
    }
}
