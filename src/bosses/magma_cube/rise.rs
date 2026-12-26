//! The Molten Cube's second wind: its magma core pushes up out of the ground while basalt
//! crust plates orbit and crack, embers pour in, and the kept soul bursts hot red.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::P;
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::phases::Prelude;

const AMBER: u32 = 0xFFA020;
const HOT: u32 = 0xFF5A1A;
const PALE: u32 = 0xFFE8B0;

const TICKS: i32 = 70;
const OPEN: Score = &[
    hit(0, "entity.magma_cube.squish", 0.5, 4.5),
    roll(2, "block.lava.pop", 0.6, 4.0, 4, 7, 0.05),
    hit(30, "item.goat_horn.sound.2", 0.55, 4.5),
];
const BURST: Score = &[
    hit(0, "block.lava.extinguish", 0.6, 5.0),
    hit(0, "entity.magma_cube.squish", 0.5, 5.0),
    roll(2, "block.lava.pop", 0.6, 4.5, 4, 2, 0.08),
];

pub struct KeptSoul {
    at: [f64; 3],
    core: Option<Prop>,
    plates: Vec<Prop>,
    sound: Option<Playing>,
}

impl KeptSoul {
    pub fn new() -> Self {
        Self { at: [0.0; 3], core: None, plates: Vec::new(), sound: None }
    }

    fn plate_at(&self, i: usize, t: i32) -> P {
        let a = i as f64 / 3.0 * std::f64::consts::TAU + t as f64 * 0.11;
        let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
        let r = 3.4 - k * 2.0;
        [self.at[0] + a.cos() * r, self.at[1] + 1.6 + k * 1.0, self.at[2] + a.sin() * r]
    }
}

impl Prelude for KeptSoul {
    fn ticks(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, dimension: &str, level: LevelRef, at: [f64; 3], t: i32) {
        if t == 0 {
            self.at = [at[0], at[1] - 0.2, at[2]];
            self.sound = Some(Playing::new(OPEN));
            if let Some(core) = Prop::spawn(
                host, dimension, Body::Block("minecraft:magma_block"),
                [at[0], at[1] - 1.8, at[2]], [0.0, 0.0],
                Pose::block_centred([0.9; 3]), Style::glowing(HOT as i32).glide(12),
            ) {
                core.glide(host, [at[0], at[1] + 1.6, at[2]], None);
                self.core = Some(core);
            }
            for i in 0..3 {
                let a = i as f64 / 3.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 3.4, at[1] + 1.6, at[2] + a.sin() * 3.4];
                if let Some(plate) = Prop::spawn(
                    host, dimension, Body::Block("minecraft:basalt"), spot, [0.0, 0.0],
                    Pose::block_centred([0.35, 0.7, 0.35]), Style::glowing(AMBER as i32).glide(5),
                ) {
                    self.plates.push(plate);
                }
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 1.8, at[2]], radius: 5.0, height: 4.0, ticks: 62, arms: 5, inward: true, look: Look::of(Pt::Lava), t: 0 },
            );
        }
        if t >= 2 && t % 2 == 0 && t < 62 {
            let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
            for (i, plate) in self.plates.iter().enumerate() {
                plate.glide(host, self.plate_at(i, t), Some([t as f32 * 28.0 + i as f32 * 55.0, 0.0]));
            }
            if t % 8 == 0 {
                look::puff(host, level, &Look::of(Pt::Lava).spread(0.6, 0.5, 0.6).speed(0.05).count(5), [at[0], at[1] + 1.6, at[2]], Tier::Ambient);
                look::puff(host, level, &Look::dust(AMBER, 1.3).spread(0.6, 0.5, 0.6).speed(0.04).count(5), [at[0], at[1] + 1.6, at[2]], Tier::Ambient);
            }
            if t % 10 == 0
                && let Some(core) = &mut self.core
            {
                let grow = 0.9 + k as f32 * 0.4 + ((t / 10) % 2) as f32 * 0.08;
                core.pose(host, Pose::block_centred([grow; 3]), 6, Tier::Show);
            }
        }
        if t == 62 {
            self.sound = Some(Playing::new(BURST));
            let core = [at[0], at[1] + 1.8, at[2]];
            look::puff(host, level, &Look::of(Pt::Lava).spread(1.4, 1.2, 1.4).speed(0.15).count(34), core, Tier::Show);
            look::puff(host, level, &Look::dust(PALE, 1.6).spread(1.3, 1.2, 1.3).count(28), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 6.5, 22, Look::of(Pt::Flame)));
            sound::play(host, level, "entity.magma_cube.squish", core, 5.0, 0.5, Tier::Show);
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 1.6, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(core) = self.core.take() {
            core.remove(host);
        }
        for plate in self.plates.drain(..) {
            plate.remove(host);
        }
    }
}
