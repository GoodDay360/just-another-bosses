//! The Wrathful Dead's second wind (**The Unquenched Wrath**): twelve ember segments burn into
//! a ring around the mark while golden blades fall in and the ring fires red.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::phases::Prelude;

const WRATH: u32 = 0xD83A2A;
const PALE: u32 = 0xFFD8B0;

const TICKS: i32 = 70;
const OPEN: Score = &[
    hit(0, "entity.zombified_piglin.ambient", 0.55, 4.5),
    roll(2, "entity.blaze.shoot", 0.55, 3.5, 4, 7, 0.05),
    hit(30, "entity.zombified_piglin.angry", 0.5, 5.0),
];
const BURST: Score = &[
    hit(0, "entity.zombified_piglin.angry", 0.5, 5.0),
    hit(0, "entity.zombified_piglin.hurt", 0.55, 5.0),
    roll(2, "entity.blaze.shoot", 0.55, 4.5, 4, 2, 0.08),
];

pub struct UnquenchedWrath {
    at: [f64; 3],
    blades: Vec<Prop>,
    sound: Option<Playing>,
}

impl UnquenchedWrath {
    pub fn new() -> Self {
        Self { at: [0.0; 3], blades: Vec::new(), sound: None }
    }
    fn blade_at(&self, i: usize, t: i32) -> P {
        let a = i as f64 / 4.0 * std::f64::consts::TAU + t as f64 * 0.12;
        let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
        let r = 3.8 - k * 2.8;
        [self.at[0] + a.cos() * r, self.at[1] + 3.8 - k * 1.6, self.at[2] + a.sin() * r]
    }
}

impl Prelude for UnquenchedWrath {
    fn ticks(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, dimension: &str, level: LevelRef, at: [f64; 3], t: i32) {
        if t == 0 {
            self.at = [at[0], at[1] - 0.2, at[2]];
            self.sound = Some(Playing::new(OPEN));
            for i in 0..4 {
                let a = i as f64 / 4.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 3.8, at[1] + 3.8, at[2] + a.sin() * 3.8];
                let pose = Pose::sized(1.5).turned(shape::quat([0.0, 0.0, 0.6], std::f32::consts::PI));
                if let Some(b) = Prop::spawn(
                    host, dimension, Body::Item("minecraft:golden_sword"), spot, [0.0, 0.0],
                    pose, Style::glowing(WRATH as i32).glide(5),
                ) {
                    self.blades.push(b);
                }
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 1.8, at[2]], radius: 5.0, height: 4.0, ticks: 62, arms: 5, inward: true, look: Look::of(Pt::Flame), t: 0 },
            );
        }
        if t >= 2 && t % 2 == 0 && t < 62 {
            let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
            for (i, b) in self.blades.iter().enumerate() {
                b.glide(host, self.blade_at(i, t), Some([t as f32 * 30.0 + i as f32 * 55.0, 0.0]));
            }
            // Twelve ember segments trace the wrath ring.
            for s in 0..12 {
                if s as i32 % 2 == (t / 2) % 2 {
                    let a = s as f64 / 12.0 * std::f64::consts::TAU + t as f64 * 0.04;
                    let r = 3.2 - k * 1.4;
                    look::puff(host, level, &Look::of(Pt::Flame).spread(0.05, 0.05, 0.05).count(1), [at[0] + a.cos() * r, at[1] + 0.3, at[2] + a.sin() * r], Tier::Ambient);
                }
            }
        }
        if t == 62 {
            self.sound = Some(Playing::new(BURST));
            let core = [at[0], at[1] + 1.8, at[2]];
            look::puff(host, level, &Look::of(Pt::Flame).spread(1.4, 1.3, 1.4).speed(0.15).count(34), core, Tier::Show);
            look::puff(host, level, &Look::dust(WRATH, 1.7).spread(1.4, 1.3, 1.4).count(30), core, Tier::Show);
            look::puff(host, level, &Look::dust(PALE, 1.4).spread(1.2, 1.2, 1.2).count(22), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 6.5, 22, Look::of(Pt::Flame)));
            sound::play(host, level, "entity.zombified_piglin.ambient", core, 5.0, 0.6, Tier::Show);
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 1.4, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for b in self.blades.drain(..) {
            b.remove(host);
        }
    }
}
