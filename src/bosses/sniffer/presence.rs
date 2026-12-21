//! The Rootkeeper's presence: buried pods circling its back, spores and mycelium drifting off
//! it, its turn when the roots answer, and its death.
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

const ARRIVE: Score = &[
    hit(0, "entity.sniffer.ambient", 0.5, 4.5),
    hit(0, "block.rooted_dirt.break", 0.55, 3.5),
    roll(4, "block.mangrove_roots.break", 0.6, 3.0, 5, 3, 0.07),
    hit(14, "item.goat_horn.sound.2", 0.55, 4.0),
];
const TURN: Score = &[
    hit(0, "entity.sniffer.hurt", 0.55, 5.0),
    hit(0, "entity.sniffer.ambient", 0.45, 4.5),
    roll(0, "block.rooted_dirt.place", 0.55, 3.5, 6, 3, 0.07),
    hit(20, "item.goat_horn.sound.7", 0.5, 5.0),
    hit(24, "entity.generic.explode", 0.65, 4.0),
];
const DEATH: Score = &[
    hit(0, "entity.sniffer.death", 0.5, 5.0),
    hit(0, "block.rooted_dirt.break", 0.55, 4.5),
    roll(2, "block.mangrove_roots.break", 0.6, 3.5, 5, 3, -0.03),
    hit(18, "item.goat_horn.sound.3", 0.6, 4.0),
];

const TURN_BLAST: Blast = Blast {
    radius: 4.5,
    centre: "minecraft:explosion_emitter",
    scatter: &[("minecraft:mycelium", 5), ("minecraft:large_smoke", 2)],
    sound: "minecraft:block.rooted_dirt.break",
};
const DEATH_BLAST: Blast = Blast {
    radius: 3.5,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:mycelium", 5), ("minecraft:large_smoke", 2)],
    sound: "minecraft:block.rooted_dirt.break",
};

pub struct Rootkeeper {
    pieces: Vec<Prop>,
    spin: f64,
    tick: i32,
    turn_sound: Option<sound::Playing>,
    intro_sound: Option<sound::Playing>,
}

impl Default for Rootkeeper {
    fn default() -> Self {
        Self {
            pieces: Vec::new(),
            spin: 0.0,
            tick: 0,
            turn_sound: None,
            intro_sound: None,
        }
    }
}

impl Rootkeeper {
    fn ensure(&mut self, cx: &mut Ctx<'_>) {
        if !self.pieces.is_empty() || self.tick % 20 != 0 {
            return;
        }
        let Some(eyes) = cx.eyes() else { return };
        let [width, height] = cx.entity.dimensions(&*cx.host).unwrap_or([1.9, 1.75]);
        for i in 0..3 {
            let a = i as f64 / 3.0 * std::f64::consts::TAU;
            if let Some(prop) = Prop::spawn(
                cx.host,
                cx.dimension,
                Body::Item("minecraft:pitcher_pod"),
                [eyes[0] + width * 0.5 * a.cos(), eyes[1] - height * 0.25, eyes[2] + width * 0.5 * a.sin()],
                [0.0, 0.0],
                Pose::sized(1.6),
                Style::glowing(AIM as i32).glide(3),
            ) {
                self.pieces.push(prop);
            }
        }
    }

    fn place(&mut self, cx: &mut Ctx<'_>) {
        let Some(eyes) = cx.eyes() else { return };
        let [width, height] = cx.entity.dimensions(&*cx.host).unwrap_or([1.9, 1.75]);
        let radius = width * 0.62;
        let lift = height * 0.15;
        let n = self.pieces.len().max(1);
        for (i, prop) in self.pieces.iter().enumerate() {
            let a = self.spin + i as f64 / n as f64 * std::f64::consts::TAU;
            let bob = ((self.tick as f64 * 0.1) + i as f64 * 1.6).sin() * 0.1;
            prop.glide(cx.host, [eyes[0] + radius * a.cos(), eyes[1] + lift + bob, eyes[2] + radius * a.sin()], None);
        }
    }
}

