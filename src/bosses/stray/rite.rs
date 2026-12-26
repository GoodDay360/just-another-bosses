//! The Rimebound Archer's rites: **The Long Watch** (summoning) and **The Rimebound Sentinel**
//! (the second phase rising).
//!
//! The Long Watch: blue ice pillars drive up around the altar, snow settles over them, a ring
//! of spectral arrows turns in the middle and locks into one great arrow beside a bow, and the
//! frost bursts open.
//! The Rimebound Sentinel: an ice-and-snow figure builds itself out of the drift, frost pours
//! off it, and it cracks across and shatters as the Sentinel returns.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Rain, Shockwave, Vortex};
use crate::common::kit::RiteShow;
use crate::common::phases::Prelude;
use crate::common::rng::Rng;

const COLD: u32 = 0x7FB8FF;
const FROST: u32 = 0xE8F6FF;
const DEEP: u32 = 0x3A6EB0;

const RITE_TICKS: i32 = 100;
const RITE_OPEN: Score = &[
    hit(0, "block.glass.place", 0.6, 3.5),
    roll(4, "block.ice.place", 0.6, 3.5, 4, 8, 0.05),
    hit(18, "item.goat_horn.sound.4", 0.65, 3.5),
];
const RITE_BOW: Score = &[
    hit(0, "item.crossbow.loading_middle", 0.6, 4.0),
    roll(2, "block.glass.break", 0.6, 3.0, 4, 6, 0.06),
    hit(28, "entity.stray.ambient", 0.7, 4.5),
];
const RITE_BURST: Score = &[
    hit(0, "block.glass.break", 0.6, 5.0),
    hit(0, "block.powder_snow.fall", 0.5, 4.5),
    roll(2, "entity.stray.ambient", 0.7, 4.0, 3, 3, 0.07),
];

pub struct LongWatch {
    at: P,
    pillars: Vec<Prop>,
    arrows: Vec<Prop>,
    bow: Option<Prop>,
    sound: Option<Playing>,
}

impl LongWatch {
    pub fn new(at: P) -> Self {
        Self {
            at: [at[0], at[1] - 0.6, at[2]],
            pillars: Vec::new(),
            arrows: Vec::new(),
            bow: None,
            sound: None,
        }
    }

    fn arrow_at(&self, i: usize, t: i32) -> P {
        let a = i as f64 / 6.0 * std::f64::consts::TAU + t as f64 * 0.08;
        let r = 3.6 - ((t - 18) as f64 / 52.0).clamp(0.0, 1.0) * 3.0;
        [
            self.at[0] + a.cos() * r,
            self.at[1] + 3.0 - ((t - 18) as f64 / 52.0).clamp(0.0, 1.0) * 1.2,
            self.at[2] + a.sin() * r,
        ]
    }
}

