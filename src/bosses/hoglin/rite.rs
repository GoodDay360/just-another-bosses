//! The Crimson Hoglin's rite: **The Herd Wakes**. Crimson stems drive up around the altar like
//! a pen, a shroomlight drops glowing above nether-wart blocks, a dust stampede circles and
//! the gate bursts open.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::P;
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::kit::RiteShow;
use crate::common::rng::Rng;

const BLOOD: u32 = 0xC04050;
const PALE: u32 = 0xFFD8D0;
const EMBER: u32 = 0xFF7A1A;

const TICKS: i32 = 100;
const OPEN: Score = &[
    hit(0, "entity.hoglin.ambient", 0.5, 4.5),
    roll(2, "block.nether_wart.place", 0.6, 3.5, 4, 7, 0.05),
    hit(20, "entity.hoglin.retreat", 0.5, 4.0),
];
const RUN: Score = &[
    roll(0, "entity.hoglin.step", 0.55, 4.0, 6, 4, 0.05),
    hit(18, "entity.hoglin.attack", 0.5, 5.0),
    hit(30, "item.goat_horn.sound.6", 0.5, 4.5),
];

pub struct HerdWakes {
    at: P,
    posts: Vec<Prop>,
    core: Option<Prop>,
    warts: Vec<Prop>,
    sound: Option<Playing>,
}

impl HerdWakes {
    pub fn new(at: P) -> Self {
        Self { at: [at[0], at[1] - 0.6, at[2]], posts: Vec::new(), core: None, warts: Vec::new(), sound: None }
    }
}

impl RiteShow for HerdWakes {
    fn length(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, dimension: &str, t: i32, _rng: &mut Rng) {
        let at = self.at;
        if t == 0 {
            self.sound = Some(Playing::new(OPEN));
            for i in 0..4 {
                let a = i as f64 / 4.0 * std::f64::consts::TAU + 0.4;
                let foot = [at[0] + a.cos() * 3.0, at[1] - 1.4, at[2] + a.sin() * 3.0];
                if let Some(post) = Prop::spawn(
                    host, dimension, Body::Block("minecraft:crimson_stem"), foot, [0.0, 0.0],
                    Pose::block([0.5, 2.6, 0.5]), Style::glowing(BLOOD as i32).glide(8),
                ) {
                    post.glide(host, [foot[0], at[1] + 1.3, foot[2]], None);
                    self.posts.push(post);
                }
            }
        }
        if t == 16 {
            if let Some(core) = Prop::spawn(
                host, dimension, Body::Block("minecraft:shroomlight"),
                [at[0], at[1] + 7.0, at[2]], [0.0, 0.0],
                Pose::block_centred([0.85; 3]), Style::glowing(EMBER as i32).glide(14),
            ) {
                core.glide(host, [at[0], at[1] + 2.4, at[2]], None);
                self.core = Some(core);
            }
            for i in 0..5 {
                let a = i as f64 / 5.0 * std::f64::consts::TAU;
                let foot = [at[0] + a.cos() * 2.2, at[1], at[2] + a.sin() * 2.2];
                if let Some(wart) = Prop::spawn(
                    host, dimension, Body::Block("minecraft:nether_wart_block"), foot, [0.0, 0.0],
                    Pose::block([0.7, 0.7, 0.7]), Style::plain().glide(5),
                ) {
                    wart.glide(host, [foot[0], at[1] + 0.4, foot[2]], None);
                    self.warts.push(wart);
                }
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 2.0, at[2]], radius: 5.0, height: 4.0, ticks: 66, arms: 5, inward: true, look: Look::dust(BLOOD, 1.4), t: 0 },
            );
        }
        if t >= 20 && t % 4 == 0 && t < 84 {
            let a = t as f64 * 0.14;
            look::puff(
                host, level,
                &Look::dust(BLOOD, 1.5).spread(0.8, 0.3, 0.8).speed(0.08).count(6),
                [at[0] + a.cos() * 3.4, at[1] + 0.4, at[2] + a.sin() * 3.4],
                Tier::Ambient,
            );
            look::puff(
                host, level,
                &Look::of(Pt::Flame).spread(0.4, 0.3, 0.4).speed(0.04).count(2),
                [at[0], at[1] + 2.4, at[2]],
                Tier::Ambient,
            );
            if t % 12 == 0
                && let Some(core) = &mut self.core
            {
                let grow = 0.85 + ((t - 20) as f32 / 64.0) * 0.4;
                core.pose(host, Pose::block_centred([grow; 3]), 6, Tier::Show);
            }
        }
        if t == 84 {
            self.sound = Some(Playing::new(RUN));
            let core = [at[0], at[1] + 2.4, at[2]];
            look::puff(host, level, &Look::dust(BLOOD, 1.7).spread(1.5, 1.2, 1.5).speed(0.16).count(34), core, Tier::Show);
            look::puff(host, level, &Look::dust(PALE, 1.5).spread(1.2, 1.2, 1.2).count(26), core, Tier::Show);
            look::puff(host, level, &Look::of(Pt::Flame).spread(1.0, 1.0, 1.0).speed(0.1).count(18), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 7.0, 22, Look::dust(BLOOD, 1.4)));
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, at)
        {
            self.sound = None;
        }
    }

    fn finale(&mut self, host: &mut dyn ServerHost, level: LevelRef, _dimension: &str, _boss: Option<u32>, _rng: &mut Rng) {
        let at = [self.at[0], self.at[1] + 1.6, self.at[2]];
        look::puff(host, level, &Look::dust(BLOOD, 1.6).spread(1.0, 1.2, 1.0).speed(0.1).count(24), at, Tier::Show);
        sound::play(host, level, "entity.hoglin.ambient", at, 5.0, 0.55, Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for post in self.posts.drain(..) {
            post.remove(host);
        }
        for wart in self.warts.drain(..) {
            wart.remove(host);
        }
        if let Some(core) = self.core.take() {
            core.remove(host);
        }
    }
}

/// The Herd Wakes, as a `Kit::rite` constructor.
pub fn herd_wakes(at: P) -> Box<dyn RiteShow> {
    Box::new(HerdWakes::new(at))
}
