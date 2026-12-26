//! The Coven Matriarch's rites: **The Coven Stirs** (summoning) and **The Unending Brew**
//! (the second phase rising).
//!
//! The Coven Stirs: a cauldron rises out of the altar, nether wart and potion flasks drop into
//! it, the brew turns from violet to acid green and foams over; violet lightning cracks the
//! air as the Matriarch steps out of the steam.
//! The Unending Brew: the cauldron heaves itself up again, potions orbit it, green bubbles
//! boil over its rim and a column of hex-fire bursts as she returns.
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

const VIOLET: u32 = 0x8A3FD0;
const ACID: u32 = 0x7CE04A;
const PALE: u32 = 0xD8F0B0;

const RITE_TICKS: i32 = 104;
const RITE_OPEN: Score = &[
    hit(0, "block.brewing_stand.brew", 0.5, 4.0),
    roll(4, "block.cauldron.fill", 0.6, 3.5, 3, 8, 0.04),
    hit(20, "entity.witch.celebrate", 0.55, 4.0),
];
const RITE_BREW: Score = &[
    roll(0, "block.brewing_stand.brew", 0.5, 4.0, 5, 5, 0.08),
    hit(12, "block.brewing_stand.brew", 0.4, 5.0),
    hit(24, "entity.witch.ambient", 0.5, 4.5),
];
const RITE_BURST: Score = &[
    hit(0, "block.cauldron.empty", 0.35, 5.0),
    hit(0, "entity.lightning_bolt.thunder", 0.8, 4.0),
    hit(4, "entity.witch.celebrate", 0.5, 5.0),
];

pub struct CovenStirs {
    at: P,
    cauldron: Option<Prop>,
    flasks: Vec<Prop>,
    sound: Option<Playing>,
}

impl CovenStirs {
    pub fn new(at: P) -> Self {
        Self {
            at: [at[0], at[1] - 0.6, at[2]],
            cauldron: None,
            flasks: Vec::new(),
            sound: None,
        }
    }

    fn flask_at(&self, i: usize, t: i32) -> P {
        let a = i as f64 * 2.4 + t as f64 * 0.16;
        let r = 3.4 - ((t - 24) as f64 / 50.0).clamp(0.0, 1.0) * 2.9;
        [
            self.at[0] + a.cos() * r,
            self.at[1] + 3.2 - ((t - 24) as f64 / 50.0).clamp(0.0, 1.0) * 1.3,
            self.at[2] + a.sin() * r,
        ]
    }
}

