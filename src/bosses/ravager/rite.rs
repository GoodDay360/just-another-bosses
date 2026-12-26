//! The Unyoked Ravager's rites: **The Unyoked Breaks Free** (summoning) and **The Hooves
//! Return** (the second phase rising).
//!
//! The Unyoked Breaks Free: hay bales stack up into a pen around the altar, a saddle drops onto
//! the middle and bursts into leather scraps; dark oak logs ram down like fence rails and dust
//! pours through the gap as the Ravager tears out.
//! The Hooves Return: the ground splits, two great dark-oak tusks drive up around the mark and
//! a stampede of dust and bone shakes the field before it bursts.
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

const HAY: u32 = 0xE0C25A;
const DUST: u32 = 0x9C7B4A;
const ROAD: u32 = 0x4A3B2E;

const RITE_TICKS: i32 = 100;
const RITE_OPEN: Score = &[
    hit(0, "entity.ravager.ambient", 0.45, 4.5),
    roll(4, "block.hay.place", 0.6, 3.5, 4, 8, 0.05),
    hit(22, "item.goat_horn.sound.5", 0.5, 4.0),
];
const RITE_RAM: Score = &[
    hit(0, "block.wood.break", 0.5, 4.5),
    roll(4, "entity.ravager.step", 0.5, 4.0, 5, 4, 0.04),
    hit(26, "entity.ravager.roar", 0.4, 5.0),
];

pub struct UnyokedBreaksFree {
    at: P,
    hay: Vec<Prop>,
    rails: Vec<Prop>,
    saddle: Option<Prop>,
    sound: Option<Playing>,
}

impl UnyokedBreaksFree {
    pub fn new(at: P) -> Self {
        Self {
            at: [at[0], at[1] - 0.6, at[2]],
            hay: Vec::new(),
            rails: Vec::new(),
            saddle: None,
            sound: None,
        }
    }
}

impl RiteShow for UnyokedBreaksFree {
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
            // Hay bales stack around the altar like a pen.
            for i in 0..6 {
                let a = i as f64 / 6.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 3.0, at[1], at[2] + a.sin() * 3.0];
                let pose = Pose::block([1.0, 1.0, 1.0]);
                if let Some(hay) = Prop::spawn(
                    host,
                    dimension,
                    Body::Block("minecraft:hay_block"),
                    spot,
                    [0.0, 0.0],
                    pose,
                    Style::plain().glide(4),
                ) {
                    hay.glide(host, [spot[0], at[1] + 0.5, spot[2]], None);
                    self.hay.push(hay);
                }
            }
        }
        if t == 14 {
            // Dark oak rails drop in across the pen and snap.
            for i in 0..4 {
                let a = i as f64 / 4.0 * std::f64::consts::TAU + 0.3;
                let high = [at[0] + a.cos() * 2.4, at[1] + 7.0, at[2] + a.sin() * 2.4];
                let pose = Pose::block([0.4, 2.6, 0.4]);
                if let Some(rail) = Prop::spawn(
                    host,
                    dimension,
                    Body::Block("minecraft:dark_oak_log"),
                    high,
                    [0.0, 0.0],
                    pose,
                    Style::glowing(DUST as i32).glide(6),
                ) {
                    rail.glide(host, [high[0], at[1] + 1.4, high[2]], None);
                    self.rails.push(rail);
                }
            }
        }
        if t == 24 {
            // The saddle falls onto the middle.
            let high = [at[0], at[1] + 6.0, at[2]];
            let pose = Pose::sized(1.4).turned(shape::quat([1.0, 0.0, 0.0], 0.4));
            if let Some(saddle) = Prop::spawn(
                host,
                dimension,
                Body::Item("minecraft:leather_horse_armor"),
                high,
                [0.0, 0.0],
                pose,
                Style::glowing(HAY as i32).glide(12),
            ) {
                saddle.glide(host, [at[0], at[1] + 1.8, at[2]], None);
                self.saddle = Some(saddle);
            }
            look::puff(
                host,
                level,
                &Look::block("minecraft:hay_block").spread(1.6, 0.3, 1.6).speed(0.1).count(12),
                [at[0], at[1] + 0.2, at[2]],
                Tier::Show,
            );
        }
        if t == 40 {
            // The saddle bursts; dust pours through the pen.
            if let Some(saddle) = self.saddle.take() {
                saddle.remove(host);
            }
            self.sound = Some(Playing::new(RITE_RAM));
            stage::play(
                host,
                dimension,
                Vortex {
                    center: [at[0], at[1] + 1.4, at[2]],
                    radius: 5.5,
                    height: 4.0,
                    ticks: 56,
                    arms: 6,
                    inward: true,
                    look: Look::block("minecraft:hay_block"),
                    t: 0,
                },
            );
            look::puff(
                host,
                level,
                &Look::dust(DUST, 1.6).spread(1.4, 1.0, 1.4).speed(0.14).count(30),
                [at[0], at[1] + 1.6, at[2]],
                Tier::Show,
            );
        }
        if t >= 44 && t % 6 == 0 {
            let a = (t as f64 * 0.5) % std::f64::consts::TAU;
            look::puff(
                host,
                level,
                &Look::block("minecraft:hay_block").spread(0.5, 0.2, 0.5).speed(0.12).count(5),
                [at[0] + a.cos() * 2.4, at[1] + 0.4, at[2] + a.sin() * 2.4],
                Tier::Ambient,
            );
        }
        if t == 86 {
            // Everything breaks at once: hay, rails and dust.
            look::puff(host, level, &Look::of(Pt::Explosion).spread(1.0, 0.8, 1.0).count(4), [at[0], at[1] + 1.0, at[2]], Tier::Show);
            look::puff(host, level, &Look::dust(HAY, 2.0).spread(1.8, 0.8, 1.8).count(40), [at[0], at[1] + 0.8, at[2]], Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 7.5, 22, Look::block("minecraft:hay_block")));
            for hay in self.hay.drain(..) {
                hay.remove(host);
            }
            for rail in self.rails.drain(..) {
                rail.remove(host);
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
        look::puff(host, level, &Look::dust(DUST, 1.8).spread(1.2, 1.2, 1.2).speed(0.1).count(26), at, Tier::Show);
        sound::play(host, level, "entity.ravager.roar", at, 5.0, 0.5, Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for prop in self.hay.drain(..) {
            prop.remove(host);
        }
        for rail in self.rails.drain(..) {
            rail.remove(host);
        }
        if let Some(saddle) = self.saddle.take() {
            saddle.remove(host);
        }
    }
}

