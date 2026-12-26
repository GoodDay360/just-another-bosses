//! The Gilded Warden's rites: **The Crown Is Forged** (summoning) and **The Crown Reforges**
//! (the second phase rising).
//!
//! The Crown Is Forged: gold blocks tumble in from the dark and lock into a crown ring over
//! the altar, a golden axe plants itself beneath it, gold ingots rain, and the anvil of the
//! Bastion rings out as the Warden takes his post.
//! The Crown Reforges: the gold blocks whirl back together over the mark, the crown closes
//! with a golden clap and a burst of pale gold light.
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

const GOLD: u32 = 0xD8A040;
const BRONZE: u32 = 0x8A6A30;
const PALE: u32 = 0xFFF0C0;

const CROWN: usize = 5;

const RITE_TICKS: i32 = 104;
const RITE_OPEN: Score = &[
    hit(0, "block.gilded_blackstone.place", 0.55, 4.0),
    roll(4, "block.gold_block.place", 0.6, 3.5, 5, 6, 0.05),
    hit(20, "block.anvil.land", 0.55, 3.5),
];
const RITE_AXE: Score = &[
    hit(0, "item.goat_horn.sound.0", 0.5, 4.5),
    roll(0, "item.armor.equip_gold", 0.65, 3.5, 4, 6, 0.06),
    hit(22, "entity.piglin_brute.ambient", 0.5, 5.0),
];
const RITE_BURST: Score = &[
    hit(0, "block.anvil.land", 0.5, 5.0),
    hit(0, "entity.piglin_brute.ambient", 0.5, 5.0),
    roll(3, "block.gold_block.break", 0.6, 4.0, 3, 3, 0.08),
];

pub struct CrownIsForged {
    at: P,
    crown: Vec<Prop>,
    axe: Option<Prop>,
    sound: Option<Playing>,
}

impl CrownIsForged {
    pub fn new(at: P) -> Self {
        Self {
            at: [at[0], at[1] - 0.6, at[2]],
            crown: Vec::new(),
            axe: None,
            sound: None,
        }
    }

    fn crown_at(&self, i: usize, t: i32, closed: bool) -> P {
        let a = i as f64 / CROWN as f64 * std::f64::consts::TAU + if closed { 0.0 } else { t as f64 * 0.14 };
        let r = if closed { 1.1 } else { 4.6 - (t as f64 / 60.0).clamp(0.0, 1.0) * 3.1 };
        let y = if closed { 3.1 } else { 5.0 - (t as f64 / 60.0).clamp(0.0, 1.0) * 1.9 };
        [self.at[0] + a.cos() * r, self.at[1] + y, self.at[2] + a.sin() * r]
    }
}

impl RiteShow for CrownIsForged {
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
            for i in 0..CROWN {
                let a = i as f64 / CROWN as f64 * std::f64::consts::TAU;
                let from = [at[0] + a.cos() * 4.6, at[1] + 5.0, at[2] + a.sin() * 4.6];
                if let Some(block) = Prop::spawn(
                    host,
                    dimension,
                    Body::Block("minecraft:gold_block"),
                    from,
                    [0.0, 0.0],
                    Pose::block_centred([0.45; 3]),
                    Style::glowing(GOLD as i32).glide(6),
                ) {
                    self.crown.push(block);
                }
            }
        }
        if (4..64).contains(&t) && t % 2 == 0 {
            for (i, block) in self.crown.iter().enumerate() {
                let pos = self.crown_at(i, t, false);
                block.glide(
                    host,
                    pos,
                    Some([t as f32 * 30.0 + i as f32 * 50.0, 0.0]),
                );
            }
            if t % 12 == 0 {
                look::puff(
                    host,
                    level,
                    &Look::dust(GOLD, 1.2).spread(0.8, 0.5, 0.8).speed(0.04).count(6),
                    [at[0], at[1] + 3.2, at[2]],
                    Tier::Ambient,
                );
            }
        }
        if t == 30 {
            let high = [at[0], at[1] + 6.0, at[2]];
            let pose = Pose::sized(1.8).turned(shape::quat([0.0, 0.0, 1.0], std::f32::consts::PI));
            if let Some(axe) = Prop::spawn(
                host,
                dimension,
                Body::Item("minecraft:golden_axe"),
                high,
                [0.0, 0.0],
                pose,
                Style::glowing(PALE as i32).glide(10),
            ) {
                axe.glide(host, [at[0], at[1] + 1.8, at[2]], None);
                self.axe = Some(axe);
            }
        }
        if t == 64 {
            self.sound = Some(Playing::new(RITE_AXE));
            let places: Vec<P> = (0..self.crown.len()).map(|i| self.crown_at(i, t, true)).collect();
            for (i, block) in self.crown.iter_mut().enumerate() {
                block.glide(host, places[i], Some([0.0, 0.0]));
                block.pose(host, Pose::block_centred([0.5; 3]), 8, Tier::Show);
            }
            look::puff(
                host,
                level,
                &Look::dust(PALE, 1.5).spread(0.9, 0.4, 0.9).speed(0.06).count(20),
                [at[0], at[1] + 3.1, at[2]],
                Tier::Show,
            );
        }
        if t == 84 {
            self.sound = Some(Playing::new(RITE_BURST));
            let core = [at[0], at[1] + 2.4, at[2]];
            look::puff(host, level, &Look::of(Pt::Crit).spread(1.2, 1.2, 1.2).speed(0.14).count(32), core, Tier::Show);
            look::puff(host, level, &Look::dust(PALE, 1.6).spread(1.2, 1.2, 1.2).count(26), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 7.0, 22, Look::dust(GOLD, 1.4)));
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
        look::puff(host, level, &Look::dust(GOLD, 1.6).spread(1.1, 1.2, 1.1).speed(0.1).count(26), at, Tier::Show);
        sound::play(host, level, "entity.piglin_brute.ambient", at, 5.0, 0.5, Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for block in self.crown.drain(..) {
            block.remove(host);
        }
        if let Some(axe) = self.axe.take() {
            axe.remove(host);
        }
    }
}

