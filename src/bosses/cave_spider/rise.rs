//! The Deep Stalker's second wind (**The Brood-Mother Below**): a clutch of eggs swells up out
//! of the ground in a ring of venom mist, cracks acid-green and hatches in a burst.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::phases::Prelude;

const VENOM: u32 = 0x3FA890;
const ACID: u32 = 0x8CFF4A;

const TICKS: i32 = 70;
const OPEN: Score = &[
    hit(0, "entity.cave_spider.ambient", 0.65, 4.5),
    roll(2, "block.nether_wart.place", 0.6, 3.5, 4, 7, 0.05),
    hit(30, "entity.spider.ambient", 0.6, 5.0),
];
const BURST: Score = &[
    hit(0, "entity.spider.hurt", 0.6, 5.0),
    hit(0, "block.nether_wart.break", 0.6, 5.0),
    roll(2, "entity.cave_spider.ambient", 0.65, 4.5, 4, 2, 0.08),
];

pub struct BroodMother {
    at: [f64; 3],
    eggs: Vec<Prop>,
    sound: Option<Playing>,
}

impl BroodMother {
    pub fn new() -> Self {
        Self { at: [0.0; 3], eggs: Vec::new(), sound: None }
    }

    fn egg_at(&self, i: usize, t: i32) -> [f64; 3] {
        let a = i as f64 / 5.0 * std::f64::consts::TAU + t as f64 * 0.06;
        let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
        let r = 3.4 - k * 2.2;
        [self.at[0] + a.cos() * r, self.at[1] + 0.5 + k * 0.5, self.at[2] + a.sin() * r]
    }
}

impl Prelude for BroodMother {
    fn ticks(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, dimension: &str, level: LevelRef, at: [f64; 3], t: i32) {
        if t == 0 {
            self.at = [at[0], at[1] - 0.2, at[2]];
            self.sound = Some(Playing::new(OPEN));
            for i in 0..5 {
                let a = i as f64 / 5.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 3.4, at[1] - 1.4, at[2] + a.sin() * 3.4];
                if let Some(egg) = Prop::spawn(
                    host, dimension, Body::Item("minecraft:egg"), spot, [0.0, 0.0],
                    Pose::sized(0.9), Style::glowing(VENOM as i32).glide(8),
                ) {
                    egg.glide(host, [spot[0], at[1] + 0.5, spot[2]], None);
                    self.eggs.push(egg);
                }
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 1.2, at[2]], radius: 4.8, height: 4.0, ticks: 62, arms: 6, inward: true, look: Look::tinted(Pt::Spore, VENOM), t: 0 },
            );
        }
        if t >= 2 && t % 2 == 0 && t < 62 {
            let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
            for (i, egg) in self.eggs.iter().enumerate() {
                egg.glide(host, self.egg_at(i, t), Some([t as f32 * 26.0 + i as f32 * 45.0, 0.0]));
            }
            if t % 8 == 0 {
                look::puff(host, level, &Look::tinted(Pt::Spore, VENOM).spread(0.6, 0.5, 0.6).speed(0.05).count(4), [at[0], at[1] + 1.0, at[2]], Tier::Ambient);
                look::puff(host, level, &Look::dust(ACID, 1.3).spread(0.5, 0.4, 0.5).speed(0.04).count(4), [at[0], at[1] + 1.0 + k * 0.5, at[2]], Tier::Ambient);
            }
        }
        if t == 62 {
            self.sound = Some(Playing::new(BURST));
            let core = [at[0], at[1] + 1.0, at[2]];
            look::puff(host, level, &Look::tinted(Pt::Spore, VENOM).spread(1.4, 1.2, 1.4).speed(0.14).count(34), core, Tier::Show);
            look::puff(host, level, &Look::dust(ACID, 1.6).spread(1.3, 1.2, 1.3).count(28), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 6.5, 22, Look::tinted(Pt::Spore, VENOM)));
            sound::play(host, level, "entity.cave_spider.ambient", core, 5.0, 0.65, Tier::Show);
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 1.0, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for egg in self.eggs.drain(..) {
            egg.remove(host);
        }
    }
}
