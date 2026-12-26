//! The Gale Breeze's kit: a gyroscope of breeze rods spinning around it on two tilted rings,
//! air shearing off it, its moves, its turn into a living storm, its death (the wind dying),
//! and the rite where the gale gathers.
//!
//! Its dangers are pale sky blue while it aims and turn storm violet once they can't move.
use mod_api::{LevelRef, ServerHost};

use crate::common::boss::{Attack, Ctx};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Debris, Keyframed, Shockwave, Vortex};
use crate::common::cine::tell::Palette;
use crate::common::kit::{Kit, Mood, Presence, RiteShow};
use crate::common::rng::Rng;

use super::moves;

pub const SKY: u32 = 0xA8E6FF;
pub const STORM: u32 = 0xB77BFF;
pub const PALETTE: Palette = Palette::new(Look::dust(SKY, 1.5), Look::dust(STORM, 1.8), 8);

pub const WIND_BLAST: Blast = Blast {
    radius: 3.0,
    centre: "minecraft:gust_emitter_large",
    scatter: &[("minecraft:gust", 2), ("minecraft:cloud", 3), ("minecraft:white_ash", 2)],
    sound: "minecraft:entity.wind_charge.wind_burst",
};

pub struct BreezeKit;
pub static KIT: BreezeKit = BreezeKit;

impl Kit for BreezeKit {
    fn prelude(&self) -> Option<Box<dyn crate::common::phases::Prelude>> {
        Some(Box::new(super::rise::EndlessGale::new()))
    }

    fn count(&self) -> usize {
        4
    }

    fn config(&self) -> String {
        moves::CONFIG.to_owned()
    }

    fn start(&self, index: usize, cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Box<dyn Attack>> {
        match index {
            0 => Some(Box::new(moves::CycloneLanes::start(cx, rng, focus, enraged)?)),
            1 => Some(Box::new(moves::Downburst::start(cx, rng, focus, enraged)?)),
            2 => Some(Box::new(moves::GaleCrescents::start(cx, rng, focus, enraged)?)),
            3 => Some(Box::new(moves::EyeOfTheStorm::start(cx, rng)?)),
            _ => None,
        }
    }

    fn presence(&self) -> Box<dyn Presence> {
        Box::new(Gyre::default())
    }

    fn rite(&self, at: P) -> Option<Box<dyn RiteShow>> {
        Some(Box::new(GaleGathers::new(at)))
    }
}

/// Rods on each of its two rings.
const PER_RING: usize = 3;

const ARRIVE: Score = &[
    hit(0, "entity.breeze.wind_burst", 0.5, 4.0),
    hit(0, "entity.breeze.inhale", 0.5, 3.0),
    roll(2, "entity.breeze.whirl", 0.5, 3.0, 4, 4, 0.12),
    hit(8, "item.goat_horn.sound.2", 0.7, 3.0),
];
const TURN: Score = &[
    hit(0, "entity.breeze.inhale", 0.5, 4.0),
    roll(0, "entity.breeze.whirl", 0.5, 3.0, 12, 4, 0.08),
    roll(10, "item.elytra.flying", 0.6, 2.0, 2, 18, 0.2),
    hit(44, "item.goat_horn.sound.2", 0.5, 5.0),
    hit(45, "entity.wind_charge.wind_burst", 0.5, 5.0),
];
const DEATH: Score = &[
    hit(0, "entity.breeze.death", 0.5, 4.0),
    roll(0, "entity.breeze.whirl", 1.2, 2.0, 10, 3, -0.07),
    hit(30, "entity.breeze.wind_burst", 0.5, 3.0),
];

/// Where rod `i` of ring `ring` sits at `spin`, around `centre`: each ring tilted its own way.
fn gyre_point(centre: P, ring: usize, i: usize, spin: f64, radius: f64) -> P {
    let a = spin * if ring == 0 { 1.0 } else { -1.3 } + i as f64 / PER_RING as f64 * std::f64::consts::TAU;
    let (x, z) = (radius * a.cos(), radius * a.sin());
    // Tilt: ring 0 around x, ring 1 around z.
    let tilt: f64 = if ring == 0 { 0.6 } else { -0.6 };
    let (s, c) = tilt.sin_cos();
    if ring == 0 {
        [centre[0] + x, centre[1] + z * s, centre[2] + z * c]
    } else {
        [centre[0] + x * c, centre[1] + x * s, centre[2] + z]
    }
}

#[derive(Default)]
struct Gyre {
    rods: Vec<Prop>,
    spin: f64,
    tick: i32,
    started: bool,
    sound: Option<Playing>,
    spread: f64,
}

impl Gyre {
    fn ensure(&mut self, cx: &mut Ctx<'_>) {
        self.started = true;
        if !self.rods.is_empty() || self.tick % 20 != 0 {
            return;
        }
        let Some(eyes) = cx.eyes() else { return };
        for _ in 0..PER_RING * 2 {
            if let Some(p) = Prop::spawn(cx.host, cx.dimension, Body::Item("minecraft:breeze_rod"), eyes, [0.0, 0.0], Pose::sized(1.1), Style::glowing(SKY as i32).glide(2)) {
                self.rods.push(p);
            }
        }
        self.spread = 1.0;
    }

