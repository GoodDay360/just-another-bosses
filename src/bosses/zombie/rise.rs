//! The Hollow Lord's second wind (**The Lord of Echoes**): three crying-obsidian shards orbit
//! a dark sun gathering over the mark, ghostly teal echoes ring outward and it all falls in.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::phases::Prelude;

const GRAVE: u32 = 0x9A6BFF;
const SOUL: u32 = 0xBFE8FF;
const DARK: u32 = 0x2A2040;

const TICKS: i32 = 70;
const OPEN: Score = &[
    hit(0, "entity.zombie.ambient", 0.5, 4.5),
    roll(2, "block.crying_obsidian.place", 0.55, 3.5, 4, 8, 0.05),
    hit(30, "entity.wither.spawn", 0.5, 3.5),
];
const BURST: Score = &[
    hit(0, "entity.zombie_villager.death", 0.55, 5.0),
    hit(0, "entity.wither.break_block", 0.5, 5.0),
    roll(2, "entity.wither.spawn", 0.5, 4.0, 4, 2, 0.07),
];

pub struct LordOfEchoes {
    at: [f64; 3],
    sun: Option<Prop>,
    shards: Vec<Prop>,
    sound: Option<Playing>,
}

impl LordOfEchoes {
    pub fn new() -> Self {
        Self { at: [0.0; 3], sun: None, shards: Vec::new(), sound: None }
    }
    fn shard_at(&self, i: usize, t: i32) -> P {
        let a = i as f64 / 3.0 * std::f64::consts::TAU + t as f64 * 0.1;
        let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
        let r = 4.2 - k * 2.8;
        [self.at[0] + a.cos() * r, self.at[1] + 2.2 + k * 1.0, self.at[2] + a.sin() * r]
    }
}

impl Prelude for LordOfEchoes {
    fn ticks(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, dimension: &str, level: LevelRef, at: [f64; 3], t: i32) {
        if t == 0 {
            self.at = [at[0], at[1] - 0.2, at[2]];
            self.sound = Some(Playing::new(OPEN));
            if let Some(sun) = Prop::spawn(
                host, dimension, Body::Block("minecraft:crying_obsidian"),
                [at[0], at[1] + 7.0, at[2]], [0.0, 0.0],
                Pose::block_centred([0.95; 3]), Style::glowing(GRAVE as i32).glide(16),
            ) {
                sun.glide(host, [at[0], at[1] + 2.2, at[2]], None);
                self.sun = Some(sun);
            }
            for i in 0..3 {
                let a = i as f64 / 3.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 4.2, at[1] + 2.2, at[2] + a.sin() * 4.2];
                if let Some(shard) = Prop::spawn(
                    host, dimension, Body::Block("minecraft:crying_obsidian"), spot, [0.0, 0.0],
                    Pose::block_centred([0.3; 3]), Style::glowing(SOUL as i32).glide(5),
                ) {
                    self.shards.push(shard);
                }
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 2.2, at[2]], radius: 5.0, height: 4.5, ticks: 62, arms: 6, inward: true, look: Look::tinted(Pt::Soul, SOUL), t: 0 },
            );
        }
        if t >= 2 && t % 2 == 0 && t < 62 {
            let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
            for (i, shard) in self.shards.iter().enumerate() {
                shard.glide(host, self.shard_at(i, t), Some([t as f32 * 24.0 + i as f32 * 60.0, 0.0]));
            }
            if t % 10 == 0 {
                for r in [1.6, 2.8] {
                    let ring = shape::ring([at[0], at[1] + 0.15, at[2]], r + k * 0.8, 22, t as f64 * 0.2);
                    look::draw(host, level, &Look::dust(SOUL, 1.2), &ring, Tier::Ambient);
                }
                look::puff(host, level, &Look::dust(GRAVE, 1.4).spread(0.6, 0.5, 0.6).speed(0.05).count(5), [at[0], at[1] + 2.2, at[2]], Tier::Ambient);
            }
            if t % 12 == 0
                && let Some(sun) = &mut self.sun
            {
                let grow = 0.95 + k as f32 * 0.3;
                sun.pose(host, Pose::block_centred([grow; 3]).turned(shape::quat([0.0, 1.0, 0.0], t as f32 * 0.08)), 6, Tier::Show);
            }
        }
        if t == 62 {
            self.sound = Some(Playing::new(BURST));
            let core = [at[0], at[1] + 2.2, at[2]];
            look::puff(host, level, &Look::tinted(Pt::Soul, SOUL).spread(1.5, 1.4, 1.5).speed(0.15).count(36), core, Tier::Show);
            look::puff(host, level, &Look::dust(GRAVE, 1.7).spread(1.4, 1.3, 1.4).count(32), core, Tier::Show);
            look::puff(host, level, &Look::dust(DARK, 1.5).spread(1.4, 1.3, 1.4).count(26), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 7.5, 22, Look::tinted(Pt::Soul, SOUL)));
            sound::play(host, level, "entity.zombie.ambient", core, 5.0, 0.5, Tier::Show);
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 2.0, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(sun) = self.sun.take() {
            sun.remove(host);
        }
        for shard in self.shards.drain(..) {
            shard.remove(host);
        }
    }
}
