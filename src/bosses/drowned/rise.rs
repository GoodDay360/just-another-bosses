//! The Drowned Captain's second wind (**Admiral of the Sunken Fleet**): a whirlpool opens
//! around the mark and his trident rises out of it beside the heart of the sea, then the brine
//! bursts brass.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape;
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::phases::Prelude;

const BRINE: u32 = 0x3FA890;
const BRASS: u32 = 0xE0B040;

const TICKS: i32 = 70;
const OPEN: Score = &[
    hit(0, "entity.drowned.ambient_water", 0.55, 4.5),
    roll(2, "block.water.ambient", 0.5, 3.5, 4, 8, 0.05),
    hit(30, "item.trident.thunder", 0.5, 4.5),
];
const BURST: Score = &[
    hit(0, "item.trident.thunder", 0.5, 5.0),
    hit(0, "entity.drowned.ambient", 0.5, 5.0),
    roll(2, "entity.drowned.hurt_water", 0.55, 4.5, 4, 2, 0.07),
];

pub struct SunkenAdmiral {
    at: [f64; 3],
    trident: Option<Prop>,
    heart: Option<Prop>,
    sound: Option<Playing>,
}

impl SunkenAdmiral {
    pub fn new() -> Self {
        Self { at: [0.0; 3], trident: None, heart: None, sound: None }
    }
}

impl Prelude for SunkenAdmiral {
    fn ticks(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, dimension: &str, level: LevelRef, at: [f64; 3], t: i32) {
        if t == 0 {
            self.at = [at[0], at[1] - 0.2, at[2]];
            self.sound = Some(Playing::new(OPEN));
            let pose = Pose::sized(2.0).turned(shape::quat([0.0, 0.0, 1.0], std::f32::consts::PI));
            if let Some(trident) = Prop::spawn(
                host, dimension, Body::Item("minecraft:trident"),
                [at[0], at[1] - 1.6, at[2]], [0.0, 0.0],
                pose, Style::glowing(BRASS as i32).glide(12),
            ) {
                trident.glide(host, [at[0], at[1] + 2.0, at[2]], None);
                self.trident = Some(trident);
            }
            if let Some(heart) = Prop::spawn(
                host, dimension, Body::Item("minecraft:heart_of_the_sea"),
                [at[0] + 1.6, at[1] + 1.0, at[2]], [0.0, 0.0],
                Pose::sized(0.9), Style::glowing(BRINE as i32).glide(6),
            ) {
                self.heart = Some(heart);
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 1.2, at[2]], radius: 5.4, height: 4.2, ticks: 62, arms: 6, inward: true, look: Look::tinted(Pt::Bubble, BRINE), t: 0 },
            );
        }
        if t >= 2 && t % 2 == 0 && t < 62 {
            let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
            if let Some(heart) = &self.heart {
                let a = t as f64 * 0.15;
                heart.glide(host, [at[0] + a.cos() * (1.6 - k * 0.6), at[1] + 1.0 + k * 1.0, at[2] + a.sin() * (1.6 - k * 0.6)], None);
            }
            if t % 8 == 0 {
                look::puff(host, level, &Look::tinted(Pt::Splash, BRINE).spread(0.8, 0.6, 0.8).speed(0.06).count(5), [at[0], at[1] + 1.4, at[2]], Tier::Ambient);
            }
            if t % 10 == 0
                && let Some(trident) = &mut self.trident
            {
                trident.pose(host, Pose::sized(2.0 + k as f32 * 0.4).turned(shape::quat([0.0, 0.0, 1.0], std::f32::consts::PI)), 6, Tier::Show);
            }
        }
        if t == 62 {
            self.sound = Some(Playing::new(BURST));
            let core = [at[0], at[1] + 2.0, at[2]];
            look::puff(host, level, &Look::tinted(Pt::Splash, BRINE).spread(1.5, 1.4, 1.5).speed(0.15).count(36), core, Tier::Show);
            look::puff(host, level, &Look::dust(BRASS, 1.6).spread(1.3, 1.3, 1.3).count(28), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 6.5, 22, Look::tinted(Pt::Splash, BRINE)));
            sound::play(host, level, "entity.drowned.ambient", core, 5.0, 0.6, Tier::Show);
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 1.4, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(trident) = self.trident.take() {
            trident.remove(host);
        }
        if let Some(heart) = self.heart.take() {
            heart.remove(host);
        }
    }
}