// --- The Hooves Return -----------------------------------------------------------------------

const RISE_TICKS: i32 = 70;
const RISE_OPEN: Score = &[
    hit(0, "entity.ravager.ambient", 0.45, 4.5),
    roll(4, "entity.ravager.step", 0.5, 4.5, 6, 5, 0.05),
    hit(34, "entity.ravager.roar", 0.4, 5.0),
];

/// The Hooves Return: two great dark-oak tusks split the ground and rise around the mark while
/// a storm of dust circles them.
pub struct HoovesReturn {
    at: P,
    tusks: Vec<Prop>,
    sound: Option<Playing>,
}

impl HoovesReturn {
    pub fn new() -> Self {
        Self {
            at: [0.0; 3],
            tusks: Vec::new(),
            sound: None,
        }
    }
}

impl Prelude for HoovesReturn {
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
            for (i, dir) in [-1.0_f64, 1.0].into_iter().enumerate() {
                let x = at[0] + dir * 1.9;
                let pose = Pose::block([0.55, 3.2, 0.55]).turned(shape::quat([0.0, 0.0, 1.0], 0.22 * dir as f32));
                if let Some(tusk) = Prop::spawn(
                    host,
                    dimension,
                    Body::Block("minecraft:dark_oak_log"),
                    [x, at[1] - 2.6, at[2]],
                    [0.0, 0.0],
                    pose,
                    Style::glowing(ROAD as i32).glide(6),
                ) {
                    tusk.glide(host, [x, at[1] + (1.6 - i as f64 * 0.3), at[2]], None);
                    self.tusks.push(tusk);
                }
            }
            stage::play(
                host,
                dimension,
                Vortex {
                    center: [at[0], at[1] + 1.2, at[2]],
                    radius: 5.0,
                    height: 4.5,
                    ticks: 62,
                    arms: 5,
                    inward: true,
                    look: Look::dust(DUST, 1.4),
                    t: 0,
                },
            );
        }
        if t >= 2 && t % 4 == 0 && t < 62 {
            let a = t as f64 * 0.2;
            look::puff(
                host,
                level,
                &Look::block("minecraft:hay_block").spread(0.6, 0.2, 0.6).speed(0.1).count(4),
                [at[0] + a.cos() * 3.0, at[1] + 0.5, at[2] + a.sin() * 3.0],
                Tier::Ambient,
            );
        }
        if t == 62 {
            look::puff(host, level, &Look::of(Pt::Explosion).spread(1.0, 0.8, 1.0).count(3), [at[0], at[1] + 1.0, at[2]], Tier::Show);
            look::puff(host, level, &Look::dust(HAY, 2.0).spread(1.8, 0.8, 1.8).count(38), [at[0], at[1] + 0.8, at[2]], Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 6.5, 22, Look::block("minecraft:dark_oak_log")));
            sound::play(host, level, "entity.ravager.roar", [at[0], at[1] + 1.2, at[2]], 5.0, 0.55, Tier::Show);
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 1.2, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for tusk in self.tusks.drain(..) {
            tusk.remove(host);
        }
    }
}

/// The Unyoked Breaks Free, as a `RiteSpec::show` constructor.
pub fn unyoked_breaks_free(at: P) -> Box<dyn RiteShow> {
    Box::new(UnyokedBreaksFree::new(at))
}
