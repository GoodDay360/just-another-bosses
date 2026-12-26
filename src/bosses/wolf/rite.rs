//! The Grey Alpha's rite: **The Pack Calls**. Bone stakes drive up in a ring around the altar,
//! rabbit's feet spin in the moonlight over it and a howl rolls out across the snow before
//! the pack bursts in ember.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::P;
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::kit::RiteShow;
use crate::common::rng::Rng;

const MOON: u32 = 0xCFE0FF;
const EMBER: u32 = 0xFF8A3A;

const TICKS: i32 = 100;
const OPEN: Score = &[
    hit(0, "entity.wolf.ambient", 0.6, 4.5),
    roll(2, "block.bone_block.place", 0.6, 3.5, 4, 7, 0.05),
    hit(22, "entity.wolf.growl", 0.55, 4.0),
];
const HOWL: Score = &[
    hit(0, "entity.wolf.howl", 0.55, 5.0),
    roll(4, "entity.wolf.pant", 0.6, 3.5, 3, 8, 0.05),
    hit(28, "entity.wolf.ambient", 0.6, 5.0),
];

pub struct PackCalls {
    at: P,
    stakes: Vec<Prop>,
    feet: Vec<Prop>,
    sound: Option<Playing>,
}

impl PackCalls {
    pub fn new(at: P) -> Self {
        Self { at: [at[0], at[1] - 0.6, at[2]], stakes: Vec::new(), feet: Vec::new(), sound: None }
    }
}

impl RiteShow for PackCalls {
    fn length(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, dimension: &str, t: i32, _rng: &mut Rng) {
        let at = self.at;
        if t == 0 {
            self.sound = Some(Playing::new(OPEN));
            for i in 0..5 {
                let a = i as f64 / 5.0 * std::f64::consts::TAU + 0.3;
                let foot = [at[0] + a.cos() * 3.2, at[1] - 1.4, at[2] + a.sin() * 3.2];
                let body = if i % 2 == 0 { Body::Block("minecraft:bone_block") } else { Body::Block("minecraft:snow_block") };
                if let Some(stake) = Prop::spawn(
                    host, dimension, body, foot, [0.0, 0.0],
                    Pose::block([0.4, 2.0, 0.4]), Style::glowing(MOON as i32).glide(8),
                ) {
                    stake.glide(host, [foot[0], at[1] + 1.0, foot[2]], None);
                    self.stakes.push(stake);
                }
            }
        }
        if t == 18 {
            for i in 0..4 {
                let a = i as f64 / 4.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 4.0, at[1] + 2.4, at[2] + a.sin() * 4.0];
                if let Some(f) = Prop::spawn(
                    host, dimension, Body::Item("minecraft:rabbit_foot"), spot, [0.0, 0.0],
                    Pose::sized(0.85), Style::glowing(MOON as i32).glide(5),
                ) {
                    self.feet.push(f);
                }
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 2.0, at[2]], radius: 4.8, height: 4.0, ticks: 64, arms: 5, inward: true, look: Look::dust(MOON, 1.4), t: 0 },
            );
        }
        if t >= 20 && t % 2 == 0 && t < 84 {
            let k = ((t - 20) as f64 / 64.0).clamp(0.0, 1.0);
            for (i, f) in self.feet.iter().enumerate() {
                let a = i as f64 / 4.0 * std::f64::consts::TAU + t as f64 * 0.12;
                let r = 4.0 - k * 3.2;
                f.glide(host, [at[0] + a.cos() * r, at[1] + 2.4 - k * 0.6, at[2] + a.sin() * r], Some([t as f32 * 26.0 + i as f32 * 50.0, 0.0]));
            }
            if t % 10 == 0 {
                stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 2.0 + k as f64 * 2.5, 18, Look::dust(MOON, 1.2)));
            }
        }
        if t == 84 {
            self.sound = Some(Playing::new(HOWL));
            let core = [at[0], at[1] + 2.2, at[2]];
            look::puff(host, level, &Look::dust(MOON, 1.7).spread(1.5, 1.3, 1.5).count(34), core, Tier::Show);
            look::puff(host, level, &Look::dust(EMBER, 1.6).spread(1.4, 1.3, 1.4).count(30), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 7.0, 22, Look::dust(EMBER, 1.4)));
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, at)
        {
            self.sound = None;
        }
    }

    fn finale(&mut self, host: &mut dyn ServerHost, level: LevelRef, _dimension: &str, _boss: Option<u32>, _rng: &mut Rng) {
        let at = [self.at[0], self.at[1] + 1.6, self.at[2]];
        look::puff(host, level, &Look::dust(EMBERS_PALE, 1.6).spread(1.2, 1.2, 1.2).speed(0.1).count(24), at, Tier::Show);
        sound::play(host, level, "entity.wolf.howl", at, 5.0, 0.6, Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for s in self.stakes.drain(..) {
            s.remove(host);
        }
        for f in self.feet.drain(..) {
            f.remove(host);
        }
    }
}

const EMBERS_PALE: u32 = 0xFFD8B0;

/// The Pack Calls, as a `Kit::rite` constructor.
pub fn pack_calls(at: P) -> Box<dyn RiteShow> {
    Box::new(PackCalls::new(at))
}
