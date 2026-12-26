//! The Rotting Villager's own rites: the stall rising out of its altar (**The Stall Rises**),
//! and the emerald it comes back through (**The Stall Reopens**).
//!
//! The Stall Rises: oak-fence posts drive up around the altar, emeralds rain out of the dark
//! and spiral around an emerald block hanging over the middle; the block drops, cracks with
//! living green light and bursts, leaving the Villager standing at its stall.
//! The Stall Reopens: the emerald block pushes up out of the ground while rot-green light
//! boils off it, emerald coins whirl in and strike it, and it bursts as the next phase rises.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Rain, Shockwave, Vortex};
use crate::common::kit::RiteShow;
use crate::common::phases::Prelude;
use crate::common::rng::Rng;

/// Living green (a good trade) and rot green (a bad one).
const GOOD: u32 = 0x7CE86A;
const PALE: u32 = 0xA8FFB0;
const ROT: u32 = 0x4C7A3C;

const EMERALDS: usize = 12;

const RITE_TICKS: i32 = 110;
const RITE_OPEN: Score = &[
    hit(0, "entity.villager.ambient", 0.6, 4.0),
    roll(2, "block.wood.place", 0.55, 3.5, 4, 5, 0.06),
    hit(14, "block.amethyst_block.chime", 0.6, 3.0),
];
const RITE_DROP: Score = &[
    hit(0, "block.brewing_stand.brew", 0.5, 4.0),
    roll(2, "block.gravel.break", 0.6, 3.0, 4, 8, 0.05),
    hit(18, "entity.villager.trade", 0.55, 4.0),
];
const RITE_BURST: Score = &[
    hit(0, "block.amethyst_block.resonate", 0.5, 5.0),
    hit(0, "entity.villager.celebrate", 0.6, 4.5),
    hit(4, "entity.zombie_villager.ambient", 0.5, 5.0),
    roll(6, "block.wood.break", 0.55, 3.5, 4, 3, 0.05),
];

/// The Stall Rises: the marketplace takes shape around the altar, then bursts open.
pub struct StallRises {
    at: P,
    posts: Vec<Prop>,
    emeralds: Vec<Prop>,
    core: Option<Prop>,
    sound: Option<Playing>,
}

impl StallRises {
    pub fn new(at: P) -> Self {
        Self {
            at: [at[0], at[1] - 0.6, at[2]],
            posts: Vec::new(),
            emeralds: Vec::new(),
            core: None,
            sound: None,
        }
    }

    fn post_at(&self, corner: usize) -> P {
        let s = if corner % 2 == 0 { 1.0 } else { -1.0 };
        let t = if corner / 2 == 0 { 1.0 } else { -1.0 };
        [self.at[0] + s * 2.1, self.at[1], self.at[2] + t * 2.1]
    }

    fn orbit(&self, i: usize, t: i32) -> P {
        let a = i as f64 / EMERALDS as f64 * std::f64::consts::TAU + t as f64 * 0.11;
        let r = 4.4 - (t as f64 / RITE_TICKS as f64).clamp(0.0, 1.0) * 3.0;
        [
            self.at[0] + a.cos() * r,
            self.at[1] + 3.4 + (i % 3) as f64 * 0.5 - (t as f64 / RITE_TICKS as f64) * 1.0,
            self.at[2] + a.sin() * r,
        ]
    }
}

impl RiteShow for StallRises {
    fn length(&self) -> i32 {
        RITE_TICKS
    }

