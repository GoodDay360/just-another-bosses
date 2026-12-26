//! The Devouring Slime's rites: **The Hunger Wakes** (summoning) and **The Bottomless Hunger**
//! (the second phase rising).
//!
//! The Hunger Wakes: slime blocks drop out of the air in a ring and merge in the middle, growing
//! into a heaving mass while slime-ball morsels circle it and mud bubbles; bone blocks sink
//! into it and the mass bursts apart.
//! The Bottomless Hunger: a slime mass pushes up out of the ground, mud pours off it, morsels
//! orbit and vanish inside, and it swells once and bursts.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::P;
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::kit::RiteShow;
use crate::common::phases::Prelude;
use crate::common::rng::Rng;

const MINT: u32 = 0xB8F0C0;
const LIME: u32 = 0x6EE04A;
const MUD: u32 = 0x6B4A2E;

const RITE_TICKS: i32 = 100;
const RITE_OPEN: Score = &[
    hit(0, "entity.slime.squish.big", 0.5, 4.0),
    roll(4, "block.mud.place", 0.6, 3.5, 4, 8, 0.04),
    hit(20, "entity.slime.attack", 0.6, 3.5),
];
const RITE_FEED: Score = &[
    roll(0, "entity.slime.jump", 0.7, 3.0, 4, 6, 0.06),
    hit(14, "entity.slime.squish", 0.6, 4.5),
    hit(28, "block.bone_block.break", 0.6, 4.0),
];
const RITE_BURST: Score = &[
    hit(0, "entity.slime.death", 0.55, 5.0),
    hit(0, "entity.slime.squish.big", 0.45, 5.0),
    roll(3, "entity.slime.attack", 0.6, 4.0, 3, 3, 0.08),
];

pub struct HungerWakes {
    at: P,
    blocks: Vec<Prop>,
    morsels: Vec<Prop>,
    core: Option<Prop>,
    bones: Vec<Prop>,
    sound: Option<Playing>,
}

impl HungerWakes {
    pub fn new(at: P) -> Self {
        Self {
            at: [at[0], at[1] - 0.6, at[2]],
            blocks: Vec::new(),
            morsels: Vec::new(),
            core: None,
            bones: Vec::new(),
            sound: None,
        }
    }

    fn morsel_at(&self, i: usize, t: i32) -> P {
        let a = i as f64 / 6.0 * std::f64::consts::TAU + t as f64 * 0.09;
        let r = 3.6 - ((t - 16) as f64 / 66.0).clamp(0.0, 1.0) * 3.1;
        [
            self.at[0] + a.cos() * r,
            self.at[1] + 2.6 - ((t - 16) as f64 / 66.0).clamp(0.0, 1.0) * 1.3,
            self.at[2] + a.sin() * r,
        ]
    }
}

