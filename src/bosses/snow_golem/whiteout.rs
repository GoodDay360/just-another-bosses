//! Whiteout: the Snow Guardian's signature. It calls down a blizzard over the fight.
//!
//! The storm **blinds** everyone near it (Blindness, refreshed while it lasts), snow drifts
//! across the whole arena, and the Guardian slips to a new spot in the white and leaves **two
//! snowmen decoys** behind — snow blocks and carved pumpkins, with phantom snowballs thrown
//! from them. You have to **read the sound cues**: the real Guardian's throw sounds come from
//! its own spot; each volley marks your ground, and the circles are the only safe read. Stand
//! close (the blinding is only near it) or catch your bearings; it ends after a few seconds.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Rain};
use crate::common::cine::tell::{Mark, Voices, tick_marks};
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};

pub const CONFIG: &str = "\
[whiteout]
# A blizzard blinds everyone near, snow drifts in, and the Guardian slips away leaving snowmen
# decoys and throwing snowball volleys you must read by sound and circle.
seconds = 6.0
blind_radius = 20.0
radius = 2.75
damage = 9.5
volleys = 2
volleys_low = 3
weight = 1.2
";

const CALL: Score = &[
    hit(0, "entity.snow_golem.ambient", 0.55, 4.5),
    roll(0, "block.powder_snow.place", 0.55, 3.5, 6, 3, 0.06),
    hit(12, "item.goat_horn.sound.2", 0.5, 4.0),
];
const HOWL: Score = &[
    hit(0, "entity.snow_golem.ambient", 0.45, 5.0),
    hit(0, "block.powder_snow.place", 0.5, 4.0),
    roll(4, "entity.snow_golem.ambient", 0.7, 3.5, 4, 8, 0.04),
    roll(6, "block.powder_snow.place", 0.6, 3.5, 8, 4, 0.04),
    hit(20, "item.goat_horn.sound.3", 0.5, 4.5),
];
const DECOY: Score = &[
    hit(0, "entity.snow_golem.ambient", 0.7, 2.4),
    roll(2, "entity.snowball.throw", 0.8, 2.4, 2, 3, 0.06),
];
const THROW: Score = &[
    hit(0, "entity.snowball.throw", 0.55, 4.5),
    hit(0, "entity.snow_golem.ambient", 0.55, 4.0),
    roll(2, "entity.snowball.throw", 0.7, 3.5, 3, 2, 0.07),
];
const FALL: Score = &[
    hit(0, "block.snow.break", 0.6, 4.0),
    hit(0, "entity.snowball.throw", 0.8, 3.0),
];

const STORM_BLAST: Blast = Blast {
    radius: 3.0,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:snowflake", 5), ("minecraft:poof", 3)],
    sound: "minecraft:block.snow.break",
};

enum Phase {
    Windup,
    Storm,
    Tail,
}

pub struct Whiteout {
    center: P,
    blind_radius: f64,
    radius: f64,
    damage: f32,
    range: f64,
    focus: Option<u32>,
    left: i32,
    total: i32,
    duration: i32,
    blizzard: i32,
    volleys_left: u8,
    volley_in: i32,
    marks: Vec<Mark>,
    decoys: Vec<(P, Vec<Prop>)>,
    decoy_voices: Voices,
    voices: Voices,
    phase: Phase,
    tail: i32,
    tick: i32,
}

