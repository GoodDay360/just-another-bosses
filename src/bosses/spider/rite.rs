//! The Silk Widow's rite: **The Web Spins**. Three anchor pillars drive up around the altar,
//! strings whip between them, a spider eye burns at the middle and the web snaps taut in a
//! burst of soul-green.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::P;
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::kit::RiteShow;
use crate::common::rng::Rng;

const SILK: u32 = 0xE8E4D8;
const SOUL: u32 = 0x7CE06A;

const TICKS: i32 = 100;
const OPEN: Score = &[
    hit(0, "entity.spider.ambient", 0.6, 4.5),
    roll(2, "block.cobweb.place", 0.6, 3.5, 4, 7, 0.05),
    hit(20, "entity.spider.step", 0.6, 4.0),
];
const TAUT: Score = &[
    roll(0, "block.cobweb.break", 0.6, 4.0, 4, 6, -0.04),
    hit(18, "entity.spider.hurt", 0.6, 5.0),
    hit(30, "entity.spider.death", 0.6, 4.5),
];

pub struct WebSpins {
    at: P,
    posts: Vec<Prop>,
    strings: Vec<Prop>,
    eye: Option<Prop>,
    sound: Option<Playing>,
}

impl WebSpins {
    pub fn new(at: P) -> Self {
        Self { at: [at[0], at[1] - 0.6, at[2]], posts: Vec::new(), strings: Vec::new(), eye: None, sound: None }
    }

    fn post_at(&self, i: usize) -> P {
        let a = i as f64 / 3.0 * std::f64::consts::TAU + 0.3;
        [self.at[0] + a.cos() * 3.2, self.at[1] + 1.3, self.at[2] + a.sin() * 3.2]
    }
}

impl RiteShow for WebSpins {
    fn length(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, dimension: &str, t: i32, _rng: &mut Rng) {
        let at = self.at;
        if t == 0 {
            self.sound = Some(Playing::new(OPEN));
            for i in 0..3 {
                let foot = [self.post_at(i)[0], at[1] - 1.6, self.post_at(i)[2]];
                if let Some(post) = Prop::spawn(
                    host, dimension, Body::Block("minecraft:cobweb"), foot, [0.0, 0.0],
                    Pose::block([0.5, 2.6, 0.5]), Style::glowing(SILK as i32).glide(8),
                ) {
                    post.glide(host, self.post_at(i), None);
                    self.posts.push(post);
                }
            }
        }
        if t == 18 {
            for i in 0..6 {
                let a = i as f64 / 6.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 4.0, at[1] + 2.4, at[2] + a.sin() * 4.0];
                if let Some(s) = Prop::spawn(
                    host, dimension, Body::Item("minecraft:string"), spot, [0.0, 0.0],
                    Pose::sized(0.8), Style::glowing(SILK as i32).glide(5),
                ) {
                    self.strings.push(s);
                }
            }
            if let Some(eye) = Prop::spawn(
                host, dimension, Body::Item("minecraft:spider_eye"),
                [at[0], at[1] + 2.2, at[2]], [0.0, 0.0],
                Pose::sized(1.1), Style::glowing(SOUL as i32).glide(6),
            ) {
                self.eye = Some(eye);
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 2.2, at[2]], radius: 4.8, height: 4.0, ticks: 64, arms: 6, inward: true, look: Look::of(Pt::ItemSlime), t: 0 },
            );
        }
        if t >= 20 && t % 2 == 0 && t < 84 {
            let k = ((t - 20) as f64 / 64.0).clamp(0.0, 1.0);
            for (i, s) in self.strings.iter().enumerate() {
                let a = i as f64 / 6.0 * std::f64::consts::TAU + t as f64 * 0.14;
                let r = 4.0 - k * 3.4;
                s.glide(host, [at[0] + a.cos() * r, at[1] + 2.2 + k * 0.6, at[2] + a.sin() * r], Some([t as f32 * 30.0 + i as f32 * 55.0, 0.0]));
            }
            if t % 8 == 0 {
                look::puff(host, level, &Look::of(Pt::ItemSlime).spread(0.6, 0.5, 0.6).speed(0.05).count(5), [at[0], at[1] + 2.2, at[2]], Tier::Ambient);
            }
            if t % 12 == 0
                && let Some(eye) = &mut self.eye
            {
                eye.pose(host, Pose::sized(1.1 + k as f32 * 0.4), 6, Tier::Show);
            }
        }
        if t == 84 {
            self.sound = Some(Playing::new(TAUT));
            let core = [at[0], at[1] + 2.4, at[2]];
            look::puff(host, level, &Look::dust(SILK, 1.7).spread(1.4, 1.2, 1.4).count(34), core, Tier::Show);
            look::puff(host, level, &Look::dust(SOUL, 1.5).spread(1.2, 1.2, 1.2).count(26), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 7.0, 22, Look::of(Pt::ItemSlime)));
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, at)
        {
            self.sound = None;
        }
    }

    fn finale(&mut self, host: &mut dyn ServerHost, level: LevelRef, _dimension: &str, _boss: Option<u32>, _rng: &mut Rng) {
        let at = [self.at[0], self.at[1] + 1.6, self.at[2]];
        look::puff(host, level, &Look::of(Pt::ItemSlime).spread(1.2, 1.2, 1.2).speed(0.1).count(26), at, Tier::Show);
        sound::play(host, level, "entity.spider.ambient", at, 5.0, 0.55, Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for post in self.posts.drain(..) {
            post.remove(host);
        }
        for s in self.strings.drain(..) {
            s.remove(host);
        }
        if let Some(eye) = self.eye.take() {
            eye.remove(host);
        }
    }
}

/// The Web Spins, as a `Kit::rite` constructor.
pub fn web_spins(at: P) -> Box<dyn RiteShow> {
    Box::new(WebSpins::new(at))
}