impl RiteShow for HungerWakes {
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
            // Slime blocks drop out of the air around the altar and slide inward.
            for i in 0..6 {
                let a = i as f64 / 6.0 * std::f64::consts::TAU;
                let from = [at[0] + a.cos() * 4.2, at[1] + 6.0, at[2] + a.sin() * 4.2];
                if let Some(block) = Prop::spawn(
                    host,
                    dimension,
                    Body::Block("minecraft:slime_block"),
                    from,
                    [0.0, 0.0],
                    Pose::block_centred([0.8, 0.8, 0.8]),
                    Style::glowing(LIME as i32).glide(8),
                ) {
                    block.glide(host, [at[0] + a.cos() * 0.7, at[1] + 0.9, at[2] + a.sin() * 0.7], None);
                    self.blocks.push(block);
                }
            }
        }
        if t == 16 {
            // The mass forms in the middle.
            if let Some(core) = Prop::spawn(
                host,
                dimension,
                Body::Block("minecraft:slime_block"),
                [at[0], at[1] + 1.2, at[2]],
                [0.0, 0.0],
                Pose::block_centred([0.9, 0.9, 0.9]),
                Style::glowing(MINT as i32).glide(4),
            ) {
                self.core = Some(core);
            }
            for i in 0..6 {
                let a = i as f64 / 6.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 3.6, at[1] + 2.6, at[2] + a.sin() * 3.6];
                if let Some(morsel) = Prop::spawn(
                    host,
                    dimension,
                    Body::Item("minecraft:slime_ball"),
                    spot,
                    [0.0, 0.0],
                    Pose::sized(0.85),
                    Style::glowing(MINT as i32).glide(5),
                ) {
                    self.morsels.push(morsel);
                }
            }
            stage::play(
                host,
                dimension,
                Vortex {
                    center: [at[0], at[1] + 1.2, at[2]],
                    radius: 4.6,
                    height: 3.6,
                    ticks: 60,
                    arms: 5,
                    inward: true,
                    look: Look::dust(MUD, 1.4),
                    t: 0,
                },
            );
        }
        if t == 36 {
            // Bone blocks sink into it; the mass swells.
            for i in 0..3 {
                let a = i as f64 / 3.0 * std::f64::consts::TAU + 0.5;
                let spot = [at[0] + a.cos() * 0.9, at[1] + 5.0, at[2] + a.sin() * 0.9];
                if let Some(bone) = Prop::spawn(
                    host,
                    dimension,
                    Body::Block("minecraft:bone_block"),
                    spot,
                    [0.0, 0.0],
                    Pose::block_centred([0.4, 0.4, 0.4]),
                    Style::plain().glide(6),
                ) {
                    bone.glide(host, [spot[0], at[1] + 1.0, spot[2]], None);
                    self.bones.push(bone);
                }
            }
        }
        if t >= 16 && t < 84 && t % 2 == 0 {
            for (i, morsel) in self.morsels.iter().enumerate() {
                morsel.glide(host, self.morsel_at(i, t), Some([t as f32 * 22.0 + i as f32 * 40.0, 0.0]));
            }
            if t % 10 == 0
                && let Some(core) = &mut self.core
            {
                let beat = ((t / 10) % 2) as f32 * 0.12;
                let grow = 0.9 + ((t - 16) as f32 / 68.0) * 0.7 + beat;
                core.pose(host, Pose::block_centred([grow; 3]), 5, Tier::Show);
                look::puff(
                    host,
                    level,
                    &Look::of(Pt::Smoke).spread(0.5, 0.3, 0.5).speed(0.04).count(4),
                    [at[0], at[1] + 1.2, at[2]],
                    Tier::Ambient,
                );
            }
        }
        if t == 84 {
            self.sound = Some(Playing::new(RITE_FEED));
            let core_at = [at[0], at[1] + 1.4, at[2]];
            look::puff(host, level, &Look::block("minecraft:slime_block").spread(1.2, 1.0, 1.2).speed(0.12).count(26), core_at, Tier::Show);
            look::puff(host, level, &Look::dust(LIME, 1.6).spread(1.1, 1.1, 1.1).count(24), core_at, Tier::Show);
        }
        if t == 92 {
            self.sound = Some(Playing::new(RITE_BURST));
            let core_at = [at[0], at[1] + 1.4, at[2]];
            look::puff(host, level, &Look::block("minecraft:slime_block").spread(1.6, 1.0, 1.6).speed(0.16).count(34), core_at, Tier::Show);
            look::puff(host, level, &Look::block("minecraft:mud").spread(1.4, 0.4, 1.4).speed(0.1).count(20), [at[0], at[1] + 0.2, at[2]], Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 6.5, 22, Look::dust(LIME, 1.4)));
            for prop in self.blocks.drain(..) {
                prop.remove(host);
            }
            for morsel in self.morsels.drain(..) {
                morsel.remove(host);
            }
            for bone in self.bones.drain(..) {
                bone.remove(host);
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
        let at = [self.at[0], self.at[1] + 1.4, self.at[2]];
        look::puff(host, level, &Look::dust(LIME, 1.6).spread(1.0, 1.1, 1.0).speed(0.1).count(24), at, Tier::Show);
        sound::play(host, level, "entity.slime.squish.big", at, 5.0, 0.6, Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(core) = self.core.take() {
            core.remove(host);
        }
        for prop in self.blocks.drain(..) {
            prop.remove(host);
        }
        for morsel in self.morsels.drain(..) {
            morsel.remove(host);
        }
        for bone in self.bones.drain(..) {
            bone.remove(host);
        }
    }
}

// --- The Bottomless Hunger -------------------------------------------------------------------

