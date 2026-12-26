//! The Unbidden Vex's rites: **The Grudge Takes Shape** (summoning) and **The Grudge
//! Unbound** (the second phase rising).
//!
//! The Grudge Takes Shape: three soul lanterns float up around the altar while a great iron
//! sword turns in the middle; blue soul light pours out of the lanterns into the blade, which
//! rings once, opens a golden glint, and shatters into the Vex.
//! The Grudge Unbound: a circle of sold-amber glint spins over the mark, the sword gathers
//! itself out of blue sparks inside it and snaps point-down as the Vex comes back.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::kit::RiteShow;
use crate::common::phases::Prelude;
use crate::common::rng::Rng;

/// Spectral blue while it is a ghost, sold amber once it is solid.
const SPECTRAL: u32 = 0x4EA8FF;
const AMBER: u32 = 0xFFB020;
const PALE: u32 = 0xCFE8FF;

const RITE_TICKS: i32 = 100;
const RITE_OPEN: Score = &[
    hit(0, "block.lantern.place", 0.7, 3.5),
    roll(4, "block.soul_sand.break", 0.5, 2.5, 4, 8, 0.05),
    hit(18, "item.goat_horn.sound.1", 0.5, 4.0),
];
const RITE_SWORD: Score = &[
    roll(0, "item.armor.equip_iron", 0.6, 3.0, 3, 10, 0.06),
    hit(14, "block.amethyst_block.resonate", 0.55, 4.5),
];
const RITE_BURST: Score = &[
    hit(0, "entity.vex.charge", 0.5, 5.0),
    hit(0, "entity.vex.ambient", 0.6, 4.5),
    roll(2, "block.amethyst_block.chime", 0.6, 4.0, 4, 3, 0.08),
];

pub struct GrudgeTakesShape {
    at: P,
    lanterns: Vec<Prop>,
    sword: Option<Prop>,
    sound: Option<Playing>,
}

impl GrudgeTakesShape {
    pub fn new(at: P) -> Self {
        Self {
            at: [at[0], at[1] - 0.6, at[2]],
            lanterns: Vec::new(),
            sword: None,
            sound: None,
        }
    }
}

