//! The Ancient Guardian's rite: **The Hall Wakes**. Prismarine-brick pylons rise out of the
//! sea floor around the altar, sea lanterns flare in a ring, a deep blue current spirals in
//! and the curse flashes violet as the Guardian wakes.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::kit::RiteShow;
use crate::common::rng::Rng;

const DEEP: u32 = 0x2A6AC0;
const MINT: u32 = 0x3FE0D0;
const CURSE: u32 = 0x9A5CFF;

const TICKS: i32 = 108;
const OPEN: Score = &[
    hit(0, "entity.elder_guardian.ambient_land", 0.55, 4.5),
    roll(2, "block.prismarine.place", 0.6, 3.5, 4, 7, 0.05),
    hit(18, "block.conduit.ambient", 0.6, 4.0),
];
const WAKE: Score = &[
    roll(0, "entity.elder_guardian.curse", 0.5, 4.0, 3, 10, 0.04),
    hit(16, "block.conduit.activate", 0.6, 4.5),
    hit(30, "entity.elder_guardian.ambient", 0.5, 5.0),
];

pub struct HallWakes {
    at: P,
    pylons: Vec<Prop>,
    lanterns: Vec<Prop>,
    sound: Option<Playing>,
}

impl HallWakes {
    pub fn new(at: P) -> Self {
        Self { at: [at[0], at[1] - 0.6, at[2]], pylons: Vec::new(), lanterns: Vec::new(), sound: None }
    }
}

impl RiteShow for HallWakes {
    fn length(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, dimension: &str, t: i32, _rng: &mut Rng) {
        let at = self.at;
        if t == 0 {
            self.sound = Some(Playing::new(OPEN));
            for i in 0..4 {
                let a = i as f64 / 4.0 * std::f64::consts::TAU + 0.4;
                let foot = [at[0] + a.cos() * 3.2, at[1] - 1.8, at[2] + a.sin() * 3.2];
                if let Some(pylon) = Prop::spawn(
                    host, dimension, Body::Block("minecraft:prismarine_bricks"), foot, [0.0, 0.0],
                    Pose::block([0.55, 2.8, 0.55]), Style::glowing(DEEP as i32).glide(10),
                ) {
                    pylon.glide(host, [foot[0], at[1] + 1.4, foot[2]], None);
                    self.pylons.push(pylon);
                }
            }
        }
        if t == 20 {
            for i in 0..6 {
                let a = i as f64 / 6.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 4.2, at[1] + 1.6, at[2] + a.sin() * 4.2];
                if let Some(lantern) = Prop::spawn(
                    host, dimension, Body::Block("minecraft:sea_lantern"), spot, [0.0, 0.0],
                    Pose::block_centred([0.4; 3]), Style::glowing(MINT as i32).glide(5),
                ) {
                    self.lanterns.push(lantern);
                }
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 1.8, at[2]], radius: 5.4, height: 5.0, ticks: 66, arms: 6, inward: true, look: Look::tinted(Pt::Bubble, DEEP), t: 0 },
            );
            let ring = shape::ring([at[0], at[1] + 0.15, at[2]], 3.2, 26, 0.0);
            look::draw(host, level, &Look::dust(DEEP, 1.4), &ring, Tier::Show);
        }
        if t >= 22 && t % 2 == 0 && t < 90 {
            let k = ((t - 22) as f64 / 68.0).clamp(0.0, 1.0);
            for (i, lantern) in self.lanterns.iter().enumerate() {
                let a = i as f64 / 6.0 * std::f64::consts::TAU + t as f64 * 0.1;
                let r = 4.2 - k * 2.6;
                lantern.glide(host, [at[0] + a.cos() * r, at[1] + 1.6 + k * 1.2, at[2] + a.sin() * r], Some([t as f32 * 26.0 + i as f32 * 48.0, 0.0]));
            }
            if t % 8 == 0 {
                look::puff(host, level, &Look::tinted(Pt::Bubble, MINT).spread(0.7, 0.6, 0.7).speed(0.05).count(5), [at[0], at[1] + 2.0, at[2]], Tier::Ambient);
                look::puff(host, level, &Look::tinted(Pt::Portal, CURSE).spread(0.4, 0.4, 0.4).speed(0.03).count(3), [at[0], at[1] + 2.4, at[2]], Tier::Ambient);
            }
        }
        if t == 74 {
            self.sound = Some(Playing::new(WAKE));
            let core = [at[0], at[1] + 2.2, at[2]];
            look::puff(host, level, &Look::tinted(Pt::Flash, CURSE).spread(0.4, 0.4, 0.4).count(3), core, Tier::Show);
            look::puff(host, level, &Look::dust(CURSE, 1.6).spread(1.2, 1.1, 1.2).count(24), core, Tier::Show);
        }
        if t == 94 {
            let core = [at[0], at[1] + 2.2, at[2]];
            look::puff(host, level, &Look::tinted(Pt::Splash, DEEP).spread(1.6, 1.4, 1.6).speed(0.14).count(36), core, Tier::Show);
            look::puff(host, level, &Look::dust(MINT, 1.6).spread(1.3, 1.3, 1.3).count(28), core, Tier::Show);
            look::puff(host, level, &Look::tinted(Pt::Portal, CURSE).spread(1.2, 1.2, 1.2).speed(0.12).count(24), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 7.5, 24, Look::tinted(Pt::Bubble, DEEP)));
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, at)
        {
            self.sound = None;
        }
    }

    fn finale(&mut self, host: &mut dyn ServerHost, level: LevelRef, _dimension: &str, _boss: Option<u32>, _rng: &mut Rng) {
        let at = [self.at[0], self.at[1] + 1.8, self.at[2]];
        look::puff(host, level, &Look::tinted(Pt::Splash, DEEP).spread(1.2, 1.2, 1.2).speed(0.1).count(28), at, Tier::Show);
        sound::play(host, level, "entity.elder_guardian.ambient", at, 5.0, 0.55, Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for pylon in self.pylons.drain(..) {
            pylon.remove(host);
        }
        for lantern in self.lanterns.drain(..) {
            lantern.remove(host);
        }
    }
}

/// The Hall Wakes, as a `Kit::rite` constructor.
pub fn hall_wakes(at: P) -> Box<dyn RiteShow> {
    Box::new(HallWakes::new(at))
}