impl Whiteout {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let center = aim::ground(cx, cx.position()?);
        let left = aim::windup(rng, 14, 4, 0.0) + PALETTE.lock;
        let mut voices = Voices::default();
        if let Some(eyes) = cx.eyes() {
            voices.play(eyes, CALL);
        }
        let _ = focus;
        Some(Self {
            center,
            blind_radius: aim::value("whiteout.blind_radius", 20.0, 8.0, 40.0),
            radius: aim::value("whiteout.radius", 2.75, 1.2, 5.0),
            damage: aim::value("whiteout.damage", 9.5, 0.0, 1000.0) as f32,
            range: 40.0,
            focus,
            left,
            total: left,
            duration: (aim::value("whiteout.seconds", 6.0, 2.0, 16.0) * 20.0).round() as i32,
            blizzard: 0,
            volleys_left: if enraged {
                aim::value("whiteout.volleys_low", 3.0, 0.0, 6.0) as u8
            } else {
                aim::value("whiteout.volleys", 2.0, 0.0, 6.0) as u8
            },
            volley_in: 0,
            marks: Vec::new(),
            decoys: Vec::new(),
            decoy_voices: Voices::default(),
            voices,
            phase: Phase::Windup,
            tail: 8,
            tick: 0,
        })
    }

    fn decoy_at(&self, rng: &mut Rng) -> P {
        if !self.decoys.is_empty() && rng.unit() < 0.75 {
            let i = (rng.unit() * self.decoys.len() as f64) as usize % self.decoys.len();
            self.decoys[i].0
        } else {
            let a = rng.unit() * std::f64::consts::TAU;
            let r = 4.0 + rng.unit() * 6.0;
            shape::up(shape::ahead(self.center, [a.cos(), a.sin()], r), 1.2)
        }
    }

    fn storm(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        self.center = aim::ground(cx, cx.position().unwrap_or(self.center));
        let home = self.center;
        // It slips to a new spot in the white; two snowmen stand where it was.
        let mut dest = home;
        for k in 0..5 {
            let a = 1.3 + k as f64 * 1.26;
            let flat = shape::ahead(home, [a.cos(), a.sin()], 6.5);
            if let Some(at) = cx.ground_below([flat[0], flat[1] + 2.0, flat[2]], 3.0, 6.0)
                && aim::open_at(cx, at, 2.4)
                && (at[1] - home[1]).abs() < 2.5
            {
                dest = at;
                break;
            }
        }
        cx.entity.teleport_to(cx.host, dest, None);
        look::puff(cx.host, cx.level, &Look::of(Pt::Snowflake).spread(1.0, 1.0, 1.0).count(24), shape::up(home, 1.0), Tier::Show);
        look::puff(cx.host, cx.level, &Look::of(Pt::Snowflake).spread(1.0, 1.0, 1.0).count(24), shape::up(dest, 1.0), Tier::Show);
        sound::play(cx.host, cx.level, "block.snow.break", shape::up(home, 0.8), 3.0, 0.7, Tier::Danger);
        // Two decoys on the other sides of the old spot.
        for k in 0..2 {
            let a = 0.4 + k as f64 * 2.6;
            let flat = shape::ahead(home, [a.cos(), a.sin()], 5.5);
            let at = cx.ground_below([flat[0], flat[1] + 2.0, flat[2]], 3.0, 6.0).unwrap_or(flat);
            let mut props = Vec::new();
            if let Some(p) = Prop::spawn(cx.host, cx.dimension, Body::Block("minecraft:snow_block"), shape::up(at, 0.7), [0.0, 0.0], Pose::block_centred([0.85, 1.35, 0.85]), Style::glowing(aim::AIM as i32).glide(2)) {
                props.push(p);
            }
            if let Some(p) = Prop::spawn(cx.host, cx.dimension, Body::Block("minecraft:carved_pumpkin"), shape::up(at, 1.6), [0.0, 0.0], Pose::block_centred([0.6, 0.6, 0.6]), Style::glowing(aim::AIM as i32).glide(2)) {
                props.push(p);
            }
            look::puff(cx.host, cx.level, &Look::of(Pt::Snowflake).spread(0.8, 0.8, 0.8).count(14), shape::up(at, 0.8), Tier::Show);
            self.decoys.push((shape::up(at, 1.0), props));
            let _ = rng;
        }
        self.center = dest;
        // The storm itself: blinding snow drifting over the arena.
        stage::play(cx.host, cx.dimension, Rain { center: shape::up(home, 0.0), radius: 16.0, height: 7.0, rate: 8, ticks: self.duration, look: Look::of(Pt::Snowflake).count(2), t: 0 });
        stage::play(cx.host, cx.dimension, Rain { center: shape::up(home, 0.0), radius: 14.0, height: 5.0, rate: 5, ticks: self.duration, look: Look::of(Pt::WhiteAsh).count(2), t: 0 });
        stage::play(cx.host, cx.dimension, Column::new(shape::up(home, 0.0), 10.0, 1.0, 10, 20, Look::of(Pt::Snowflake).spread(0.8, 0.8, 0.8).count(2)));
        impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(dest, 0.6), &STORM_BLAST, Tier::Show);
        self.voices.play(shape::up(dest, 1.0), HOWL);
        sound::play(cx.host, cx.level, "entity.snow_golem.ambient", shape::up(dest, 1.0), 4.0, 0.5, Tier::Danger);
        sound::play(cx.host, cx.level, "entity.phantom.flap", shape::up(dest, 1.0), 3.0, 0.5, Tier::Danger);
        self.blizzard = self.duration.max(1);
        self.volley_in = 22;
        // Blindness lands at once and is refreshed while the storm lasts.
        for (entity, _) in aim::near(cx, self.center, self.blind_radius) {
            aim::lay(cx, entity, "minecraft:blindness", 36, 0);
        }
        self.phase = Phase::Storm;
        let _ = rng;
    }
}