impl RiteShow for LongWatch {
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
            for i in 0..4 {
                let a = i as f64 / 4.0 * std::f64::consts::TAU + 0.4;
                let foot = [at[0] + a.cos() * 3.0, at[1] - 1.2, at[2] + a.sin() * 3.0];
                if let Some(pillar) = Prop::spawn(
                    host,
                    dimension,
                    Body::Block("minecraft:blue_ice"),
                    foot,
                    [0.0, 0.0],
                    Pose::block([0.7, 2.4, 0.7]),
                    Style::glowing(COLD as i32).glide(8),
                ) {
                    pillar.glide(host, [foot[0], at[1] + 1.2, foot[2]], None);
                    self.pillars.push(pillar);
                }
            }
            stage::play(
                host,
                dimension,
                Rain {
                    center: at,
                    radius: 5.0,
                    height: 7.0,
                    rate: 5,
                    ticks: 84,
                    look: Look::of(Pt::Snowflake).count(2),
                    t: 0,
                },
            );
        }
        if t == 18 {
            for i in 0..6 {
                let a = i as f64 / 6.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 3.6, at[1] + 3.0, at[2] + a.sin() * 3.6];
                let pose = Pose::sized(0.85).turned(shape::quat([1.0, 0.0, 0.0], 0.6));
                if let Some(arrow) = Prop::spawn(
                    host,
                    dimension,
                    Body::Item("minecraft:spectral_arrow"),
                    spot,
                    [0.0, 0.0],
                    pose,
                    Style::glowing(FROST as i32).glide(5),
                ) {
                    self.arrows.push(arrow);
                }
            }
            stage::play(
                host,
                dimension,
                Vortex {
                    center: [at[0], at[1] + 1.8, at[2]],
                    radius: 4.6,
                    height: 4.0,
                    ticks: 56,
                    arms: 5,
                    inward: true,
                    look: Look::dust(COLD, 1.3),
                    t: 0,
                },
            );
        }
        if (18..=78).contains(&t) && t % 2 == 0 {
            for (i, arrow) in self.arrows.iter().enumerate() {
                arrow.glide(host, self.arrow_at(i, t), Some([t as f32 * 26.0 + i as f32 * 60.0, 0.0]));
            }
            if t % 10 == 0 {
                look::puff(
                    host,
                    level,
                    &Look::of(Pt::Snowflake).spread(0.9, 0.5, 0.9).speed(0.05).count(8),
                    [at[0], at[1] + 2.4, at[2]],
                    Tier::Ambient,
                );
            }
        }
        if t == 38 {
            let high = [at[0], at[1] + 6.0, at[2]];
            let pose = Pose::sized(1.9).turned(shape::quat([0.0, 0.0, 1.0], 0.5));
            if let Some(bow) = Prop::spawn(
                host,
                dimension,
                Body::Item("minecraft:bow"),
                high,
                [0.0, 0.0],
                pose,
                Style::glowing(COLD as i32).glide(10),
            ) {
                bow.glide(host, [at[0], at[1] + 2.2, at[2]], None);
                self.bow = Some(bow);
            }
        }
        if t == 78 {
            self.sound = Some(Playing::new(RITE_BOW));
            let core = [at[0], at[1] + 2.2, at[2]];
            look::puff(host, level, &Look::of(Pt::Snowflake).spread(1.2, 1.0, 1.2).speed(0.1).count(30), core, Tier::Show);
            look::puff(host, level, &Look::dust(FROST, 1.5).spread(1.0, 1.0, 1.0).count(24), core, Tier::Show);
        }
        if t == 90 {
            self.sound = Some(Playing::new(RITE_BURST));
            let core = [at[0], at[1] + 2.0, at[2]];
            look::puff(host, level, &Look::of(Pt::Snowflake).spread(1.4, 1.2, 1.4).speed(0.16).count(34), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 7.0, 22, Look::dust(COLD, 1.3)));
            for arrow in self.arrows.drain(..) {
                arrow.remove(host);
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
        look::puff(host, level, &Look::of(Pt::Snowflake).spread(1.1, 1.2, 1.1).speed(0.1).count(26), at, Tier::Show);
        sound::play(host, level, "entity.stray.ambient", at, 5.0, 0.6, Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for pillar in self.pillars.drain(..) {
            pillar.remove(host);
        }
        for arrow in self.arrows.drain(..) {
            arrow.remove(host);
        }
        if let Some(bow) = self.bow.take() {
            bow.remove(host);
        }
    }
}

// --- The Rimebound Sentinel ------------------------------------------------------------------

const RISE_TICKS: i32 = 70;
const RISE_OPEN: Score = &[
    hit(0, "block.ice.place", 0.6, 4.0),
    roll(2, "block.glass.place", 0.6, 3.5, 4, 7, 0.05),
    hit(28, "item.goat_horn.sound.4", 0.65, 4.0),
];
const RISE_BURST: Score = &[
    hit(0, "block.glass.break", 0.6, 5.0),
    hit(0, "entity.stray.ambient", 0.7, 5.0),
    roll(2, "block.powder_snow.break", 0.5, 4.0, 4, 2, 0.07),
];

