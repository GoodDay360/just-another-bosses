//! The Cinder Blaze's second wind: a magma core drops into a spinning cage of blaze rods,
//! flares white-hot, and bursts in a ring of embers.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::phases::Prelude;

const EMBER: u32 = 0xFF6A1A;
const WHITE_HOT: u32 = 0xFFF2B0;

const TICKS: i32 = 70;
const OPEN: Score = &[
    hit(0, "entity.blaze.ambient", 0.5, 4.5),
    roll(2, "block.fire.ambient", 0.5, 3.5, 4, 8, 0.05),
    hit(30, "item.firecharge.use", 0.5, 4.0),
];
const BURST: Score = &[
    hit(0, "entity.generic.explode", 0.5, 5.0),
    hit(0, "entity.blaze.shoot", 0.5, 5.0),
    roll(3, "block.fire.extinguish", 0.5, 4.0, 3, 3, 0.08),
];

pub struct Unquenched {
    at: [f64; 3],
    core: Option<Prop>,
    rods: Vec<Prop>,
    sound: Option<Playing>,
}

impl Unquenched {
    pub fn new() -> Self {
        Self { at: [0.0; 3], core: None, rods: Vec::new(), sound: None }
    }
}

impl Prelude for Unquenched {
    fn ticks(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, dimension: &str, level: LevelRef, at: [f64; 3], t: i32) {
        if t == 0 {
            self.at = [at[0], at[1] - 0.2, at[2]];
            self.sound = Some(Playing::new(OPEN));
            if let Some(core) = Prop::spawn(
                host, dimension, Body::Block("minecraft:magma_block"),
                [at[0], at[1] + 7.0, at[2]], [0.0, 0.0],
                Pose::block_centred([0.9, 0.9, 0.9]),
                Style::glowing(EMBER as i32).glide(14),
            ) {
                core.glide(host, [at[0], at[1] + 2.0, at[2]], None);
                self.core = Some(core);
            }
            for i in 0..3 {
                let a = i as f64 / 3.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 4.2, at[1] + 2.0, at[2] + a.sin() * 4.2];
                let pose = Pose::sized(1.5).turned(shape_quat());
                if let Some(rod) = Prop::spawn(
                    host, dimension, Body::Item("minecraft:blaze_rod"), spot, [0.0, 0.0],
                    pose, Style::glowing(EMBER as i32).glide(5),
                ) {
                    self.rods.push(rod);
                }
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 1.8, at[2]], radius: 5.0, height: 4.5, ticks: 62, arms: 5, inward: true, look: Look::of(Pt::Flame), t: 0 },
            );
        }
        if t >= 2 && t % 2 == 0 && t < 62 {
            let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
            let n = self.rods.len().max(1);
            for (i, rod) in self.rods.iter().enumerate() {
                let a = i as f64 / n as f64 * std::f64::consts::TAU + k * 3.2;
                let r = 4.2 - k * 2.7;
                rod.glide(host, [at[0] + a.cos() * r, at[1] + 2.0 + (k * 0.6).sin(), at[2] + a.sin() * r], Some([t as f32 * 35.0 + i as f32 * 60.0, 0.0]));
            }
            if t % 8 == 0 {
                look::puff(host, level, &Look::of(Pt::Flame).spread(0.7, 0.5, 0.7).speed(0.06).count(6), [at[0], at[1] + 2.0, at[2]], Tier::Ambient);
            }
            if t % 10 == 0
                && let Some(core) = &mut self.core
            {
                let grow = 0.9 + k as f32 * 0.4 + ((t / 10) % 2) as f32 * 0.1;
                core.pose(host, Pose::block_centred([grow; 3]), 6, Tier::Show);
                look::puff(host, level, &Look::dust(WHITE_HOT, 1.4).spread(0.5, 0.5, 0.5).count(4), [at[0], at[1] + 2.0, at[2]], Tier::Ambient);
            }
        }
        if t == 62 {
            self.sound = Some(Playing::new(BURST));
            let core_at = [at[0], at[1] + 2.0, at[2]];
            look::puff(host, level, &Look::of(Pt::Flame).spread(1.4, 1.3, 1.4).speed(0.16).count(36), core_at, Tier::Show);
            look::puff(host, level, &Look::dust(WHITE_HOT, 1.6).spread(1.2, 1.2, 1.2).count(26), core_at, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 7.0, 22, Look::of(Pt::Flame)));
            sound::play(host, level, "entity.blaze.shoot", core_at, 5.0, 0.6, Tier::Show);
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 1.8, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(core) = self.core.take() {
            core.remove(host);
        }
        for rod in self.rods.drain(..) {
            rod.remove(host);
        }
    }
}

/// Turned upright for a rod.
fn shape_quat() -> [f32; 4] {
    crate::common::cine::shape::quat([0.0, 0.0, 1.0], -std::f32::consts::FRAC_PI_4)
}
