//! The Snow Guardian's rite: **The Ever-Winter**. Snow blocks stack themselves into a body, a
//! carved pumpkin settles on top, the snowstorm thickens and the winter flashes ice-blue.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Rain, Shockwave, Vortex};
use crate::common::kit::RiteShow;
use crate::common::rng::Rng;

const SNOW: u32 = 0xE8F4FF;
const ICE: u32 = 0x8FD0FF;
const BLUE: u32 = 0x3A7AC8;

const TICKS: i32 = 100;
const OPEN: Score = &[
    hit(0, "block.snow.place", 0.65, 3.5),
    roll(2, "block.powder_snow.fall", 0.55, 3.5, 4, 7, 0.05),
    hit(22, "entity.snow_golem.hurt", 0.6, 4.5),
];
const FROST: Score = &[
    roll(0, "block.glass.place", 0.6, 3.5, 4, 6, 0.05),
    hit(16, "item.goat_horn.sound.4", 0.6, 4.5),
    hit(28, "entity.snow_golem.death", 0.55, 5.0),
];

pub struct EverWinter {
    at: P,
    body: Vec<Prop>,
    head: Option<Prop>,
    sound: Option<Playing>,
}

impl EverWinter {
    pub fn new(at: P) -> Self {
        Self { at: [at[0], at[1] - 0.6, at[2]], body: Vec::new(), head: None, sound: None }
    }
}

impl RiteShow for EverWinter {
    fn length(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, dimension: &str, t: i32, _rng: &mut Rng) {
        let at = self.at;
        if t == 0 {
            self.sound = Some(Playing::new(OPEN));
            let parts: [(&str, [f64; 3], [f32; 3]); 3] = [
                ("minecraft:snow_block", [0.0, 0.5, 0.0], [0.85, 0.85, 0.85]),
                ("minecraft:snow_block", [0.0, 1.3, 0.0], [0.65, 0.65, 0.65]),
                ("minecraft:snow_block", [0.0, 1.95, 0.0], [0.5, 0.5, 0.5]),
            ];
            for (i, (block, off, size)) in parts.iter().enumerate() {
                let from = [at[0] + (i as f64 - 1.0) * 2.4, at[1] - 1.2, at[2] + (i as f64 % 2.0 - 0.5) * 2.2];
                if let Some(p) = Prop::spawn(
                    host, dimension, Body::Block(block), from, [0.0, 0.0],
                    Pose::block_centred(*size), Style::glowing(SNOW as i32).glide(8),
                ) {
                    p.glide(host, [at[0] + off[0], at[1] + off[1], at[2] + off[2]], None);
                    self.body.push(p);
                }
            }
            stage::play(
                host, dimension,
                Rain { center: at, radius: 5.0, height: 7.0, rate: 5, ticks: 84, look: Look::of(Pt::Snowflake).count(2), t: 0 },
            );
        }
        if t == 18 {
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 1.8, at[2]], radius: 5.0, height: 4.5, ticks: 64, arms: 6, inward: true, look: Look::of(Pt::Snowflake), t: 0 },
            );
        }
        if t == 46 {
            let high = [at[0], at[1] + 5.5, at[2]];
            if let Some(head) = Prop::spawn(
                host, dimension, Body::Block("minecraft:carved_pumpkin"), high, [0.0, 0.0],
                Pose::block_centred([0.55; 3]), Style::glowing(ICE as i32).glide(12),
            ) {
                head.glide(host, [at[0], at[1] + 2.55, at[2]], None);
                self.head = Some(head);
            }
        }
        if t >= 20 && t % 6 == 0 && t < 84 {
            let k = ((t - 20) as f64 / 64.0).clamp(0.0, 1.0);
            let ring = shape::ring([at[0], at[1] + 0.15, at[2]], 3.8 - k * 1.6, 22, t as f64 * 0.2);
            look::draw(host, level, &Look::dust(ICE, 1.3), &ring, Tier::Ambient);
            look::puff(host, level, &Look::of(Pt::Snowflake).spread(0.8, 0.5, 0.8).speed(0.05).count(5), [at[0], at[1] + 2.0, at[2]], Tier::Ambient);
        }
        if t == 84 {
            self.sound = Some(Playing::new(FROST));
            let core = [at[0], at[1] + 2.2, at[2]];
            look::puff(host, level, &Look::of(Pt::Snowflake).spread(1.5, 1.3, 1.5).speed(0.15).count(36), core, Tier::Show);
            look::puff(host, level, &Look::dust(ICE, 1.7).spread(1.4, 1.3, 1.4).count(32), core, Tier::Show);
            look::puff(host, level, &Look::dust(BLUE, 1.4).spread(1.2, 1.2, 1.2).count(24), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 7.0, 22, Look::dust(SNOW, 1.4)));
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, at)
        {
            self.sound = None;
        }
    }

    fn finale(&mut self, host: &mut dyn ServerHost, level: LevelRef, _dimension: &str, _boss: Option<u32>, _rng: &mut Rng) {
        let at = [self.at[0], self.at[1] + 2.0, self.at[2]];
        look::puff(host, level, &Look::of(Pt::Snowflake).spread(1.2, 1.0, 1.2).speed(0.1).count(26), at, Tier::Show);
        sound::play(host, level, "entity.snow_golem.ambient", at, 5.0, 0.6, Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for p in self.body.drain(..) {
            p.remove(host);
        }
        if let Some(head) = self.head.take() {
            head.remove(host);
        }
    }
}

/// The Ever-Winter, as a `Kit::rite` constructor.
pub fn ever_winter(at: P) -> Box<dyn RiteShow> {
    Box::new(EverWinter::new(at))
}
