//! The Bogged Archer's kit: the fen's shroud around it (mushrooms circling its knees, mist at
//! its feet, spores drifting off it), its moves, its turn, its sinking death, and the rite where
//! the fen gives it back.
//!
//! Its dangers are moss green while it aims and turn bile yellow once they can't move.
use mod_api::{LevelRef, ServerHost};

use crate::common::boss::{Attack, Ctx};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Debris, Keyframed, Rain, Shockwave, Spikes, Vortex};
use crate::common::cine::tell::Palette;
use crate::common::kit::{Kit, Mood, Presence, RiteShow};
use crate::common::rng::Rng;

use super::moves;

pub const MOSS: u32 = 0x7FA33A;
pub const BILE: u32 = 0xE8F06A;
pub const PALETTE: Palette = Palette::new(Look::dust(MOSS, 1.5), Look::dust(BILE, 1.8), 8);

/// The fen bursting: mud, spores and water.
pub const FEN_BLAST: Blast = Blast {
    radius: 3.0,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:splash", 3), ("minecraft:spore_blossom_air", 2), ("minecraft:large_smoke", 1)],
    sound: "minecraft:block.mud.break",
};

pub struct BoggedKit;
pub static KIT: BoggedKit = BoggedKit;

impl Kit for BoggedKit {
    fn prelude(&self) -> Option<Box<dyn crate::common::phases::Prelude>> {
        Some(Box::new(super::rise::SunkenOath::new()))
    }

    fn count(&self) -> usize {
        4
    }

    fn config(&self) -> String {
        moves::CONFIG.to_owned()
    }

    fn start(&self, index: usize, cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Box<dyn Attack>> {
        match index {
            0 => Some(Box::new(moves::FenRain::start(cx, rng, focus, enraged)?)),
            1 => Some(Box::new(moves::Rootsnare::start(cx, rng, focus, enraged)?)),
            2 => Some(Box::new(moves::SporeBloom::start(cx, rng, focus, enraged)?)),
            3 => Some(Box::new(moves::DrowningShot::start(cx, rng, focus)?)),
            _ => None,
        }
    }

    fn presence(&self) -> Box<dyn Presence> {
        Box::new(Shroud::default())
    }

    fn rite(&self, at: P) -> Option<Box<dyn RiteShow>> {
        Some(Box::new(FenGivesBack::new(at)))
    }
}

const MUSHROOMS: [&str; 4] = ["minecraft:red_mushroom", "minecraft:brown_mushroom", "minecraft:red_mushroom", "minecraft:brown_mushroom"];

const ARRIVE: Score = &[
    hit(0, "entity.bogged.ambient", 0.5, 4.0),
    hit(0, "block.mud.break", 0.5, 3.0),
    roll(2, "entity.generic.splash", 0.6, 2.5, 3, 5, -0.05),
    hit(8, "item.goat_horn.sound.4", 0.5, 3.0),
];
const TURN: Score = &[
    hit(0, "entity.bogged.hurt", 0.5, 4.0),
    roll(0, "block.bubble_column.whirlpool_inside", 0.5, 3.0, 6, 8, 0.05),
    roll(10, "block.roots.break", 0.5, 3.0, 3, 10, 0.1),
    hit(44, "item.goat_horn.sound.4", 0.6, 4.0),
    hit(45, "block.mud.break", 0.5, 4.0),
];
const DEATH: Score = &[
    hit(0, "entity.bogged.death", 0.5, 4.0),
    roll(0, "block.mud.step", 0.5, 3.0, 8, 4, -0.02),
    roll(6, "block.bubble_column.upwards_inside", 0.5, 3.0, 4, 8, -0.05),
    hit(30, "ambient.underwater.exit", 0.5, 3.0),
];

#[derive(Default)]
struct Shroud {
    props: Vec<Prop>,
    started: bool,
    tick: i32,
    big: bool,
    sound: Option<Playing>,
}

impl Shroud {
    fn ensure(&mut self, cx: &mut Ctx<'_>) {
        self.started = true;
        if !self.props.is_empty() || self.tick % 20 != 0 {
            return;
        }
        let Some(at) = cx.position() else { return };
        for item in MUSHROOMS {
            if let Some(p) = Prop::spawn(cx.host, cx.dimension, Body::Item(item), shape::up(at, 0.8), [0.0, 0.0], Pose::sized(0.9), Style::lit().glide(3)) {
                self.props.push(p);
            }
        }
    }