    fn place(&mut self, cx: &mut Ctx<'_>, radius: f64) {
        let Some(at) = cx.position() else { return };
        let centre = shape::up(at, 0.9);
        for (k, p) in self.rods.iter().enumerate() {
            let pt = gyre_point(centre, k / PER_RING, k % PER_RING, self.spin, radius);
            p.glide(cx.host, pt, Some([(self.spin * 120.0) as f32 + k as f32 * 60.0, (self.spin * 80.0) as f32]));
        }
    }
}

impl Presence for Gyre {
    fn arrive(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        self.ensure(cx);
        let Some(at) = cx.position() else { return };
        stage::play(cx.host, cx.dimension, stage::Sound::new(at, ARRIVE));
        stage::play(cx.host, cx.dimension, Shockwave::new(at, 9.0, 12, Look::of(Pt::Cloud).count(2)).trail(Look::of(Pt::Gust)));
        stage::play(cx.host, cx.dimension, Vortex { center: at, radius: 1.5, height: 6.0, ticks: 20, arms: 4, inward: false, look: Look::of(Pt::WhiteAsh).count(3), t: 0 });
        impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 1.0), &WIND_BLAST, Tier::Show);
        Debris::burst(cx.host, cx.dimension, "minecraft:tuff", at, 4, 0.5, 0.35, rng);
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, mood: Mood, _rng: &mut Rng) {
        self.ensure(cx);
        self.tick += 1;
        self.spin += if mood.enraged { 0.32 } else { 0.18 };
        if self.tick % 2 == 0 && self.sound.is_none() {
            self.place(cx, if mood.enraged { 1.9 } else { 1.5 } * mood.size);
        }
        let Some(at) = cx.position() else { return };
        if self.tick % 2 == 0 {
            // Air shearing off it in a slow spiral.
            let h = shape::helix(shape::up(at, 0.2), 1.1 * mood.size, 2.4 * mood.size, 1.2, self.spin * 0.7, 8);
            look::draw(cx.host, cx.level, &Look::of(Pt::WhiteAsh).count(2), &h, Tier::Ambient);
        }
        if self.tick % 4 == 0 {
            look::puff(cx.host, cx.level, &Look::of(Pt::Cloud).spread(0.8, 0.05, 0.8).speed(0.02).count(2), at, Tier::Ambient);
        }
        if mood.enraged && self.tick % 6 == 0 {
            look::puff(cx.host, cx.level, &Look::of(Pt::Gust).spread(1.5, 1.0, 1.5).count(1), shape::up(at, 1.2), Tier::Ambient);
            look::puff(cx.host, cx.level, &Look::dust(STORM, 1.2).spread(1.5, 1.5, 1.5).count(6), shape::up(at, 1.2), Tier::Ambient);
        }
    }

    fn enrage_ticks(&self) -> i32 {
        60
    }

    fn enrage(&mut self, cx: &mut Ctx<'_>, t: i32, rng: &mut Rng) {
        let Some(at) = cx.position() else { return };
        if t == 0 {
            self.sound = Some(Playing::new(TURN));
        }
        if let Some(s) = &mut self.sound
            && !s.tick(cx.host, cx.level, at)
        {
            self.sound = None;
        }
        // The rings spin up and swell into a storm around it, then snap tight.
        self.tick += 1;
        self.spin += 0.2 + 0.02 * t.min(44) as f64;
        let radius = if t < 44 { 1.5 + 3.5 * shape::ease(t as f64 / 44.0) } else { 1.9 };
        if t % 2 == 0 {
            self.place(cx, radius);
        }
        if t % 2 == 0 {
            let h = shape::helix(at, radius + 0.5, 7.0, 3.0, self.spin, 24);
            look::draw(cx.host, cx.level, &Look::of(Pt::Cloud).count(1), &h, Tier::Show);
            let h2 = shape::helix(at, radius * 0.6, 7.0, 3.0, self.spin + 3.1, 16);
            look::draw(cx.host, cx.level, &Look::dust(STORM, 1.6), &h2, Tier::Show);
        }
        if t == 45 {
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 1.0), &Blast { radius: 6.0, ..WIND_BLAST }, Tier::Show);
            stage::play(cx.host, cx.dimension, Shockwave::new(at, 14.0, 14, Look::of(Pt::Gust)).trail(Look::of(Pt::Cloud).count(2)));
            stage::play(cx.host, cx.dimension, Shockwave::new(at, 10.0, 10, PALETTE.locked));
            stage::play(cx.host, cx.dimension, Column::new(at, 14.0, 1.0, 5, 8, Look::of(Pt::Cloud).spread(0.3, 0.6, 0.3)));
            Debris::burst(cx.host, cx.dimension, "minecraft:tuff", at, 6, 0.7, 0.4, rng);
        }
    }

    fn death(&mut self, cx: &mut Ctx<'_>, _last: bool, _rng: &mut Rng) {
        let Some(at) = cx.position() else { return };
        // The rods drop out of the air and fade; the last of its wind spirals in and stops.
        for p in self.rods.drain(..) {
            stage::play(cx.host, cx.dimension, Keyframed::new(p, vec![(20, Pose::sized(0.01).turned(shape::quat([1.0, 0.0, 0.0], 3.0)))], 0));
        }
        stage::play(cx.host, cx.dimension, stage::Sound::new(at, DEATH));
        stage::play(cx.host, cx.dimension, Vortex { center: at, radius: 6.0, height: 4.0, ticks: 30, arms: 6, inward: true, look: Look::of(Pt::Cloud).count(2), t: 0 });
        stage::later(cx.host, cx.dimension, 30, Shockwave::new(at, 6.0, 10, Look::of(Pt::WhiteAsh).count(3)));
        look::puff(cx.host, cx.level, &Look::of(Pt::Gust).spread(1.0, 1.0, 1.0).count(6), shape::up(at, 1.0), Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for p in self.rods.drain(..) {
            p.remove(host);
        }
    }
}