impl RiteShow for GrudgeTakesShape {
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
            // Three soul lanterns rise around the altar.
            for i in 0..3 {
                let a = i as f64 / 3.0 * std::f64::consts::TAU;
                let foot = [at[0] + a.cos() * 2.8, at[1] - 1.0, at[2] + a.sin() * 2.8];
                let pose = Pose::block_centred([0.55, 0.65, 0.55]);
                if let Some(lantern) = Prop::spawn(
                    host,
                    dimension,
                    Body::Block("minecraft:soul_lantern"),
                    foot,
                    [0.0, 0.0],
                    pose,
                    Style::glowing(SPECTRAL as i32).glide(6),
                ) {
                    lantern.glide(host, [foot[0], at[1] + 2.2, foot[2]], None);
                    self.lanterns.push(lantern);
                }
            }
        }
        if t == 16 {
            // The grudge's sword turns in the middle, point down.
            let high = [at[0], at[1] + 5.0, at[2]];
            let pose = Pose::sized(1.9).turned(shape::quat([0.0, 0.0, 1.0], std::f32::consts::PI));
            if let Some(sword) = Prop::spawn(
                host,
                dimension,
                Body::Item("minecraft:iron_sword"),
                high,
                [0.0, 0.0],
                pose,
                Style::glowing(SPECTRAL as i32).glide(10),
            ) {
                sword.glide(host, [at[0], at[1] + 2.0, at[2]], None);
                self.sword = Some(sword);
            }
            stage::play(
                host,
                dimension,
                Vortex {
                    center: [at[0], at[1] + 2.0, at[2]],
                    radius: 4.8,
                    height: 4.0,
                    ticks: 64,
                    arms: 5,
                    inward: true,
                    look: Look::of(Pt::Soul),
                    t: 0,
                },
            );
        }
        if t >= 18 && t % 5 == 0 {
            // The lanterns' souls stream into the blade.
            let a = t as f64 * 0.16;
            for (i, lantern) in self.lanterns.iter().enumerate() {
                let start = [at[0] + (i as f64 / 3.0 * std::f64::consts::TAU).cos() * 2.8, at[1] + 2.2, at[2] + (i as f64 / 3.0 * std::f64::consts::TAU).sin() * 2.8];
                lantern.glide(host, [start[0], start[1] + (a + i as f64).sin() * 0.25, start[2]], None);
            }
            if let Some(sword) = &mut self.sword {
                let k = ((t - 16) as f32 * 0.09 + a as f32 * 0.3) % (std::f32::consts::PI * 2.0);
                sword.pose(
                    host,
                    Pose::sized(1.9 + (t as f32 / RITE_TICKS as f32) * 0.5)
                        .turned(shape::quat([0.0, 0.0, 1.0], std::f32::consts::PI))
                        .spun(shape::quat([0.0, 1.0, 0.0], k)),
                    6,
                    Tier::Show,
                );
            }
            look::puff(
                host,
                level,
                &Look::tinted(Pt::Soul, SPECTRAL).spread(0.4, 0.4, 0.4).speed(0.05).count(2),
                [at[0], at[1] + 2.0, at[2]],
                Tier::Ambient,
            );
        }
        if t == 74 {
            // The blade rings once and the golden glint opens.
            self.sound = Some(Playing::new(RITE_SWORD));
            let core = [at[0], at[1] + 2.0, at[2]];
            look::puff(host, level, &Look::tinted(Pt::Flash, AMBER).spread(0.2, 0.2, 0.2).count(2), core, Tier::Show);
            let ring = shape::ring(core, 1.7, 20, 0.0);
            look::draw(host, level, &Look::dust(AMBER, 1.4), &ring, Tier::Show);
        }
        if t == 86 {
            // The blade shatters.
            self.sound = Some(Playing::new(RITE_BURST));
            let core = [at[0], at[1] + 2.0, at[2]];
            look::puff(host, level, &Look::of(Pt::Soul).spread(1.0, 1.0, 1.0).speed(0.14).count(30), core, Tier::Show);
            look::puff(host, level, &Look::dust(PALE, 1.5).spread(1.0, 1.0, 1.0).count(22), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 6.5, 20, Look::dust(SPECTRAL, 1.3)));
            if let Some(sword) = self.sword.take() {
                sword.remove(host);
            }
            for lantern in self.lanterns.drain(..) {
                lantern.remove(host);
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
        let at = [self.at[0], self.at[1] + 2.0, self.at[2]];
        look::puff(host, level, &Look::tinted(Pt::Soul, SPECTRAL).spread(1.0, 1.2, 1.0).speed(0.1).count(24), at, Tier::Show);
        sound::play(host, level, "entity.vex.ambient", at, 5.0, 0.6, Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for lantern in self.lanterns.drain(..) {
            lantern.remove(host);
        }
        if let Some(sword) = self.sword.take() {
            sword.remove(host);
        }
    }
}

// --- The Grudge Unbound ----------------------------------------------------------------------

const RISE_TICKS: i32 = 70;
const RISE_OPEN: Score = &[
    hit(0, "entity.vex.charge", 0.5, 4.5),
    roll(2, "block.amethyst_block.chime", 0.6, 3.5, 3, 10, 0.06),
    hit(30, "item.goat_horn.sound.1", 0.5, 4.5),
];
const RISE_BURST: Score = &[
    hit(0, "block.amethyst_block.resonate", 0.55, 5.0),
    hit(0, "entity.vex.ambient", 0.6, 5.0),
    roll(3, "entity.vex.charge", 0.5, 4.5, 3, 3, 0.08),
];

pub struct GrudgeUnbound {
    at: P,
    sword: Option<Prop>,
    glints: Vec<Prop>,
    sound: Option<Playing>,
}

