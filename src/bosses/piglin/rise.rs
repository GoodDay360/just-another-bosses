//! The Hoardkeeper's second wind (**The Gilded Sovereign**): gold blocks stack themselves into
//! a glowing core while ingots orbit it, the hoard's light runs pale gold and it bursts open.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::P;
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::phases::Prelude;

const GOLD: u32 = 0xF2C14E;
const PALE: u32 = 0xFFF0C0;

const TICKS: i32 = 70;
const OPEN: Score = &[
    hit(0, "entity.piglin.ambient", 0.55, 4.5),
    roll(2, "block.gold_block.place", 0.6, 3.5, 4, 7, 0.05),
    hit(30, "entity.piglin.celebrate", 0.55, 4.5),
];
const BURST: Score = &[
    hit(0, "entity.piglin.celebrate", 0.55, 5.0),
    hit(0, "item.goat_horn.sound.2", 0.5, 5.0),
    roll(2, "block.amethyst_block.chime", 0.65, 4.5, 4, 2, 0.08),
];

pub struct GildedSovereign {
    at: [f64; 3],
    core: Option<Prop>,
    blocks: Vec<Prop>,
    sound: Option<Playing>,
}

impl GildedSovereign {
    pub fn new() -> Self {
        Self { at: [0.0; 3], core: None, blocks: Vec::new(), sound: None }
    }
    fn block_at(&self, i: usize, t: i32) -> P {
        let a = i as f64 / 4.0 * std::f64::consts::TAU + t as f64 * 0.1;
        let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
        let r = 3.8 - k * 2.6;
        [self.at[0] + a.cos() * r, self.at[1] + 0.6 + k * 1.2, self.at[2] + a.sin() * r]
    }
}

impl Prelude for GildedSovereign {
    fn ticks(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, dimension: &str, level: LevelRef, at: [f64; 3], t: i32) {
        if t == 0 {
            self.at = [at[0], at[1] - 0.2, at[2]];
            self.sound = Some(Playing::new(OPEN));
            if let Some(core) = Prop::spawn(
                host, dimension, Body::Block("minecraft:gold_block"),
                [at[0], at[1] - 1.8, at[2]], [0.0, 0.0],
                Pose::block_centred([0.9; 3]), Style::glowing(GOLD as i32).glide(12),
            ) {
                core.glide(host, [at[0], at[1] + 1.4, at[2]], None);
                self.core = Some(core);
            }
            for i in 0..4 {
                let a = i as f64 / 4.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 3.8, at[1] + 0.6, at[2] + a.sin() * 3.8];
                if let Some(block) = Prop::spawn(
                    host, dimension, Body::Item("minecraft:gold_ingot"), spot, [0.0, 0.0],
                    Pose::sized(0.8), Style::glowing(GOLD as i32).glide(5),
                ) {
                    self.blocks.push(block);
                }
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 1.6, at[2]], radius: 4.8, height: 4.0, ticks: 62, arms: 5, inward: true, look: Look::of(Pt::EnchantedHit), t: 0 },
            );
        }
        if t >= 2 && t % 2 == 0 && t < 62 {
            let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
            for (i, b) in self.blocks.iter().enumerate() {
                b.glide(host, self.block_at(i, t), Some([t as f32 * 30.0 + i as f32 * 55.0, 0.0]));
            }
            if t % 8 == 0 {
                look::puff(host, level, &Look::dust(GOLD, 1.3).spread(0.6, 0.5, 0.6).speed(0.05).count(5), [at[0], at[1] + 1.6, at[2]], Tier::Ambient);
            }
            if t % 10 == 0
                && let Some(core) = &mut self.core
            {
                core.pose(host, Pose::block_centred([0.9 + k as f32 * 0.35; 3]), 6, Tier::Show);
            }
        }
        if t == 62 {
            self.sound = Some(Playing::new(BURST));
            let core = [at[0], at[1] + 1.6, at[2]];
            look::puff(host, level, &Look::dust(GOLD, 1.7).spread(1.5, 1.4, 1.5).count(36), core, Tier::Show);
            look::puff(host, level, &Look::of(Pt::EnchantedHit).spread(1.3, 1.3, 1.3).speed(0.14).count(30), core, Tier::Show);
            look::puff(host, level, &Look::dust(PALE, 1.6).spread(1.3, 1.3, 1.3).count(28), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 6.5, 22, Look::dust(GOLD, 1.4)));
            sound::play(host, level, "entity.piglin.ambient", core, 5.0, 0.55, Tier::Show);
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 1.4, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(core) = self.core.take() {
            core.remove(host);
        }
        for b in self.blocks.drain(..) {
            b.remove(host);
        }
    }
}