    fn circle(&mut self, cx: &mut Ctx<'_>, radius: f64, height: f64) {
        let Some(at) = cx.position() else { return };
        let n = self.props.len().max(1);
        for (i, p) in self.props.iter().enumerate() {
            let a = self.tick as f64 * 0.06 + i as f64 / n as f64 * std::f64::consts::TAU;
            let bob = ((self.tick as f64) * 0.1 + i as f64 * 1.7).sin() * 0.15;
            p.glide(cx.host, [at[0] + radius * a.cos(), at[1] + height + bob, at[2] + radius * a.sin()], Some([(a.to_degrees() as f32) * 2.0, 0.0]));
        }
    }
}

impl Presence for Shroud {
    fn arrive(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        self.ensure(cx);
        let Some(at) = cx.position() else { return };
        stage::play(cx.host, cx.dimension, stage::Sound::new(at, ARRIVE));
        stage::play(cx.host, cx.dimension, Column::new(at, 6.0, 0.7, 6, 8, Look::block("minecraft:mud").spread(0.2, 0.3, 0.2).count(3)));
        stage::play(cx.host, cx.dimension, Shockwave::new(at, 7.0, 14, Look::of(Pt::Splash).count(3)).trail(Look::of(Pt::SporeAir)));
        let ring = shape::ring(at, 3.0, 8, rng.unit());
        Spikes::erupt(cx.host, cx.dimension, "minecraft:mangrove_roots", &ring, 2.6, 0.5, 6, 30, 14, rng);
        impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 0.5), &FEN_BLAST, Tier::Show);
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, mood: Mood, _rng: &mut Rng) {
        self.ensure(cx);
        self.tick += 1;
        if self.tick % 2 == 0 && self.sound.is_none() {
            self.circle(cx, 1.3 * mood.size, 0.5 * mood.size);
        }
        if mood.enraged && !self.big {
            self.big = true;
            for p in &mut self.props {
                p.pose(cx.host, Pose::sized(1.5), 12, Tier::Show);
            }
        }
        let Some(at) = cx.position() else { return };
        if self.tick % 3 == 0 {
            look::puff(cx.host, cx.level, &Look::of(Pt::SporeAir).spread(1.6, 1.2, 1.6).count(5), shape::up(at, 1.4), Tier::Ambient);
            look::puff(cx.host, cx.level, &Look::of(Pt::Cloud).spread(1.4, 0.05, 1.4).count(2), shape::up(at, 0.1), Tier::Ambient);
            look::puff(cx.host, cx.level, &Look::of(Pt::FallingWater).spread(0.4, 0.3, 0.4).count(2), shape::up(at, 2.6 * mood.size), Tier::Ambient);
        }
        if mood.enraged && self.tick % 5 == 0 {
            look::puff(cx.host, cx.level, &Look::of(Pt::Spore).spread(3.0, 0.5, 3.0).count(6), shape::up(at, 3.0), Tier::Ambient);
        }
    }

    fn enrage_ticks(&self) -> i32 {
        60
    }

    fn enrage(&mut self, cx: &mut Ctx<'_>, t: i32, rng: &mut Rng) {
        let Some(at) = cx.position() else { return };
        if t == 0 {
            self.sound = Some(Playing::new(TURN));
            stage::play(cx.host, cx.dimension, Vortex { center: at, radius: 2.0, height: 4.0, ticks: 44, arms: 6, inward: false, look: Look::of(Pt::SporeAir).count(2), t: 0 });
        }
        if let Some(s) = &mut self.sound
            && !s.tick(cx.host, cx.level, at)
        {
            self.sound = None;
        }
        self.tick += 1;
        if t % 2 == 0 {
            self.circle(cx, 1.3 + 2.5 * shape::ease((t as f64 / 40.0).min(1.0)) * if t > 44 { 0.0 } else { 1.0 }, 0.5 + t as f64 * 0.03);
        }
        // Three rings of roots tear up around it, each wider.
        for (k, when) in [(1.0, 10), (2.0, 20), (3.0, 30)] {
            if t == when {
                let ring = shape::ring(at, 2.5 * k, 6 + 4 * k as usize, rng.unit());
                Spikes::erupt(cx.host, cx.dimension, "minecraft:mangrove_roots", &ring, 2.0 + k as f32 * 0.8, 0.5, 5, 40 - when, 12, rng);
                look::puff(cx.host, cx.level, &Look::block("minecraft:mud").spread(2.5 * k, 0.2, 2.5 * k).speed(0.2).count(30), at, Tier::Show);
            }
        }
        if t == 45 {
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 1.0), &Blast { radius: 6.0, centre: "minecraft:explosion_emitter", ..FEN_BLAST }, Tier::Show);
            stage::play(cx.host, cx.dimension, Shockwave::new(at, 13.0, 18, Look::of(Pt::SporeAir).count(3)).trail(Look::of(Pt::Splash).count(2)));
            stage::play(cx.host, cx.dimension, Shockwave::new(at, 9.0, 12, PALETTE.locked));
            Debris::burst(cx.host, cx.dimension, "minecraft:mud", at, 8, 0.6, 0.45, rng);
        }
    }

    fn death(&mut self, cx: &mut Ctx<'_>, _last: bool, rng: &mut Rng) {
        let Some(at) = cx.position() else { return };
        // The mushrooms wilt; the fen takes it back.
        for p in self.props.drain(..) {
            stage::play(cx.host, cx.dimension, Keyframed::new(p, vec![(16, Pose::sized(0.01))], 0));
        }
        stage::play(cx.host, cx.dimension, stage::Sound::new(at, DEATH));
        stage::play(cx.host, cx.dimension, Rain { center: at, radius: 5.0, height: 6.0, rate: 8, ticks: 100, look: Look::of(Pt::Spore).count(2), t: 0 });
        stage::play(cx.host, cx.dimension, Column::new(at, 3.0, 1.2, 20, 60, Look::of(Pt::Bubble).spread(0.4, 0.2, 0.4).count(2)));
        let ring = shape::ring(at, 1.8, 7, rng.unit());
        Spikes::erupt(cx.host, cx.dimension, "minecraft:mangrove_roots", &ring, 3.2, 0.45, 14, 40, 20, rng);
        look::puff(cx.host, cx.level, &Look::block("minecraft:mud").spread(1.5, 0.5, 1.5).speed(0.15).count(60), shape::up(at, 0.5), Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for p in self.props.drain(..) {
            p.remove(host);
        }
    }
}

