//! The Gale Breeze's second wind: three breeze rods ride a funnel of wind around a spinning
//! core, then snap together and burst outward in a storm ring.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::phases::Prelude;

const SKY: u32 = 0x6FB8FF;
const VIOLET: u32 = 0x9A6BFF;

const TICKS: i32 = 70;
const OPEN: Score = &[
    hit(0, "entity.breeze.whirl", 0.6, 4.5),
    roll(2, "entity.breeze.idle_air", 0.6, 3.5, 4, 8, 0.05),
    hit(30, "entity.breeze.charge", 0.5, 4.5),
];
const BURST: Score = &[
    hit(0, "entity.breeze.wind_burst", 0.5, 5.0),
    hit(0, "entity.breeze.whirl", 0.5, 5.0),
    roll(2, "entity.breeze.idle_air", 0.6, 4.5, 4, 2, 0.08),
];

pub struct EndlessGale {
    at: [f64; 3],
    rods: Vec<Prop>,
    sound: Option<Playing>,
}

impl EndlessGale {
    pub fn new() -> Self {
        Self { at: [0.0; 3], rods: Vec::new(), sound: None }
    }

    fn rod_at(&self, i: usize, t: i32) -> [f64; 3] {
        let a = i as f64 / 3.0 * std::f64::consts::TAU + t as f64 * 0.16;
        let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
        let r = 3.8 - k * 3.0;
        [self.at[0] + a.cos() * r, self.at[1] + 1.0 + k * 2.4, self.at[2] + a.sin() * r]
    }
}

impl Prelude for EndlessGale {
    fn ticks(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, dimension: &str, level: LevelRef, at: [f64; 3], t: i32) {
        if t == 0 {
            self.at = [at[0], at[1] - 0.2, at[2]];
            self.sound = Some(Playing::new(OPEN));
            for i in 0..3 {
                let a = i as f64 / 3.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 3.8, at[1] + 1.0, at[2] + a.sin() * 3.8];
                if let Some(rod) = Prop::spawn(
                    host, dimension, Body::Item("minecraft:breeze_rod"), spot, [0.0, 0.0],
                    Pose::sized(0.9), Style::glowing(SKY as i32).glide(5),
                ) {
                    self.rods.push(rod);
                }
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 2.0, at[2]], radius: 5.0, height: 5.0, ticks: 62, arms: 6, inward: true, look: Look::of(Pt::Gust), t: 0 },
            );
        }
        if t >= 2 && t % 2 == 0 && t < 62 {
            let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
            for (i, rod) in self.rods.iter().enumerate() {
                rod.glide(host, self.rod_at(i, t), Some([t as f32 * 40.0 + i as f32 * 70.0, 0.0]));
            }
            if t % 8 == 0 {
                look::puff(host, level, &Look::dust(SKY, 1.3).spread(0.8, 0.5, 0.8).speed(0.04).count(6), [at[0], at[1] + 2.0 + k * 0.8, at[2]], Tier::Ambient);
                look::puff(host, level, &Look::tinted(Pt::Cloud, VIOLET).spread(0.8, 0.4, 0.8).speed(0.03).count(3), [at[0], at[1] + 1.6, at[2]], Tier::Ambient);
            }
        }
        if t == 62 {
            self.sound = Some(Playing::new(BURST));
            let core = [at[0], at[1] + 2.4, at[2]];
            look::puff(host, level, &Look::of(Pt::GustEmitter).spread(1.0, 1.0, 1.0).count(6), core, Tier::Show);
            look::puff(host, level, &Look::tinted(Pt::Cloud, VIOLET).spread(1.4, 1.2, 1.4).speed(0.12).count(26), core, Tier::Show);
            look::puff(host, level, &Look::dust(SKY, 1.5).spread(1.2, 1.2, 1.2).count(24), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 7.0, 22, Look::dust(VIOLET, 1.4)));
            sound::play(host, level, "entity.breeze.wind_burst", core, 5.0, 0.6, Tier::Show);
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 1.8, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for rod in self.rods.drain(..) {
            rod.remove(host);
        }
    }
}