const RISE_TICKS: i32 = 70;
const RISE_OPEN: Score = &[
    hit(0, "entity.slime.squish.big", 0.5, 4.5),
    roll(2, "block.mud.place", 0.6, 3.5, 4, 7, 0.05),
    hit(30, "entity.slime.attack", 0.6, 4.0),
];
const RISE_BURST: Score = &[
    hit(0, "entity.slime.death", 0.55, 5.0),
    hit(0, "entity.slime.squish.big", 0.45, 5.0),
    roll(3, "entity.slime.jump", 0.7, 4.0, 3, 3, 0.08),
];

pub struct BottomlessHunger {
    at: P,
    core: Option<Prop>,
    morsels: Vec<Prop>,
    sound: Option<Playing>,
}

impl BottomlessHunger {
    pub fn new() -> Self {
        Self {
            at: [0.0; 3],
            core: None,
            morsels: Vec::new(),
            sound: None,
        }
    }

    fn morsel_at(&self, i: usize, t: i32) -> P {
        let a = i as f64 / 5.0 * std::f64::consts::TAU + t as f64 * 0.1;
        let r = 4.0 - (t as f64 / RISE_TICKS as f64) * 3.5;
        [
            self.at[0] + a.cos() * r,
            self.at[1] + 2.4 - (t as f64 / RISE_TICKS as f64) * 1.0,
            self.at[2] + a.sin() * r,
        ]
    }
}

impl Prelude for BottomlessHunger {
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
            if let Some(core) = Prop::spawn(
                host,
                dimension,
                Body::Block("minecraft:slime_block"),
                [at[0], at[1] - 1.6, at[2]],
                [0.0, 0.0],
                Pose::block_centred([0.9, 0.9, 0.9]),
                Style::glowing(LIME as i32).glide(10),
            ) {
                core.glide(host, [at[0], at[1] + 1.0, at[2]], None);
                self.core = Some(core);
            }
            for i in 0..5 {
                let a = i as f64 / 5.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 4.0, at[1] + 2.4, at[2] + a.sin() * 4.0];
                if let Some(morsel) = Prop::spawn(
                    host,
                    dimension,
                    Body::Item("minecraft:slime_ball"),
                    spot,
                    [0.0, 0.0],
                    Pose::sized(0.85),
                    Style::glowing(MINT as i32).glide(5),
                ) {
                    self.morsels.push(morsel);
                }
            }
            stage::play(
                host,
                dimension,
                Vortex {
                    center: [at[0], at[1] + 1.2, at[2]],
                    radius: 5.0,
                    height: 4.0,
                    ticks: 62,
                    arms: 5,
                    inward: true,
                    look: Look::dust(MUD, 1.4),
                    t: 0,
                },
            );
        }
        if t >= 2 && t % 2 == 0 {
            for (i, morsel) in self.morsels.iter().enumerate() {
                morsel.glide(host, self.morsel_at(i, t), Some([t as f32 * 22.0 + i as f32 * 42.0, 0.0]));
            }
            if t % 10 == 0
                && let Some(core) = &mut self.core
            {
                let beat = ((t / 10) % 2) as f32 * 0.12;
                let grow = 0.9 + (t as f32 / RISE_TICKS as f32) * 0.9 + beat;
                core.pose(host, Pose::block_centred([grow; 3]), 5, Tier::Show);
            }
        }
        if t == 62 {
            self.sound = Some(Playing::new(RISE_BURST));
            let core_at = [at[0], at[1] + 1.2, at[2]];
            look::puff(host, level, &Look::block("minecraft:slime_block").spread(1.5, 1.0, 1.5).speed(0.15).count(34), core_at, Tier::Show);
            look::puff(host, level, &Look::block("minecraft:mud").spread(1.3, 0.4, 1.3).speed(0.1).count(18), [at[0], at[1] + 0.2, at[2]], Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 6.5, 22, Look::dust(LIME, 1.4)));
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 1.2, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(core) = self.core.take() {
            core.remove(host);
        }
        for morsel in self.morsels.drain(..) {
            morsel.remove(host);
        }
    }
}

/// The Hunger Wakes, as a `RiteSpec::show` constructor.
pub fn hunger_wakes(at: P) -> Box<dyn RiteShow> {
    Box::new(HungerWakes::new(at))
}
