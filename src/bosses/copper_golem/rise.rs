//! The Copper Timekeeper's second wind (**The Final Hour**): copper hands sweep around a
//! golden dial of sparks, the bell tolls twice and the last hour strikes in a burst of gold.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::phases::Prelude;

const COPPER: u32 = 0xD87840;
const GOLD: u32 = 0xFFD860;

const TICKS: i32 = 70;
const OPEN: Score = &[
    hit(0, "block.bell.resonate", 0.5, 4.5),
    roll(2, "block.copper_bulb.turn_on", 0.6, 3.5, 4, 7, 0.05),
    hit(30, "block.bell.use", 0.55, 4.5),
];
const BURST: Score = &[
    hit(0, "block.bell.use", 0.5, 5.0),
    hit(0, "entity.lightning_bolt.thunder", 0.8, 4.0),
    roll(2, "block.copper_bulb.turn_on", 0.6, 4.5, 4, 2, 0.07),
];

pub struct FinalHour {
    at: [f64; 3],
    hands: Vec<Prop>,
    sound: Option<Playing>,
}

impl FinalHour {
    pub fn new() -> Self {
        Self { at: [0.0; 3], hands: Vec::new(), sound: None }
    }

    fn hand_at(&self, i: usize, t: i32) -> [f64; 3] {
        let speed = if i == 0 { 0.12 } else { 0.04 };
        let len = if i == 0 { 3.2 } else { 2.2 };
        let a = i as f64 * 1.2 + t as f64 * speed;
        [self.at[0] + a.cos() * len * 0.6, self.at[1] + 1.6, self.at[2] + a.sin() * len * 0.6]
    }
}

impl Prelude for FinalHour {
    fn ticks(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, dimension: &str, level: LevelRef, at: [f64; 3], t: i32) {
        if t == 0 {
            self.at = [at[0], at[1] - 0.2, at[2]];
            self.sound = Some(Playing::new(OPEN));
            for i in 0..2 {
                let body = if i == 0 { Body::Block("minecraft:cut_copper") } else { Body::Block("minecraft:copper_grate") };
                if let Some(p) = Prop::spawn(
                    host, dimension, body, [at[0], at[1] + 1.6, at[2]], [0.0, 0.0],
                    Pose::block_centred([0.25, 0.12, 1.6]), Style::glowing(COPPER as i32).glide(5),
                ) {
                    self.hands.push(p);
                }
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 1.6, at[2]], radius: 4.8, height: 4.0, ticks: 62, arms: 4, inward: true, look: Look::of(Pt::ElectricSpark), t: 0 },
            );
        }
        if t >= 2 && t % 2 == 0 && t < 62 {
            for (i, p) in self.hands.iter().enumerate() {
                let speed = if i == 0 { 0.12 } else { 0.04 };
                let a = i as f64 * 1.2 + t as f64 * speed;
                p.glide(host, self.hand_at(i, t), Some([(a.to_degrees() as f32) + 90.0, 0.0]));
            }
            if t % 8 == 0 {
                let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
                for s in 0..12 {
                    let a = s as f64 / 12.0 * std::f64::consts::TAU;
                    let r = 3.0 - k * 0.8;
                    look::puff(host, level, &Look::of(Pt::ElectricSpark).spread(0.05, 0.05, 0.05).count(1), [at[0] + a.cos() * r, at[1] + 0.4, at[2] + a.sin() * r], Tier::Ambient);
                }
                look::puff(host, level, &Look::dust(GOLD, 1.3).spread(0.6, 0.5, 0.6).speed(0.05).count(5), [at[0], at[1] + 1.6, at[2]], Tier::Ambient);
            }
        }
        if t == 62 {
            self.sound = Some(Playing::new(BURST));
            let core = [at[0], at[1] + 1.6, at[2]];
            look::puff(host, level, &Look::of(Pt::ElectricSpark).spread(1.4, 1.3, 1.4).speed(0.15).count(36), core, Tier::Show);
            look::puff(host, level, &Look::dust(GOLD, 1.7).spread(1.4, 1.3, 1.4).count(32), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 6.5, 22, Look::of(Pt::ElectricSpark)));
            sound::play(host, level, "block.bell.resonate", core, 5.0, 0.6, Tier::Show);
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 1.4, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for p in self.hands.drain(..) {
            p.remove(host);
        }
    }
}