    fn tick(
        &mut self,
        host: &mut dyn ServerHost,
        level: LevelRef,
        dimension: &str,
        t: i32,
        rng: &mut Rng,
    ) {
        let at = self.at;
        if t == 0 {
            self.sound = Some(Playing::new(RITE_OPEN));
            // Four oak-fence posts drive up around the altar, like a stall being planted.
            for corner in 0..4 {
                let below = [self.post_at(corner)[0], at[1] - 1.5, self.post_at(corner)[2]];
                let pose = Pose::block_centred([0.24, 2.0, 0.24]);
                if let Some(post) = Prop::spawn(
                    host,
                    dimension,
                    Body::Block("minecraft:oak_fence"),
                    below,
                    [0.0, 0.0],
                    pose,
                    Style::glowing(GOOD as i32).glide(8),
                ) {
                    self.posts.push(post);
                }
            }
        }
        if t == 4 {
            for corner in 0..4 {
                let here = self.post_at(corner);
                let up = [here[0], here[1] + 1.1, here[2]];
                if let Some(post) = self.posts.get(corner) {
                    post.glide(host, up, None);
                }
            }
            look::puff(
                host,
                level,
                &Look::block("minecraft:oak_planks").spread(0.9, 0.15, 0.9).speed(0.12).count(5),
                [at[0], at[1] + 0.1, at[2]],
                Tier::Show,
            );
        }
        if t == 18 {
            // Emeralds rain out of the dark above the altar.
            stage::play(
                host,
                dimension,
                Rain {
                    center: at,
                    radius: 4.5,
                    height: 7.0,
                    rate: 4,
                    ticks: 64,
                    look: Look::dust(GOOD, 1.2).count(2),
                    t: 0,
                },
            );
            for i in 0..EMERALDS {
                let a = i as f64 / EMERALDS as f64 * std::f64::consts::TAU;
                let high = [at[0] + a.cos() * 4.4, at[1] + 6.0 + (i % 3) as f64 * 0.8, at[2] + a.sin() * 4.4];
                let pose = Pose::sized(0.7).turned(shape::quat([0.0, 1.0, 0.0], i as f32 * 0.5));
                if let Some(gem) = Prop::spawn(
                    host,
                    dimension,
                    Body::Item("minecraft:emerald"),
                    high,
                    [0.0, 0.0],
                    pose,
                    Style::glowing(GOOD as i32).glide(6),
                ) {
                    self.emeralds.push(gem);
                }
            }
        }
        if t == 26 {
            // The emerald block hangs over the middle, then drops.
            let high = [at[0], at[1] + 7.5, at[2]];
            if let Some(core) = Prop::spawn(
                host,
                dimension,
                Body::Block("minecraft:emerald_block"),
                high,
                [0.0, 0.0],
                Pose::block_centred([0.85; 3]),
                Style::glowing(GOOD as i32).glide(20),
            ) {
                self.core = Some(core);
            }
        }
        if t >= 18 && t < 104 && t % 2 == 0 {
            for (i, gem) in self.emeralds.iter().enumerate() {
                gem.glide(host, self.orbit(i, t), Some([t as f32 * 12.0 + i as f32 * 30.0, 0.0]));
            }
        }
        if t == 44
            && let Some(core) = &self.core
        {
            core.glide(host, [at[0], at[1] + 2.1, at[2]], None);
            self.sound = Some(Playing::new(RITE_DROP));
            stage::play(
                host,
                dimension,
                Vortex {
                    center: [at[0], at[1] + 2.0, at[2]],
                    radius: 5.0,
                    height: 4.0,
                    ticks: 50,
                    arms: 5,
                    inward: true,
                    look: Look::dust(GOOD, 1.3),
                    t: 0,
                },
            );
        }
        // The core cracks: pulse and spill living green light.
        if t >= 60 && t < 100 && t % 8 == 0
            && let Some(core) = &mut self.core
        {
            let grow = 0.9 + (t - 60) as f32 * 0.006;
            core.pose(host, Pose::block_centred([grow; 3]).turned(shape::quat([0.0, 1.0, 0.0], t as f32 * 0.08)), 6, Tier::Show);
            let core_at = [at[0], at[1] + 2.1, at[2]];
            look::puff(host, level, &Look::of(Pt::Totem).spread(0.5, 0.5, 0.5).speed(0.05).count(5), core_at, Tier::Show);
            look::puff(host, level, &Look::of(Pt::Witch).spread(0.5, 0.5, 0.5).speed(0.04).count(3), core_at, Tier::Show);
            if rng.unit() < 0.5 {
                sound::play(host, level, "block.amethyst_block.chime", core_at, 1.6, 1.4 - t as f32 * 0.004, Tier::Show);
            }
        }
        if t >= 60 && t % 10 == 0 {
            let core_at = [at[0], at[1] + 0.2, at[2]];
            stage::play(
                host,
                dimension,
                Column::new(core_at, 3.4, 0.5, 26, 12, Look::dust(GOOD, 1.1).spread(0.2, 0.2, 0.2).count(2)),
            );
        }
        if t == 100 {
            self.sound = Some(Playing::new(RITE_BURST));
            let core_at = [at[0], at[1] + 2.1, at[2]];
            look::puff(host, level, &Look::of(Pt::Totem).spread(0.9, 0.9, 0.9).speed(0.12).count(30), core_at, Tier::Show);
            look::puff(host, level, &Look::dust(PALE, 1.6).spread(0.9, 0.9, 0.9).count(26), core_at, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 7.0, 26, Look::dust(GOOD, 1.3)));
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
        look::puff(host, level, &Look::of(Pt::Witch).spread(1.0, 1.2, 1.0).speed(0.08).count(34), at, Tier::Show);
        look::puff(host, level, &Look::dust(GOOD, 1.5).spread(1.0, 1.2, 1.0).count(24), at, Tier::Show);
        sound::play(host, level, "block.amethyst_block.chime", at, 5.0, 0.6, Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for post in self.posts.drain(..) {
            post.remove(host);
        }
        for gem in self.emeralds.drain(..) {
            gem.remove(host);
        }
        if let Some(core) = self.core.take() {
            core.remove(host);
        }
    }
}

// --- The Stall Reopens: the second rise ----------------------------------------------------

const RISE_TICKS: i32 = 70;
const RISE_OPEN: Score = &[
    hit(0, "entity.villager.trade", 0.55, 4.5),
    roll(2, "block.brewing_stand.brew", 0.5, 3.5, 3, 7, 0.06),
    hit(26, "entity.villager.celebrate", 0.55, 4.0),
];
const RISE_BURST: Score = &[
    hit(0, "block.amethyst_block.resonate", 0.5, 5.0),
    hit(0, "item.goat_horn.sound.7", 0.5, 5.0),
    hit(3, "entity.zombie_villager.ambient", 0.5, 5.0),
];

/// The Stall Reopens: an emerald block pushes up out of the altar with the rot boiling off it
/// while emerald coins spin in and break against it.
pub struct StallReopens {
    at: P,
    core: Option<Prop>,
    coins: Vec<Prop>,
    sound: Option<Playing>,
}

impl StallReopens {
    pub fn new() -> Self {
        Self {
            at: [0.0; 3],
            core: None,
            coins: Vec::new(),
            sound: None,
        }
    }

