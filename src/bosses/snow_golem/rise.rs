//! The Snow Guardian's second wind (**The Ever-Winter Warden**): a blizzard spirals into a
//! column of snow, builds a snowman tower out of the drift and snaps blue.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape;
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::phases::Prelude;

const SNOW: u32 = 0xE8F4FF;
const ICE: u32 = 0x8FD0FF;

const TICKS: i32 = 70;
const OPEN: Score = &[
    hit(0, "block.powder_snow.fall", 0.55, 4.5),
    roll(2, "block.snow.place", 0.65, 3.5, 4, 7, 0.05),
    hit(30, "item.goat_horn.sound.4", 0.6, 4.5),
];
const BURST: Score = &[
    hit(0, "block.glass.break", 0.6, 5.0),
    hit(0, "entity.snow_golem.hurt", 0.6, 5.0),
    roll(2, "entity.snow_golem.death", 0.6, 4.5, 4, 2, 0.07),
];

pub struct EverWinterWarden {
    at: [f64; 3],
    tower: Vec<Prop>,
    sound: Option<Playing>,
}

impl EverWinterWarden {
    pub fn new() -> Self {
        Self { at: [0.0; 3], tower: Vec::new(), sound: None }
    }
}

impl Prelude for EverWinterWarden {
    fn ticks(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, dimension: &str, level: LevelRef, at: [f64; 3], t: i32) {
        if t == 0 {
            self.at = [at[0], at[1] - 0.2, at[2]];
            self.sound = Some(Playing::new(OPEN));
            for (i, y) in [0.7_f64, 1.6, 2.4].into_iter().enumerate() {
                let size = 0.85 - i as f32 * 0.17;
                if let Some(p) = Prop::spawn(
                    host, dimension, Body::Block("minecraft:snow_block"),
                    [at[0], at[1] - 1.4, at[2]], [0.0, 0.0],
                    Pose::block_centred([size; 3]), Style::glowing(SNOW as i32).glide(8),
                ) {
                    p.glide(host, [at[0], at[1] + y, at[2]], None);
                    self.tower.push(p);
                }
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 1.8, at[2]], radius: 5.0, height: 4.5, ticks: 62, arms: 6, inward: true, look: Look::of(Pt::Snowflake), t: 0 },
            );
        }
        if t >= 2 && t % 4 == 0 && t < 62 {
            let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
            let ring = shape::ring([at[0], at[1] + 0.15, at[2]], 3.8 - k * 1.6, 22, t as f64 * 0.2);
            look::draw(host, level, &Look::dust(ICE, 1.3), &ring, Tier::Ambient);
            look::puff(host, level, &Look::of(Pt::Snowflake).spread(0.8, 0.6, 0.8).speed(0.06).count(5), [at[0], at[1] + 1.8, at[2]], Tier::Ambient);
            if t % 12 == 0
                && let Some(p) = self.tower.first_mut()
            {
                p.pose(host, Pose::block_centred([0.85 + k as f32 * 0.1; 3]), 6, Tier::Show);
            }
        }
        if t == 62 {
            self.sound = Some(Playing::new(BURST));
            let core = [at[0], at[1] + 2.2, at[2]];
            look::puff(host, level, &Look::of(Pt::Snowflake).spread(1.5, 1.3, 1.5).speed(0.15).count(36), core, Tier::Show);
            look::puff(host, level, &Look::dust(ICE, 1.6).spread(1.4, 1.3, 1.4).count(32), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 6.5, 22, Look::dust(SNOW, 1.4)));
            sound::play(host, level, "entity.snow_golem.ambient", core, 5.0, 0.6, Tier::Show);
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 1.4, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for p in self.tower.drain(..) {
            p.remove(host);
        }
    }
}
