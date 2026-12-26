//! The Fearless Zoglin's rites: **The Stampede Answers** (summoning) and **The Charge
//! Returns** (the second phase rising).
//!
//! The Stampede Answers: crimson-stem gate posts rise around the altar, warped fungus burns
//! away in the air, a dusty charge lane draws out in front and a wall of embers slams down the
//! lane and bursts.
//! The Charge Returns: the lane burns again, a column of dust and embers funnels into it, and
//! the charge runs the whole lane into a burst at its end.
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

const EMBER: u32 = 0xFF7A1A;
const PALE: u32 = 0xFFE0B0;
const CRIMSON: u32 = 0x8A1F1F;

const RITE_TICKS: i32 = 100;
const RITE_OPEN: Score = &[
    hit(0, "entity.zoglin.ambient", 0.5, 4.5),
    roll(4, "block.crimson_stem.place", 0.55, 3.5, 4, 8, 0.04),
    hit(22, "item.goat_horn.sound.5", 0.5, 4.0),
];
const RITE_RUN: Score = &[
    roll(0, "entity.zoglin.step", 0.5, 4.5, 6, 3, 0.05),
    hit(18, "block.wood.break", 0.5, 5.0),
    hit(22, "entity.zoglin.attack", 0.5, 5.0),
];

pub struct StampedeAnswers {
    at: P,
    posts: Vec<Prop>,
    fungus: Vec<Prop>,
    sound: Option<Playing>,
}

impl StampedeAnswers {
    pub fn new(at: P) -> Self {
        Self {
            at: [at[0], at[1] - 0.6, at[2]],
            posts: Vec::new(),
            fungus: Vec::new(),
            sound: None,
        }
    }
}

impl RiteShow for StampedeAnswers {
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
            // Two crimson gate posts drive up, like the mouth of a lane.
            for (i, side) in [-1.0_f64, 1.0].into_iter().enumerate() {
                let foot = [at[0] + side * 1.9, at[1] - 1.4, at[2]];
                if let Some(post) = Prop::spawn(
                    host,
                    dimension,
                    Body::Block("minecraft:crimson_stem"),
                    foot,
                    [0.0, 0.0],
                    Pose::block([0.6, 2.8, 0.6]),
                    Style::glowing(EMBER as i32).glide(8),
                ) {
                    post.glide(host, [foot[0], at[1] + 1.4, foot[2]], None);
                    self.posts.push(post);
                }
                let _ = i;
            }
            look::puff(
                host,
                level,
                &Look::block("minecraft:crimson_nylium").spread(1.4, 0.2, 1.4).speed(0.08).count(10),
                [at[0], at[1] + 0.1, at[2]],
                Tier::Show,
            );
        }
        if t == 22 {
            // Warped fungus floats up and burns away.
            for i in 0..6 {
                let a = i as f64 / 6.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 3.2, at[1] + 1.4, at[2] + a.sin() * 3.2];
                if let Some(shroom) = Prop::spawn(
                    host,
                    dimension,
                    Body::Item("minecraft:warped_fungus"),
                    spot,
                    [0.0, 0.0],
                    Pose::sized(0.8),
                    Style::glowing(EMBER as i32).glide(4),
                ) {
                    shroom.glide(host, [at[0] + a.cos() * 1.2, at[1] + 3.2, at[2] + a.sin() * 1.2], None);
                    self.fungus.push(shroom);
                }
            }
            stage::play(
                host,
                dimension,
                Vortex {
                    center: [at[0], at[1] + 1.6, at[2]],
                    radius: 4.4,
                    height: 4.0,
                    ticks: 50,
                    arms: 5,
                    inward: true,
                    look: Look::of(Pt::Flame),
                    t: 0,
                },
            );
        }
        if (22..=64).contains(&t) && t % 3 == 0 {
            for shroom in &mut self.fungus {
                if let Some(pos) = shroom.position(&*host) {
                    look::puff(
                        host,
                        level,
                        &Look::of(Pt::Flame).spread(0.2, 0.2, 0.2).speed(0.03).count(2),
                        [pos[0], pos[1] + 0.3, pos[2]],
                        Tier::Ambient,
                    );
                }
            }
            if t == 64 {
                for shroom in self.fungus.drain(..) {
                    shroom.remove(host);
                }
            }
        }
        if t == 74 {
            // The charge lane burns across the ground; the wall hits its end.
            self.sound = Some(Playing::new(RITE_RUN));
            let from = shape::ahead([at[0], at[1] + 0.15, at[2]], [0.0, 1.0], -1.0);
            let to = shape::ahead([at[0], at[1] + 0.15, at[2]], [0.0, 1.0], 6.5);
            let line = shape::line(from, to, 26);
            look::draw(host, level, &Look::dust(EMBER, 1.5), &line, Tier::Show);
            stage::play(
                host,
                dimension,
                Shockwave::new([at[0], at[1] + 0.1, at[2]], 7.0, 22, Look::of(Pt::Flame)),
            );
        }
        if t == 88 {
            let burst = [at[0], at[1] + 1.4, at[2]];
            look::puff(host, level, &Look::of(Pt::Flame).spread(1.3, 1.2, 1.3).speed(0.15).count(34), burst, Tier::Show);
            look::puff(host, level, &Look::dust(PALE, 1.5).spread(1.2, 1.0, 1.2).count(24), burst, Tier::Show);
            look::puff(host, level, &Look::dust(CRIMSON, 1.4).spread(1.4, 0.6, 1.4).count(24), [at[0], at[1] + 0.4, at[2]], Tier::Show);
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
        look::puff(host, level, &Look::of(Pt::Flame).spread(1.0, 1.2, 1.0).speed(0.1).count(24), at, Tier::Show);
        sound::play(host, level, "entity.zoglin.ambient", at, 5.0, 0.6, Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for post in self.posts.drain(..) {
            post.remove(host);
        }
        for shroom in self.fungus.drain(..) {
            shroom.remove(host);
        }
    }
}