// --- The rite: the fen gives it back -----------------------------------------------------

const RITE_TICKS: i32 = 130;
const RITE_OPEN: Score = &[
    hit(0, "ambient.underwater.loop.additions.rare", 0.5, 3.0),
    roll(0, "block.bubble_column.whirlpool_inside", 0.5, 2.5, 10, 8, 0.03),
    hit(12, "item.goat_horn.sound.4", 0.5, 3.0),
    roll(40, "block.roots.break", 0.5, 3.0, 6, 9, 0.06),
    roll(70, "block.mud.step", 0.5, 3.0, 12, 4, 0.02),
    hit(96, "entity.bogged.ambient", 0.5, 3.5),
];
const RITE_FINALE: Score = &[
    hit(0, "block.mud.break", 0.5, 5.0),
    hit(0, "entity.generic.splash", 0.5, 4.0),
    hit(1, "item.crossbow.shoot", 0.5, 4.0),
    hit(2, "item.goat_horn.sound.4", 0.6, 5.0),
    roll(4, "entity.bogged.ambient", 0.5, 3.0, 2, 10, -0.05),
];

struct FenGivesBack {
    at: P,
    caps: Vec<Prop>,
    bow: Option<Prop>,
    sound: Option<Playing>,
}

impl FenGivesBack {
    fn new(at: P) -> Self {
        Self {
            at: [at[0], at[1] - 0.6, at[2]],
            caps: Vec::new(),
            bow: None,
            sound: None,
        }
    }
}