pub struct RimeboundSentinel {
    at: P,
    body: Vec<Prop>,
    sound: Option<Playing>,
}

impl RimeboundSentinel {
    pub fn new() -> Self {
        Self {
            at: [0.0; 3],
            body: Vec::new(),
            sound: None,
        }
    }
}

impl Prelude for RimeboundSentinel {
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
            // A figure of packed ice and snow assembles itself.
            let parts: [(&str, [f64; 3], [f32; 3]); 4] = [
                ("minecraft:packed_ice", [0.0, 0.3, 0.0], [0.45, 1.4, 0.45]),
                ("minecraft:snow_block", [0.0, 1.0, 0.0], [0.5, 0.7, 0.5]),
                ("minecraft:blue_ice", [0.0, 1.75, 0.0], [0.38, 0.45, 0.38]),
                ("minecraft:packed_ice", [0.0, 2.35, 0.0], [0.55, 0.55, 0.55]),
            ];
            for (i, (block, offset, size)) in parts.iter().enumerate() {
                let from = [at[0] + (i as f64 - 1.5) * 1.6, at[1] - 1.2, at[2] + (i as f64 % 2.0 - 0.5) * 2.4];
                if let Some(part) = Prop::spawn(
                    host,
                    dimension,
                    Body::Block(block),
                    from,
                    [0.0, 0.0],
                    Pose::block_centred(*size),
                    Style::glowing(COLD as i32).glide(8),
                ) {
                    part.glide(host, [at[0] + offset[0], at[1] + offset[1], at[2] + offset[2]], None);
                    self.body.push(part);
                }
            }
            stage::play(
                host,
                dimension,
                Vortex {
                    center: [at[0], at[1] + 1.4, at[2]],
                    radius: 4.8,
                    height: 4.5,
                    ticks: 62,
                    arms: 5,
                    inward: true,
                    look: Look::of(Pt::Snowflake),
                    t: 0,
                },
            );
        }
        if t >= 2 && t % 4 == 0 && t < 62 {
            let k = (t as f64 / RISE_TICKS as f64).clamp(0.0, 1.0);
            for (i, part) in self.body.iter_mut().enumerate() {
                let shake = if i % 2 == 0 { 0.05 } else { -0.05 } * ((t / 4) % 2) as f32;
                part.pose(host, Pose::block_centred([0.5, 0.7, 0.5]).turned(shape::quat([0.0, 0.0, 1.0], shake)), 4, Tier::Show);
            }
            look::puff(
                host,
                level,
                &Look::of(Pt::Snowflake).spread(0.7, 0.9, 0.7).speed(0.06).count(4),
                [at[0], at[1] + 1.4 + k * 0.6, at[2]],
                Tier::Ambient,
            );
            if t % 8 == 0 {
                let ring = shape::ring([at[0], at[1] + 0.3, at[2]], 3.0 - k * 1.5, 20, t as f64 * 0.2);
                look::draw(host, level, &Look::dust(FROST, 1.3), &ring, Tier::Show);
            }
        }
        if t == 62 {
            self.sound = Some(Playing::new(RISE_BURST));
            let core = [at[0], at[1] + 1.6, at[2]];
            look::puff(host, level, &Look::of(Pt::Snowflake).spread(1.4, 1.4, 1.4).speed(0.16).count(34), core, Tier::Show);
            look::puff(host, level, &Look::dust(FROST, 1.6).spread(1.2, 1.2, 1.2).count(24), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 6.5, 22, Look::dust(DEEP, 1.3)));
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 1.2, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for part in self.body.drain(..) {
            part.remove(host);
        }
    }
}

/// The Long Watch, as a `RiteSpec::show` constructor.
pub fn long_watch(at: P) -> Box<dyn RiteShow> {
    Box::new(LongWatch::new(at))
}
