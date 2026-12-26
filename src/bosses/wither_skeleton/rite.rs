//! The Cinder Knight's rites: **The Oath Rekindles** (summoning) and **The Oath Unbroken**
//! (the second phase rising).
//!
//! The Oath Rekindles: blackstone posts drive up around the altar, soul fire pours in, three
//! wither skulls circle the middle and fuse into one over a sword planted point-down; blight
//! green fire bursts along the ground as the Knight takes his post.
//! The Oath Unbroken: his blight line burns across the ground, the sword rises out of it, the
//! skulls wheel back into place and the line collapses in a burst of flame.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Shockwave, Vortex};
use crate::common::kit::RiteShow;
use crate::common::phases::Prelude;
use crate::common::rng::Rng;

const BLIGHT: u32 = 0x7ED957;
const PALE: u32 = 0xE8F0D8;

const RITE_TICKS: i32 = 104;
const RITE_OPEN: Score = &[
    hit(0, "entity.wither_skeleton.ambient", 0.55, 4.5),
    roll(4, "block.blackstone.place", 0.55, 3.5, 5, 7, 0.05),
    hit(16, "block.soul_sand.place", 0.5, 4.0),
];
const RITE_FUSE: Score = &[
    roll(0, "entity.wither.spawn", 0.5, 3.0, 3, 10, 0.06),
    hit(16, "item.armor.equip_iron", 0.6, 3.5),
    hit(30, "item.goat_horn.sound.7", 0.5, 4.5),
];
const RITE_BURST: Score = &[
    hit(0, "entity.wither_skeleton.hurt", 0.5, 5.0),
    hit(0, "block.blastfurnace.firecharge", 0.6, 4.5),
    roll(2, "block.fire.ambient", 0.5, 4.0, 4, 3, 0.06),
];

pub struct OathRekindles {
    at: P,
    posts: Vec<Prop>,
    skulls: Vec<Prop>,
    sword: Option<Prop>,
    sound: Option<Playing>,
}

impl OathRekindles {
    pub fn new(at: P) -> Self {
        Self {
            at: [at[0], at[1] - 0.6, at[2]],
            posts: Vec::new(),
            skulls: Vec::new(),
            sword: None,
            sound: None,
        }
    }

    fn skull_at(&self, i: usize, t: i32) -> P {
        let a = i as f64 / 3.0 * std::f64::consts::TAU + t as f64 * 0.1;
        let r = 3.4 - ((t - 24) as f64 / 48.0).clamp(0.0, 1.0) * 3.0;
        [
            self.at[0] + a.cos() * r,
            self.at[1] + 3.2 - ((t - 24) as f64 / 48.0).clamp(0.0, 1.0) * 1.0,
            self.at[2] + a.sin() * r,
        ]
    }
}

impl RiteShow for OathRekindles {
    fn length(&self) -> i32 {
        RITE_TICKS
    }

