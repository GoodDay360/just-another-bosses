//! The Dune Husk's rite: **The Thirst Calls**. Chiseled sandstone pillars drive up around the
//! altar, a name tag floats up over the middle, sand pours in and the heat bleaches everything
//! white before it bursts.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Rain, Shockwave, Vortex};
use crate::common::kit::RiteShow;
use crate::common::rng::Rng;

const OCHRE: u32 = 0xD8A860;
const BLEACH: u32 = 0xFFF0D0;
const SAND: u32 = 0xE0C890;

const TICKS: i32 = 100;
const OPEN: Score = &[
    hit(0, "entity.husk.ambient", 0.55, 4.5),
    roll(2, "block.sandstone.place", 0.55, 3.5, 4, 7, 0.05),
    hit(18, "block.sand.break", 0.5, 4.0),
];
const DRY: Score = &[
    roll(0, "item.goat_horn.sound.4", 0.55, 4.0, 2, 10, 0.05),
    hit(16, "entity.husk.hurt", 0.55, 4.5),
    roll(24, "block.sand.break", 0.55, 4.0, 3, 6, 0.06),
];

pub struct ThirstCalls {
    at: P,
    posts: Vec<Prop>,
    tag: Option<Prop>,
    sound: Option<Playing>,
}

impl ThirstCalls {
    pub fn new(at: P) -> Self {
        Self { at: [at[0], at[1] - 0.6, at[2]], posts: Vec::new(), tag: None, sound: None }
    }
}

impl RiteShow for ThirstCalls {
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
                    host, dimension, Body::Block("minecraft:chiseled_sandstone"), foot, [0.0, 0.0],
                    Pose::block([0.6, 2.4, 0.6]), Style::glowing(OCHRE as i32).glide(8),
                ) {
                    post.glide(host, [foot[0], at[1] + 1.2, foot[2]], None);
                    self.posts.push(post);
                }
            }
            stage::play(
                host, dimension,
                Rain { center: at, radius: 5.0, height: 7.0, rate: 5, ticks: 84, look: Look::block("minecraft:sand").count(2), t: 0 },
            );
        }
        if t == 18 {
            let high = [at[0], at[1] + 6.0, at[2]];
            if let Some(tag) = Prop::spawn(
                host, dimension, Body::Item("minecraft:name_tag"), high, [0.0, 0.0],
                Pose::sized(1.2), Style::glowing(BLEACH as i32).glide(12),
            ) {
                tag.glide(host, [at[0], at[1] + 2.6, at[2]], None);
                self.tag = Some(tag);
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 2.0, at[2]], radius: 5.0, height: 4.5, ticks: 64, arms: 5, inward: true, look: Look::block("minecraft:sand"), t: 0 },
            );
        }
        if t >= 20 && t % 6 == 0 && t < 86 {
            let k = (t - 20) as f64 / 66.0;
            let ring = shape::ring([at[0], at[1] + 0.15, at[2]], 3.8 - k * 1.6, 22, t as f64 * 0.2);
            look::draw(host, level, &Look::dust(OCHRE, 1.3), &ring, Tier::Ambient);
            look::puff(host, level, &Look::block("minecraft:sand").spread(0.9, 0.3, 0.9).speed(0.08).count(5), [at[0], at[1] + 0.3, at[2]], Tier::Ambient);
            if t % 12 == 0
                && let Some(tag) = &mut self.tag
            {
                tag.pose(host, Pose::sized(1.2 + k as f32 * 0.4), 6, Tier::Show);
            }
        }
        if t == 86 {
            self.sound = Some(Playing::new(DRY));
            let core = [at[0], at[1] + 2.4, at[2]];
            look::puff(host, level, &Look::tinted(Pt::Flash, BLEACH).spread(0.4, 0.4, 0.4).count(3), core, Tier::Show);
            look::puff(host, level, &Look::dust(BLEACH, 1.7).spread(1.5, 1.3, 1.5).count(34), core, Tier::Show);
            look::puff(host, level, &Look::block("minecraft:sand").spread(1.6, 0.8, 1.6).speed(0.14).count(30), [at[0], at[1] + 0.4, at[2]], Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 7.0, 22, Look::dust(SAND, 1.4)));
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, at)
        {
            self.sound = None;
        }
    }

    fn finale(&mut self, host: &mut dyn ServerHost, level: LevelRef, _dimension: &str, _boss: Option<u32>, _rng: &mut Rng) {
        let at = [self.at[0], self.at[1] + 1.6, self.at[2]];
        look::puff(host, level, &Look::dust(OCHRE, 1.6).spread(1.0, 1.2, 1.0).speed(0.1).count(24), at, Tier::Show);
        sound::play(host, level, "entity.husk.ambient", at, 5.0, 0.55, Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for post in self.posts.drain(..) {
            post.remove(host);
        }
        if let Some(tag) = self.tag.take() {
            tag.remove(host);
        }
    }
}

/// The Thirst Calls, as a `Kit::rite` constructor.
pub fn thirst_calls(at: P) -> Box<dyn RiteShow> {
    Box::new(ThirstCalls::new(at))
}
