//! The Rift Seer's second wind (**The Unblinking Eye**): a great eye opens over the mark while
//! obsidian shards and violet sparks wheel into it, then it flashes flare-pink.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::phases::Prelude;

const VIOLET: u32 = 0x9A5CFF;
const PINK: u32 = 0xFF9CC8;

const TICKS: i32 = 70;
const OPEN: Score = &[
    hit(0, "entity.enderman.stare", 0.5, 4.5),
    roll(2, "entity.enderman.teleport", 0.5, 4.0, 4, 7, 0.05),
    hit(30, "entity.enderman.scream", 0.5, 5.0),
];
const BURST: Score = &[
    hit(0, "entity.enderman.scream", 0.5, 5.0),
    hit(0, "entity.enderman.teleport", 0.5, 5.0),
    roll(2, "block.amethyst_block.chime", 0.6, 4.5, 4, 2, 0.08),
];

pub struct UnblinkingEye {
    at: [f64; 3],
    eye: Option<Prop>,
    shards: Vec<Prop>,
    sound: Option<Playing>,
}

impl UnblinkingEye {
    pub fn new() -> Self {
        Self { at: [0.0; 3], eye: None, shards: Vec::new(), sound: None }
    }

    fn shard_at(&self, i: usize, t: i32) -> [f64; 3] {
        let a = i as f64 / 4.0 * std::f64::consts::TAU - t as f64 * 0.12;
        let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
        let r = 4.0 - k * 2.8;
        [self.at[0] + a.cos() * r, self.at[1] + 2.6 + (i % 2) as f64 * 0.6, self.at[2] + a.sin() * r]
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
                Pose::sized(2.0), Style::glowing(VIOLET as i32).glide(14),
            ) {
                eye.glide(host, [at[0], at[1] + 2.8, at[2]], None);
                self.eye = Some(eye);
            }
            for i in 0..4 {
                let a = i as f64 / 4.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 4.0, at[1] + 2.6, at[2] + a.sin() * 4.0];
                if let Some(shard) = Prop::spawn(
                    host, dimension, Body::Block("minecraft:obsidian"), spot, [0.0, 0.0],
                    Pose::block_centred([0.28; 3]), Style::glowing(VIOLET as i32).glide(5),
                ) {
                    self.shards.push(shard);
                }
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 2.6, at[2]], radius: 5.0, height: 4.5, ticks: 62, arms: 5, inward: true, look: Look::tinted(Pt::Portal, VIOLET), t: 0 },
            );
        }
        if t >= 2 && t % 2 == 0 && t < 62 {
            let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
            for (i, shard) in self.shards.iter().enumerate() {
                shard.glide(host, self.shard_at(i, t), Some([t as f32 * 30.0 + i as f32 * 55.0, 0.0]));
            }
            if t % 8 == 0 {
                look::puff(host, level, &Look::tinted(Pt::ReversePortal, VIOLET).spread(0.5, 0.5, 0.5).speed(0.04).count(4), [at[0], at[1] + 2.8, at[2]], Tier::Ambient);
            }
            if t % 10 == 0
                && let Some(eye) = &mut self.eye
            {
                eye.pose(host, Pose::sized(2.0 + k as f32 * 0.5), 6, Tier::Show);
            }
        }
        if t == 62 {
            self.sound = Some(Playing::new(BURST));
            let core = [at[0], at[1] + 2.8, at[2]];
            look::puff(host, level, &Look::tinted(Pt::Flash, PINK).spread(0.3, 0.3, 0.3).count(4), core, Tier::Show);
            look::puff(host, level, &Look::dust(PINK, 1.7).spread(1.4, 1.5, 1.4).count(34), core, Tier::Show);
            look::puff(host, level, &Look::tinted(Pt::Portal, VIOLET).spread(1.2, 1.3, 1.2).speed(0.12).count(26), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 6.5, 22, Look::dust(PINK, 1.4)));
            sound::play(host, level, "entity.enderman.scream", core, 5.0, 0.85, Tier::Show);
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
        for shard in self.shards.drain(..) {
            shard.remove(host);
        }
    }
}
