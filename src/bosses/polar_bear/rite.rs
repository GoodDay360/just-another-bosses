//! The Glacier Bear's rite: **The Long Winter**. Packed-ice pillars rise around the altar,
//! snow swirls into a column of frost, and the cold snaps blue as the bear wakes.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Rain, Shockwave, Vortex};
use crate::common::kit::RiteShow;
use crate::common::rng::Rng;

const FROST: u32 = 0xCFE8FF;
const DEEP: u32 = 0x4A8AD0;

const TICKS: i32 = 100;
const OPEN: Score = &[
    hit(0, "entity.polar_bear.ambient", 0.5, 4.5),
    roll(2, "block.ice.place", 0.6, 3.5, 4, 8, 0.05),
    hit(20, "block.powder_snow.fall", 0.6, 4.0),
];
const COLD: Score = &[
    roll(0, "entity.polar_bear.growl", 0.5, 4.0, 3, 10, 0.05),
    hit(16, "block.glass.break", 0.6, 4.5),
    hit(30, "entity.polar_bear.ambient", 0.45, 5.0),
];

pub struct LongWinter {
    at: P,
    pillars: Vec<Prop>,
    sound: Option<Playing>,
}

impl LongWinter {
    pub fn new(at: P) -> Self {
        Self { at: [at[0], at[1] - 0.6, at[2]], pillars: Vec::new(), sound: None }
    }
}

impl RiteShow for LongWinter {
    fn length(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, dimension: &str, t: i32, _rng: &mut Rng) {
        let at = self.at;
        if t == 0 {
            self.sound = Some(Playing::new(OPEN));
            for i in 0..5 {
                let a = i as f64 / 5.0 * std::f64::consts::TAU + 0.3;
                let foot = [at[0] + a.cos() * 3.1, at[1] - 1.6, at[2] + a.sin() * 3.1];
                let body = if i % 2 == 0 { Body::Block("minecraft:packed_ice") } else { Body::Block("minecraft:snow_block") };
                if let Some(p) = Prop::spawn(
                    host, dimension, body, foot, [0.0, 0.0],
                    Pose::block([0.5, 2.4, 0.5]), Style::glowing(FROST as i32).glide(8),
                ) {
                    p.glide(host, [foot[0], at[1] + 1.2, foot[2]], None);
                    self.pillars.push(p);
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
                Vortex { center: [at[0], at[1] + 2.0, at[2]], radius: 5.0, height: 4.5, ticks: 64, arms: 6, inward: true, look: Look::of(Pt::Snowflake), t: 0 },
            );
        }
        if t >= 20 && t % 6 == 0 && t < 84 {
            let k = ((t - 20) as f64 / 64.0).clamp(0.0, 1.0);
            let ring = shape::ring([at[0], at[1] + 0.15, at[2]], 3.8 - k * 1.6, 22, t as f64 * 0.2);
            look::draw(host, level, &Look::dust(FROST, 1.3), &ring, Tier::Ambient);
            look::puff(host, level, &Look::of(Pt::Snowflake).spread(0.8, 0.5, 0.8).speed(0.05).count(5), [at[0], at[1] + 2.0, at[2]], Tier::Ambient);
        }
        if t == 84 {
            self.sound = Some(Playing::new(COLD));
            let core = [at[0], at[1] + 2.0, at[2]];
            look::puff(host, level, &Look::of(Pt::Snowflake).spread(1.5, 1.3, 1.5).speed(0.15).count(36), core, Tier::Show);
            look::puff(host, level, &Look::dust(FROST, 1.7).spread(1.4, 1.3, 1.4).count(32), core, Tier::Show);
            look::puff(host, level, &Look::dust(DEEP, 1.5).spread(1.3, 1.2, 1.3).count(24), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 7.0, 22, Look::dust(FROST, 1.4)));
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, at)
        {
            self.sound = None;
        }
    }

    fn finale(&mut self, host: &mut dyn ServerHost, level: LevelRef, _dimension: &str, _boss: Option<u32>, _rng: &mut Rng) {
        let at = [self.at[0], self.at[1] + 1.4, self.at[2]];
        look::puff(host, level, &Look::of(Pt::Snowflake).spread(1.2, 1.0, 1.2).speed(0.1).count(26), at, Tier::Show);
        sound::play(host, level, "entity.polar_bear.ambient", at, 5.0, 0.5, Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for p in self.pillars.drain(..) {
            p.remove(host);
        }
    }
}

/// The Long Winter, as a `Kit::rite` constructor.
pub fn long_winter(at: P) -> Box<dyn RiteShow> {
    Box::new(LongWinter::new(at))
}
