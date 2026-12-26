//! The Last Vindicator's rites: **The Docket Opens** (summoning) and **The Final Verdict**
//! (the second phase rising).
//!
//! The Docket Opens: writable books and quills gather over the altar, red ink dripping from
//! the quills into a crimson ring; a great axe hangs over the middle and falls, splitting the
//! books, and the house's verdict throws the Vindicator out of the wreck.
//! The Final Verdict: pages of the List whirl back in around a planted axe while two crimson
//! strokes cross the altar and the axe rings like a bell.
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

const CRIMSON: u32 = 0xA84030;
const PALE: u32 = 0xFFE2C8;
const DEEP: u32 = 0x6E1E18;

const RITE_TICKS: i32 = 100;
const RITE_OPEN: Score = &[
    hit(0, "item.book.page_turn", 0.7, 4.0),
    roll(2, "block.wood.place", 0.55, 3.0, 3, 14, 0.04),
    hit(18, "block.bell.resonate", 0.5, 4.0),
];
const RITE_FALL: Score = &[
    hit(0, "item.goat_horn.sound.0", 0.5, 4.5),
    roll(2, "item.armor.equip_iron", 0.6, 3.0, 3, 12, 0.08),
];
const RITE_BURST: Score = &[
    hit(0, "block.anvil.land", 0.5, 5.0),
    hit(0, "entity.vindicator.ambient", 0.55, 5.0),
    roll(4, "block.wood.break", 0.55, 3.5, 3, 4, 0.06),
];

pub struct DocketOpens {
    at: P,
    books: Vec<Prop>,
    pages: Vec<Prop>,
    axe: Option<Prop>,
    sound: Option<Playing>,
}

impl DocketOpens {
    pub fn new(at: P) -> Self {
        Self {
            at: [at[0], at[1] - 0.6, at[2]],
            books: Vec::new(),
            pages: Vec::new(),
            axe: None,
            sound: None,
        }
    }

    fn page_at(&self, i: usize, t: i32) -> P {
        let a = i as f64 / 8.0 * std::f64::consts::TAU + t as f64 * 0.1;
        let r = 3.8 - (t as f64 / 56.0).clamp(0.0, 1.0) * 2.6;
        [
            self.at[0] + a.cos() * r,
            self.at[1] + 2.8 + ((i % 3) as f64) * 0.45 - (t as f64 / 56.0) * 0.9,
            self.at[2] + a.sin() * r,
        ]
    }
}

