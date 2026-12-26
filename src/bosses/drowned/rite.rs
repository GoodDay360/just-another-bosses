//! The Drowned Captain's rite: **The Fleet Answers**. Spruce hull planks push up around the
//! altar, the heart of the sea and a trident wheel at the middle over a whirlpool, and the
//! brine flashes brass as he steps out.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::kit::RiteShow;
use crate::common::rng::Rng;

const BRINE: u32 = 0x3FA890;
const BRASS: u32 = 0xE0B040;

const TICKS: i32 = 100;
const OPEN: Score = &[
    hit(0, "entity.drowned.ambient", 0.55, 4.5),
    roll(2, "block.wood.place", 0.6, 3.5, 4, 7, 0.05),
    hit(20, "block.conduit.ambient", 0.6, 4.0),
];
const CREW: Score = &[
    roll(0, "entity.drowned.ambient_water", 0.55, 4.0, 3, 8, 0.05),
    hit(16, "item.trident.thunder", 0.5, 4.5),
    hit(30, "entity.drowned.ambient", 0.5, 5.0),
];

pub struct FleetAnswers {
    at: P,
    planks: Vec<Prop>,
    trident: Option<Prop>,
    heart: Option<Prop>,
    sound: Option<Playing>,
}

impl FleetAnswers {
    pub fn new(at: P) -> Self {
        Self { at: [at[0], at[1] - 0.6, at[2]], planks: Vec::new(), trident: None, heart: None, sound: None }
    }
}

impl RiteShow for FleetAnswers {
    fn length(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, dimension: &str, t: i32, _rng: &mut Rng) {
        let at = self.at;
        if t == 0 {
            self.sound = Some(Playing::new(OPEN));
            for i in 0..5 {
                let a = i as f64 / 5.0 * std::f64::consts::TAU + 0.3;
                let foot = [at[0] + a.cos() * 3.2, at[1] - 1.4, at[2] + a.sin() * 3.2];
                if let Some(plank) = Prop::spawn(
                    host, dimension, Body::Block("minecraft:spruce_planks"), foot, [0.0, 0.0],
                    Pose::block([0.35, 2.4, 0.9]).turned(shape::quat([0.0, 1.0, 0.0], a as f32)),
                    Style::glowing(BRINE as i32).glide(8),
                ) {
                    plank.glide(host, [foot[0], at[1] + 1.2, foot[2]], None);
                    self.planks.push(plank);
                }
            }
        }
        if t == 16 {
            if let Some(heart) = Prop::spawn(
                host, dimension, Body::Item("minecraft:heart_of_the_sea"),
                [at[0], at[1] + 5.5, at[2]], [0.0, 0.0],
                Pose::sized(1.0), Style::glowing(BRINE as i32).glide(10),
            ) {
                heart.glide(host, [at[0], at[1] + 2.2, at[2]], None);
                self.heart = Some(heart);
            }
            let pose = Pose::sized(1.8).turned(shape::quat([0.0, 0.0, 1.0], std::f32::consts::PI));
            if let Some(trident) = Prop::spawn(
                host, dimension, Body::Item("minecraft:trident"),
                [at[0] + 2.2, at[1] + 3.4, at[2]], [0.0, 0.0],
                pose, Style::glowing(BRASS as i32).glide(5),
            ) {
                self.trident = Some(trident);
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 2.0, at[2]], radius: 5.2, height: 4.5, ticks: 64, arms: 5, inward: true, look: Look::tinted(Pt::Bubble, BRINE), t: 0 },
            );
        }
        if t >= 18 && t % 2 == 0 && t < 84 {
            let k = ((t - 18) as f64 / 66.0).clamp(0.0, 1.0);
            if let Some(trident) = &self.trident {
                let a = t as f64 * 0.13;
                let r = 2.4 - k * 0.8;
                trident.glide(host, [at[0] + a.cos() * r, at[1] + 2.0 + (a * 0.7).sin() * 0.4, at[2] + a.sin() * r], Some([t as f32 * 24.0, 0.0]));
            }
            if t % 8 == 0 {
                look::puff(host, level, &Look::tinted(Pt::Splash, BRINE).spread(0.7, 0.5, 0.7).speed(0.05).count(5), [at[0], at[1] + 2.0, at[2]], Tier::Ambient);
            }
            if t % 12 == 0
                && let Some(heart) = &mut self.heart
            {
                heart.pose(host, Pose::sized(1.0 + k as f32 * 0.4), 6, Tier::Show);
            }
        }
        if t == 84 {
            self.sound = Some(Playing::new(CREW));
            let core = [at[0], at[1] + 2.2, at[2]];
            look::puff(host, level, &Look::tinted(Pt::Splash, BRINE).spread(1.5, 1.4, 1.5).speed(0.14).count(36), core, Tier::Show);
            look::puff(host, level, &Look::dust(BRASS, 1.6).spread(1.3, 1.3, 1.3).count(26), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 7.0, 22, Look::tinted(Pt::Splash, BRINE)));
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, at)
        {
            self.sound = None;
        }
    }

    fn finale(&mut self, host: &mut dyn ServerHost, level: LevelRef, _dimension: &str, _boss: Option<u32>, _rng: &mut Rng) {
        let at = [self.at[0], self.at[1] + 1.8, self.at[2]];
        look::puff(host, level, &Look::tinted(Pt::Splash, BRINE).spread(1.2, 1.2, 1.2).speed(0.1).count(26), at, Tier::Show);
        sound::play(host, level, "entity.drowned.ambient", at, 5.0, 0.6, Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for plank in self.planks.drain(..) {
            plank.remove(host);
        }
        if let Some(trident) = self.trident.take() {
            trident.remove(host);
        }
        if let Some(heart) = self.heart.take() {
            heart.remove(host);
        }
    }
}

/// The Fleet Answers, as a `Kit::rite` constructor.
pub fn fleet_answers(at: P) -> Box<dyn RiteShow> {
    Box::new(FleetAnswers::new(at))
}