// --- The Charge Returns ----------------------------------------------------------------------

const RISE_TICKS: i32 = 70;
const RISE_OPEN: Score = &[
    hit(0, "entity.zoglin.ambient", 0.5, 4.5),
    roll(2, "entity.zoglin.step", 0.5, 4.5, 6, 5, 0.05),
    hit(30, "item.goat_horn.sound.5", 0.5, 4.5),
];
const RISE_BURST: Score = &[
    hit(0, "block.wood.break", 0.5, 5.0),
    hit(0, "entity.zoglin.attack", 0.5, 5.0),
    roll(2, "entity.zoglin.step", 0.5, 4.5, 4, 2, 0.07),
];

pub struct ChargeReturns {
    at: P,
    sound: Option<Playing>,
}

impl ChargeReturns {
    pub fn new() -> Self {
        Self {
            at: [0.0; 3],
            sound: None,
        }
    }
}

impl Prelude for ChargeReturns {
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
            let from = shape::ahead([at[0], at[1] + 0.15, at[2]], [0.0, 1.0], -7.0);
            let to = shape::ahead([at[0], at[1] + 0.15, at[2]], [0.0, 1.0], 2.0);
            let line = shape::line(from, to, 26);
            look::draw(host, level, &Look::dust(EMBER, 1.5), &line, Tier::Show);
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
                    look: Look::of(Pt::Flame),
                    t: 0,
                },
            );
            stage::play(
                host,
                dimension,
                Shockwave::new([at[0], at[1] + 0.1, at[2]], 5.0, 30, Look::dust(CRIMSON, 1.3)),
            );
        }
        if t >= 2 && t % 4 == 0 && t < 62 {
            let k = t as f64 / RISE_TICKS as f64;
            let spot = shape::ahead([at[0], at[1] + 0.4, at[2]], [0.0, 1.0], -6.0 + k * 8.0);
            look::puff(
                host,
                level,
                &Look::of(Pt::Flame).spread(0.5, 0.4, 0.5).speed(0.1).count(6),
                spot,
                Tier::Ambient,
            );
            look::puff(
                host,
                level,
                &Look::dust(EMBER, 1.3).spread(0.6, 0.4, 0.6).speed(0.08).count(6),
                spot,
                Tier::Ambient,
            );
        }
        if t == 62 {
            self.sound = Some(Playing::new(RISE_BURST));
            let burst = [at[0], at[1] + 1.4, at[2]];
            look::puff(host, level, &Look::of(Pt::Flame).spread(1.4, 1.3, 1.4).speed(0.16).count(36), burst, Tier::Show);
            look::puff(host, level, &Look::dust(PALE, 1.6).spread(1.2, 1.1, 1.2).count(26), burst, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 6.5, 22, Look::of(Pt::Flame)));
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 1.2, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}

/// The Stampede Answers, as a `RiteSpec::show` constructor.
pub fn stampede_answers(at: P) -> Box<dyn RiteShow> {
    Box::new(StampedeAnswers::new(at))
}
