//! The Night Phantom's second wind: membranes wheel in like wings around a spiral of dark
//! void-light, the mark darkens under it and a moon-white flash brings it down.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::phases::Prelude;

const DUSK: u32 = 0x7A5CFF;
const MOON: u32 = 0xF0F4FF;

const TICKS: i32 = 70;
const OPEN: Score = &[
    hit(0, "entity.phantom.ambient", 0.55, 4.5),
    roll(2, "entity.phantom.flap", 0.6, 3.5, 4, 7, 0.04),
    hit(30, "entity.phantom.swoop", 0.6, 4.5),
];
const BURST: Score = &[
    hit(0, "entity.phantom.bite", 0.55, 5.0),
    hit(0, "entity.phantom.swoop", 0.55, 5.0),
    roll(2, "entity.phantom.flap", 0.6, 4.5, 4, 2, 0.08),
];

pub struct SleeplessSky {
    at: [f64; 3],
    wings: Vec<Prop>,
    sound: Option<Playing>,
}

impl SleeplessSky {
    pub fn new() -> Self {
        Self { at: [0.0; 3], wings: Vec::new(), sound: None }
    }

    fn wing_at(&self, i: usize, t: i32) -> P {
        let a = i as f64 / 6.0 * std::f64::consts::TAU + t as f64 * 0.14;
        let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
        let r = 4.4 - k * 3.3;
        [self.at[0] + a.cos() * r, self.at[1] + 3.4 - k * 1.6 + (i % 2) as f64 * 0.5, self.at[2] + a.sin() * r]
    }
}

impl Prelude for SleeplessSky {
    fn ticks(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, dimension: &str, level: LevelRef, at: [f64; 3], t: i32) {
        if t == 0 {
            self.at = [at[0], at[1] - 0.2, at[2]];
            self.sound = Some(Playing::new(OPEN));
            for i in 0..6 {
                let a = i as f64 / 6.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 4.4, at[1] + 3.4, at[2] + a.sin() * 4.4];
                if let Some(wing) = Prop::spawn(
                    host, dimension, Body::Item("minecraft:phantom_membrane"), spot, [0.0, 0.0],
                    Pose::sized(0.85), Style::glowing(DUSK as i32).glide(5),
                ) {
                    self.wings.push(wing);
                }
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 2.2, at[2]], radius: 5.0, height: 4.5, ticks: 62, arms: 6, inward: true, look: Look::tinted(Pt::Portal, DUSK), t: 0 },
            );
            let shadow = shape::ring([at[0], at[1] + 0.15, at[2]], 3.6, 24, 0.0);
            look::draw(host, level, &Look::dust(MOON, 1.3), &shadow, Tier::Show);
        }
        if t >= 2 && t % 2 == 0 && t < 62 {
            for (i, wing) in self.wings.iter().enumerate() {
                wing.glide(host, self.wing_at(i, t), Some([t as f32 * 34.0 + i as f32 * 55.0, 0.0]));
            }
            if t % 8 == 0 {
                look::puff(host, level, &Look::tinted(Pt::Portal, DUSK).spread(0.7, 0.4, 0.7).speed(0.05).count(5), [at[0], at[1] + 2.2, at[2]], Tier::Ambient);
                look::puff(host, level, &Look::dust(MOON, 1.2).spread(0.5, 0.3, 0.5).speed(0.03).count(4), [at[0], at[1] + 3.0, at[2]], Tier::Ambient);
            }
        }
        if t == 62 {
            self.sound = Some(Playing::new(BURST));
            let core = [at[0], at[1] + 2.2, at[2]];
            look::puff(host, level, &Look::tinted(Pt::Flash, MOON).spread(0.3, 0.3, 0.3).count(3), core, Tier::Show);
            look::puff(host, level, &Look::tinted(Pt::Portal, DUSK).spread(1.2, 1.2, 1.2).speed(0.14).count(30), core, Tier::Show);
            look::puff(host, level, &Look::dust(MOON, 1.6).spread(1.3, 1.2, 1.3).count(28), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 6.5, 22, Look::dust(DUSK, 1.4)));
            sound::play(host, level, "entity.phantom.ambient", core, 5.0, 0.6, Tier::Show);
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 2.0, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for wing in self.wings.drain(..) {
            wing.remove(host);
        }
    }
}