impl RiteShow for CovenStirs {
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
            // A cauldron sinks into the middle of the altar.
            let pose = Pose::block_centred([1.0, 1.0, 1.0]);
            if let Some(cauldron) = Prop::spawn(
                host,
                dimension,
                Body::Block("minecraft:cauldron"),
                [at[0], at[1] + 1.6, at[2]],
                [0.0, 0.0],
                pose,
                Style::glowing(VIOLET as i32).glide(10),
            ) {
                cauldron.glide(host, [at[0], at[1] + 0.5, at[2]], None);
                self.cauldron = Some(cauldron);
            }
            let ring = shape::ring([at[0], at[1] + 0.2, at[2]], 2.6, 22, 0.0);
            look::draw(host, level, &Look::dust(VIOLET, 1.3), &ring, Tier::Show);
        }
        if t == 14 {
            // Nether wart drops in with a sputter.
            look::puff(
                host,
                level,
                &Look::tinted(Pt::Witch, VIOLET).spread(0.5, 0.4, 0.5).speed(0.08).count(18),
                [at[0], at[1] + 1.4, at[2]],
                Tier::Show,
            );
        }
        if t == 24 {
            // Flasks float up around the cauldron and pour toward it.
            for i in 0..5 {
                let a = i as f64 * 2.4;
                let spot = [at[0] + a.cos() * 3.4, at[1] + 3.2, at[2] + a.sin() * 3.4];
                if let Some(flask) = Prop::spawn(
                    host,
                    dimension,
                    Body::Item("minecraft:potion"),
                    spot,
                    [0.0, 0.0],
                    Pose::sized(0.75),
                    Style::glowing(if i % 2 == 0 { VIOLET as i32 } else { ACID as i32 }).glide(5),
                ) {
                    self.flasks.push(flask);
                }
            }
            stage::play(
                host,
                dimension,
                Vortex {
                    center: [at[0], at[1] + 1.4, at[2]],
                    radius: 4.4,
                    height: 3.5,
                    ticks: 52,
                    arms: 4,
                    inward: true,
                    look: Look::tinted(Pt::Effect, VIOLET),
                    t: 0,
                },
            );
        }
        if (24..=74).contains(&t) && t % 2 == 0 {
            for (i, flask) in self.flasks.iter().enumerate() {
                flask.glide(host, self.flask_at(i, t), Some([t as f32 * 30.0 + i as f32 * 50.0, 0.0]));
            }
            if t % 8 == 0 {
                let colour = if t < 48 { VIOLET } else { ACID };
                look::puff(
                    host,
                    level,
                    &Look::tinted(Pt::Witch, colour).spread(0.7, 0.5, 0.7).speed(0.07).count(8),
                    [at[0], at[1] + 1.6, at[2]],
                    Tier::Show,
                );
            }
        }
        if t == 56 {
            // The brew turns acid green and foams over.
            let foam = Look::tinted(Pt::Cloud, ACID).spread(0.8, 0.5, 0.8).speed(0.05).count(10);
            look::puff(host, level, &foam, [at[0], at[1] + 1.5, at[2]], Tier::Show);
        }
        if t == 80 {
            self.sound = Some(Playing::new(RITE_BREW));
            if let Some(cauldron) = &mut self.cauldron {
                cauldron.pose(host, Pose::block_centred([1.15, 1.15, 1.15]), 10, Tier::Show);
            }
        }
        if t == 92 {
            self.sound = Some(Playing::new(RITE_BURST));
            let top = [at[0], at[1] + 1.8, at[2]];
            look::puff(host, level, &Look::tinted(Pt::Witch, ACID).spread(1.3, 1.2, 1.3).speed(0.14).count(34), top, Tier::Show);
            look::puff(host, level, &Look::dust(PALE, 1.6).spread(1.1, 1.1, 1.1).count(26), top, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 7.0, 22, Look::tinted(Pt::Witch, VIOLET)));
            for flask in self.flasks.drain(..) {
                flask.remove(host);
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
        let at = [self.at[0], self.at[1] + 1.8, self.at[2]];
        look::puff(host, level, &Look::tinted(Pt::Effect, ACID).spread(1.0, 1.2, 1.0).speed(0.1).count(24), at, Tier::Show);
        sound::play(host, level, "entity.witch.celebrate", at, 5.0, 0.6, Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(cauldron) = self.cauldron.take() {
            cauldron.remove(host);
        }
        for flask in self.flasks.drain(..) {
            flask.remove(host);
        }
    }
}

// --- The Unending Brew -----------------------------------------------------------------------

const RISE_TICKS: i32 = 70;
const RISE_OPEN: Score = &[
    hit(0, "block.brewing_stand.brew", 0.5, 4.5),
    roll(2, "block.cauldron.fill", 0.6, 3.5, 3, 8, 0.05),
    hit(28, "entity.witch.celebrate", 0.55, 4.5),
];
const RISE_BURST: Score = &[
    hit(0, "block.cauldron.empty", 0.35, 5.0),
    hit(0, "entity.witch.ambient", 0.5, 5.0),
    hit(3, "entity.lightning_bolt.thunder", 0.8, 4.5),
];

pub struct UnendingBrew {
    at: P,
    cauldron: Option<Prop>,
    flasks: Vec<Prop>,
    sound: Option<Playing>,
}

