//! The Wrathful Dead's rite: **The Wrath Wakes**. Red nether-brick posts drive up around the
//! altar, golden swords wheel overhead and plunge one by one while an ember ring burns on the
//! floor, and the last blade lights the wrath red.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::kit::RiteShow;
use crate::common::rng::Rng;

const WRATH: u32 = 0xD83A2A;
const PALE: u32 = 0xFFD8B0;
const GOLD: u32 = 0xE8B040;

const TICKS: i32 = 100;
const OPEN: Score = &[
    hit(0, "entity.zombified_piglin.ambient", 0.55, 4.5),
    roll(2, "block.nether_bricks.place", 0.6, 3.5, 4, 7, 0.05),
    hit(20, "entity.zombified_piglin.angry", 0.55, 4.5),
];
const BLADE: Score = &[
    roll(0, "item.armor.equip_gold", 0.65, 3.5, 4, 6, 0.06),
    hit(16, "item.trident.throw", 0.55, 4.5),
    hit(30, "entity.zombified_piglin.angry", 0.5, 5.0),
];

pub struct WrathWakes {
    at: P,
    posts: Vec<Prop>,
    swords: Vec<Prop>,
    sound: Option<Playing>,
}

impl WrathWakes {
    pub fn new(at: P) -> Self {
        Self { at: [at[0], at[1] - 0.6, at[2]], posts: Vec::new(), swords: Vec::new(), sound: None }
    }

    fn sword_at(&self, i: usize, t: i32) -> P {
        let a = i as f64 / 4.0 * std::f64::consts::TAU + t as f64 * 0.1;
        let k = ((t - 18) as f64 / 62.0).clamp(0.0, 1.0);
        let r = 3.8 - k * 2.6;
        [self.at[0] + a.cos() * r, self.at[1] + 4.4 - k * 2.2, self.at[2] + a.sin() * r]
    }
}

impl RiteShow for WrathWakes {
    fn length(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, dimension: &str, t: i32, _rng: &mut Rng) {
        let at = self.at;
        if t == 0 {
            self.sound = Some(Playing::new(OPEN));
            for i in 0..4 {
                let a = i as f64 / 4.0 * std::f64::consts::TAU + 0.4;
                let foot = [at[0] + a.cos() * 3.1, at[1] - 1.5, at[2] + a.sin() * 3.1];
                if let Some(post) = Prop::spawn(
                    host, dimension, Body::Block("minecraft:red_nether_bricks"), foot, [0.0, 0.0],
                    Pose::block([0.55, 2.4, 0.55]), Style::glowing(WRATH as i32).glide(8),
                ) {
                    post.glide(host, [foot[0], at[1] + 1.2, foot[2]], None);
                    self.posts.push(post);
                }
            }
            let ring = shape::ring([at[0], at[1] + 0.15, at[2]], 3.0, 24, 0.0);
            look::draw(host, level, &Look::dust(WRATH, 1.4), &ring, Tier::Show);
        }
        if t == 18 {
            for i in 0..4 {
                let a = i as f64 / 4.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 3.8, at[1] + 4.4, at[2] + a.sin() * 3.8];
                let pose = Pose::sized(1.5).turned(shape::quat([0.0, 0.0, 1.0], std::f32::consts::PI));
                if let Some(sword) = Prop::spawn(
                    host, dimension, Body::Item("minecraft:golden_sword"), spot, [0.0, 0.0],
                    pose, Style::glowing(GOLD as i32).glide(5),
                ) {
                    self.swords.push(sword);
                }
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 2.0, at[2]], radius: 4.8, height: 4.5, ticks: 62, arms: 5, inward: true, look: Look::of(Pt::Flame), t: 0 },
            );
        }
        if t >= 20 && t % 2 == 0 && t < 84 {
            for (i, sword) in self.swords.iter().enumerate() {
                sword.glide(host, self.sword_at(i, t), Some([t as f32 * 28.0 + i as f32 * 50.0, 0.0]));
            }
            if t % 8 == 0 {
                look::puff(host, level, &Look::of(Pt::Flame).spread(0.5, 0.4, 0.5).speed(0.05).count(4), [at[0], at[1] + 0.6, at[2]], Tier::Ambient);
                look::puff(host, level, &Look::dust(WRATH, 1.3).spread(0.6, 0.4, 0.6).speed(0.04).count(4), [at[0], at[1] + 2.0, at[2]], Tier::Ambient);
            }
        }
        if t == 84 {
            self.sound = Some(Playing::new(BLADE));
            let core = [at[0], at[1] + 2.2, at[2]];
            look::puff(host, level, &Look::of(Pt::Flame).spread(1.4, 1.3, 1.4).speed(0.15).count(34), core, Tier::Show);
            look::puff(host, level, &Look::dust(WRATH, 1.7).spread(1.4, 1.3, 1.4).count(30), core, Tier::Show);
            look::puff(host, level, &Look::dust(PALE, 1.4).spread(1.2, 1.2, 1.2).count(22), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 7.0, 22, Look::of(Pt::Flame)));
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, at)
        {
            self.sound = None;
        }
    }

    fn finale(&mut self, host: &mut dyn ServerHost, level: LevelRef, _dimension: &str, _boss: Option<u32>, _rng: &mut Rng) {
        let at = [self.at[0], self.at[1] + 1.6, self.at[2]];
        look::puff(host, level, &Look::dust(WRATH, 1.6).spread(1.2, 1.2, 1.2).speed(0.1).count(26), at, Tier::Show);
        sound::play(host, level, "entity.zombified_piglin.ambient", at, 5.0, 0.6, Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for p in self.posts.drain(..) {
            p.remove(host);
        }
        for s in self.swords.drain(..) {
            s.remove(host);
        }
    }
}

/// The Wrath Wakes, as a `Kit::rite` constructor.
pub fn wrath_wakes(at: P) -> Box<dyn RiteShow> {
    Box::new(WrathWakes::new(at))
}
