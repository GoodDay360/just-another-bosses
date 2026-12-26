//! The Copper Timekeeper's rite: **The Clock Wakes**. Copper pillars rise at the quarters,
//! a great bell drops and swings over the middle while sparks tick around it like a dial, and
//! the hour strikes gold.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::kit::RiteShow;
use crate::common::rng::Rng;

const COPPER: u32 = 0xD87840;
const GOLD: u32 = 0xFFD860;
const PALE: u32 = 0xFFF0C0;

const TICKS: i32 = 100;
const OPEN: Score = &[
    hit(0, "block.copper.place", 0.6, 3.5),
    roll(2, "block.copper_bulb.turn_on", 0.6, 3.5, 4, 7, 0.05),
    hit(20, "block.bell.resonate", 0.5, 4.0),
];
const STRIKE: Score = &[
    roll(0, "block.bell.use", 0.55, 4.0, 4, 6, 0.04),
    hit(16, "block.copper_bulb.turn_on", 0.6, 4.5),
    hit(28, "entity.lightning_bolt.thunder", 0.8, 3.5),
];

pub struct ClockWakes {
    at: P,
    pillars: Vec<Prop>,
    bell: Option<Prop>,
    sound: Option<Playing>,
}

impl ClockWakes {
    pub fn new(at: P) -> Self {
        Self { at: [at[0], at[1] - 0.6, at[2]], pillars: Vec::new(), bell: None, sound: None }
    }
}

impl RiteShow for ClockWakes {
    fn length(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, dimension: &str, t: i32, _rng: &mut Rng) {
        let at = self.at;
        if t == 0 {
            self.sound = Some(Playing::new(OPEN));
            for i in 0..4 {
                let a = i as f64 / 4.0 * std::f64::consts::TAU + 0.4;
                let foot = [at[0] + a.cos() * 3.0, at[1] - 1.5, at[2] + a.sin() * 3.0];
                let body = if i % 2 == 0 { Body::Block("minecraft:copper_grate") } else { Body::Block("minecraft:cut_copper") };
                if let Some(p) = Prop::spawn(
                    host, dimension, body, foot, [0.0, 0.0],
                    Pose::block([0.6, 2.4, 0.6]), Style::glowing(COPPER as i32).glide(8),
                ) {
                    p.glide(host, [foot[0], at[1] + 1.2, foot[2]], None);
                    self.pillars.push(p);
                }
            }
        }
        if t == 18 {
            if let Some(bell) = Prop::spawn(
                host, dimension, Body::Item("minecraft:bell"),
                [at[0], at[1] + 6.0, at[2]], [0.0, 0.0],
                Pose::sized(1.7), Style::glowing(GOLD as i32).glide(14),
            ) {
                bell.glide(host, [at[0], at[1] + 2.6, at[2]], None);
                self.bell = Some(bell);
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 2.0, at[2]], radius: 4.8, height: 4.0, ticks: 64, arms: 4, inward: true, look: Look::of(Pt::ElectricSpark), t: 0 },
            );
        }
        if t >= 20 && t < 84 && t % 2 == 0 {
            let k = ((t - 20) as f64 / 64.0).clamp(0.0, 1.0);
            // Twelve ticks of spark trace the dial.
            for s in 0..12 {
                if (s as i32 / 2) % 4 == (t / 4) % 4 {
                    let a = s as f64 / 12.0 * std::f64::consts::TAU + t as f64 * 0.03;
                    let r = 3.4 - k * 1.2;
                    let spot = [at[0] + a.cos() * r, at[1] + 0.3, at[2] + a.sin() * r];
                    look::puff(host, level, &Look::of(Pt::ElectricSpark).spread(0.05, 0.05, 0.05).count(1), spot, Tier::Ambient);
                    look::draw(host, level, &Look::dust(GOLD, 1.2), &[spot], Tier::Ambient);
                }
            }
            if let Some(bell) = &mut self.bell {
                let swing = (t as f32 * 0.12).sin() * 0.35;
                bell.pose(host, Pose::sized(1.7 + k as f32 * 0.3).turned(shape::quat([0.0, 0.0, 1.0], swing)), 4, Tier::Show);
            }
        }
        if t == 84 {
            self.sound = Some(Playing::new(STRIKE));
            let core = [at[0], at[1] + 2.4, at[2]];
            look::puff(host, level, &Look::of(Pt::ElectricSpark).spread(1.4, 1.3, 1.4).speed(0.15).count(36), core, Tier::Show);
            look::puff(host, level, &Look::dust(GOLD, 1.7).spread(1.4, 1.3, 1.4).count(32), core, Tier::Show);
            look::puff(host, level, &Look::dust(PALE, 1.5).spread(1.3, 1.3, 1.3).count(26), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 7.0, 22, Look::of(Pt::ElectricSpark)));
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, at)
        {
            self.sound = None;
        }
    }

    fn finale(&mut self, host: &mut dyn ServerHost, level: LevelRef, _dimension: &str, _boss: Option<u32>, _rng: &mut Rng) {
        let at = [self.at[0], self.at[1] + 2.0, self.at[2]];
        look::puff(host, level, &Look::of(Pt::ElectricSpark).spread(1.2, 1.2, 1.2).speed(0.1).count(26), at, Tier::Show);
        sound::play(host, level, "block.bell.resonate", at, 5.0, 0.6, Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for p in self.pillars.drain(..) {
            p.remove(host);
        }
        if let Some(bell) = self.bell.take() {
            bell.remove(host);
        }
    }
}

/// The Clock Wakes, as a `Kit::rite` constructor.
pub fn clock_wakes(at: P) -> Box<dyn RiteShow> {
    Box::new(ClockWakes::new(at))
}
