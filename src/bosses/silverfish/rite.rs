//! The Infested Nest's rites: **The Nest Stirs** (summoning) and **The Stone Remembers**
//! (the second phase rising).
//!
//! The Nest Stirs: cracked and mossy stone bricks fly in and lock into a cube over the altar;
//! the cube shivers, grit spilling from every seam, cracks glow hot rust and it breaks open
//! from the inside.
//! The Stone Remembers: a chiseled pillar pushes up out of the ground, shudders with silver
//! grit, glows rust from its seams and bursts.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::kit::RiteShow;
use crate::common::phases::Prelude;
use crate::common::rng::Rng;

const ASH: u32 = 0x8E8A84;
const RUST: u32 = 0xB0562A;
const PALE: u32 = 0xD8D2C8;

const RITE_TICKS: i32 = 100;
const RITE_OPEN: Score = &[
    hit(0, "entity.silverfish.ambient", 0.7, 4.0),
    roll(4, "block.stone.place", 0.6, 3.5, 5, 6, 0.05),
    hit(22, "entity.silverfish.hurt", 0.7, 3.5),
];
const RITE_CRACK: Score = &[
    roll(0, "entity.silverfish.step", 0.8, 3.0, 6, 3, 0.05),
    hit(14, "block.stone.break", 0.55, 4.5),
    hit(28, "entity.silverfish.ambient", 0.65, 4.5),
];
const RITE_BURST: Score = &[
    hit(0, "block.stone.break", 0.5, 5.0),
    hit(0, "block.deepslate.break", 0.5, 4.5),
    roll(2, "entity.silverfish.hurt", 0.7, 4.0, 4, 2, 0.08),
];

pub struct NestStirs {
    at: P,
    bricks: Vec<Prop>,
    core: Option<Prop>,
    sound: Option<Playing>,
}

impl NestStirs {
    pub fn new(at: P) -> Self {
        Self {
            at: [at[0], at[1] - 0.6, at[2]],
            bricks: Vec::new(),
            core: None,
            sound: None,
        }
    }

    fn brick_slot(i: usize) -> [f64; 3] {
        let dx = if i % 2 == 0 { -0.5 } else { 0.5 };
        let dy = if (i / 2) % 2 == 0 { -0.5 } else { 0.5 };
        let dz = if (i / 4) % 2 == 0 { -0.5 } else { 0.5 };
        [dx, dy, dz]
    }
}

impl RiteShow for NestStirs {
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
            // Eight stone bricks fly in from a ring and lock into a cube.
            for i in 0..8 {
                let a = i as f64 / 8.0 * std::f64::consts::TAU;
                let from = [at[0] + a.cos() * 4.6, at[1] + 2.2 + (i % 2) as f64 * 0.8, at[2] + a.sin() * 4.6];
                let block = match i % 3 {
                    0 => "minecraft:cracked_stone_bricks",
                    1 => "minecraft:mossy_stone_bricks",
                    _ => "minecraft:chiseled_stone_bricks",
                };
                let slot = Self::brick_slot(i);
                if let Some(brick) = Prop::spawn(
                    host,
                    dimension,
                    Body::Block(block),
                    from,
                    [0.0, 0.0],
                    Pose::block_centred([0.9, 0.9, 0.9]),
                    Style::glowing(ASH as i32).glide(6),
                ) {
                    brick.glide(host, [at[0] + slot[0], at[1] + 1.5 + slot[1], at[2] + slot[2]], None);
                    self.bricks.push(brick);
                }
            }
        }
        if t == 22 {
            if let Some(core) = Prop::spawn(
                host,
                dimension,
                Body::Block("minecraft:chiseled_stone_bricks"),
                [at[0], at[1] + 1.5, at[2]],
                [0.0, 0.0],
                Pose::block_centred([0.5, 0.5, 0.5]),
                Style::glowing(RUST as i32),
            ) {
                self.core = Some(core);
            }
        }
        if t >= 24 && t < 84 && t % 4 == 0 {
            // The cube shivers; silver grit spills from the seams.
            let k = ((t / 4) % 2) as f64 * 0.07;
            for (i, brick) in self.bricks.iter().enumerate() {
                let slot = Self::brick_slot(i);
                let j = if i % 2 == 0 { k } else { -k };
                brick.glide(
                    host,
                    [at[0] + slot[0] + j, at[1] + 1.5 + slot[1], at[2] + slot[2] - j],
                    None,
                );
            }
            look::puff(
                host,
                level,
                &Look::block("minecraft:cracked_stone_bricks").spread(0.8, 0.8, 0.8).speed(0.06).count(4),
                [at[0], at[1] + 1.5, at[2]],
                Tier::Ambient,
            );
            if t % 12 == 0 {
                let ring = shape::ring([at[0], at[1] + 0.4, at[2]], 2.8 - ((t - 24) as f64 / 60.0) * 1.6, 20, t as f64 * 0.2);
                look::draw(host, level, &Look::dust(RUST, 1.3), &ring, Tier::Show);
                sound::play(host, level, "entity.silverfish.step", [at[0], at[1] + 1.5, at[2]], 2.0, 1.3, Tier::Show);
            }
        }
        if t == 52 {
            self.sound = Some(Playing::new(RITE_CRACK));
            let core_at = [at[0], at[1] + 1.5, at[2]];
            look::puff(host, level, &Look::dust(RUST, 1.5).spread(1.0, 1.0, 1.0).count(20), core_at, Tier::Show);
            look::puff(host, level, &Look::dust(PALE, 1.2).spread(0.9, 0.9, 0.9).count(14), core_at, Tier::Show);
        }
        if t == 86 {
            self.sound = Some(Playing::new(RITE_BURST));
            let core_at = [at[0], at[1] + 1.5, at[2]];
            look::puff(host, level, &Look::block("minecraft:cracked_stone_bricks").spread(1.4, 1.4, 1.4).speed(0.16).count(34), core_at, Tier::Show);
            look::puff(host, level, &Look::block("minecraft:stone").spread(1.2, 1.2, 1.2).count(28), core_at, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 7.0, 22, Look::dust(RUST, 1.4)));
            for brick in self.bricks.drain(..) {
                brick.remove(host);
            }
            if let Some(core) = self.core.take() {
                core.remove(host);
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
        let at = [self.at[0], self.at[1] + 1.5, self.at[2]];
        look::puff(host, level, &Look::block("minecraft:cracked_stone_bricks").spread(1.0, 1.0, 1.0).speed(0.1).count(22), at, Tier::Show);
        sound::play(host, level, "entity.silverfish.ambient", at, 5.0, 0.6, Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for brick in self.bricks.drain(..) {
            brick.remove(host);
        }
        if let Some(core) = self.core.take() {
            core.remove(host);
        }
    }
}

