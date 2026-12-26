//! The Desert Parched's second wind: a dry sun of gold rises over the mark while its bow and
//! arrows wheel around it and the debt burns pale gold, then it all drops in one crimson burst.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::phases::Prelude;

const SUN: u32 = 0xF2C14E;
const CRIMSON: u32 = 0xC03A2A;

const TICKS: i32 = 70;
const OPEN: Score = &[
    hit(0, "entity.parched.ambient", 0.6, 4.5),
    roll(2, "block.sand.place", 0.6, 3.5, 4, 7, 0.05),
    hit(30, "entity.parched.hurt", 0.6, 4.0),
];
const BURST: Score = &[
    hit(0, "entity.parched.death", 0.55, 5.0),
    hit(0, "item.goat_horn.sound.3", 0.5, 5.0),
    roll(2, "entity.arrow.shoot", 0.6, 4.0, 4, 2, 0.08),
];

pub struct DryAnswer {
    at: [f64; 3],
    sun: Option<Prop>,
    arrows: Vec<Prop>,
    sound: Option<Playing>,
}

impl DryAnswer {
    pub fn new() -> Self {
        Self { at: [0.0; 3], sun: None, arrows: Vec::new(), sound: None }
    }

    fn arrow_at(&self, i: usize, t: i32) -> P {
        let a = i as f64 / 5.0 * std::f64::consts::TAU + t as f64 * 0.12;
        let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
        let r = 4.4 - k * 3.2;
        [self.at[0] + a.cos() * r, self.at[1] + 2.0 + k * 1.6, self.at[2] + a.sin() * r]
    }
}

impl Prelude for DryAnswer {
    fn ticks(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, dimension: &str, level: LevelRef, at: [f64; 3], t: i32) {
        if t == 0 {
            self.at = [at[0], at[1] - 0.2, at[2]];
            self.sound = Some(Playing::new(OPEN));
            if let Some(sun) = Prop::spawn(
                host, dimension, Body::Block("minecraft:gold_block"),
                [at[0], at[1] + 7.0, at[2]], [0.0, 0.0],
                Pose::block_centred([0.9; 3]),
                Style::glowing(SUN as i32).glide(14),
            ) {
                sun.glide(host, [at[0], at[1] + 2.6, at[2]], None);
                self.sun = Some(sun);
            }
            for i in 0..5 {
                let a = i as f64 / 5.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 4.4, at[1] + 2.0, at[2] + a.sin() * 4.4];
                let pose = Pose::sized(0.9).turned(shape::quat([1.0, 0.0, 0.0], 0.5));
                if let Some(arrow) = Prop::spawn(
                    host, dimension, Body::Item("minecraft:spectral_arrow"), spot, [0.0, 0.0],
                    pose, Style::glowing(SUN as i32).glide(5),
                ) {
                    self.arrows.push(arrow);
                }
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 2.4, at[2]], radius: 5.0, height: 4.5, ticks: 62, arms: 6, inward: true, look: Look::dust(SUN, 1.4), t: 0 },
            );
        }
        if t >= 2 && t % 2 == 0 && t < 62 {
            let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
            for (i, arrow) in self.arrows.iter().enumerate() {
                arrow.glide(host, self.arrow_at(i, t), Some([t as f32 * 30.0 + i as f32 * 60.0, 0.0]));
            }
            if t % 8 == 0 {
                let ring = shape::ring([at[0], at[1] + 0.15, at[2]], 3.8 - k * 1.4, 22, t as f64 * 0.2);
                look::draw(host, level, &Look::dust(CRIMSON, 1.3), &ring, Tier::Ambient);
                look::puff(host, level, &Look::block("minecraft:sand").spread(0.8, 0.3, 0.8).speed(0.06).count(5), [at[0], at[1] + 0.3, at[2]], Tier::Ambient);
            }
            if t % 10 == 0
                && let Some(sun) = &mut self.sun
            {
                let grow = 0.9 + k as f32 * 0.35 + ((t / 10) % 2) as f32 * 0.08;
                sun.pose(host, Pose::block_centred([grow; 3]).turned(shape::quat([0.0, 1.0, 0.0], t as f32 * 0.12)), 6, Tier::Show);
            }
        }
        if t == 62 {
            self.sound = Some(Playing::new(BURST));
            let core = [at[0], at[1] + 2.4, at[2]];
            look::puff(host, level, &Look::tinted(Pt::Flash, SUN).spread(0.4, 0.4, 0.4).count(3), core, Tier::Show);
            look::puff(host, level, &Look::dust(CRIMSON, 1.6).spread(1.4, 1.2, 1.4).count(32), core, Tier::Show);
            look::puff(host, level, &Look::dust(SUN, 1.5).spread(1.3, 1.2, 1.3).count(26), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 7.0, 22, Look::dust(CRIMSON, 1.4)));
            sound::play(host, level, "entity.parched.ambient", core, 5.0, 0.6, Tier::Show);
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 2.2, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(sun) = self.sun.take() {
            sun.remove(host);
        }
        for arrow in self.arrows.drain(..) {
            arrow.remove(host);
        }
    }
}
