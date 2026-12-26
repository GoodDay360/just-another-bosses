//! The Dune Husk's own kit: its orbiting sandstone shards, its arrival, its second wind, its
//! death (and the Drought's clock, ticked through its presence).
//!
//! Its language is dry heat: ochre while a danger still follows, bleached white-sand once it
//! locks; sand, not embers, is everything it throws.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape;
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Debris, Rain, Shockwave, Vortex};
use crate::common::kit::{Kit, Mood, Presence};
use crate::common::rng::Rng;

use super::hit::{GLOW, SAND};
use super::{cleave, grip, shroud, thirst, tomb};

pub struct HuskKit;

pub static KIT: HuskKit = HuskKit;

impl Kit for HuskKit {
    fn prelude(&self) -> Option<Box<dyn crate::common::phases::Prelude>> {
        Some(Box::new(super::rise::Thirst::new()))
    }

    fn rite(&self, at: [f64; 3]) -> Option<Box<dyn crate::common::kit::RiteShow>> {
        Some(super::rite::thirst_calls(at))
    }

    fn count(&self) -> usize {
        4
    }

    fn config(&self) -> String {
        [
            thirst::CONFIG,
            cleave::CONFIG,
            grip::CONFIG,
            shroud::CONFIG,
            tomb::CONFIG,
        ]
        .join("\n")
    }

    fn start(
        &self,
        index: usize,
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
    ) -> Option<Box<dyn Attack>> {
        match index {
            0 => cleave::DryCleave::start(cx, rng, focus, enraged)
                .map(|move_| Box::new(move_) as Box<dyn Attack>),
            1 => grip::WitheringGrip::start(cx, rng, focus)
                .map(|move_| Box::new(move_) as Box<dyn Attack>),
            2 => shroud::SandShroud::start(cx, rng, focus, enraged)
                .map(|move_| Box::new(move_) as Box<dyn Attack>),
            3 => tomb::SandTomb::start(cx, rng, focus)
                .map(|move_| Box::new(move_) as Box<dyn Attack>),
            _ => None,
        }
    }

    fn presence(&self) -> Box<dyn Presence> {
        Box::new(Shroud::default())
    }
}

/// The sand blast of his heavier hits: a harmless explosion packet in sand and dust.
pub const SAND_BLAST: Blast = Blast {
    radius: 3.0,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:poof", 3), ("minecraft:large_smoke", 1)],
    sound: "minecraft:block.sand.break",
};

// --- Presence: the sandstone shards and the Drought ----------------------------------------

const SHARDS: usize = 4;
const SHARD_A: &str = "minecraft:chiseled_sandstone";
const SHARD_B: &str = "minecraft:cut_sandstone";
const SHARD_HOT: &str = "minecraft:red_sandstone";

const ARRIVE: Score = &[
    hit(0, "entity.husk.ambient", 0.5, 4.0),
    hit(0, "block.sand.break", 0.5, 3.0),
    roll(3, "entity.husk.step", 0.55, 2.5, 3, 5, 0.05),
    hit(12, "item.goat_horn.sound.3", 0.55, 3.5),
];
const TURN: Score = &[
    hit(0, "entity.husk.hurt", 0.5, 4.0),
    roll(0, "entity.breeze.charge", 0.5, 3.0, 3, 6, 0.1),
    roll(4, "block.sand.break", 0.5, 3.0, 8, 4, 0.05),
    hit(44, "item.goat_horn.sound.5", 0.5, 4.0),
    hit(46, "entity.husk.attack", 0.5, 4.0),
];
const DEATH: Score = &[
    hit(0, "entity.husk.death", 0.5, 4.0),
    hit(0, "block.sand.break", 0.5, 3.5),
    roll(4, "block.sand.break", 0.55, 2.5, 5, 5, -0.03),
    hit(16, "entity.breeze.wind_burst", 0.5, 3.0),
];

#[derive(Default)]
struct Shroud {
    pieces: Vec<Prop>,
    spin: f64,
    hot: bool,
    tick: i32,
    spread: f64,
    turn_sound: Option<Playing>,
    started: bool,
    boss: Option<u32>,
}

