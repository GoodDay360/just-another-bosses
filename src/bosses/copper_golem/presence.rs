//! The Copper Timekeeper's presence: copper-bulb satellites circling it, sparks ticking off
//! its core, the storm's bell beat, its turn and its death.
use mod_api::ServerHost;

use crate::common::boss::Ctx;
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape;
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Debris, Rain, Shockwave, Spikes, Vortex};
use crate::common::kit::{Mood, Presence};
use crate::common::rng::Rng;

use super::aim::{self, AIM, LOCKED};
use super::storm;

const ARRIVE: Score = &[
    hit(0, "block.copper_bulb.turn_on", 0.6, 4.5),
    hit(0, "block.bell.use", 0.55, 4.0),
    roll(4, "block.copper_bulb.turn_on", 0.7, 3.0, 4, 3, 0.1),
    hit(14, "item.goat_horn.sound.2", 0.55, 4.0),
];
const TURN: Score = &[
    hit(0, "entity.lightning_bolt.impact", 0.5, 5.0),
    hit(0, "block.bell.resonate", 0.6, 4.5),
    roll(0, "block.copper_bulb.turn_on", 0.6, 3.5, 4, 3, 0.1),
    hit(20, "item.goat_horn.sound.7", 0.5, 5.0),
    hit(24, "entity.lightning_bolt.thunder", 0.6, 4.0),
];
const DEATH: Score = &[
    hit(0, "block.copper_bulb.break", 0.5, 5.0),
    hit(0, "block.bell.use", 0.55, 4.5),
    roll(2, "block.copper_grate.break", 0.6, 3.5, 5, 3, -0.03),
    hit(18, "item.goat_horn.sound.3", 0.6, 4.0),
];

const TURN_BLAST: Blast = Blast {
    radius: 4.0,
    centre: "minecraft:explosion_emitter",
    scatter: &[("minecraft:electric_spark", 5), ("minecraft:large_smoke", 2)],
    sound: "minecraft:entity.lightning_bolt.thunder",
};
const DEATH_BLAST: Blast = Blast {
    radius: 3.0,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:electric_spark", 4), ("minecraft:large_smoke", 2)],
    sound: "minecraft:block.copper_bulb.break",
};

pub struct Clock {
    owner: Option<u32>,
    pieces: Vec<Prop>,
    spin: f64,
    tick: i32,
    turn_sound: Option<sound::Playing>,
    intro_sound: Option<sound::Playing>,
}

impl Default for Clock {
    fn default() -> Self {
        Self {
            owner: None,
            pieces: Vec::new(),
            spin: 0.0,
            tick: 0,
            turn_sound: None,
            intro_sound: None,
        }
    }
}

impl Clock {
    fn ensure(&mut self, cx: &mut Ctx<'_>) {
        if !self.pieces.is_empty() || self.tick % 20 != 0 {
            return;
        }
        let Some(eyes) = cx.eyes() else { return };
        for i in 0..3 {
            let a = i as f64 / 3.0 * std::f64::consts::TAU;
            if let Some(prop) = Prop::spawn(
                cx.host,
                cx.dimension,
                Body::Block("minecraft:copper_bulb"),
                [eyes[0] + 0.8 * a.cos(), eyes[1] + 0.3, eyes[2] + 0.8 * a.sin()],
                [0.0, 0.0],
                Pose::block_centred([0.22; 3]),
                Style::glowing(AIM as i32).glide(3),
            ) {
                self.pieces.push(prop);
            }
        }
    }

    fn place(&mut self, cx: &mut Ctx<'_>) {
        let Some(eyes) = cx.eyes() else { return };
        let [width, height] = cx.entity.dimensions(&*cx.host).unwrap_or([0.9, 1.6]);
        let radius = width * 0.8;
        let lift = height * 0.45;
        let n = self.pieces.len().max(1);
        for (i, prop) in self.pieces.iter().enumerate() {
            let a = self.spin + i as f64 / n as f64 * std::f64::consts::TAU;
            let bob = ((self.tick as f64 * 0.12) + i as f64 * 1.6).sin() * 0.08;
            prop.glide(cx.host, [eyes[0] + radius * a.cos(), eyes[1] + lift + bob, eyes[2] + radius * a.sin()], None);
        }
    }
}