impl UnendingBrew {
    pub fn new() -> Self {
        Self {
            at: [0.0; 3],
            cauldron: None,
            flasks: Vec::new(),
            sound: None,
        }
    }

    fn flask_at(&self, i: usize, t: i32) -> P {
        let a = i as f64 / 4.0 * std::f64::consts::TAU + t as f64 * 0.11;
        let r = 2.6 + (t as f64 / RISE_TICKS as f64) * 0.6;
        [
            self.at[0] + a.cos() * r,
            self.at[1] + 2.0 + (i as f64 % 2.0) * 0.6,
            self.at[2] + a.sin() * r,
        ]
    }
}

impl Prelude for UnendingBrew {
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
            if let Some(cauldron) = Prop::spawn(
                host,
                dimension,
                Body::Block("minecraft:cauldron"),
                [at[0], at[1] - 1.6, at[2]],
                [0.0, 0.0],
                Pose::block_centred([1.0, 1.0, 1.0]),
                Style::glowing(ACID as i32).glide(10),
            ) {
                cauldron.glide(host, [at[0], at[1] + 0.8, at[2]], None);
                self.cauldron = Some(cauldron);
            }
            for i in 0..4 {
                let a = i as f64 / 4.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 2.6, at[1] + 2.0, at[2] + a.sin() * 2.6];
                if let Some(flask) = Prop::spawn(
                    host,
                    dimension,
                    Body::Item("minecraft:potion"),
                    spot,
                    [0.0, 0.0],
                    Pose::sized(0.75),
                    Style::glowing(if i % 2 == 0 { VIOLET as i32 } else { ACID as i32 }).glide(5),
                ) {
                    self.flasks.push(flask);
                }
            }
            stage::play(
                host,
                dimension,
                Vortex {
                    center: [at[0], at[1] + 1.6, at[2]],
                    radius: 4.8,
                    height: 4.0,
                    ticks: 62,
                    arms: 5,
                    inward: false,
                    look: Look::tinted(Pt::Effect, ACID),
                    t: 0,
                },
            );
        }
        if t >= 2 && t % 2 == 0 {
            for (i, flask) in self.flasks.iter().enumerate() {
                flask.glide(host, self.flask_at(i, t), Some([t as f32 * 30.0 + i as f32 * 55.0, 0.0]));
            }
            if t % 6 == 0 {
                look::puff(
                    host,
                    level,
                    &Look::tinted(Pt::Cloud, ACID).spread(0.6, 0.3, 0.6).speed(0.04).count(4),
                    [at[0], at[1] + 1.8, at[2]],
                    Tier::Ambient,
                );
            }
            if t % 12 == 0
                && let Some(cauldron) = &mut self.cauldron
            {
                let grow = 1.0 + (t as f32 / RISE_TICKS as f32) * 0.25;
                cauldron.pose(host, Pose::block_centred([grow; 3]), 12, Tier::Show);
            }
        }
        if t == 62 {
            self.sound = Some(Playing::new(RISE_BURST));
            let top = [at[0], at[1] + 2.0, at[2]];
            look::puff(host, level, &Look::tinted(Pt::Witch, ACID).spread(1.2, 1.2, 1.2).speed(0.14).count(34), top, Tier::Show);
            look::puff(host, level, &Look::dust(PALE, 1.6).spread(1.2, 1.2, 1.2).count(26), top, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 6.5, 22, Look::tinted(Pt::Witch, VIOLET)));
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 1.8, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(cauldron) = self.cauldron.take() {
            cauldron.remove(host);
        }
        for flask in self.flasks.drain(..) {
            flask.remove(host);
        }
    }
}

/// The Coven Stirs, as a `RiteSpec::show` constructor.
pub fn coven_stirs(at: P) -> Box<dyn RiteShow> {
    Box::new(CovenStirs::new(at))
}