// --- The rite: the gale gathers ------------------------------------------------------------

const RITE_TICKS: i32 = 120;
const RITE_OPEN: Score = &[
    hit(0, "entity.breeze.inhale", 0.5, 3.0),
    roll(0, "entity.breeze.idle_air", 0.5, 3.0, 8, 10, 0.06),
    roll(20, "entity.breeze.whirl", 0.5, 3.0, 20, 4, 0.04),
    hit(50, "item.goat_horn.sound.2", 0.6, 3.5),
    roll(80, "item.elytra.flying", 0.5, 2.5, 2, 20, 0.3),
];
const RITE_FINALE: Score = &[
    hit(0, "entity.breeze.wind_burst", 0.5, 5.0),
    hit(0, "entity.wind_charge.wind_burst", 0.5, 5.0),
    hit(2, "item.goat_horn.sound.2", 0.5, 5.0),
    roll(4, "entity.breeze.shoot", 0.6, 3.0, 3, 4, 0.1),
];

struct GaleGathers {
    at: P,
    rods: Vec<Prop>,
    spin: f64,
    sound: Option<Playing>,
}

impl GaleGathers {
    fn new(at: P) -> Self {
        Self { at: [at[0], at[1] - 0.6, at[2]], rods: Vec::new(), spin: 0.0, sound: None }
    }
}