impl RiteShow for FenGivesBack {
    fn length(&self) -> i32 {
        RITE_TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, dimension: &str, t: i32, rng: &mut Rng) {
        let at = self.at;
        if t == 0 {
            self.sound = Some(Playing::new(RITE_OPEN));
            stage::play(host, dimension, Vortex { center: at, radius: 7.0, height: 0.6, ticks: 110, arms: 6, inward: true, look: Look::of(Pt::Cloud).count(2), t: 0 });
            stage::play(host, dimension, Rain { center: at, radius: 6.0, height: 6.0, rate: 6, ticks: 120, look: Look::of(Pt::Spore).count(2), t: 0 });
        }
        if t == 30 {
            Spikes::erupt(host, dimension, "minecraft:mangrove_roots", &shape::ring(at, 3.2, 8, 0.2), 2.2, 0.5, 10, 96, 10, rng);
        }
        if t == 55 {
            Spikes::erupt(host, dimension, "minecraft:mangrove_roots", &shape::ring(at, 5.0, 12, 0.5), 3.0, 0.55, 12, 70, 12, rng);
        }
        // Mushroom caps swell on the altar's corners.
        if t == 40 {
            for (dx, dz) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let corner = [at[0] + dx * 1.6, at[1] + 1.0, at[2] + dz * 1.6];
                if let Some(p) = Prop::spawn(host, dimension, Body::Block("minecraft:red_mushroom_block"), corner, [0.0, 0.0], Pose::block_centred([0.05, 0.02, 0.05]), Style::plain()) {
                    self.caps.push(p);
                }
            }
        }
        if t == 42 {
            for p in &mut self.caps {
                p.pose(host, Pose::block_centred([1.4, 0.6, 1.4]), 40, Tier::Show);
            }
        }
        // The bow climbs out of the mud, turning.
        if t == 60 {
            let pose = Pose::sized(0.1).turned(shape::quat([0.0, 0.0, 1.0], -std::f32::consts::FRAC_PI_4));
            self.bow = Prop::spawn(host, dimension, Body::Item("minecraft:bow"), shape::up(at, 0.3), [0.0, 0.0], pose, Style::glowing(MOSS as i32).glide(4));
        }
        if t == 62
            && let Some(b) = &mut self.bow
        {
            b.pose(host, Pose::sized(3.0).turned(shape::quat([0.0, 0.0, 1.0], -std::f32::consts::FRAC_PI_4)), 50, Tier::Show);
        }
        if t > 62 && t % 3 == 0
            && let Some(b) = &self.bow
        {
            let k = shape::ease(((t - 62) as f64 / 60.0).min(1.0));
            b.glide(host, shape::up(at, 0.3 + 2.4 * k), Some([t as f32 * 9.0, 0.0]));
        }
        if t % 4 == 0 {
            look::puff(host, level, &Look::block("minecraft:mud").spread(0.8, 0.1, 0.8).speed(0.15).count(6), shape::up(at, 0.2), Tier::Show);
            look::puff(host, level, &Look::of(Pt::Bubble).spread(0.6, 0.3, 0.6).count(4), shape::up(at, 0.5), Tier::Ambient);
        }
        if t > 90 && t % 6 == 0 {
            look::puff(host, level, &Look::dust(BILE, 2.0).spread(1.0, 1.5, 1.0).count(10), shape::up(at, 2.0), Tier::Show);
        }
        if let Some(s) = &mut self.sound
            && !s.tick(host, level, at)
        {
            self.sound = None;
        }
    }

    fn finale(&mut self, host: &mut dyn ServerHost, level: LevelRef, dimension: &str, _boss: Option<u32>, rng: &mut Rng) {
        let at = self.at;
        for p in self.caps.drain(..) {
            if let Some(from) = p.position(&*host) {
                Debris::burst(host, dimension, "minecraft:red_mushroom_block", from, 2, 0.4, 0.4, rng);
            }
            p.remove(host);
        }
        if let Some(b) = self.bow.take() {
            stage::play(host, dimension, Keyframed::new(b, vec![(8, Pose::sized(0.01))], 0));
        }
        impact::blast(host, level, None, shape::up(at, 0.5), &Blast { radius: 6.0, centre: "minecraft:explosion_emitter", ..FEN_BLAST }, Tier::Show);
        stage::play(host, dimension, stage::Sound::new(at, RITE_FINALE));
        stage::play(host, dimension, Column::new(at, 10.0, 0.8, 5, 12, Look::of(Pt::Splash).spread(0.3, 0.5, 0.3).count(4)));
        stage::play(host, dimension, Shockwave::new(at, 10.0, 16, Look::of(Pt::SporeAir).count(3)).trail(Look::block("minecraft:mud").count(2)));
        Debris::burst(host, dimension, "minecraft:mud", at, 9, 0.6, 0.45, rng);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for p in self.caps.drain(..) {
            p.remove(host);
        }
        if let Some(b) = self.bow.take() {
            b.remove(host);
        }
    }
}
