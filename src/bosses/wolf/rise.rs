//! The Grey Alpha's second wind (**The Unending Hunt**): three wolf-shadows ride a ring of
//! moonlight around the mark, grow bolder and lunge in together in a burst of ember.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::phases::Prelude;

const MOON: u32 = 0xCFE0FF;
const EMBER: u32 = 0xFF8A3A;

const TICKS: i32 = 70;
const OPEN: Score = &[
    hit(0, "entity.wolf.growl", 0.55, 4.5),
    roll(2, "entity.wolf.step", 0.6, 3.5, 6, 6, 0.05),
    hit(30, "entity.wolf.howl", 0.55, 5.0),
];
const BURST: Score = &[
    hit(0, "entity.wolf.ambient", 0.6, 5.0),
    hit(0, "entity.wolf.hurt", 0.6, 5.0),
    roll(2, "entity.wolf.ambient", 0.6, 4.5, 4, 2, 0.08),
];

pub struct UnendingHunt {
    at: [f64; 3],
    shadows: Vec<Prop>,
    sound: Option<Playing>,
}

impl UnendingHunt {
    pub fn new() -> Self {
        Self { at: [0.0; 3], shadows: Vec::new(), sound: None }
    }

    fn shadow_at(&self, i: usize, t: i32) -> [f64; 3] {
        let a = i as f64 / 3.0 * std::f64::consts::TAU + t as f64 * 0.14;
        let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
        let r = 4.6 - k * 3.4;
        [self.at[0] + a.cos() * r, self.at[1] + 0.4, self.at[2] + a.sin() * r]
    }
}

impl Prelude for UnendingHunt {
    fn ticks(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, dimension: &str, level: LevelRef, at: [f64; 3], t: i32) {
        if t == 0 {
            self.at = [at[0], at[1] - 0.2, at[2]];
            self.sound = Some(Playing::new(OPEN));
            for i in 0..3 {
                let a = i as f64 / 3.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 4.6, at[1] + 0.4, at[2] + a.sin() * 4.6];
                if let Some(shadow) = Prop::spawn(
                    host, dimension, Body::Block("minecraft:black_wool"), spot, [0.0, 0.0],
                    Pose::block_centred([0.5, 0.7, 1.1]), Style::glowing(MOON as i32).glide(5),
                ) {
                    self.shadows.push(shadow);
                }
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 1.0, at[2]], radius: 5.0, height: 3.5, ticks: 62, arms: 5, inward: true, look: Look::dust(MOON, 1.3), t: 0 },
            );
        }
        if t >= 2 && t % 2 == 0 && t < 62 {
            let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
            for (i, shadow) in self.shadows.iter().enumerate() {
                let p = self.shadow_at(i, t);
                let a = i as f64 / 3.0 * std::f64::consts::TAU + t as f64 * 0.14;
                shadow.glide(host, p, Some([a.to_degrees() as f32 + 90.0, 0.0]));
            }
            if t % 10 == 0 {
                stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 2.0 + k as f64 * 2.5, 16, Look::dust(MOON, 1.2)));
            }
            if t % 8 == 0 {
                look::puff(host, level, &Look::of(Pt::Smoke).spread(0.6, 0.2, 0.6).speed(0.05).count(4), [at[0], at[1] + 0.3, at[2]], Tier::Ambient);
            }
        }
        if t == 62 {
            self.sound = Some(Playing::new(BURST));
            let core = [at[0], at[1] + 1.0, at[2]];
            look::puff(host, level, &Look::dust(MOON, 1.6).spread(1.4, 1.2, 1.4).speed(0.14).count(34), core, Tier::Show);
            look::puff(host, level, &Look::dust(EMBER, 1.6).spread(1.4, 1.2, 1.4).count(30), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 6.5, 22, Look::dust(EMBER, 1.4)));
            sound::play(host, level, "entity.wolf.howl", core, 5.0, 0.6, Tier::Show);
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 1.0, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for shadow in self.shadows.drain(..) {
            shadow.remove(host);
        }
    }
}
