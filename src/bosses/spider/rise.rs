//! The Silk Widow's second wind (**The Soul-Weaver**): a cocoon of silk blocks knits itself
//! together around the mark while string winds tight over it and glows soul-green, then it
//! splits open.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::phases::Prelude;

const SILK: u32 = 0xE8E4D8;
const SOUL: u32 = 0x7CE06A;

const TICKS: i32 = 70;
const OPEN: Score = &[
    hit(0, "entity.spider.ambient", 0.6, 4.5),
    roll(2, "block.cobweb.place", 0.6, 3.5, 4, 7, 0.05),
    hit(30, "entity.spider.hurt", 0.6, 5.0),
];
const BURST: Score = &[
    hit(0, "block.cobweb.break", 0.6, 5.0),
    hit(0, "entity.spider.death", 0.6, 5.0),
    roll(2, "entity.spider.step", 0.6, 4.5, 4, 2, 0.08),
];

pub struct SoulWeaver {
    at: [f64; 3],
    silk: Vec<Prop>,
    sound: Option<Playing>,
}

impl SoulWeaver {
    pub fn new() -> Self {
        Self { at: [0.0; 3], silk: Vec::new(), sound: None }
    }

    fn block_at(&self, i: usize, t: i32) -> [f64; 3] {
        let a = i as f64 / 6.0 * std::f64::consts::TAU - t as f64 * 0.1;
        let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
        let r = 3.8 - k * 2.4;
        [self.at[0] + a.cos() * r, self.at[1] + 0.8 + k * 1.4 + (i % 2) as f64 * 0.5, self.at[2] + a.sin() * r]
    }
}

impl Prelude for SoulWeaver {
    fn ticks(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, dimension: &str, level: LevelRef, at: [f64; 3], t: i32) {
        if t == 0 {
            self.at = [at[0], at[1] - 0.2, at[2]];
            self.sound = Some(Playing::new(OPEN));
            for i in 0..6 {
                let a = i as f64 / 6.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 3.8, at[1] + 0.8, at[2] + a.sin() * 3.8];
                if let Some(block) = Prop::spawn(
                    host, dimension, Body::Block("minecraft:cobweb"), spot, [0.0, 0.0],
                    Pose::block_centred([0.55; 3]), Style::glowing(SILK as i32).glide(5),
                ) {
                    self.silk.push(block);
                }
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 1.6, at[2]], radius: 4.8, height: 4.0, ticks: 62, arms: 6, inward: true, look: Look::of(Pt::ItemSlime), t: 0 },
            );
        }
        if t >= 2 && t % 2 == 0 && t < 62 {
            let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
            for (i, block) in self.silk.iter().enumerate() {
                block.glide(host, self.block_at(i, t), Some([t as f32 * 30.0 + i as f32 * 50.0, 0.0]));
            }
            if t % 8 == 0 {
                look::puff(host, level, &Look::of(Pt::ItemSlime).spread(0.6, 0.6, 0.6).speed(0.05).count(5), [at[0], at[1] + 1.6, at[2]], Tier::Ambient);
                look::puff(host, level, &Look::dust(SOUL, 1.3).spread(0.6, 0.5, 0.6).speed(0.04).count(5), [at[0], at[1] + 1.6 + k * 0.5, at[2]], Tier::Ambient);
            }
        }
        if t == 62 {
            self.sound = Some(Playing::new(BURST));
            let core = [at[0], at[1] + 1.8, at[2]];
            look::puff(host, level, &Look::dust(SILK, 1.6).spread(1.5, 1.5, 1.5).speed(0.15).count(34), core, Tier::Show);
            look::puff(host, level, &Look::dust(SOUL, 1.6).spread(1.3, 1.3, 1.3).count(28), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 6.5, 22, Look::of(Pt::ItemSlime)));
            sound::play(host, level, "entity.spider.ambient", core, 5.0, 0.55, Tier::Show);
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 1.4, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for block in self.silk.drain(..) {
            block.remove(host);
        }
    }
}
