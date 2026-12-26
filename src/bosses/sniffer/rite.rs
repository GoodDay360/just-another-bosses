//! The Rootkeeper's rite: **The Roots Wake**. Rooted dirt and moss push up around the altar,
//! a sniffer egg floats down into the middle and mangrove roots coil up to hold it until the
//! green breaks out.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::P;
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::kit::RiteShow;
use crate::common::rng::Rng;

const EARTH: u32 = 0xB08050;
const GREEN: u32 = 0x7CC850;
const PALE: u32 = 0xD8F0B0;

const TICKS: i32 = 100;
const OPEN: Score = &[
    hit(0, "entity.sniffer.ambient", 0.45, 4.5),
    roll(2, "block.rooted_dirt.place", 0.6, 3.5, 4, 7, 0.05),
    hit(20, "block.moss.place", 0.6, 3.5),
];
const ROOT: Score = &[
    roll(0, "entity.sniffer.step", 0.45, 4.0, 4, 7, 0.04),
    hit(16, "entity.sniffer.scenting", 0.55, 4.5),
    hit(30, "entity.sniffer.searching", 0.55, 4.5),
];

pub struct RootsWake {
    at: P,
    posts: Vec<Prop>,
    roots: Vec<Prop>,
    egg: Option<Prop>,
    sound: Option<Playing>,
}

impl RootsWake {
    pub fn new(at: P) -> Self {
        Self { at: [at[0], at[1] - 0.6, at[2]], posts: Vec::new(), roots: Vec::new(), egg: None, sound: None }
    }
}

impl RiteShow for RootsWake {
    fn length(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, dimension: &str, t: i32, _rng: &mut Rng) {
        let at = self.at;
        if t == 0 {
            self.sound = Some(Playing::new(OPEN));
            for i in 0..4 {
                let a = i as f64 / 4.0 * std::f64::consts::TAU + 0.4;
                let foot = [at[0] + a.cos() * 3.1, at[1] - 1.4, at[2] + a.sin() * 3.1];
                let body = if i % 2 == 0 { Body::Block("minecraft:rooted_dirt") } else { Body::Block("minecraft:moss_block") };
                if let Some(p) = Prop::spawn(
                    host, dimension, body, foot, [0.0, 0.0],
                    Pose::block([0.55, 2.2, 0.55]), Style::glowing(EARTH as i32).glide(8),
                ) {
                    p.glide(host, [foot[0], at[1] + 1.1, foot[2]], None);
                    self.posts.push(p);
                }
            }
        }
        if t == 16 {
            if let Some(egg) = Prop::spawn(
                host, dimension, Body::Item("minecraft:sniffer_egg"),
                [at[0], at[1] + 6.0, at[2]], [0.0, 0.0],
                Pose::sized(1.2), Style::glowing(PALE as i32).glide(14),
            ) {
                egg.glide(host, [at[0], at[1] + 2.4, at[2]], None);
                self.egg = Some(egg);
            }
        }
        if t == 30 {
            for i in 0..5 {
                let a = i as f64 / 5.0 * std::f64::consts::TAU;
                let foot = [at[0] + a.cos() * 2.2, at[1] - 1.2, at[2] + a.sin() * 2.2];
                if let Some(root) = Prop::spawn(
                    host, dimension, Body::Block("minecraft:mangrove_roots"), foot, [0.0, 0.0],
                    Pose::block([0.4, 1.8, 0.4]), Style::glowing(GREEN as i32).glide(7),
                ) {
                    root.glide(host, [foot[0], at[1] + 0.9, foot[2]], None);
                    self.roots.push(root);
                }
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 1.8, at[2]], radius: 4.8, height: 4.0, ticks: 54, arms: 5, inward: true, look: Look::block("minecraft:moss_block"), t: 0 },
            );
        }
        if t >= 32 && t % 6 == 0 && t < 84 {
            let k = ((t - 32) as f64 / 52.0).clamp(0.0, 1.0);
            look::puff(host, level, &Look::block("minecraft:moss_block").spread(0.8, 0.4, 0.8).speed(0.06).count(5), [at[0], at[1] + 0.3, at[2]], Tier::Ambient);
            look::puff(host, level, &Look::dust(GREEN, 1.3).spread(0.6, 0.5, 0.6).speed(0.05).count(4), [at[0], at[1] + 2.4, at[2]], Tier::Ambient);
            if t % 12 == 0
                && let Some(egg) = &mut self.egg
            {
                egg.pose(host, Pose::sized(1.2 + k as f32 * 0.3), 6, Tier::Show);
            }
        }
        if t == 84 {
            self.sound = Some(Playing::new(ROOT));
            let core = [at[0], at[1] + 2.4, at[2]];
            look::puff(host, level, &Look::block("minecraft:moss_block").spread(1.4, 1.2, 1.4).speed(0.13).count(34), core, Tier::Show);
            look::puff(host, level, &Look::dust(GREEN, 1.6).spread(1.4, 1.3, 1.4).count(32), core, Tier::Show);
            look::puff(host, level, &Look::dust(PALE, 1.4).spread(1.2, 1.2, 1.2).count(24), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 7.0, 22, Look::block("minecraft:moss_block")));
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, at)
        {
            self.sound = None;
        }
    }

    fn finale(&mut self, host: &mut dyn ServerHost, level: LevelRef, _dimension: &str, _boss: Option<u32>, _rng: &mut Rng) {
        let at = [self.at[0], self.at[1] + 1.6, self.at[2]];
        look::puff(host, level, &Look::dust(GREEN, 1.6).spread(1.2, 1.2, 1.2).speed(0.1).count(26), at, Tier::Show);
        sound::play(host, level, "entity.sniffer.ambient", at, 5.0, 0.6, Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for p in self.posts.drain(..) {
            p.remove(host);
        }
        for r in self.roots.drain(..) {
            r.remove(host);
        }
        if let Some(egg) = self.egg.take() {
            egg.remove(host);
        }
    }
}

/// The Roots Wake, as a `Kit::rite` constructor.
pub fn roots_wake(at: P) -> Box<dyn RiteShow> {
    Box::new(RootsWake::new(at))
}