impl Whiteout {
    /// Ticks and lands the snowball volley's marks (also runs while the storm dies down).
    fn land_marks(&mut self, cx: &mut Ctx<'_>) {
        for mark in tick_marks(cx, &PALETTE, &mut self.marks) {
            let at = mark.at;
            let radius = self.radius;
            let blow = Blow::new(self.damage, Kind::Physical).push(0.3, 0.15);
            // Snowballs fall from above: a shield raised overhead holds.
            let from = shape::up(at, 8.0);
            for (entity, _) in aim::near(cx, at, radius) {
                strike::land(cx, entity, from, blow, None);
            }
            look::puff(cx.host, cx.level, &Look::of(Pt::Snowflake).spread(0.6, 0.3, 0.6).speed(0.15).count(14), shape::up(at, 0.5), Tier::Show);
            sound::play(cx.host, cx.level, "block.snow.break", shape::up(at, 0.4), 2.4, 0.8, Tier::Danger);
            self.voices.play(shape::up(at, 0.4), FALL);
        }
    }
}

impl Attack for Whiteout {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        match self.phase {
            Phase::Windup => {
                if let Some(me) = cx.position() {
                    self.center = aim::ground(cx, me);
                }
                let k = 1.0 - self.left as f64 / self.total.max(1) as f64;
                let pts = aim::circle_points(self.center, 1.5 + 3.0 * k, self.left, self.total);
                PALETTE.draw(cx, &pts, self.left);
                if self.tick % 3 == 0 {
                    look::puff(cx.host, cx.level, &Look::of(Pt::Snowflake).spread(2.0 + 2.0 * k, 0.6, 2.0 + 2.0 * k).count(4), shape::up(self.center, 1.5), Tier::Ambient);
                }
                if self.left == PALETTE.lock {
                    sound::play(cx.host, cx.level, "entity.snow_golem.ambient", shape::up(self.center, 1.0), 3.2, 0.6, Tier::Danger);
                }
                self.left -= 1;
                if self.left <= 0 {
                    self.storm(cx, rng);
                }
            }
            Phase::Storm => {
                if self.blizzard % 15 == 0 {
                    for (entity, _) in aim::near(cx, self.center, self.blind_radius) {
                        aim::lay(cx, entity, "minecraft:blindness", 36, 0);
                    }
                }
                // Phantom throws from the decoys (and the wind).
                if self.tick % 15 == 7 {
                    let at = self.decoy_at(rng);
                    self.decoy_voices.play(at, DECOY);
                    look::puff(cx.host, cx.level, &Look::of(Pt::Snowflake).spread(0.3, 0.3, 0.3).count(4), at, Tier::Ambient);
                }
                // Its own volleys, announced by its voice.
                self.volley_in -= 1;
                if self.volley_in <= 0 && self.volleys_left > 0 {
                    self.volleys_left -= 1;
                    self.volley_in = 30;
                    if let Some(eyes) = cx.eyes() {
                        self.voices.play(eyes, THROW);
                    }
                    let target = cx.aim_at(self.focus, self.range).unwrap_or(shape::up(self.center, 0.0));
                    for i in 0..3 {
                        // One mark on the target, two spaced well clear of it and of each other,
                        // so one fighter cannot be caught by two circles at once.
                        let a = i as f64 / 3.0 * std::f64::consts::TAU + rng.unit() * 0.7;
                        let r = if i == 0 { 0.0 } else { self.radius * 1.7 };
                        let at = aim::ground(cx, [target[0] + r * a.cos(), target[1], target[2] + r * a.sin()]);
                        let wind = aim::windup(rng, 11, 4, 0.2) + PALETTE.lock + i as i32 * 4;
                        self.marks.push(Mark::new(at, self.radius, wind, 0));
                    }
                }
                self.land_marks(cx);
                self.blizzard -= 1;
                if self.blizzard <= 0 {
                    // The storm breaks: the decoys crumble.
                    for (at, mut props) in self.decoys.drain(..) {
                        for p in props.drain(..) {
                            p.remove(cx.host);
                        }
                        look::puff(cx.host, cx.level, &Look::of(Pt::Snowflake).spread(0.5, 0.8, 0.5).count(14), at, Tier::Show);
                        look::puff(cx.host, cx.level, &Look::of(Pt::Poof).spread(0.4, 0.6, 0.4).count(8), at, Tier::Show);
                        sound::play(cx.host, cx.level, "block.snow.break", at, 2.4, 0.75, Tier::Show);
                    }
                    // Any marks still up resolve quietly when they land naturally.
                    self.phase = Phase::Tail;
                    self.tail = 10;
                }
            }
            Phase::Tail => {
                self.land_marks(cx);
                self.tail -= 1;
                if self.tail <= 0 && self.marks.is_empty() {
                    self.voices.tick(cx.host, cx.level);
                    self.decoy_voices.tick(cx.host, cx.level);
                    return Progress::Done;
                }
            }
        }
        self.voices.tick(cx.host, cx.level);
        self.decoy_voices.tick(cx.host, cx.level);
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for (_, mut props) in self.decoys.drain(..) {
            for p in props.drain(..) {
                p.remove(host);
            }
        }
    }
}
