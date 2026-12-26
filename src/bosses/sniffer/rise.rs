//! The Rootkeeper's second wind (**The First Root**): a giant mangrove root erupts out of the
//! earth over the mark, seed pods and relics orbit it, and the green breaks out in a wave.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::P;
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::phases::Prelude;

const EARTH: u32 = 0xB08050;
const GREEN: u32 = 0x7CC850;
const PALE: u32 = 0xD8F0B0;

const TICKS: i32 = 70;
const OPEN: Score = &[
    hit(0, "entity.sniffer.ambient", 0.45, 4.5),
    roll(2, "block.rooted_dirt.place", 0.6, 3.5, 4, 7, 0.05),
    hit(30, "entity.sniffer.searching", 0.55, 4.5),
];
const BURST: Score = &[
    hit(0, "block.rooted_dirt.break", 0.55, 5.0),
    hit(0, "entity.sniffer.hurt", 0.5, 5.0),
    roll(2, "block.moss.break", 0.6, 4.5, 4, 2, 0.07),
];

pub struct FirstRoot {
    at: [f64; 3],
    root: Option<Prop>,
    pods: Vec<Prop>,
    sound: Option<Playing>,
}

impl FirstRoot {
    pub fn new() -> Self {
        Self { at: [0.0; 3], root: None, pods: Vec::new(), sound: None }
    }
    fn pod_at(&self, i: usize, t: i32) -> P {
        let a = i as f64 / 5.0 * std::f64::consts::TAU + t as f64 * 0.1;
        let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
        let r = 3.8 - k * 2.6;
        [self.at[0] + a.cos() * r, self.at[1] + 2.6 + k * 0.5, self.at[2] + a.sin() * r]
    }
}

impl Prelude for FirstRoot {
    fn ticks(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, dimension: &str, level: LevelRef, at: [f64; 3], t: i32) {
        if t == 0 {
            self.at = [at[0], at[1] - 0.2, at[2]];
            self.sound = Some(Playing::new(OPEN));
            if let Some(root) = Prop::spawn(
                host, dimension, Body::Block("minecraft:mangrove_roots"),
                [at[0], at[1] - 2.2, at[2]], [0.0, 0.0],
                Pose::block([1.4, 3.2, 1.4]), Style::glowing(EARTH as i32).glide(12),
            ) {
                root.glide(host, [at[0], at[1] + 0.2, at[2]], None);
                self.root = Some(root);
            }
            for i in 0..5 {
                let a = i as f64 / 5.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 3.8, at[1] + 2.6, at[2] + a.sin() * 3.8];
                if let Some(pod) = Prop::spawn(
                    host, dimension, Body::Item("minecraft:pitcher_pod"), spot, [0.0, 0.0],
                    Pose::sized(0.7), Style::glowing(GREEN as i32).glide(5),
                ) {
                    self.pods.push(pod);
                }
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 1.8, at[2]], radius: 5.0, height: 4.0, ticks: 62, arms: 5, inward: true, look: Look::block("minecraft:moss_block"), t: 0 },
            );
        }
        if t >= 2 && t % 2 == 0 && t < 62 {
            let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
            for (i, pod) in self.pods.iter().enumerate() {
                pod.glide(host, self.pod_at(i, t), Some([t as f32 * 28.0 + i as f32 * 52.0, 0.0]));
            }
            if t % 8 == 0 {
                look::puff(host, level, &Look::block("minecraft:moss_block").spread(0.8, 0.5, 0.8).speed(0.06).count(5), [at[0], at[1] + 0.6, at[2]], Tier::Ambient);
            }
            if t % 12 == 0
                && let Some(root) = &mut self.root
            {
                let grow = 1.0 + k as f32 * 0.25;
                root.pose(host, Pose::block([1.4 * grow, 3.2, 1.4 * grow]), 6, Tier::Show);
            }
        }
        if t == 62 {
            self.sound = Some(Playing::new(BURST));
            let core = [at[0], at[1] + 1.8, at[2]];
            look::puff(host, level, &Look::block("minecraft:moss_block").spread(1.4, 1.3, 1.4).speed(0.14).count(34), core, Tier::Show);
            look::puff(host, level, &Look::dust(GREEN, 1.7).spread(1.4, 1.3, 1.4).count(32), core, Tier::Show);
            look::puff(host, level, &Look::dust(PALE, 1.4).spread(1.2, 1.2, 1.2).count(24), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 6.5, 22, Look::block("minecraft:moss_block")));
            sound::play(host, level, "entity.sniffer.ambient", core, 5.0, 0.6, Tier::Show);
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 1.4, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(root) = self.root.take() {
            root.remove(host);
        }
        for pod in self.pods.drain(..) {
            pod.remove(host);
        }
    }
}