// --- The Stone Remembers ---------------------------------------------------------------------

const RISE_TICKS: i32 = 70;
const RISE_OPEN: Score = &[
    hit(0, "entity.silverfish.ambient", 0.7, 4.5),
    roll(2, "block.stone.place", 0.6, 3.5, 4, 8, 0.05),
    hit(28, "entity.silverfish.hurt", 0.7, 4.0),
];
const RISE_BURST: Score = &[
    hit(0, "block.stone.break", 0.5, 5.0),
    hit(0, "block.deepslate.break", 0.5, 5.0),
    roll(2, "entity.silverfish.hurt", 0.7, 4.0, 4, 2, 0.08),
];

pub struct StoneRemembers {
    at: P,
    pillar: Option<Prop>,
    sound: Option<Playing>,
}

impl StoneRemembers {
    pub fn new() -> Self {
        Self {
            at: [0.0; 3],
            pillar: None,
            sound: None,
        }
    }
}

impl Prelude for StoneRemembers {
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
            if let Some(pillar) = Prop::spawn(
                host,
                dimension,
                Body::Block("minecraft:chiseled_stone_bricks"),
                [at[0], at[1] - 2.4, at[2]],
                [0.0, 0.0],
                Pose::block([1.0, 2.5, 1.0]),
                Style::glowing(ASH as i32).glide(10),
            ) {
                pillar.glide(host, [at[0], at[1] + 0.4, at[2]], None);
                self.pillar = Some(pillar);
            }
            stage::play(
                host,
                dimension,
                Vortex {
                    center: [at[0], at[1] + 1.2, at[2]],
                    radius: 4.6,
                    height: 4.0,
                    ticks: 62,
                    arms: 5,
                    inward: true,
                    look: Look::dust(RUST, 1.4),
                    t: 0,
                },
            );
        }
        if t >= 2 && t % 4 == 0 {
            if let Some(pillar) = &mut self.pillar {
                let shake = ((t / 4) % 2) as f32 * 0.08 - 0.04;
                pillar.pose(
                    host,
                    Pose::block([1.0, 2.5, 1.0]).turned(shape::quat([0.0, 0.0, 1.0], shake)),
                    4,
                    Tier::Show,
                );
                look::puff(
                    host,
                    level,
                    &Look::block("minecraft:cracked_stone_bricks").spread(0.6, 0.7, 0.6).speed(0.06).count(4),
                    [at[0], at[1] + 1.6, at[2]],
                    Tier::Ambient,
                );
            }
            if t % 8 == 0 {
                let ring = shape::ring([at[0], at[1] + 0.3, at[2]], 2.8 - (t as f64 / RISE_TICKS as f64) * 1.6, 18, t as f64 * 0.2);
                look::draw(host, level, &Look::dust(RUST, 1.3), &ring, Tier::Show);
            }
        }
        if t == 62 {
            self.sound = Some(Playing::new(RISE_BURST));
            let core_at = [at[0], at[1] + 1.5, at[2]];
            look::puff(host, level, &Look::block("minecraft:cracked_stone_bricks").spread(1.4, 1.4, 1.4).speed(0.16).count(34), core_at, Tier::Show);
            look::puff(host, level, &Look::dust(PALE, 1.5).spread(1.2, 1.2, 1.2).count(22), core_at, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 6.5, 22, Look::dust(RUST, 1.4)));
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 1.2, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(pillar) = self.pillar.take() {
            pillar.remove(host);
        }
    }
}

/// The Nest Stirs, as a `RiteSpec::show` constructor.
pub fn nest_stirs(at: P) -> Box<dyn RiteShow> {
    Box::new(NestStirs::new(at))
}