impl RiteShow for DocketOpens {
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
            // Books and quills gather in a ring over the altar.
            for i in 0..4 {
                let a = i as f64 / 4.0 * std::f64::consts::TAU + 0.4;
                let spot = [at[0] + a.cos() * 3.4, at[1] + 1.2, at[2] + a.sin() * 3.4];
                let pose = Pose::sized(0.9).turned(shape::quat([1.0, 0.0, 0.0], -0.5));
                let body = if i % 2 == 0 {
                    Body::Item("minecraft:writable_book")
                } else {
                    Body::Item("minecraft:feather")
                };
                if let Some(prop) = Prop::spawn(
                    host,
                    dimension,
                    body,
                    spot,
                    [0.0, 0.0],
                    pose,
                    Style::glowing(CRIMSON as i32).glide(6),
                ) {
                    self.books.push(prop);
                }
            }
            stage::play(
                host,
                dimension,
                Vortex {
                    center: [at[0], at[1] + 1.6, at[2]],
                    radius: 4.2,
                    height: 3.5,
                    ticks: 56,
                    arms: 4,
                    inward: true,
                    look: Look::dust(CRIMSON, 1.2),
                    t: 0,
                },
            );
        }
        if (4..58).contains(&t) && t % 2 == 0 {
            let k = (t as f64 - 4.0) / 54.0;
            for (i, prop) in self.books.iter().enumerate() {
                let a = i as f64 / 4.0 * std::f64::consts::TAU + 0.4 + k * 2.4;
                let r = 3.4 * (1.0 - k * 0.7);
                prop.glide(
                    host,
                    [at[0] + a.cos() * r, at[1] + 1.2 + k * 1.6, at[2] + a.sin() * r],
                    Some([k as f32 * 90.0 + i as f32 * 30.0, 0.0]),
                );
            }
            if t % 12 == 0 {
                look::puff(
                    host,
                    level,
                    &Look::dust(CRIMSON, 1.2).spread(1.4, 0.3, 1.4).count(10),
                    [at[0], at[1] + 0.2, at[2]],
                    Tier::Show,
                );
            }
        }
        if t == 18 {
            // Pages of the List flutter up from the altar and circle it.
            for i in 0..8 {
                let a = i as f64 / 8.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 3.8, at[1] + 0.8, at[2] + a.sin() * 3.8];
                let pose = Pose::sized(0.7).turned(shape::quat([0.0, 1.0, 0.0], i as f32 * 0.6));
                if let Some(page) = Prop::spawn(
                    host,
                    dimension,
                    Body::Item("minecraft:paper"),
                    spot,
                    [0.0, 0.0],
                    pose,
                    Style::glowing(PALE as i32).glide(5),
                ) {
                    self.pages.push(page);
                }
            }
        }
        if (18..=76).contains(&t) && t % 2 == 0 {
            for (i, page) in self.pages.iter().enumerate() {
                page.glide(host, self.page_at(i, t), Some([t as f32 * 18.0 + i as f32 * 45.0, 0.0]));
            }
        }
        if t == 44 {
            // The axe appears high over the altar and hangs a moment.
            let high = [at[0], at[1] + 8.5, at[2]];
            let pose = Pose::sized(2.0).turned(shape::quat([0.0, 0.0, 1.0], std::f32::consts::PI));
            if let Some(axe) = Prop::spawn(
                host,
                dimension,
                Body::Item("minecraft:iron_axe"),
                high,
                [0.0, 0.0],
                pose,
                Style::glowing(CRIMSON as i32).glide(14),
            ) {
                self.axe = Some(axe);
            }
        }
        if t == 62
            && let Some(axe) = &self.axe
        {
            axe.glide(host, [at[0], at[1] + 1.4, at[2]], None);
            self.sound = Some(Playing::new(RITE_FALL));
            stage::play(
                host,
                dimension,
                Column::new([at[0], at[1] + 0.1, at[2]], 4.0, 0.5, 30, 20, Look::dust(CRIMSON, 1.2)),
            );
        }
        if t == 76 {
            self.sound = Some(Playing::new(RITE_BURST));
            let hit_at = [at[0], at[1] + 1.4, at[2]];
            look::puff(host, level, &Look::of(Pt::Crit).spread(1.1, 1.1, 1.1).speed(0.14).count(30), hit_at, Tier::Show);
            look::puff(host, level, &Look::dust(PALE, 1.5).spread(1.0, 1.0, 1.0).count(24), hit_at, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 7.5, 22, Look::dust(CRIMSON, 1.3)));
            for page in self.pages.drain(..) {
                page.remove(host);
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
        look::puff(host, level, &Look::of(Pt::Crit).spread(1.0, 1.2, 1.0).speed(0.1).count(24), at, Tier::Show);
        sound::play(host, level, "block.anvil.land", at, 5.0, 0.5, Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for prop in self.books.drain(..) {
            prop.remove(host);
        }
        for page in self.pages.drain(..) {
            page.remove(host);
        }
        if let Some(axe) = self.axe.take() {
            axe.remove(host);
        }
    }
}

// --- The Final Verdict rising -----------------------------------------------------------------

const RISE_TICKS: i32 = 70;
const RISE_OPEN: Score = &[
    hit(0, "entity.vindicator.celebrate", 0.55, 4.5),
    roll(2, "item.book.page_turn", 0.7, 3.5, 4, 6, 0.05),
    hit(30, "block.bell.resonate", 0.5, 4.5),
];
const RISE_BURST: Score = &[
    hit(0, "block.anvil.land", 0.5, 5.0),
    hit(0, "item.goat_horn.sound.0", 0.5, 5.0),
    hit(3, "entity.vindicator.ambient", 0.5, 5.0),
];

