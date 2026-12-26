//! The Dune Husk's second wind: a sandstone monolith pushes up out of the sand while a sun
//! ring bleaches the ground and all the moisture is drawn into it, then it bursts white.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape;
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::phases::Prelude;

const OCHRE: u32 = 0xD8A860;
const BLEACH: u32 = 0xFFF0D0;
const SAND: u32 = 0xE0C890;

const TICKS: i32 = 70;
const OPEN: Score = &[
    hit(0, "entity.husk.ambient", 0.55, 4.5),
    roll(2, "block.sandstone.place", 0.55, 3.5, 4, 7, 0.05),
    hit(30, "item.goat_horn.sound.4", 0.55, 4.5),
];
const BURST: Score = &[
    hit(0, "entity.husk.hurt", 0.55, 5.0),
    hit(0, "block.sand.break", 0.5, 5.0),
    roll(2, "block.sandstone.break", 0.55, 4.0, 4, 2, 0.07),
];

pub struct Thirst {
    at: [f64; 3],
    monolith: Option<Prop>,
    sound: Option<Playing>,
}

impl Thirst {
    pub fn new() -> Self {
        Self { at: [0.0; 3], monolith: None, sound: None }
    }
}

impl Prelude for Thirst {
    fn ticks(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, dimension: &str, level: LevelRef, at: [f64; 3], t: i32) {
        if t == 0 {
            self.at = [at[0], at[1] - 0.2, at[2]];
            self.sound = Some(Playing::new(OPEN));
            if let Some(monolith) = Prop::spawn(
                host, dimension, Body::Block("minecraft:chiseled_sandstone"),
                [at[0], at[1] - 2.6, at[2]], [0.0, 0.0],
                Pose::block([1.0, 2.8, 1.0]), Style::glowing(OCHRE as i32).glide(10),
            ) {
                monolith.glide(host, [at[0], at[1] + 0.4, at[2]], None);
                self.monolith = Some(monolith);
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 1.6, at[2]], radius: 5.0, height: 4.0, ticks: 62, arms: 5, inward: true, look: Look::block("minecraft:sand"), t: 0 },
            );
        }
        if t >= 2 && t % 4 == 0 && t < 62 {
            let k = t as f64 / TICKS as f64;
            let ring = shape::ring([at[0], at[1] + 0.15, at[2]], (3.8 * (1.0 - k)).max(0.7), 22, t as f64 * 0.2);
            look::draw(host, level, &Look::dust(OCHRE, 1.3), &ring, Tier::Ambient);
            look::puff(host, level, &Look::block("minecraft:sand").spread(0.8, 0.3, 0.8).speed(0.08).count(4), [at[0], at[1] + 0.3, at[2]], Tier::Ambient);
            if t % 12 == 0
                && let Some(monolith) = &mut self.monolith
            {
                let grow = 1.0 + k as f32 * 0.2;
                monolith.pose(host, Pose::block([grow, 2.8, grow]), 6, Tier::Show);
            }
        }
        if t == 62 {
            self.sound = Some(Playing::new(BURST));
            let core = [at[0], at[1] + 1.6, at[2]];
            look::puff(host, level, &Look::tinted(Pt::Flash, BLEACH).spread(0.4, 0.4, 0.4).count(3), core, Tier::Show);
            look::puff(host, level, &Look::dust(BLEACH, 1.6).spread(1.5, 1.3, 1.5).count(34), core, Tier::Show);
            look::puff(host, level, &Look::block("minecraft:sand").spread(1.5, 1.0, 1.5).speed(0.15).count(32), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 6.5, 22, Look::dust(SAND, 1.4)));
            sound::play(host, level, "entity.husk.ambient", core, 5.0, 0.55, Tier::Show);
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 1.4, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(monolith) = self.monolith.take() {
            monolith.remove(host);
        }
    }
}