impl Presence for Clock {
    fn arrive(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let owner = cx.entity.id();
        self.owner = Some(owner);
        storm::ensure(owner);
        self.intro_sound = Some(sound::Playing::new(ARRIVE));
        self.ensure(cx);
        if let Some(at) = cx.position() {
            let ground = aim::ground(cx, at);
            stage::play(cx.host, cx.dimension, Shockwave::new(ground, 6.5, 12, Look::of(Pt::ElectricSpark).count(2)).trail(Look::of(Pt::LargeSmoke)));
            stage::play(cx.host, cx.dimension, Column::new(ground, 8.0, 0.7, 8, 10, Look::of(Pt::ElectricSpark).spread(0.25, 0.4, 0.25).count(2)));
            Debris::burst(cx.host, cx.dimension, "minecraft:copper_block", shape::up(ground, 0.5), 5, 0.5, 0.28, rng);
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(ground, 0.6), &DEATH_BLAST, Tier::Show);
        }
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, _mood: Mood, _rng: &mut Rng) {
        let owner = cx.entity.id();
        self.owner = Some(owner);
        self.tick += 1;
        storm::ensure(owner);
        storm::tick(cx, owner, self.tick);
        self.ensure(cx);
        self.spin += 0.12;
        if self.tick % 2 == 0 {
            self.place(cx);
        }
        if let Some(playing) = &mut self.intro_sound
            && let Some(eyes) = cx.eyes()
            && !playing.tick(cx.host, cx.level, eyes)
        {
            self.intro_sound = None;
        }
        if let Some(playing) = &mut self.turn_sound
            && let Some(eyes) = cx.eyes()
            && !playing.tick(cx.host, cx.level, eyes)
        {
            self.turn_sound = None;
        }
        if self.tick % 3 == 0
            && let (Some(at), Some(eyes)) = (cx.position(), cx.eyes())
        {
            look::puff(cx.host, cx.level, &Look::of(Pt::ElectricSpark).spread(0.5, 0.6, 0.5).count(2), eyes, Tier::Ambient);
            look::puff(cx.host, cx.level, &Look::dust(AIM, 1.1).spread(0.7, 0.08, 0.7).count(3), shape::up(at, 0.15), Tier::Ambient);
        }
    }

    fn enrage_ticks(&self) -> i32 {
        44
    }

    fn enrage(&mut self, cx: &mut Ctx<'_>, t: i32, rng: &mut Rng) {
        let Some(at) = cx.position() else { return };
        let ground = aim::ground(cx, at);
        if t == 0 {
            self.turn_sound = Some(sound::Playing::new(TURN));
            stage::play(cx.host, cx.dimension, Vortex { center: shape::up(ground, 0.2), radius: 7.0, height: 4.0, ticks: 28, arms: 6, inward: true, look: Look::of(Pt::ElectricSpark).count(2), t: 0 });
        }
        if t < 32 && t % 3 == 0 {
            let k = t as f64 / 32.0;
            let pts = shape::ring(shape::up(ground, 0.15), 6.5 * (1.0 - k) + 0.6, 22, t as f64 * 0.2);
            look::draw(cx.host, cx.level, &Look::dust(LOCKED, 1.5), &pts, Tier::Danger);
        }
        if t == 32 {
            // The storm answers faster now.
            if let Some(owner) = self.owner {
                storm::hasten(owner, 2);
            }
            let ring = shape::ring(shape::up(ground, 0.0), 2.6, 8, 0.0);
            Spikes::erupt(cx.host, cx.dimension, "minecraft:copper_block", &ring, 1.8, 0.6, 2, 18, 8, rng);
            stage::play(cx.host, cx.dimension, Shockwave::new(ground, 7.5, 10, Look::of(Pt::ElectricSpark).count(2)).trail(Look::of(Pt::LargeSmoke)));
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(ground, 0.6), &TURN_BLAST, Tier::Show);
            cx.level.strike_lightning(cx.host, shape::up(ground, 0.0), true);
        }
    }

    fn death(&mut self, cx: &mut Ctx<'_>, _last: bool, rng: &mut Rng) {
        let Some(at) = cx.position() else { return };
        let ground = aim::ground(cx, at);
        for prop in self.pieces.drain(..) {
            if let Some(from) = prop.position(&*cx.host) {
                Debris::fling(cx.host, cx.dimension, "minecraft:copper_block", from, [rng.range(-0.1, 0.1), 0.24, rng.range(-0.1, 0.1)], ground[1], 0.22, rng);
            }
            prop.remove(cx.host);
        }
        Debris::burst(cx.host, cx.dimension, "minecraft:copper_block", shape::up(ground, 0.5), 8, 0.6, 0.28, rng);
        stage::play(cx.host, cx.dimension, stage::Sound::new(shape::up(ground, 0.8), DEATH));
        stage::play(cx.host, cx.dimension, Shockwave::new(ground, 7.0, 12, Look::of(Pt::ElectricSpark).count(2)).trail(Look::of(Pt::LargeSmoke)));
        stage::play(cx.host, cx.dimension, Column::new(ground, 10.0, 0.7, 10, 12, Look::of(Pt::ElectricSpark).spread(0.25, 0.4, 0.25).count(2)));
        stage::play(cx.host, cx.dimension, Rain { center: shape::up(ground, 0.0), radius: 6.5, height: 7.0, rate: 5, ticks: 60, look: Look::of(Pt::ElectricSpark).count(2), t: 0 });
        impact::blast(cx.host, cx.level, None, shape::up(ground, 0.6), &DEATH_BLAST, Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for prop in self.pieces.drain(..) {
            prop.remove(host);
        }
        if let Some(owner) = self.owner.take() {
            storm::remove(owner, host);
        }
        self.turn_sound = None;
        self.intro_sound = None;
    }
}