impl Shroud {
    fn ensure(&mut self, cx: &mut Ctx<'_>) {
        if !self.started {
            self.started = true;
            let id = cx.entity.id();
            self.boss = Some(id);
            thirst::begin(id);
        }
        if !self.pieces.is_empty() || self.tick % 20 != 0 {
            return;
        }
        let Some(feet) = cx.position() else { return };
        let k = super::hit::bulk(cx);
        for i in 0..SHARDS {
            let block = if self.hot {
                SHARD_HOT
            } else if i % 2 == 0 {
                SHARD_A
            } else {
                SHARD_B
            };
            let pose = Pose::block_centred([0.28; 3])
                .turned(shape::quat([0.0, 1.0, 0.0], i as f32 * std::f32::consts::FRAC_PI_2));
            let at = shape::up(feet, 1.1 * k);
            if let Some(prop) = Prop::spawn(
                cx.host,
                cx.dimension,
                Body::Block(block),
                at,
                [0.0, 0.0],
                pose,
                Style::glowing(if self.hot { 0xFF7A1A } else { GLOW }).glide(2),
            ) {
                self.pieces.push(prop);
            }
        }
        self.spread = 1.0;
    }

    fn place(&mut self, cx: &mut Ctx<'_>, radius: f64, lift: f64) {
        let Some(feet) = cx.position() else { return };
        let n = self.pieces.len().max(1) as f64;
        for (i, prop) in self.pieces.iter().enumerate() {
            let a = self.spin + i as f64 / n * std::f64::consts::TAU;
            let bob = ((self.tick as f64 * 0.14) + i as f64 * 1.4).sin() * 0.07;
            let at = [
                feet[0] + radius * a.cos(),
                feet[1] + lift + bob,
                feet[2] + radius * a.sin(),
            ];
            prop.glide(cx.host, at, None);
        }
    }

    fn remove_all(&mut self, host: &mut dyn ServerHost) {
        for prop in self.pieces.drain(..) {
            prop.remove(host);
        }
    }
}