impl RiteShow for GaleGathers {
    fn length(&self) -> i32 {
        RITE_TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, dimension: &str, t: i32, _rng: &mut Rng) {
        let at = self.at;
        if t == 0 {
            self.sound = Some(Playing::new(RITE_OPEN));
            stage::play(host, dimension, Vortex { center: at, radius: 8.0, height: 1.0, ticks: 110, arms: 6, inward: true, look: Look::of(Pt::Gust), t: 0 });
        }
        if t == 30 {
            for _ in 0..PER_RING * 2 {
                if let Some(p) = Prop::spawn(host, dimension, Body::Item("minecraft:breeze_rod"), shape::up(at, 1.5), [0.0, 0.0], Pose::sized(1.6), Style::glowing(SKY as i32).glide(2)) {
                    self.rods.push(p);
                }
            }
        }
        // The gyroscope spins up from wide and slow to tight and screaming.
        let k = shape::ease(((t - 30).max(0) as f64 / 80.0).min(1.0));
        self.spin += 0.08 + 0.35 * k;
        if t > 30 && t % 2 == 0 {
            let centre = shape::up(at, 1.5 + k);
            for (i, p) in self.rods.iter().enumerate() {
                let pt = gyre_point(centre, i / PER_RING, i % PER_RING, self.spin, 4.0 - 2.6 * k);
                p.glide(host, pt, Some([(self.spin * 150.0) as f32, (self.spin * 90.0) as f32]));
            }
        }
        // A funnel of cloud climbs out of the altar.
        if t > 10 && t % 2 == 0 {
            let height = 9.0 * shape::ease(((t - 10) as f64 / 90.0).min(1.0));
            let h = shape::helix(at, 0.6 + height * 0.15, height, 3.0, self.spin, 28);
            look::draw(host, level, &Look::of(Pt::Cloud).count(1), &h, Tier::Show);
            look::draw(host, level, &Look::dust(SKY, 1.4), &shape::helix(at, 0.4 + height * 0.1, height, 3.0, self.spin + 3.14, 16), Tier::Show);
        }
        if t > 90 && t % 5 == 0 {
            look::puff(host, level, &Look::dust(STORM, 2.0).spread(1.2, 2.0, 1.2).count(12), shape::up(at, 3.0), Tier::Show);
        }
        if let Some(s) = &mut self.sound
            && !s.tick(host, level, at)
        {
            self.sound = None;
        }
    }

    fn finale(&mut self, host: &mut dyn ServerHost, level: LevelRef, dimension: &str, _boss: Option<u32>, rng: &mut Rng) {
        let at = self.at;
        for p in self.rods.drain(..) {
            stage::play(host, dimension, Keyframed::new(p, vec![(6, Pose::sized(0.01))], 0));
        }
        impact::blast(host, level, None, shape::up(at, 1.0), &Blast { radius: 6.0, ..WIND_BLAST }, Tier::Show);
        stage::play(host, dimension, stage::Sound::new(at, RITE_FINALE));
        stage::play(host, dimension, Shockwave::new(at, 12.0, 14, Look::of(Pt::Cloud).count(2)).trail(Look::of(Pt::Gust)));
        stage::play(host, dimension, Column::new(at, 16.0, 0.8, 4, 10, Look::of(Pt::Cloud).spread(0.3, 0.8, 0.3)));
        Debris::burst(host, dimension, "minecraft:tuff_bricks", at, 8, 0.75, 0.45, rng);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for p in self.rods.drain(..) {
            p.remove(host);
        }
    }
}