// --- The Crown Reforges ----------------------------------------------------------------------

const RISE_TICKS: i32 = 70;
const RISE_OPEN: Score = &[
    hit(0, "item.armor.equip_gold", 0.65, 4.0),
    roll(2, "block.gold_block.place", 0.6, 3.5, 4, 7, 0.05),
    hit(28, "block.anvil.land", 0.5, 4.5),
];
const RISE_BURST: Score = &[
    hit(0, "block.anvil.land", 0.5, 5.0),
    hit(0, "item.goat_horn.sound.0", 0.5, 5.0),
    hit(3, "entity.piglin_brute.ambient", 0.5, 5.0),
];

pub struct CrownReforges {
    at: P,
    crown: Vec<Prop>,
    sound: Option<Playing>,
}

impl CrownReforges {
    pub fn new() -> Self {
        Self {
            at: [0.0; 3],
            crown: Vec::new(),
            sound: None,
        }
    }

    fn block_at(&self, i: usize, t: i32) -> P {
        let a = i as f64 / CROWN as f64 * std::f64::consts::TAU + t as f64 * 0.13;
        let k = (t as f64 / RISE_TICKS as f64).clamp(0.0, 1.0);
        let r = 4.4 - k * 3.3;
        let y = 1.4 + k * 1.7;
        [self.at[0] + a.cos() * r, self.at[1] + y, self.at[2] + a.sin() * r]
    }
}

impl Prelude for CrownReforges {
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
            for i in 0..CROWN {
                let a = i as f64 / CROWN as f64 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 4.4, at[1] + 1.4, at[2] + a.sin() * 4.4];
                if let Some(block) = Prop::spawn(
                    host,
                    dimension,
                    Body::Block("minecraft:gold_block"),
                    spot,
                    [0.0, 0.0],
                    Pose::block_centred([0.42; 3]),
                    Style::glowing(GOLD as i32).glide(5),
                ) {
                    self.crown.push(block);
                }
            }
            stage::play(
                host,
                dimension,
                Vortex {
                    center: [at[0], at[1] + 2.0, at[2]],
                    radius: 4.8,
                    height: 4.0,
                    ticks: 62,
                    arms: 5,
                    inward: true,
                    look: Look::of(Pt::Crit),
                    t: 0,
                },
            );
        }
        if t >= 2 && t % 2 == 0 {
            for (i, block) in self.crown.iter().enumerate() {
                block.glide(host, self.block_at(i, t), Some([t as f32 * 32.0 + i as f32 * 52.0, 0.0]));
            }
            if t % 10 == 0 {
                look::puff(
                    host,
                    level,
                    &Look::dust(GOLD, 1.3).spread(0.6, 0.4, 0.6).speed(0.05).count(5),
                    [at[0], at[1] + 2.2, at[2]],
                    Tier::Ambient,
                );
            }
        }
        if t == 62 {
            self.sound = Some(Playing::new(RISE_BURST));
            let core = [at[0], at[1] + 2.4, at[2]];
            look::puff(host, level, &Look::dust(PALE, 1.6).spread(1.2, 1.2, 1.2).speed(0.14).count(32), core, Tier::Show);
            look::puff(host, level, &Look::dust(BRONZE, 1.5).spread(1.3, 1.0, 1.3).count(24), [at[0], at[1] + 1.0, at[2]], Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 6.5, 22, Look::dust(GOLD, 1.4)));
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 1.8, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for block in self.crown.drain(..) {
            block.remove(host);
        }
    }
}

/// The Crown Is Forged, as a `RiteSpec::show` constructor.
pub fn crown_is_forged(at: P) -> Box<dyn RiteShow> {
    Box::new(CrownIsForged::new(at))
}
