//! The Bogged Archer's second wind: mangrove roots claw up out of the fen around a giant
//! arrow that descends point-down, while mud and spores spiral into it.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::phases::Prelude;

const MOSS: u32 = 0x5E8C4A;
const BILE: u32 = 0xD8E04A;

const TICKS: i32 = 70;
const OPEN: Score = &[
    hit(0, "entity.bogged.ambient", 0.55, 4.5),
    roll(2, "block.mud.place", 0.6, 3.5, 4, 7, 0.05),
    hit(28, "item.goat_horn.sound.4", 0.6, 4.0),
];
const BURST: Score = &[
    hit(0, "block.mud.break", 0.5, 5.0),
    hit(0, "entity.bogged.ambient", 0.55, 5.0),
    roll(2, "block.mangrove_roots.break", 0.55, 4.0, 4, 2, 0.07),
];

pub struct SunkenOath {
    at: [f64; 3],
    arrow: Option<Prop>,
    roots: Vec<Prop>,
    sound: Option<Playing>,
}

impl SunkenOath {
    pub fn new() -> Self {
        Self { at: [0.0; 3], arrow: None, roots: Vec::new(), sound: None }
    }
}

impl Prelude for SunkenOath {
    fn ticks(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, dimension: &str, level: LevelRef, at: [f64; 3], t: i32) {
        if t == 0 {
            self.at = [at[0], at[1] - 0.2, at[2]];
            self.sound = Some(Playing::new(OPEN));
            let pose = Pose::sized(1.9).turned(crate::common::cine::shape::quat([0.0, 0.0, 1.0], std::f32::consts::PI));
            if let Some(arrow) = Prop::spawn(
                host, dimension, Body::Item("minecraft:spectral_arrow"),
                [at[0], at[1] + 7.0, at[2]], [0.0, 0.0], pose,
                Style::glowing(BILE as i32).glide(14),
            ) {
                arrow.glide(host, [at[0], at[1] + 1.9, at[2]], None);
                self.arrow = Some(arrow);
            }
            // Root arcs claw up from the ground in a ring.
            for i in 0..8 {
                let a = i as f64 / 8.0 * std::f64::consts::TAU;
                let foot = [at[0] + a.cos() * 3.4, at[1] - 1.6, at[2] + a.sin() * 3.4];
                if let Some(root) = Prop::spawn(
                    host, dimension, Body::Block("minecraft:mangrove_roots"),
                    foot, [0.0, 0.0],
                    Pose::block([0.5, 2.0, 0.5]).turned(crate::common::cine::shape::quat([0.0, 0.0, 1.0], -0.35 * (i as f32 % 2.0 * 2.0 - 1.0))),
                    Style::glowing(MOSS as i32).glide(7),
                ) {
                    root.glide(host, [foot[0], at[1] + 0.7, foot[2]], None);
                    self.roots.push(root);
                }
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 1.8, at[2]], radius: 5.0, height: 4.5, ticks: 62, arms: 6, inward: true, look: Look::block("minecraft:mud"), t: 0 },
            );
        }
        if t >= 2 && t % 2 == 0 && t < 62 {
            let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
            for (i, root) in self.roots.iter().enumerate() {
                let a = i as f64 / 8.0 * std::f64::consts::TAU;
                let r = 3.4 - k * 2.3;
                root.glide(host, [at[0] + a.cos() * r, at[1] + 0.7 + k * 0.6, at[2] + a.sin() * r], None);
            }
            if t % 8 == 0 {
                look::puff(host, level, &Look::tinted(Pt::Spore, MOSS).spread(0.8, 0.6, 0.8).speed(0.05).count(6), [at[0], at[1] + 1.8, at[2]], Tier::Ambient);
            }
            if t % 10 == 0
                && let Some(arrow) = &mut self.arrow
            {
                arrow.pose(host, Pose::sized(1.9 + k as f32 * 0.4).turned(crate::common::cine::shape::quat([0.0, 0.0, 1.0], std::f32::consts::PI)), 6, Tier::Show);
            }
        }
        if t == 62 {
            self.sound = Some(Playing::new(BURST));
            let core = [at[0], at[1] + 1.8, at[2]];
            look::puff(host, level, &Look::block("minecraft:mud").spread(1.4, 1.2, 1.4).speed(0.14).count(32), core, Tier::Show);
            look::puff(host, level, &Look::dust(BILE, 1.6).spread(1.2, 1.2, 1.2).count(26), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 6.5, 22, Look::dust(MOSS, 1.4)));
            sound::play(host, level, "entity.bogged.ambient", core, 5.0, 0.6, Tier::Show);
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 1.8, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(arrow) = self.arrow.take() {
            arrow.remove(host);
        }
        for root in self.roots.drain(..) {
            root.remove(host);
        }
    }
}
