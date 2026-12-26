//! The Wailing Ghast's second wind: a block of crying obsidian rises over the mark while its
//! tears rain back into it and a wail climbs into one white burst.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Shockwave, Vortex};
use crate::common::phases::Prelude;

const TEAR: u32 = 0x6FD0FF;
const WHITE: u32 = 0xFFFFFF;

const TICKS: i32 = 70;
const OPEN: Score = &[
    hit(0, "entity.ghast.ambient", 0.4, 4.5),
    roll(2, "entity.ghast.moan", 0.5, 3.5, 3, 10, 0.04),
    hit(34, "entity.ghast.warn", 0.5, 4.5),
];
const BURST: Score = &[
    hit(0, "entity.ghast.scream", 0.5, 5.0),
    hit(0, "entity.ghast.shoot", 0.5, 5.0),
    roll(2, "entity.ghast.affectionate_scream", 0.5, 4.0, 4, 2, 0.07),
];

pub struct EndlessCry {
    at: [f64; 3],
    obsidian: Option<Prop>,
    tears: Vec<Prop>,
    sound: Option<Playing>,
}

impl EndlessCry {
    pub fn new() -> Self {
        Self { at: [0.0; 3], obsidian: None, tears: Vec::new(), sound: None }
    }

    fn tear_at(&self, i: usize, t: i32) -> [f64; 3] {
        let a = i as f64 / 6.0 * std::f64::consts::TAU + t as f64 * 0.1;
        let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
        let r = 4.4 - k * 3.6;
        [
            self.at[0] + a.cos() * r,
            self.at[1] + 4.8 - k * 2.4 + (i % 2) as f64 * 0.5,
            self.at[2] + a.sin() * r,
        ]
    }
}

impl Prelude for EndlessCry {
    fn ticks(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, dimension: &str, level: LevelRef, at: [f64; 3], t: i32) {
        if t == 0 {
            self.at = [at[0], at[1] - 0.2, at[2]];
            self.sound = Some(Playing::new(OPEN));
            if let Some(block) = Prop::spawn(
                host, dimension, Body::Block("minecraft:crying_obsidian"),
                [at[0], at[1] - 1.6, at[2]], [0.0, 0.0],
                Pose::block_centred([0.9, 0.9, 0.9]),
                Style::glowing(TEAR as i32).glide(12),
            ) {
                block.glide(host, [at[0], at[1] + 2.2, at[2]], None);
                self.obsidian = Some(block);
            }
            for i in 0..6 {
                let a = i as f64 / 6.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 4.4, at[1] + 4.8, at[2] + a.sin() * 4.4];
                if let Some(tear) = Prop::spawn(
                    host, dimension, Body::Item("minecraft:ghast_tear"), spot, [0.0, 0.0],
                    Pose::sized(0.8), Style::glowing(WHITE as i32).glide(5),
                ) {
                    self.tears.push(tear);
                }
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 2.2, at[2]], radius: 5.0, height: 4.5, ticks: 62, arms: 6, inward: true, look: Look::of(Pt::DragonBreath), t: 0 },
            );
        }
        if t >= 2 && t % 2 == 0 && t < 62 {
            let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
            for (i, tear) in self.tears.iter().enumerate() {
                tear.glide(host, self.tear_at(i, t), Some([t as f32 * 26.0 + i as f32 * 45.0, 0.0]));
            }
            if t % 8 == 0 {
                look::puff(host, level, &Look::tinted(Pt::Portal, TEAR).spread(0.5, 0.5, 0.5).speed(0.04).count(4), [at[0], at[1] + 2.2, at[2]], Tier::Ambient);
            }
            if t % 10 == 0
                && let Some(block) = &mut self.obsidian
            {
                let grow = 0.9 + k as f32 * 0.35 + ((t / 10) % 2) as f32 * 0.08;
                block.pose(host, Pose::block_centred([grow; 3]), 6, Tier::Show);
            }
        }
        if t == 62 {
            self.sound = Some(Playing::new(BURST));
            let core = [at[0], at[1] + 2.4, at[2]];
            stage::play(host, dimension, Column::new([at[0], at[1] + 0.1, at[2]], 7.0, 1.2, 22, 10, Look::tinted(Pt::Flash, WHITE)));
            look::puff(host, level, &Look::of(Pt::SonicBoom).spread(0.4, 0.4, 0.4).count(3), core, Tier::Show);
            look::puff(host, level, &Look::dust(TEAR, 1.6).spread(1.4, 1.2, 1.4).count(30), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 7.0, 22, Look::dust(WHITE, 1.4)));
            sound::play(host, level, "entity.ghast.scream", core, 5.0, 0.6, Tier::Show);
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 2.2, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(block) = self.obsidian.take() {
            block.remove(host);
        }
        for tear in self.tears.drain(..) {
            tear.remove(host);
        }
    }
}
