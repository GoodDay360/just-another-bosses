//! The Tide Guardian's second wind: a great eye opens above the mark, four sea lanterns rise
//! around it in a prismarine ring and its gaze flashes the whole field sea-cyan.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::phases::Prelude;

const SEA: u32 = 0x3FD0D0;
const CORAL: u32 = 0xFF7A6A;

const TICKS: i32 = 70;
const OPEN: Score = &[
    hit(0, "entity.guardian.ambient_land", 0.6, 4.5),
    roll(2, "block.conduit.ambient", 0.6, 3.5, 4, 7, 0.05),
    hit(30, "entity.guardian.attack", 0.5, 4.5),
];
const BURST: Score = &[
    hit(0, "entity.guardian.attack", 0.5, 5.0),
    hit(0, "block.beacon.activate", 0.6, 5.0),
    roll(2, "block.conduit.activate", 0.6, 4.0, 3, 3, 0.08),
];

pub struct UnblinkingEye {
    at: [f64; 3],
    eye: Option<Prop>,
    lanterns: Vec<Prop>,
    sound: Option<Playing>,
}

impl UnblinkingEye {
    pub fn new() -> Self {
        Self { at: [0.0; 3], eye: None, lanterns: Vec::new(), sound: None }
    }

    fn lantern_at(&self, i: usize, t: i32) -> P {
        let a = i as f64 / 4.0 * std::f64::consts::TAU + t as f64 * 0.05;
        let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
        let r = 3.6 - k * 1.4;
        [self.at[0] + a.cos() * r, self.at[1] + 1.2 + k * 1.2, self.at[2] + a.sin() * r]
    }
}

impl Prelude for UnblinkingEye {
    fn ticks(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, dimension: &str, level: LevelRef, at: [f64; 3], t: i32) {
        if t == 0 {
            self.at = [at[0], at[1] - 0.2, at[2]];
            self.sound = Some(Playing::new(OPEN));
            if let Some(eye) = Prop::spawn(
                host, dimension, Body::Item("minecraft:ender_eye"),
                [at[0], at[1] + 6.0, at[2]], [0.0, 0.0],
                Pose::sized(1.7), Style::glowing(SEA as i32).glide(14),
            ) {
                eye.glide(host, [at[0], at[1] + 3.0, at[2]], None);
                self.eye = Some(eye);
            }
            for i in 0..4 {
                let a = i as f64 / 4.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 3.6, at[1] + 1.2, at[2] + a.sin() * 3.6];
                if let Some(lantern) = Prop::spawn(
                    host, dimension, Body::Block("minecraft:sea_lantern"), spot, [0.0, 0.0],
                    Pose::block_centred([0.45; 3]), Style::glowing(CORAL as i32).glide(6),
                ) {
                    self.lanterns.push(lantern);
                }
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 2.4, at[2]], radius: 5.0, height: 4.5, ticks: 62, arms: 6, inward: true, look: Look::tinted(Pt::Bubble, SEA), t: 0 },
            );
        }
        if t >= 2 && t % 2 == 0 && t < 62 {
            let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
            for (i, lantern) in self.lanterns.iter().enumerate() {
                lantern.glide(host, self.lantern_at(i, t), Some([t as f32 * 24.0 + i as f32 * 45.0, 0.0]));
            }
            if t % 8 == 0 {
                let ring = shape::ring([at[0], at[1] + 0.15, at[2]], 3.8 - k * 1.6, 24, t as f64 * 0.2);
                look::draw(host, level, &Look::dust(SEA, 1.3), &ring, Tier::Ambient);
                look::puff(host, level, &Look::tinted(Pt::Splash, SEA).spread(0.6, 0.4, 0.6).speed(0.04).count(4), [at[0], at[1] + 3.0, at[2]], Tier::Ambient);
            }
            if t % 10 == 0
                && let Some(eye) = &mut self.eye
            {
                eye.pose(host, Pose::sized(1.7 + k as f32 * 0.4), 6, Tier::Show);
            }
        }
        if t == 62 {
            self.sound = Some(Playing::new(BURST));
            let eye_at = [at[0], at[1] + 3.0, at[2]];
            look::puff(host, level, &Look::tinted(Pt::Flash, SEA).spread(0.4, 0.4, 0.4).count(3), eye_at, Tier::Show);
            look::puff(host, level, &Look::of(Pt::SonicBoom).spread(0.4, 0.4, 0.4).count(3), eye_at, Tier::Show);
            look::puff(host, level, &Look::tinted(Pt::Splash, SEA).spread(1.5, 1.3, 1.5).speed(0.14).count(34), eye_at, Tier::Show);
            look::puff(host, level, &Look::dust(CORAL, 1.6).spread(1.2, 1.2, 1.2).count(24), eye_at, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 6.5, 22, Look::dust(SEA, 1.4)));
            sound::play(host, level, "entity.guardian.attack", eye_at, 5.0, 0.6, Tier::Show);
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 2.4, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(eye) = self.eye.take() {
            eye.remove(host);
        }
        for lantern in self.lanterns.drain(..) {
            lantern.remove(host);
        }
    }
}