    fn tick(
        &mut self,
        host: &mut dyn ServerHost,
        level: LevelRef,
        dimension: &str,
        t: i32,
        _rng: &mut Rng,
    ) {
        let at = self.at;
        if t == 0 {
            self.sound = Some(Playing::new(RITE_OPEN));
            for i in 0..6 {
                let a = i as f64 / 6.0 * std::f64::consts::TAU + 0.3;
                let foot = [at[0] + a.cos() * 3.1, at[1] - 1.4, at[2] + a.sin() * 3.1];
                if let Some(post) = Prop::spawn(
                    host,
                    dimension,
                    Body::Block("minecraft:blackstone"),
                    foot,
                    [0.0, 0.0],
                    Pose::block([0.5, 2.4, 0.5]),
                    Style::glowing(BLIGHT as i32).glide(8),
                ) {
                    post.glide(host, [foot[0], at[1] + 1.2, foot[2]], None);
                    self.posts.push(post);
                }
            }
        }
        if t == 16 {
            stage::play(
                host,
                dimension,
                Vortex {
                    center: [at[0], at[1] + 1.4, at[2]],
                    radius: 4.8,
                    height: 4.5,
                    ticks: 68,
                    arms: 5,
                    inward: true,
                    look: Look::of(Pt::SoulFlame),
                    t: 0,
                },
            );
            let ring = shape::ring([at[0], at[1] + 0.2, at[2]], 2.8, 24, 0.0);
            look::draw(host, level, &Look::dust(BLIGHT, 1.3), &ring, Tier::Show);
        }
        if t == 24 {
            for i in 0..3 {
                let a = i as f64 / 3.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 3.4, at[1] + 3.2, at[2] + a.sin() * 3.4];
                if let Some(skull) = Prop::spawn(
                    host,
                    dimension,
                    Body::Item("minecraft:wither_skeleton_skull"),
                    spot,
                    [0.0, 0.0],
                    Pose::sized(1.1),
                    Style::glowing(BLIGHT as i32).glide(5),
                ) {
                    self.skulls.push(skull);
                }
            }
        }
        if (24..=72).contains(&t) && t % 2 == 0 {
            for (i, skull) in self.skulls.iter().enumerate() {
                skull.glide(host, self.skull_at(i, t), Some([t as f32 * 24.0 + i as f32 * 60.0, 0.0]));
            }
        }
        if t == 44 {
            // The sword plants itself point-down in the middle.
            let high = [at[0], at[1] + 6.0, at[2]];
            let pose = Pose::sized(1.9).turned(shape::quat([0.0, 0.0, 1.0], std::f32::consts::PI));
            if let Some(sword) = Prop::spawn(
                host,
                dimension,
                Body::Item("minecraft:iron_sword"),
                high,
                [0.0, 0.0],
                pose,
                Style::glowing(PALE as i32).glide(10),
            ) {
                sword.glide(host, [at[0], at[1] + 1.7, at[2]], None);
                self.sword = Some(sword);
            }
        }
        if t == 72 {
            self.sound = Some(Playing::new(RITE_FUSE));
            let core = [at[0], at[1] + 1.7, at[2]];
            look::puff(host, level, &Look::of(Pt::SoulFlame).spread(1.0, 1.0, 1.0).speed(0.1).count(24), core, Tier::Show);
            look::puff(host, level, &Look::dust(BLIGHT, 1.5).spread(1.0, 1.0, 1.0).count(20), core, Tier::Show);
            stage::play(
                host,
                dimension,
                Column::new([at[0], at[1] + 0.1, at[2]], 3.4, 0.6, 22, 12, Look::of(Pt::SoulFlame)),
            );
        }
        if t == 90 {
            self.sound = Some(Playing::new(RITE_BURST));
            let core = [at[0], at[1] + 1.7, at[2]];
            look::puff(host, level, &Look::of(Pt::SoulFlame).spread(1.3, 1.2, 1.3).speed(0.15).count(34), core, Tier::Show);
            look::puff(host, level, &Look::dust(BLIGHT, 1.6).spread(1.2, 1.2, 1.2).count(26), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 7.0, 22, Look::of(Pt::SoulFlame)));
            for skull in self.skulls.drain(..) {
                skull.remove(host);
            }
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, at)
        {
            self.sound = None;
        }
    }

    fn finale(
        &mut self,
        host: &mut dyn ServerHost,
        level: LevelRef,
        _dimension: &str,
        _boss: Option<u32>,
        _rng: &mut Rng,
    ) {
        let at = [self.at[0], self.at[1] + 1.6, self.at[2]];
        look::puff(host, level, &Look::of(Pt::SoulFlame).spread(1.0, 1.2, 1.0).speed(0.1).count(26), at, Tier::Show);
        look::puff(host, level, &Look::dust(BLIGHT, 1.4).spread(1.0, 1.2, 1.0).count(20), at, Tier::Show);
        sound::play(host, level, "entity.wither_skeleton.ambient", at, 5.0, 0.5, Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for post in self.posts.drain(..) {
            post.remove(host);
        }
        for skull in self.skulls.drain(..) {
            skull.remove(host);
        }
        if let Some(sword) = self.sword.take() {
            sword.remove(host);
        }
    }
}

// --- The Oath Unbroken -----------------------------------------------------------------------

const RISE_TICKS: i32 = 70;
const RISE_OPEN: Score = &[
    hit(0, "entity.wither_skeleton.ambient", 0.55, 4.5),
    roll(2, "block.fire.ambient", 0.5, 3.5, 4, 8, 0.05),
    hit(30, "item.goat_horn.sound.7", 0.5, 4.5),
];
const RISE_BURST: Score = &[
    hit(0, "entity.wither_skeleton.hurt", 0.5, 5.0),
    hit(0, "block.blastfurnace.firecharge", 0.6, 4.5),
    roll(2, "entity.wither.spawn", 0.5, 4.0, 3, 3, 0.08),
];

pub struct OathUnbroken {
    at: P,
    sword: Option<Prop>,
    skulls: Vec<Prop>,
    sound: Option<Playing>,
}

impl OathUnbroken {
    pub fn new() -> Self {
        Self {
            at: [0.0; 3],
            sword: None,
            skulls: Vec::new(),
            sound: None,
        }
    }

