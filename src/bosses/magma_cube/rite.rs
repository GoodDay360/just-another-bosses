//! The Molten Cube's rite: **The Core Forms**. Basalt posts rise around the altar, magma
//! cream globs circle in and fuse over a growing magma block, lava pops under it, and the
//! core bursts into a ring of flame.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::P;
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::kit::RiteShow;
use crate::common::rng::Rng;

const AMBER: u32 = 0xFFA020;
const HOT: u32 = 0xFF5A1A;
const PALE: u32 = 0xFFE8B0;

const TICKS: i32 = 102;
const OPEN: Score = &[
    hit(0, "entity.magma_cube.squish", 0.5, 4.5),
    roll(2, "block.basalt.place", 0.6, 3.5, 4, 7, 0.05),
    hit(18, "block.lava.pop", 0.6, 4.0),
];
const FUSE: Score = &[
    roll(0, "block.lava.pop", 0.6, 4.0, 5, 5, 0.06),
    hit(14, "entity.magma_cube.jump", 0.5, 4.5),
    hit(28, "block.lava.extinguish", 0.6, 4.0),
];

pub struct CoreForms {
    at: P,
    posts: Vec<Prop>,
    globs: Vec<Prop>,
    core: Option<Prop>,
    sound: Option<Playing>,
}

impl CoreForms {
    pub fn new(at: P) -> Self {
        Self { at: [at[0], at[1] - 0.6, at[2]], posts: Vec::new(), globs: Vec::new(), core: None, sound: None }
    }

    fn glob_at(&self, i: usize, t: i32) -> P {
        let a = i as f64 / 5.0 * std::f64::consts::TAU + t as f64 * 0.14;
        let k = ((t - 18) as f64 / 60.0).clamp(0.0, 1.0);
        let r = 4.4 - k * 3.4;
        [self.at[0] + a.cos() * r, self.at[1] + 3.4 - k * 1.6, self.at[2] + a.sin() * r]
    }
}

impl RiteShow for CoreForms {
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
                    host, dimension, Body::Block("minecraft:basalt"), foot, [0.0, 0.0],
                    Pose::block([0.5, 2.2, 0.5]), Style::glowing(AMBER as i32).glide(8),
                ) {
                    post.glide(host, [foot[0], at[1] + 1.1, foot[2]], None);
                    self.posts.push(post);
                }
            }
        }
        if t == 18 {
            for i in 0..5 {
                let a = i as f64 / 5.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 4.4, at[1] + 3.4, at[2] + a.sin() * 4.4];
                if let Some(glob) = Prop::spawn(
                    host, dimension, Body::Item("minecraft:magma_cream"), spot, [0.0, 0.0],
                    Pose::sized(0.85), Style::glowing(AMBER as i32).glide(5),
                ) {
                    self.globs.push(glob);
                }
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 1.8, at[2]], radius: 5.0, height: 4.0, ticks: 64, arms: 5, inward: true, look: Look::of(Pt::Lava), t: 0 },
            );
        }
        if t == 34 {
            if let Some(core) = Prop::spawn(
                host, dimension, Body::Block("minecraft:magma_block"),
                [at[0], at[1] - 1.4, at[2]], [0.0, 0.0],
                Pose::block_centred([0.85; 3]), Style::glowing(HOT as i32).glide(14),
            ) {
                core.glide(host, [at[0], at[1] + 1.8, at[2]], None);
                self.core = Some(core);
            }
        }
        if t >= 18 && t % 2 == 0 && t < 84 {
            for (i, glob) in self.globs.iter().enumerate() {
                glob.glide(host, self.glob_at(i, t), Some([t as f32 * 28.0 + i as f32 * 52.0, 0.0]));
            }
            if t % 8 == 0 {
                look::puff(host, level, &Look::of(Pt::Lava).spread(0.6, 0.4, 0.6).speed(0.05).count(5), [at[0], at[1] + 1.8, at[2]], Tier::Ambient);
            }
            if t % 12 == 0
                && let Some(core) = &mut self.core
            {
                let grow = 0.85 + ((t - 34) as f32 / 50.0).clamp(0.0, 1.0) * 0.4 + ((t / 12) % 2) as f32 * 0.08;
                core.pose(host, Pose::block_centred([grow; 3]), 6, Tier::Show);
            }
        }
        if t == 84 {
            self.sound = Some(Playing::new(FUSE));
            let core = [at[0], at[1] + 1.8, at[2]];
            look::puff(host, level, &Look::of(Pt::Lava).spread(1.4, 1.2, 1.4).speed(0.14).count(34), core, Tier::Show);
            look::puff(host, level, &Look::dust(PALE, 1.6).spread(1.2, 1.2, 1.2).count(26), core, Tier::Show);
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
        look::puff(host, level, &Look::of(Pt::Flame).spread(1.0, 1.2, 1.0).speed(0.1).count(24), at, Tier::Show);
        sound::play(host, level, "entity.magma_cube.squish", at, 5.0, 0.5, Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for post in self.posts.drain(..) {
            post.remove(host);
        }
        for glob in self.globs.drain(..) {
            glob.remove(host);
        }
        if let Some(core) = self.core.take() {
            core.remove(host);
        }
    }
}

/// The Core Forms, as a `Kit::rite` constructor.
pub fn core_forms(at: P) -> Box<dyn RiteShow> {
    Box::new(CoreForms::new(at))
}
