//! The Raid Captain's rites: **The Raid Answers** (summoning) and **The Raid Unending**
//! (the second phase rising).
//!
//! The Raid Answers: red raid banners drive up around the altar, a war horn sounds, a volley of
//! arrow fall on the middle and a firework scatters red and gold as the Captain steps out.
//! The Raid Unending: the banner rises again amid a fresh horn call, bolts converge on the mark
//! and the raid's colours burn over the field.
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

const RAID: u32 = 0xB03028;
const GOLD: u32 = 0xF2C14E;
const SMOKE: u32 = 0x5A5450;

const RITE_TICKS: i32 = 100;
const RITE_OPEN: Score = &[
    hit(0, "item.goat_horn.sound.0", 0.5, 4.5),
    roll(6, "block.wood.place", 0.55, 3.5, 4, 8, 0.05),
    hit(26, "event.raid.horn", 0.7, 3.5),
];
const RITE_VOLLEY: Score = &[
    hit(0, "item.crossbow.loading_middle", 0.6, 4.0),
    roll(2, "item.crossbow.shoot", 0.6, 3.5, 4, 4, 0.07),
];
const RITE_BURST: Score = &[
    hit(0, "entity.firework_rocket.launch", 0.6, 5.0),
    hit(0, "entity.firework_rocket.large_blast", 0.5, 5.0),
    hit(4, "entity.pillager.ambient", 0.55, 5.0),
];

pub struct RaidAnswers {
    at: P,
    banners: Vec<Prop>,
    arrows: Vec<Prop>,
    horn: Option<Prop>,
    sound: Option<Playing>,
}

impl RaidAnswers {
    pub fn new(at: P) -> Self {
        Self {
            at: [at[0], at[1] - 0.6, at[2]],
            banners: Vec::new(),
            arrows: Vec::new(),
            horn: None,
            sound: None,
        }
    }

    fn arrow_at(&self, i: usize, t: i32) -> P {
        let a = i as f64 / 10.0 * std::f64::consts::TAU + t as f64 * 0.08;
        let r = 4.6 - ((t as f64 - 30.0) / 30.0).clamp(0.0, 1.0) * 3.8;
        [
            self.at[0] + a.cos() * r,
            self.at[1] + 5.0 - ((t as f64 - 30.0) / 30.0).clamp(0.0, 1.0) * 3.2,
            self.at[2] + a.sin() * r,
        ]
    }
}

impl RiteShow for RaidAnswers {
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
            // Raid banners push up in a ring around the altar.
            for i in 0..5 {
                let a = i as f64 / 5.0 * std::f64::consts::TAU;
                let foot = [at[0] + a.cos() * 3.2, at[1], at[2] + a.sin() * 3.2];
                let pose = Pose::block([0.35, 2.6, 0.35]);
                if let Some(banner) = Prop::spawn(
                    host,
                    dimension,
                    Body::Block("minecraft:red_concrete"),
                    foot,
                    [0.0, 0.0],
                    pose,
                    Style::glowing(RAID as i32).glide(5),
                ) {
                    self.banners.push(banner);
                }
            }
        }
        if t == 8 {
            for (i, banner) in self.banners.iter().enumerate() {
                let a = i as f64 / 5.0 * std::f64::consts::TAU;
                banner.glide(
                    host,
                    [at[0] + a.cos() * 3.2, at[1] + 1.3, at[2] + a.sin() * 3.2],
                    None,
                );
            }
            look::puff(
                host,
                level,
                &Look::block("minecraft:red_wool").spread(1.4, 0.2, 1.4).speed(0.08).count(8),
                [at[0], at[1] + 0.1, at[2]],
                Tier::Show,
            );
        }
        if t == 26 {
            // The great horn hangs above the middle.
            let high = [at[0], at[1] + 5.0, at[2]];
            let pose = Pose::sized(1.8).turned(shape::quat([0.0, 0.0, 1.0], 0.7));
            if let Some(horn) = Prop::spawn(
                host,
                dimension,
                Body::Item("minecraft:goat_horn"),
                high,
                [0.0, 0.0],
                pose,
                Style::glowing(GOLD as i32).glide(10),
            ) {
                horn.glide(host, [at[0], at[1] + 2.6, at[2]], None);
                self.horn = Some(horn);
            }
            stage::play(
                host,
                dimension,
                Vortex {
                    center: [at[0], at[1] + 2.2, at[2]],
                    radius: 5.0,
                    height: 4.5,
                    ticks: 56,
                    arms: 6,
                    inward: true,
                    look: Look::dust(RAID, 1.3),
                    t: 0,
                },
            );
        }
        if t == 34 {
            // The volley falls toward the horn.
            self.sound = Some(Playing::new(RITE_VOLLEY));
            for i in 0..10 {
                let a = i as f64 / 10.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 4.6, at[1] + 5.0, at[2] + a.sin() * 4.6];
                let pose = Pose::sized(0.9).turned(shape::quat([1.0, 0.0, 0.0], 0.5));
                if let Some(arrow) = Prop::spawn(
                    host,
                    dimension,
                    Body::Item("minecraft:arrow"),
                    spot,
                    [0.0, 0.0],
                    pose,
                    Style::glowing(GOLD as i32).glide(4),
                ) {
                    self.arrows.push(arrow);
                }
            }
        }
        if (34..=74).contains(&t) && t % 2 == 0 {
            for (i, arrow) in self.arrows.iter().enumerate() {
                arrow.glide(host, self.arrow_at(i, t), Some([t as f32 * 22.0 + i as f32 * 36.0, 0.0]));
            }
            if t % 10 == 0 {
                look::puff(
                    host,
                    level,
                    &Look::dust(GOLD, 1.1).spread(0.8, 0.8, 0.8).count(6),
                    [at[0], at[1] + 2.4, at[2]],
                    Tier::Ambient,
                );
            }
        }
        if t == 76 {
            self.sound = Some(Playing::new(RITE_BURST));
            let burst = [at[0], at[1] + 2.4, at[2]];
            look::puff(host, level, &Look::tinted(Pt::Firework, RAID).spread(1.4, 1.4, 1.4).speed(0.16).count(24), burst, Tier::Show);
            look::puff(host, level, &Look::tinted(Pt::Firework, GOLD).spread(1.2, 1.2, 1.2).speed(0.12).count(20), burst, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 7.0, 22, Look::dust(RAID, 1.2)));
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
        let at = [self.at[0], self.at[1] + 1.6, self.at[2]];
        look::puff(host, level, &Look::of(Pt::Firework).spread(1.0, 1.2, 1.0).speed(0.1).count(24), at, Tier::Show);
        sound::play(host, level, "entity.pillager.celebrate", at, 5.0, 0.6, Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for prop in self.banners.drain(..) {
            prop.remove(host);
        }
        for arrow in self.arrows.drain(..) {
            arrow.remove(host);
        }
        if let Some(horn) = self.horn.take() {
            horn.remove(host);
        }
    }
}