    fn skull_at(&self, i: usize, t: i32) -> P {
        let a = i as f64 / 3.0 * std::f64::consts::TAU - t as f64 * 0.12;
        let r = 2.0 + (t as f64 / RISE_TICKS as f64) * 1.6;
        [
            self.at[0] + a.cos() * r,
            self.at[1] + 2.2 + (i as f64 % 2.0) * 0.6,
            self.at[2] + a.sin() * r,
        ]
    }
}

impl Prelude for OathUnbroken {
    fn ticks(&self) -> i32 {
        RISE_TICKS
    }

    fn tick(
        &mut self,
        host: &mut dyn ServerHost,
        dimension: &str,
        level: LevelRef,
        at: [f64; 3],
        t: i32,
    ) {
        if t == 0 {
            self.at = [at[0], at[1] - 0.2, at[2]];
            self.sound = Some(Playing::new(RISE_OPEN));
            // The blight line burns across the ground in front.
            let from = shape::ahead([at[0], at[1] + 0.15, at[2]], [0.0, 1.0], -6.0);
            let to = shape::ahead([at[0], at[1] + 0.15, at[2]], [0.0, 1.0], 6.0);
            let line = shape::line(from, to, 22);
            look::draw(host, level, &Look::dust(BLIGHT, 1.4), &line, Tier::Show);
            stage::play(
                host,
                dimension,
                Vortex {
                    center: [at[0], at[1] + 1.4, at[2]],
                    radius: 5.0,
                    height: 4.5,
                    ticks: 62,
                    arms: 5,
                    inward: true,
                    look: Look::of(Pt::SoulFlame),
                    t: 0,
                },
            );
            let pose = Pose::sized(1.8).turned(shape::quat([0.0, 0.0, 1.0], std::f32::consts::PI));
            if let Some(sword) = Prop::spawn(
                host,
                dimension,
                Body::Item("minecraft:iron_sword"),
                [at[0], at[1] - 1.4, at[2]],
                [0.0, 0.0],
                pose,
                Style::glowing(PALE as i32).glide(12),
            ) {
                sword.glide(host, [at[0], at[1] + 1.7, at[2]], None);
                self.sword = Some(sword);
            }
            for i in 0..3 {
                let a = i as f64 / 3.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 2.0, at[1] + 2.2, at[2] + a.sin() * 2.0];
                if let Some(skull) = Prop::spawn(
                    host,
                    dimension,
                    Body::Item("minecraft:wither_skeleton_skull"),
                    spot,
                    [0.0, 0.0],
                    Pose::sized(1.0),
                    Style::glowing(BLIGHT as i32).glide(5),
                ) {
                    self.skulls.push(skull);
                }
            }
        }
        if t >= 2 && t % 2 == 0 {
            for (i, skull) in self.skulls.iter().enumerate() {
                skull.glide(host, self.skull_at(i, t), Some([t as f32 * 25.0 + i as f32 * 55.0, 0.0]));
            }
            if t % 8 == 0 {
                let from = shape::ahead([at[0], at[1] + 0.15, at[2]], [0.0, 1.0], -6.0);
                let to = shape::ahead([at[0], at[1] + 0.15, at[2]], [0.0, 1.0], 6.0);
                let line = shape::line(from, to, 22);
                look::draw(host, level, &Look::of(Pt::SoulFlame), &line, Tier::Ambient);
                look::puff(
                    host,
                    level,
                    &Look::dust(BLIGHT, 1.3).spread(0.5, 0.3, 0.5).speed(0.05).count(4),
                    [at[0], at[1] + 1.7, at[2]],
                    Tier::Ambient,
                );
            }
        }
        if t == 62 {
            self.sound = Some(Playing::new(RISE_BURST));
            let core = [at[0], at[1] + 1.6, at[2]];
            look::puff(host, level, &Look::of(Pt::SoulFlame).spread(1.3, 1.3, 1.3).speed(0.15).count(34), core, Tier::Show);
            look::puff(host, level, &Look::dust(BLIGHT, 1.6).spread(1.2, 1.2, 1.2).count(26), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 6.5, 22, Look::of(Pt::SoulFlame)));
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 1.2, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(sword) = self.sword.take() {
            sword.remove(host);
        }
        for skull in self.skulls.drain(..) {
            skull.remove(host);
        }
    }
}

/// The Oath Rekindles, as a `RiteSpec::show` constructor.
pub fn oath_rekindles(at: P) -> Box<dyn RiteShow> {
    Box::new(OathRekindles::new(at))
}