impl Presence for Rootkeeper {
    fn arrive(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        self.intro_sound = Some(sound::Playing::new(ARRIVE));
        self.ensure(cx);
        if let Some(at) = cx.position() {
            let ground = aim::ground(cx, at);
            stage::play(cx.host, cx.dimension, Shockwave::new(ground, 8.0, 12, Look::of(Pt::Mycelium).count(2)).trail(Look::of(Pt::Poof)));
            stage::play(cx.host, cx.dimension, Column::new(ground, 9.0, 0.9, 8, 10, Look::of(Pt::Spore).spread(0.3, 0.4, 0.3).count(3)));
            Debris::burst(cx.host, cx.dimension, "minecraft:rooted_dirt", shape::up(ground, 0.5), 6, 0.55, 0.32, rng);
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(ground, 0.6), &DEATH_BLAST, Tier::Show);
        }
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, mood: Mood, _rng: &mut Rng) {
        self.tick += 1;
        self.ensure(cx);
        self.spin += if mood.enraged { 0.2 } else { 0.1 };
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
            look::puff(cx.host, cx.level, &Look::of(Pt::Spore).spread(0.5, 0.6, 0.5).speed(0.02).count(2), eyes, Tier::Ambient);
            look::puff(cx.host, cx.level, &Look::dust(AIM, 1.1).spread(0.8, 0.08, 0.8).count(3), shape::up(at, 0.15), Tier::Ambient);
            if mood.enraged {
                look::puff(cx.host, cx.level, &Look::dust(LOCKED, 1.3).spread(0.5, 0.7, 0.5).count(3), eyes, Tier::Ambient);
            }
        }
    }

    fn enrage_ticks(&self) -> i32 {
        50
    }

    fn enrage(&mut self, cx: &mut Ctx<'_>, t: i32, rng: &mut Rng) {
        let Some(at) = cx.position() else { return };
        let ground = aim::ground(cx, at);
        if t == 0 {
            self.turn_sound = Some(sound::Playing::new(TURN));
            stage::play(cx.host, cx.dimension, Vortex { center: shape::up(ground, 0.2), radius: 8.0, height: 4.0, ticks: 30, arms: 6, inward: true, look: Look::of(Pt::Mycelium).count(2), t: 0 });
        }
        if t < 34 && t % 3 == 0 {
            let k = t as f64 / 34.0;
            let pts = shape::ring(shape::up(ground, 0.15), 7.5 * (1.0 - k) + 0.7, 24, t as f64 * 0.2);
            look::draw(cx.host, cx.level, &Look::dust(LOCKED, 1.5), &pts, Tier::Danger);
        }
        if t == 34 {
            let ring = shape::ring(shape::up(ground, 0.0), 3.0, 8, 0.0);
            Spikes::erupt(cx.host, cx.dimension, "minecraft:mangrove_roots", &ring, 2.0, 0.7, 2, 18, 9, rng);
            Debris::burst(cx.host, cx.dimension, "minecraft:rooted_dirt", shape::up(ground, 0.5), 8, 0.6, 0.34, rng);
            stage::play(cx.host, cx.dimension, Shockwave::new(ground, 8.5, 10, Look::of(Pt::Mycelium).count(2)).trail(Look::of(Pt::Poof)));
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(ground, 0.6), &TURN_BLAST, Tier::Show);
        }
    }

    fn death(&mut self, cx: &mut Ctx<'_>, _last: bool, rng: &mut Rng) {
        let Some(at) = cx.position() else { return };
        let ground = aim::ground(cx, at);
        let n = self.pieces.len().max(1) as f64;
        for (i, prop) in self.pieces.drain(..).enumerate() {
            if let Some(from) = prop.position(&*cx.host) {
                let a = i as f64 / n * std::f64::consts::TAU;
                Debris::fling(cx.host, cx.dimension, "minecraft:rooted_dirt", from, [a.cos() * 0.1, 0.24, a.sin() * 0.1], ground[1], 0.3, rng);
            }
            prop.remove(cx.host);
        }
        Debris::burst(cx.host, cx.dimension, "minecraft:rooted_dirt", shape::up(ground, 0.5), 9, 0.65, 0.34, rng);
        Debris::burst(cx.host, cx.dimension, "minecraft:mangrove_roots", shape::up(ground, 0.5), 5, 0.6, 0.3, rng);
        stage::play(cx.host, cx.dimension, stage::Sound::new(shape::up(ground, 0.8), DEATH));
        stage::play(cx.host, cx.dimension, Shockwave::new(ground, 8.0, 12, Look::of(Pt::Mycelium).count(2)).trail(Look::of(Pt::Poof)));
        stage::play(cx.host, cx.dimension, Column::new(ground, 11.0, 0.8, 10, 12, Look::of(Pt::Spore).spread(0.3, 0.4, 0.3).count(3)));
        stage::play(cx.host, cx.dimension, Rain { center: shape::up(ground, 0.0), radius: 7.0, height: 7.0, rate: 5, ticks: 60, look: Look::of(Pt::Mycelium).count(2), t: 0 });
        impact::blast(cx.host, cx.level, None, shape::up(ground, 0.6), &DEATH_BLAST, Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for prop in self.pieces.drain(..) {
            prop.remove(host);
        }
        self.turn_sound = None;
        self.intro_sound = None;
    }
}