// --- The Raid Unending rising ----------------------------------------------------------------

const RISE_TICKS: i32 = 70;
const RISE_OPEN: Score = &[
    hit(0, "event.raid.horn", 0.7, 4.0),
    roll(4, "item.crossbow.loading_middle", 0.6, 3.5, 3, 8, 0.05),
    hit(26, "entity.pillager.celebrate", 0.55, 4.5),
];
const RISE_BURST: Score = &[
    hit(0, "entity.firework_rocket.large_blast", 0.5, 5.0),
    hit(0, "item.goat_horn.sound.0", 0.5, 5.0),
    hit(3, "entity.pillager.ambient", 0.5, 5.0),
];

pub struct RaidUnending {
    at: P,
    horn: Option<Prop>,
    bolts: Vec<Prop>,
    sound: Option<Playing>,
}

impl RaidUnending {
    pub fn new() -> Self {
        Self {
            at: [0.0; 3],
            horn: None,
            bolts: Vec::new(),
            sound: None,
        }
    }

    fn bolt_at(&self, i: usize, t: i32) -> P {
        let a = i as f64 / 6.0 * std::f64::consts::TAU + t as f64 * 0.07;
        let r = 5.0 - (t as f64 / RISE_TICKS as f64).clamp(0.0, 1.0) * 4.2;
        [
            self.at[0] + a.cos() * r,
            self.at[1] + 2.4 + (i % 2) as f64 * 0.8,
            self.at[2] + a.sin() * r,
        ]
    }
}

impl Prelude for RaidUnending {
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
            let pose = Pose::sized(1.6).turned(shape::quat([0.0, 0.0, 1.0], 0.7));
            if let Some(horn) = Prop::spawn(
                host,
                dimension,
                Body::Item("minecraft:goat_horn"),
                [at[0], at[1] + 5.5, at[2]],
                [0.0, 0.0],
                pose,
                Style::glowing(GOLD as i32).glide(12),
            ) {
                horn.glide(host, [at[0], at[1] + 2.0, at[2]], None);
                self.horn = Some(horn);
            }
            for i in 0..6 {
                let a = i as f64 / 6.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 5.0, at[1] + 2.4, at[2] + a.sin() * 5.0];
                let p = Pose::sized(0.85).turned(shape::quat([1.0, 0.0, 0.0], 0.5));
                if let Some(bolt) = Prop::spawn(
                    host,
                    dimension,
                    Body::Item("minecraft:arrow"),
                    spot,
                    [0.0, 0.0],
                    p,
                    Style::glowing(RAID as i32).glide(5),
                ) {
                    self.bolts.push(bolt);
                }
            }
        }
        if t >= 2 && t % 2 == 0 {
            for (i, bolt) in self.bolts.iter().enumerate() {
                bolt.glide(host, self.bolt_at(i, t), Some([t as f32 * 25.0 + i as f32 * 40.0, 0.0]));
            }
            if t % 8 == 0
                && let Some(horn) = &mut self.horn
            {
                horn.pose(
                    host,
                    Pose::sized(1.6 + (t as f32 / RISE_TICKS as f32) * 0.4).turned(shape::quat([0.0, 0.0, 1.0], 0.7 + t as f32 * 0.02)),
                    8,
                    Tier::Show,
                );
                look::puff(
                    host,
                    level,
                    &Look::dust(RAID, 1.2).spread(0.4, 0.3, 0.4).speed(0.05).count(4),
                    [at[0], at[1] + 2.0, at[2]],
                    Tier::Ambient,
                );
            }
        }
        if t == 62 {
            self.sound = Some(Playing::new(RISE_BURST));
            let burst = [at[0], at[1] + 2.0, at[2]];
            look::puff(host, level, &Look::tinted(Pt::Firework, RAID).spread(1.2, 1.2, 1.2).speed(0.14).count(30), burst, Tier::Show);
            look::puff(host, level, &Look::dust(GOLD, 1.6).spread(1.2, 1.2, 1.2).count(24), burst, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 6.5, 22, Look::dust(SMOKE, 1.2)));
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 1.2, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(horn) = self.horn.take() {
            horn.remove(host);
        }
        for bolt in self.bolts.drain(..) {
            bolt.remove(host);
        }
    }
}

/// The Raid Answers, as a `RiteSpec::show` constructor.
pub fn raid_answers(at: P) -> Box<dyn RiteShow> {
    Box::new(RaidAnswers::new(at))
}