pub struct FinalVerdict {
    at: P,
    axe: Option<Prop>,
    pages: Vec<Prop>,
    sound: Option<Playing>,
}

impl FinalVerdict {
    pub fn new() -> Self {
        Self {
            at: [0.0; 3],
            axe: None,
            pages: Vec::new(),
            sound: None,
        }
    }

    fn page_at(&self, i: usize, t: i32) -> P {
        let a = i as f64 / 6.0 * std::f64::consts::TAU - t as f64 * 0.12;
        let r = 1.2 + ((t as f64 / RISE_TICKS as f64).clamp(0.0, 1.0)) * 3.6;
        [
            self.at[0] + a.cos() * r,
            self.at[1] + 1.0 + (i % 3) as f64 * 0.6 + (t as f64 * 0.02).sin(),
            self.at[2] + a.sin() * r,
        ]
    }
}

impl Prelude for FinalVerdict {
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
            // The axe plants itself in the altar first.
            let pose = Pose::sized(1.7).turned(shape::quat([1.0, 0.0, 0.0], 0.25));
            if let Some(axe) = Prop::spawn(
                host,
                dimension,
                Body::Item("minecraft:iron_axe"),
                [at[0], at[1] + 6.0, at[2]],
                [0.0, 0.0],
                pose,
                Style::glowing(CRIMSON as i32).glide(14),
            ) {
                axe.glide(host, [at[0], at[1] + 1.1, at[2]], None);
                self.axe = Some(axe);
            }
            for i in 0..6 {
                let a = i as f64 / 6.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 1.2, at[1] + 1.0, at[2] + a.sin() * 1.2];
                if let Some(page) = Prop::spawn(
                    host,
                    dimension,
                    Body::Item("minecraft:paper"),
                    spot,
                    [0.0, 0.0],
                    Pose::sized(0.7),
                    Style::glowing(PALE as i32).glide(6),
                ) {
                    self.pages.push(page);
                }
            }
            stage::play(
                host,
                dimension,
                Vortex {
                    center: [at[0], at[1] + 1.2, at[2]],
                    radius: 5.0,
                    height: 4.0,
                    ticks: 60,
                    arms: 5,
                    inward: false,
                    look: Look::dust(DEEP, 1.3),
                    t: 0,
                },
            );
        }
        if t >= 4 && t % 2 == 0 {
            for (i, page) in self.pages.iter().enumerate() {
                page.glide(host, self.page_at(i, t), Some([t as f32 * 24.0 + i as f32 * 50.0, 0.0]));
            }
            if t % 8 == 0
                && let Some(axe) = &mut self.axe
            {
                let grow = 1.7 + (t as f32 / RISE_TICKS as f32) * 0.5;
                axe.pose(host, Pose::sized(grow).turned(shape::quat([1.0, 0.0, 0.0], 0.25)), 8, Tier::Show);
                look::puff(
                    host,
                    level,
                    &Look::of(Pt::Crit).spread(0.5, 0.2, 0.5).speed(0.05).count(4),
                    [at[0], at[1] + 1.1, at[2]],
                    Tier::Ambient,
                );
            }
        }
        if t == 62 {
            self.sound = Some(Playing::new(RISE_BURST));
            let hit_at = [at[0], at[1] + 1.1, at[2]];
            look::puff(host, level, &Look::of(Pt::Crit).spread(1.2, 1.2, 1.2).speed(0.12).count(34), hit_at, Tier::Show);
            look::puff(host, level, &Look::dust(CRIMSON, 1.6).spread(1.2, 1.2, 1.2).count(28), hit_at, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 6.5, 22, Look::dust(PALE, 1.2)));
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 1.2, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(axe) = self.axe.take() {
            axe.remove(host);
        }
        for page in self.pages.drain(..) {
            page.remove(host);
        }
    }
}

/// The Docket Opens, as a `RiteSpec::show` constructor.
pub fn docket_opens(at: P) -> Box<dyn RiteShow> {
    Box::new(DocketOpens::new(at))
}
