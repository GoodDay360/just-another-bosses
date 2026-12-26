//! The Fuse Creeper's second wind: its fuse re-lights over the mark — a flint and steel hangs
//! above a closing ring of TNT blocks, the hiss climbs, the ring closes and everything whites
//! out in one blast.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave};
use crate::common::phases::Prelude;

const GREEN: u32 = 0x5BD85B;
const FLASH: u32 = 0xFFFFFF;

const TICKS: i32 = 70;
const OPEN: Score = &[
    hit(0, "entity.creeper.primed", 0.7, 4.5),
    roll(2, "block.tnt.primed", 0.6, 3.5, 3, 12, 0.05),
    hit(40, "entity.creeper.primed", 0.5, 5.0),
];
const BURST: Score = &[
    hit(0, "entity.generic.explode", 0.45, 5.0),
    hit(0, "entity.creeper.primed", 0.6, 5.0),
    roll(2, "entity.generic.explode", 0.5, 4.0, 3, 3, 0.08),
];

pub struct FuseRelit {
    at: [f64; 3],
    tnt: Vec<Prop>,
    lighter: Option<Prop>,
    sound: Option<Playing>,
}

impl FuseRelit {
    pub fn new() -> Self {
        Self { at: [0.0; 3], tnt: Vec::new(), lighter: None, sound: None }
    }

    fn tnt_at(&self, i: usize, t: i32) -> P {
        let a = i as f64 / 6.0 * std::f64::consts::TAU + t as f64 * 0.03;
        let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
        let r = 4.4 - k * 3.6;
        [self.at[0] + a.cos() * r, self.at[1] + 0.5, self.at[2] + a.sin() * r]
    }
}

impl Prelude for FuseRelit {
    fn ticks(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, dimension: &str, level: LevelRef, at: [f64; 3], t: i32) {
        if t == 0 {
            self.at = [at[0], at[1] - 0.2, at[2]];
            self.sound = Some(Playing::new(OPEN));
            if let Some(lighter) = Prop::spawn(
                host, dimension, Body::Item("minecraft:flint_and_steel"),
                [at[0], at[1] + 5.5, at[2]], [0.0, 0.0],
                Pose::sized(1.6), Style::glowing(GREEN as i32).glide(12),
            ) {
                lighter.glide(host, [at[0], at[1] + 2.6, at[2]], None);
                self.lighter = Some(lighter);
            }
            for i in 0..6 {
                let a = i as f64 / 6.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 4.4, at[1] + 0.5, at[2] + a.sin() * 4.4];
                if let Some(block) = Prop::spawn(
                    host, dimension, Body::Block("minecraft:tnt"), spot, [0.0, 0.0],
                    Pose::block_centred([0.45, 0.45, 0.45]),
                    Style::glowing(GREEN as i32).glide(4),
                ) {
                    self.tnt.push(block);
                }
            }
        }
        if t >= 2 && t % 2 == 0 && t < 62 {
            let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
            for (i, block) in self.tnt.iter().enumerate() {
                block.glide(host, self.tnt_at(i, t), Some([t as f32 * 20.0 + i as f32 * 30.0, 0.0]));
            }
            if t % 4 == 0 {
                let ring = shape::ring([at[0], at[1] + 0.15, at[2]], (4.2 * (1.0 - k)).max(0.6), 24, 0.0);
                look::draw(host, level, &Look::fade(GREEN, FLASH, 1.3), &ring, Tier::Danger);
            }
            if t % 8 == 0 {
                look::puff(host, level, &Look::of(Pt::Smoke).spread(0.4, 0.4, 0.4).speed(0.04).count(3), [at[0], at[1] + 2.6, at[2]], Tier::Ambient);
                sound::play(host, level, "entity.creeper.primed", [at[0], at[1] + 1.2, at[2]], 3.5, 0.6 + k as f32 * 0.6, Tier::Show);
            }
            if t % 10 == 0
                && let Some(lighter) = &mut self.lighter
            {
                lighter.pose(host, Pose::sized(1.6 + ((t / 10) % 2) as f32 * 0.15), 5, Tier::Show);
            }
        }
        if t == 62 {
            self.sound = Some(Playing::new(BURST));
            let core = [at[0], at[1] + 1.2, at[2]];
            look::puff(host, level, &Look::tinted(Pt::Flash, FLASH).spread(0.3, 0.3, 0.3).count(3), core, Tier::Show);
            look::puff(host, level, &Look::of(Pt::ExplosionEmitter).spread(0.8, 0.6, 0.8).count(3), core, Tier::Show);
            look::puff(host, level, &Look::of(Pt::LargeSmoke).spread(1.6, 1.4, 1.6).speed(0.14).count(34), core, Tier::Show);
            look::puff(host, level, &Look::dust(GREEN, 1.5).spread(1.4, 1.2, 1.4).count(26), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 7.0, 20, Look::of(Pt::LargeSmoke)));
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 1.2, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for block in self.tnt.drain(..) {
            block.remove(host);
        }
        if let Some(lighter) = self.lighter.take() {
            lighter.remove(host);
        }
    }
}