    fn coin_at(&self, i: usize, t: i32) -> P {
        let a = i as f64 / 3.0 * std::f64::consts::TAU + t as f64 * 0.09;
        let r = 3.6 - (t as f64 / RISE_TICKS as f64) * 2.6;
        [
            self.at[0] + a.cos() * r,
            self.at[1] + 1.4 + (i as f64 * 0.4),
            self.at[2] + a.sin() * r,
        ]
    }
}

impl Prelude for StallReopens {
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
            self.at = [at[0], at[1] - 0.6, at[2]];
            self.sound = Some(Playing::new(RISE_OPEN));
            let below = [at[0], at[1] - 1.6, at[2]];
            if let Some(core) = Prop::spawn(
                host,
                dimension,
                Body::Block("minecraft:emerald_block"),
                below,
                [0.0, 0.0],
                Pose::block_centred([0.9; 3]),
                Style::glowing(GOOD as i32).glide(16),
            ) {
                self.core = Some(core);
            }
            for i in 0..3 {
                let pose = Pose::sized(0.75);
                let a = i as f64 / 3.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 4.0, at[1] + 2.4, at[2] + a.sin() * 4.0];
                if let Some(coin) = Prop::spawn(
                    host,
                    dimension,
                    Body::Item("minecraft:emerald"),
                    spot,
                    [0.0, 0.0],
                    pose,
                    Style::glowing(PALE as i32).glide(5),
                ) {
                    self.coins.push(coin);
                }
            }
            look::puff(
                host,
                level,
                &Look::of(Pt::Witch).spread(1.2, 0.3, 1.2).speed(0.08).count(18),
                [at[0], at[1] + 0.2, at[2]],
                Tier::Show,
            );
        }
        if t == 12
            && let Some(core) = &self.core
        {
            core.glide(host, [at[0], at[1] + 1.6, at[2]], None);
            stage::play(
                host,
                dimension,
                Vortex {
                    center: [at[0], at[1] + 1.6, at[2]],
                    radius: 4.5,
                    height: 4.0,
                    ticks: 52,
                    arms: 4,
                    inward: false,
                    look: Look::dust(ROT, 1.3),
                    t: 0,
                },
            );
            stage::play(
                host,
                dimension,
                Column::new([at[0], at[1] + 0.1, at[2]], 3.2, 0.55, 56, 16, Look::dust(GOOD, 1.2)),
            );
        }
        if t >= 12 && t % 2 == 0 {
            for (i, coin) in self.coins.iter().enumerate() {
                coin.glide(host, self.coin_at(i, t), Some([t as f32 * 16.0, 0.0]));
            }
            if t % 6 == 0
                && let Some(core) = &mut self.core
            {
                core.pose(
                    host,
                    Pose::block_centred([0.9 + ((t % 12) as f32) * 0.03; 3]).turned(shape::quat([0.0, 1.0, 0.0], t as f32 * 0.1)),
                    6,
                    Tier::Show,
                );
                let core_at = [at[0], at[1] + 1.6, at[2]];
                look::puff(host, level, &Look::of(Pt::Witch).spread(0.4, 0.4, 0.4).speed(0.04).count(3), core_at, Tier::Ambient);
                look::puff(host, level, &Look::dust(GOOD, 1.2).spread(0.4, 0.4, 0.4).count(3), core_at, Tier::Ambient);
            }
        }
        if t == 64 {
            self.sound = Some(Playing::new(RISE_BURST));
            let core_at = [at[0], at[1] + 1.6, at[2]];
            look::puff(host, level, &Look::of(Pt::Totem).spread(1.0, 1.0, 1.0).speed(0.12).count(30), core_at, Tier::Show);
            look::puff(host, level, &Look::dust(PALE, 1.6).spread(1.0, 1.0, 1.0).count(26), core_at, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 6.0, 22, Look::dust(GOOD, 1.2)));
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 1.4, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(core) = self.core.take() {
            core.remove(host);
        }
        for coin in self.coins.drain(..) {
            coin.remove(host);
        }
    }
}

/// The Stall Rises, as a `RiteSpec::show` constructor.
pub fn stall_rises(at: P) -> Box<dyn RiteShow> {
    Box::new(StallRises::new(at))
}
