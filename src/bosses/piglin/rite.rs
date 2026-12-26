//! The Hoardkeeper's rite: **The Hoard Opens**. Nether-gold pedestals push up around the
//! altar, blackstone ore smoulders, gold ingots pour out of the dark and circle a gold block
//! until the hoard bursts in a shower of gold.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::kit::RiteShow;
use crate::common::rng::Rng;

const GOLD: u32 = 0xF2C14E;
const PALE: u32 = 0xFFF0C0;
const DEEP: u32 = 0x4A3A1A;

const TICKS: i32 = 100;
const OPEN: Score = &[
    hit(0, "entity.piglin.ambient", 0.55, 4.5),
    roll(2, "block.gilded_blackstone.place", 0.6, 3.5, 4, 7, 0.05),
    hit(20, "block.gold_block.place", 0.6, 3.5),
];
const COIN: Score = &[
    roll(0, "block.amethyst_block.chime", 0.65, 3.5, 4, 6, 0.06),
    hit(18, "entity.piglin.celebrate", 0.55, 4.5),
    hit(30, "item.goat_horn.sound.2", 0.5, 4.5),
];

pub struct HoardOpens {
    at: P,
    posts: Vec<Prop>,
    coins: Vec<Prop>,
    core: Option<Prop>,
    sound: Option<Playing>,
}

impl HoardOpens {
    pub fn new(at: P) -> Self {
        Self { at: [at[0], at[1] - 0.6, at[2]], posts: Vec::new(), coins: Vec::new(), core: None, sound: None }
    }

    fn coin_at(&self, i: usize, t: i32) -> P {
        let a = i as f64 / 7.0 * std::f64::consts::TAU + t as f64 * 0.12;
        let k = ((t - 18) as f64 / 62.0).clamp(0.0, 1.0);
        let r = 4.4 - k * 3.4;
        [self.at[0] + a.cos() * r, self.at[1] + 3.4 - k * 1.2, self.at[2] + a.sin() * r]
    }
}

impl RiteShow for HoardOpens {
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
                let body = if i % 2 == 0 { Body::Block("minecraft:nether_gold_ore") } else { Body::Block("minecraft:polished_blackstone_bricks") };
                if let Some(post) = Prop::spawn(
                    host, dimension, body, foot, [0.0, 0.0],
                    Pose::block([0.55, 2.2, 0.55]), Style::glowing(GOLD as i32).glide(8),
                ) {
                    post.glide(host, [foot[0], at[1] + 1.1, foot[2]], None);
                    self.posts.push(post);
                }
            }
        }
        if t == 18 {
            for i in 0..7 {
                let a = i as f64 / 7.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 4.4, at[1] + 3.4, at[2] + a.sin() * 4.4];
                if let Some(coin) = Prop::spawn(
                    host, dimension, Body::Item("minecraft:gold_ingot"), spot, [0.0, 0.0],
                    Pose::sized(0.8), Style::glowing(GOLD as i32).glide(5),
                ) {
                    self.coins.push(coin);
                }
            }
            page_center(&mut self.core, host, dimension, at, GOLD);
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 2.0, at[2]], radius: 4.8, height: 4.0, ticks: 64, arms: 5, inward: true, look: Look::of(Pt::EnchantedHit), t: 0 },
            );
        }
        if t >= 20 && t % 2 == 0 && t < 84 {
            let k = ((t - 20) as f64 / 64.0).clamp(0.0, 1.0);
            for (i, coin) in self.coins.iter().enumerate() {
                coin.glide(host, self.coin_at(i, t), Some([t as f32 * 30.0 + i as f32 * 52.0, 0.0]));
            }
            if t % 8 == 0 {
                look::puff(host, level, &Look::dust(GOLD, 1.3).spread(0.6, 0.5, 0.6).speed(0.05).count(5), [at[0], at[1] + 2.2, at[2]], Tier::Ambient);
            }
            if t % 12 == 0
                && let Some(core) = &mut self.core
            {
                core.pose(host, Pose::block_centred([0.85 + k as f32 * 0.35; 3]).turned(shape::quat([0.0, 1.0, 0.0], t as f32 * 0.12)), 6, Tier::Show);
            }
        }
        if t == 84 {
            self.sound = Some(Playing::new(COIN));
            let core = [at[0], at[1] + 2.2, at[2]];
            look::puff(host, level, &Look::dust(GOLD, 1.7).spread(1.5, 1.3, 1.5).count(36), core, Tier::Show);
            look::puff(host, level, &Look::of(Pt::EnchantedHit).spread(1.3, 1.2, 1.3).speed(0.14).count(30), core, Tier::Show);
            look::puff(host, level, &Look::dust(PALE, 1.5).spread(1.3, 1.3, 1.3).count(26), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 7.0, 22, Look::dust(DEEP, 1.4)));
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, at)
        {
            self.sound = None;
        }
    }

    fn finale(&mut self, host: &mut dyn ServerHost, level: LevelRef, _dimension: &str, _boss: Option<u32>, _rng: &mut Rng) {
        let at = [self.at[0], self.at[1] + 1.8, self.at[2]];
        look::puff(host, level, &Look::dust(GOLD, 1.6).spread(1.2, 1.2, 1.2).speed(0.1).count(26), at, Tier::Show);
        sound::play(host, level, "entity.piglin.ambient", at, 5.0, 0.55, Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for p in self.posts.drain(..) {
            p.remove(host);
        }
        for c in self.coins.drain(..) {
            c.remove(host);
        }
        if let Some(core) = self.core.take() {
            core.remove(host);
        }
    }
}

fn page_center(slot: &mut Option<Prop>, host: &mut dyn ServerHost, dimension: &str, at: P, colour: u32) {
    if let Some(core) = Prop::spawn(
        host, dimension, Body::Block("minecraft:gold_block"),
        [at[0], at[1] + 2.2, at[2]], [0.0, 0.0],
        Pose::block_centred([0.85; 3]), Style::glowing(colour as i32).glide(6),
    ) {
        *slot = Some(core);
    }
}

/// The Hoard Opens, as a `Kit::rite` constructor.
pub fn hoard_opens(at: P) -> Box<dyn RiteShow> {
    Box::new(HoardOpens::new(at))
}
