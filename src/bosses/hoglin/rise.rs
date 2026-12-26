//! The Crimson Hoglin's second wind: shroomlight drops into a dust stampede between two
//! crimson-stem posts, and the herd bursts through.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape;
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::phases::Prelude;

const BLOOD: u32 = 0xC04050;
const PALE: u32 = 0xFFD8D0;
const EMBER: u32 = 0xFF7A1A;

const TICKS: i32 = 70;
const OPEN: Score = &[
    hit(0, "entity.hoglin.ambient", 0.5, 4.5),
    roll(0, "entity.hoglin.step", 0.55, 4.0, 6, 5, 0.05),
    hit(30, "item.goat_horn.sound.6", 0.5, 4.5),
];
const BURST: Score = &[
    hit(0, "entity.hoglin.attack", 0.5, 5.0),
    hit(0, "item.goat_horn.sound.6", 0.5, 5.0),
    roll(2, "entity.hoglin.step", 0.55, 4.5, 4, 2, 0.08),
];

pub struct BloodedHerd {
    at: [f64; 3],
    core: Option<Prop>,
    posts: Vec<Prop>,
    sound: Option<Playing>,
}

impl BloodedHerd {
    pub fn new() -> Self {
        Self { at: [0.0; 3], core: None, posts: Vec::new(), sound: None }
    }
}

impl Prelude for BloodedHerd {
    fn ticks(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, dimension: &str, level: LevelRef, at: [f64; 3], t: i32) {
        if t == 0 {
            self.at = [at[0], at[1] - 0.2, at[2]];
            self.sound = Some(Playing::new(OPEN));
            if let Some(core) = Prop::spawn(
                host, dimension, Body::Block("minecraft:shroomlight"),
                [at[0], at[1] + 6.5, at[2]], [0.0, 0.0],
                Pose::block_centred([0.8; 3]), Style::glowing(EMBER as i32).glide(14),
            ) {
                core.glide(host, [at[0], at[1] + 2.6, at[2]], None);
                self.core = Some(core);
            }
            for (i, side) in [-1.0_f64, 1.0].into_iter().enumerate() {
                let x = at[0] + side * 2.1;
                if let Some(post) = Prop::spawn(
                    host, dimension, Body::Block("minecraft:crimson_stem"),
                    [x, at[1] - 1.4, at[2]], [0.0, 0.0],
                    Pose::block([0.5, 2.8, 0.5]), Style::glowing(EMBER as i32).glide(8),
                ) {
                    post.glide(host, [x, at[1] + (1.4 - i as f64 * 0.3), at[2]], None);
                    self.posts.push(post);
                }
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 1.4, at[2]], radius: 5.0, height: 4.0, ticks: 62, arms: 5, inward: true, look: Look::dust(BLOOD, 1.4), t: 0 },
            );
        }
        if t >= 2 && t % 4 == 0 && t < 62 {
            let k = t as f64 / TICKS as f64;
            let spot = shape::ahead([at[0], at[1] + 0.4, at[2]], [0.0, 1.0], -6.0 + k * 8.0);
            look::puff(host, level, &Look::dust(BLOOD, 1.5).spread(0.7, 0.3, 0.7).speed(0.08).count(6), spot, Tier::Ambient);
            look::puff(host, level, &Look::of(Pt::Flame).spread(0.4, 0.3, 0.4).speed(0.04).count(2), [at[0], at[1] + 2.6, at[2]], Tier::Ambient);
        }
        if t == 62 {
            self.sound = Some(Playing::new(BURST));
            let core = [at[0], at[1] + 2.0, at[2]];
            look::puff(host, level, &Look::dust(BLOOD, 1.7).spread(1.5, 1.2, 1.5).speed(0.16).count(36), core, Tier::Show);
            look::puff(host, level, &Look::dust(PALE, 1.5).spread(1.2, 1.2, 1.2).count(26), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 6.5, 22, Look::dust(BLOOD, 1.4)));
            sound::play(host, level, "entity.hoglin.ambient", core, 5.0, 0.55, Tier::Show);
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 1.4, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(core) = self.core.take() {
            core.remove(host);
        }
        for post in self.posts.drain(..) {
            post.remove(host);
        }
    }
}