impl GrudgeUnbound {
    pub fn new() -> Self {
        Self {
            at: [0.0; 3],
            sword: None,
            glints: Vec::new(),
            sound: None,
        }
    }
}

impl Prelude for GrudgeUnbound {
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
            // Sold-amber glints mark the moments it is solid: a ring of them closes in.
            for i in 0..8 {
                let a = i as f64 / 8.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 4.6, at[1] + 1.6, at[2] + a.sin() * 4.6];
                if let Some(glint) = Prop::spawn(
                    host,
                    dimension,
                    Body::Item("minecraft:gold_nugget"),
                    spot,
                    [0.0, 0.0],
                    Pose::sized(0.9),
                    Style::glowing(AMBER as i32).glide(6),
                ) {
                    self.glints.push(glint);
                }
            }
            // The sword gathers itself out of blue sparks overhead.
            let high = [at[0], at[1] + 6.5, at[2]];
            let pose = Pose::sized(1.8).turned(shape::quat([0.0, 0.0, 1.0], std::f32::consts::PI));
            if let Some(sword) = Prop::spawn(
                host,
                dimension,
                Body::Item("minecraft:iron_sword"),
                high,
                [0.0, 0.0],
                pose,
                Style::glowing(SPECTRAL as i32).glide(14),
            ) {
                sword.glide(host, [at[0], at[1] + 1.9, at[2]], None);
                self.sword = Some(sword);
            }
            stage::play(
                host,
                dimension,
                Vortex {
                    center: [at[0], at[1] + 1.8, at[2]],
                    radius: 5.0,
                    height: 4.5,
                    ticks: 62,
                    arms: 6,
                    inward: true,
                    look: Look::tinted(Pt::Soul, SPECTRAL),
                    t: 0,
                },
            );
        }
        if t >= 2 && t % 2 == 0 && t < 62 {
            let k = (t as f64 / RISE_TICKS as f64).clamp(0.0, 1.0);
            for (i, glint) in self.glints.iter().enumerate() {
                let a = i as f64 / 8.0 * std::f64::consts::TAU + k * 1.8;
                let r = 4.6 * (1.0 - k * 0.72);
                glint.glide(
                    host,
                    [at[0] + a.cos() * r, at[1] + 1.6 + k * 0.5, at[2] + a.sin() * r],
                    Some([t as f32 * 25.0 + i as f32 * 45.0, 0.0]),
                );
            }
            if t % 6 == 0
                && let Some(sword) = &mut self.sword
            {
                let spin = t as f32 * 0.09;
                sword.pose(
                    host,
                    Pose::sized(1.8 + k as f32 * 0.5)
                        .turned(shape::quat([0.0, 0.0, 1.0], std::f32::consts::PI))
                        .spun(shape::quat([0.0, 1.0, 0.0], spin)),
                    6,
                    Tier::Show,
                );
            }
        }
        if t == 62 {
            self.sound = Some(Playing::new(RISE_BURST));
            let core = [at[0], at[1] + 1.9, at[2]];
            look::puff(host, level, &Look::tinted(Pt::Soul, SPECTRAL).spread(1.1, 1.1, 1.1).speed(0.14).count(30), core, Tier::Show);
            look::puff(host, level, &Look::dust(AMBER, 1.6).spread(1.1, 1.1, 1.1).count(24), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 6.5, 22, Look::dust(PALE, 1.2)));
            for glint in self.glints.drain(..) {
                glint.remove(host);
            }
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 1.8, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(sword) = self.sword.take() {
            sword.remove(host);
        }
        for glint in self.glints.drain(..) {
            glint.remove(host);
        }
    }
}

/// The Grudge Takes Shape, as a `RiteSpec::show` constructor.
pub fn grudge_takes_shape(at: P) -> Box<dyn RiteShow> {
    Box::new(GrudgeTakesShape::new(at))
}
