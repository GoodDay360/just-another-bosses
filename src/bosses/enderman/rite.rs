//! The Rift Seer's rite: **The Seer Looks**. Obsidian pillars rise at the altar's corners, its
//! eyes float up in a ring and turn inward on a violet spiral until the stare flashes open.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::P;
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::kit::RiteShow;
use crate::common::rng::Rng;

const VIOLET: u32 = 0x9A5CFF;
const PINK: u32 = 0xFF9CC8;

const TICKS: i32 = 100;
const OPEN: Score = &[
    hit(0, "entity.enderman.ambient", 0.55, 4.5),
    roll(2, "block.obsidian.place", 0.55, 3.5, 4, 8, 0.05),
    hit(20, "entity.enderman.stare", 0.5, 4.0),
];
const LOOK: Score = &[
    roll(0, "entity.enderman.teleport", 0.5, 4.0, 3, 10, 0.05),
    hit(14, "entity.enderman.scream", 0.5, 5.0),
];

pub struct SeerLooks {
    at: P,
    posts: Vec<Prop>,
    eyes: Vec<Prop>,
    sound: Option<Playing>,
}

impl SeerLooks {
    pub fn new(at: P) -> Self {
        Self { at: [at[0], at[1] - 0.6, at[2]], posts: Vec::new(), eyes: Vec::new(), sound: None }
    }

    fn eye_at(&self, i: usize, t: i32) -> P {
        let a = i as f64 / 6.0 * std::f64::consts::TAU + t as f64 * 0.11;
        let k = ((t - 18) as f64 / 62.0).clamp(0.0, 1.0);
        let r = 4.2 - k * 3.4;
        [self.at[0] + a.cos() * r, self.at[1] + 2.6 - k * 0.4, self.at[2] + a.sin() * r]
    }
}

impl RiteShow for SeerLooks {
    fn length(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, dimension: &str, t: i32, _rng: &mut Rng) {
        let at = self.at;
        if t == 0 {
            self.sound = Some(Playing::new(OPEN));
            for i in 0..4 {
                let a = i as f64 / 4.0 * std::f64::consts::TAU + 0.4;
                let foot = [at[0] + a.cos() * 3.1, at[1] - 1.8, at[2] + a.sin() * 3.1];
                if let Some(post) = Prop::spawn(
                    host, dimension, Body::Block("minecraft:obsidian"), foot, [0.0, 0.0],
                    Pose::block([0.6, 2.8, 0.6]), Style::glowing(VIOLET as i32).glide(10),
                ) {
                    post.glide(host, [foot[0], at[1] + 1.4, foot[2]], None);
                    self.posts.push(post);
                }
            }
        }
        if t == 18 {
            for i in 0..6 {
                let a = i as f64 / 6.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 4.2, at[1] + 2.6, at[2] + a.sin() * 4.2];
                if let Some(eye) = Prop::spawn(
                    host, dimension, Body::Item("minecraft:ender_eye"), spot, [0.0, 0.0],
                    Pose::sized(0.75), Style::glowing(VIOLET as i32).glide(5),
                ) {
                    self.eyes.push(eye);
                }
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 2.4, at[2]], radius: 5.0, height: 4.5, ticks: 64, arms: 5, inward: true, look: Look::tinted(Pt::Portal, VIOLET), t: 0 },
            );
        }
        if t >= 20 && t % 2 == 0 && t < 82 {
            for (i, eye) in self.eyes.iter().enumerate() {
                eye.glide(host, self.eye_at(i, t), Some([t as f32 * 26.0 + i as f32 * 52.0, 0.0]));
            }
            if t % 8 == 0 {
                look::puff(host, level, &Look::tinted(Pt::ReversePortal, VIOLET).spread(0.6, 0.5, 0.6).speed(0.05).count(5), [at[0], at[1] + 2.4, at[2]], Tier::Ambient);
            }
        }
        if t == 80 {
            self.sound = Some(Playing::new(LOOK));
            let core = [at[0], at[1] + 2.4, at[2]];
            look::puff(host, level, &Look::tinted(Pt::Flash, PINK).spread(0.3, 0.3, 0.3).count(3), core, Tier::Show);
            look::puff(host, level, &Look::dust(PINK, 1.7).spread(1.3, 1.3, 1.3).count(30), core, Tier::Show);
            look::puff(host, level, &Look::tinted(Pt::Portal, VIOLET).spread(1.2, 1.2, 1.2).speed(0.12).count(26), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 7.0, 22, Look::dust(VIOLET, 1.4)));
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, at)
        {
            self.sound = None;
        }
    }

    fn finale(&mut self, host: &mut dyn ServerHost, level: LevelRef, _dimension: &str, _boss: Option<u32>, _rng: &mut Rng) {
        let at = [self.at[0], self.at[1] + 2.2, self.at[2]];
        look::puff(host, level, &Look::dust(VIOLET, 1.6).spread(1.0, 1.2, 1.0).speed(0.1).count(24), at, Tier::Show);
        sound::play(host, level, "entity.enderman.ambient", at, 5.0, 0.85, Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for post in self.posts.drain(..) {
            post.remove(host);
        }
        for eye in self.eyes.drain(..) {
            eye.remove(host);
        }
    }
}

/// The Seer Looks, as a `Kit::rite` constructor.
pub fn seer_looks(at: P) -> Box<dyn RiteShow> {
    Box::new(SeerLooks::new(at))
}