impl Presence for Shroud {
    fn arrive(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        self.ensure(cx);
        let Some(feet) = cx.position() else { return };
        let k = super::hit::bulk(cx);
        let chest = shape::up(feet, 1.2 * k);
        stage::play(cx.host, cx.dimension, stage::Sound::new(chest, ARRIVE));
        stage::play(cx.host, cx.dimension, Shockwave::new(feet, 7.0, 14, SAND));
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(feet, 6.0, 0.7 * k, 8, 10, Look::of(Pt::Poof).spread(0.2, 0.3, 0.2)),
        );
        impact::blast(cx.host, cx.level, Some(cx.entity), chest, &SAND_BLAST, Tier::Show);
        Debris::burst(cx.host, cx.dimension, "minecraft:sand", feet, 6, 0.5, 0.4, rng);
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, mood: Mood, _rng: &mut Rng) {
        self.ensure(cx);
        self.tick += 1;
        // The Drought's clock, every tick.
        thirst::tick(cx);
        let size = mood.size.max(0.5);
        self.spin += if mood.enraged { 0.2 } else { 0.1 };
        if self.tick % 2 == 0 {
            let radius = (if mood.enraged { 1.35 } else { 1.1 }) * size;
            self.place(cx, radius, 1.15 * size);
        }
        if self.tick % 4 == 0
            && let Some(feet) = cx.position()
        {
            let body = shape::up(feet, 1.0 * size);
            look::puff(
                cx.host,
                cx.level,
                &Look::block("minecraft:sand").spread(0.5, 0.6, 0.5).speed(0.03).count(2),
                body,
                Tier::Ambient,
            );
            look::puff(
                cx.host,
                cx.level,
                &Look::dust(GLOW as u32, 1.0).spread(1.0, 0.8, 1.0).count(2),
                body,
                Tier::Ambient,
            );
            if mood.enraged {
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::dust(0xFF7A1A, 1.2).spread(0.4, 0.8, 0.4).speed(0.02).count(2),
                    body,
                    Tier::Ambient,
                );
            }
        }
    }

    fn enrage_ticks(&self) -> i32 {
        60
    }

    fn enrage(&mut self, cx: &mut Ctx<'_>, t: i32, rng: &mut Rng) {
        self.ensure(cx);
        let Some(feet) = cx.position() else { return };
        let k = super::hit::bulk(cx);
        let chest = shape::up(feet, 1.2 * k);
        if t == 0 {
            self.turn_sound = Some(Playing::new(TURN));
            stage::play(
                cx.host,
                cx.dimension,
                Vortex {
                    center: chest,
                    radius: 7.0,
                    height: 4.0,
                    ticks: 40,
                    arms: 6,
                    inward: true,
                    look: SAND,
                    t: 0,
                },
            );
        }
        if let Some(playing) = &mut self.turn_sound
            && !playing.tick(cx.host, cx.level, chest)
        {
            self.turn_sound = None;
        }
        self.spin += 0.3;
        self.tick += 1;
        if t < 44 {
            self.spread = 1.0 + 3.0 * shape::ease_out(t as f64 / 30.0);
        } else {
            self.spread = 1.0 + 3.0 * (1.0 - shape::ease_in((t - 44) as f64 / 8.0));
        }
        if t % 2 == 0 {
            self.place(cx, 0.9 * self.spread * k, 1.1 + 0.35 * (self.spread - 1.0));
        }
        if t % 3 == 0 {
            look::puff(
                cx.host,
                cx.level,
                &Look::block("minecraft:sand")
                    .spread(0.8 * self.spread, 0.8, 0.8 * self.spread)
                    .speed(0.04)
                    .count(10),
                shape::up(feet, 1.4),
                Tier::Show,
            );
        }
        if t == 44 && !self.hot {
            self.hot = true;
            for prop in &self.pieces {
                prop.set_block(cx.host, SHARD_HOT, Tier::Show);
            }
        }
        if t == 46 {
            impact::flash(cx.host, cx.level, shape::up(feet, 1.5), 0xFFE9B0, Tier::Show);
            impact::blast(
                cx.host,
                cx.level,
                Some(cx.entity),
                shape::up(feet, 1.0),
                &Blast { radius: 5.0, centre: "minecraft:explosion_emitter", ..SAND_BLAST },
                Tier::Show,
            );
            stage::play(cx.host, cx.dimension, Shockwave::new(feet, 11.0, 16, SAND));
            stage::play(
                cx.host,
                cx.dimension,
                Column::new(feet, 11.0, 0.9, 6, 14, Look::of(Pt::Poof).spread(0.2, 0.4, 0.2)),
            );
            Debris::burst(cx.host, cx.dimension, "minecraft:sand", feet, 8, 0.65, 0.45, rng);
        }
    }

    fn death(&mut self, cx: &mut Ctx<'_>, _last: bool, rng: &mut Rng) {
        let Some(feet) = cx.position() else {
            self.remove_all(cx.host);
            return;
        };
        let chest = shape::up(feet, 1.2);
        // The shards crumble back into sand where they hang.
        for prop in self.pieces.drain(..) {
            if let Some(at) = prop.position(&*cx.host) {
                Debris::fling(
                    cx.host,
                    cx.dimension,
                    "minecraft:sand",
                    at,
                    [rng.range(-0.15, 0.15), 0.2, rng.range(-0.15, 0.15)],
                    feet[1],
                    0.3,
                    rng,
                );
            }
            prop.remove(cx.host);
        }
        stage::play(cx.host, cx.dimension, stage::Sound::new(chest, DEATH));
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(feet, 14.0, 0.6, 26, 36, Look::of(Pt::SignalSmoke).spread(0.2, 0.4, 0.2).speed(0.02)),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Rain {
                center: shape::up(feet, 1.0),
                radius: 5.0,
                height: 6.0,
                rate: 6,
                ticks: 80,
                look: Look::block("minecraft:sand").spread(0.2, 0.2, 0.2).count(1),
                t: 0,
            },
        );
        impact::blast(cx.host, cx.level, None, chest, &SAND_BLAST, Tier::Show);
        Debris::burst(cx.host, cx.dimension, "minecraft:sand", feet, 10, 0.7, 0.45, rng);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        self.remove_all(host);
        thirst::clear(host, self.boss);
        self.boss = None;
    }
}
