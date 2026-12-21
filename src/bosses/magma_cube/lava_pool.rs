//! Lava Pool: the ground under the mark turns to molten rock.
//!
//! A marked circle bursts once (Soul), then stays molten for a few seconds: it hurts in short
//! pulses to anyone standing in it (Soul), clearly visible as a bright pool. Step out of it.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave};
use crate::common::cine::tell::{Mark, Voices, tick_marks};
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};

pub const CONFIG: &str = "\
[lava_pool]
# A marked patch bursts (Soul), then stays molten and pulses Soul to whoever stands in it.
range = 28.0
damage = 5.0
pulse_damage = 3.0
radius = 4.5
seconds = 4.5
pulse_seconds = 0.8
weight = 1.0
";

const CALL: Score = &[
    hit(0, "block.lava.pop", 0.55, 4.0),
    hit(0, "entity.magma_cube.squish", 0.6, 3.5),
    roll(3, "block.fire.ambient", 0.65, 3.0, 4, 3, 0.08),
    hit(12, "item.goat_horn.sound.3", 0.55, 3.5),
];
const BURST: Score = &[
    hit(0, "entity.generic.splash", 0.6, 4.5),
    hit(0, "block.lava.pop", 0.6, 4.0),
    roll(2, "block.fire.ambient", 0.6, 3.5, 3, 3, 0.06),
];

const POOL_BLAST: Blast = Blast {
    radius: 3.4,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:lava", 4), ("minecraft:flame", 3), ("minecraft:large_smoke", 1)],
    sound: "minecraft:block.lava.pop",
};

pub struct LavaPool {
    at: P,
    radius: f64,
    mark: Option<Mark>,
    damage: f32,
    pulse_damage: f32,
    linger: i32,
    pulse_in: i32,
    pulse_every: i32,
    tick: i32,
    burst: bool,
    tail: i32,
    voices: Voices,
}

impl LavaPool {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let range = aim::value("lava_pool.range", 28.0, 4.0, 64.0);
        let target = cx.aim_at(focus, range)?;
        let at = aim::ground(cx, target);
        let radius = aim::value("lava_pool.radius", 4.5, 1.5, 10.0) + if enraged { 0.5 } else { 0.0 };
        let wind = aim::windup(rng, 24, 8, 0.15) + PALETTE.lock;
        let mut voices = Voices::default();
        voices.play(at, CALL);
        Some(Self {
            at,
            radius,
            mark: Some(Mark::new(at, radius, wind, 0)),
            damage: aim::value("lava_pool.damage", 5.0, 0.0, 1000.0) as f32,
            pulse_damage: aim::value("lava_pool.pulse_damage", 3.0, 0.0, 1000.0) as f32,
            linger: (aim::value("lava_pool.seconds", 4.5, 0.5, 15.0) * 20.0).round() as i32,
            pulse_in: 0,
            pulse_every: (aim::value("lava_pool.pulse_seconds", 0.8, 0.2, 5.0) * 20.0).round().max(4.0) as i32,
            tick: 0,
            burst: false,
            tail: 4,
            voices,
        })
    }
}

impl Attack for LavaPool {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        if !self.burst {
            if let Some(mark) = self.mark {
                let mut one = vec![mark];
                let landed = tick_marks(cx, &PALETTE, &mut one);
                if let Some(m) = one.pop() {
                    self.mark = Some(m);
                }
                if !landed.is_empty() {
                    self.mark = None;
                    self.burst = true;
                    self.pulse_in = 10;
                    let at = self.at;
                    let radius = self.radius;
                    let blow = Blow::new(self.damage, Kind::Soul).push(0.3, 0.2);
                    strike::disc(cx, at, radius, 3.0, blow, 0.5, None);
                    impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 0.6), &POOL_BLAST, Tier::Show);
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Shockwave::new(at, radius + 1.5, 9, Look::of(Pt::Lava).count(2)).trail(Look::of(Pt::Flame)),
                    );
                    lookup_pool(cx, at, radius, self.tick);
                    sound::play(cx.host, cx.level, "entity.generic.splash", shape::up(at, 0.4), 3.0, 0.6, Tier::Danger);
                    sound::play(cx.host, cx.level, "block.lava.pop", shape::up(at, 0.4), 3.0, 0.65, Tier::Danger);
                    self.voices.play(shape::up(at, 0.4), BURST);
                }
            }
        } else if self.linger > 0 {
            let at = self.at;
            let radius = self.radius;
            if self.tick % 2 == 0 {
                let pts = shape::ring(shape::up(at, 0.12), radius, 28, self.tick as f64 * 0.06);
                PALETTE.draw(cx, &pts, 1);
                let swirl = shape::ring(shape::up(at, 0.2), radius * 0.55, 14, -self.tick as f64 * 0.12);
                look::draw(cx.host, cx.level, &Look::of(Pt::Lava), &swirl, Tier::Ambient);
            }
            if self.tick % 5 == 0 {
                let a = (self.tick as f64 * 1.3).sin() * radius * 0.6;
                let b = (self.tick as f64 * 2.1).cos() * radius * 0.6;
                look::puff(cx.host, cx.level, &Look::of(Pt::Flame).spread(0.25, 0.2, 0.25).count(3), shape::up([at[0] + a, at[1], at[2] + b], 0.4), Tier::Ambient);
            }
            self.pulse_in -= 1;
            if self.pulse_in <= 0 {
                self.pulse_in = self.pulse_every;
                let blow = Blow::new(self.pulse_damage, Kind::Soul).push(0.0, 0.1);
                for (entity, _) in aim::near(cx, at, radius) {
                    strike::land(cx, entity, at, blow, None);
                }
                look::puff(cx.host, cx.level, &Look::of(Pt::Lava).spread(radius * 0.55, 0.1, radius * 0.55).count(10), shape::up(at, 0.3), Tier::Show);
                sound::play(cx.host, cx.level, "block.lava.pop", shape::up(at, 0.3), 2.2, 0.8, Tier::Ambient);
            }
            let _ = rng;
            self.linger -= 1;
        }
        self.voices.tick(cx.host, cx.level);
        if self.burst && self.linger <= 0 {
            self.tail -= 1;
            if self.tail <= 0 {
                return Progress::Done;
            }
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}

fn lookup_pool(cx: &mut Ctx<'_>, at: P, radius: f64, tick: i32) {
    look::puff(
        cx.host,
        cx.level,
        &Look::of(Pt::Lava).spread(radius * 0.45, 0.15, radius * 0.45).count(14),
        shape::up(at, 0.4),
        Tier::Show,
    );
    look::puff(
        cx.host,
        cx.level,
        &Look::dust(super::aim::LOCKED, 1.6).spread(radius * 0.45, 0.2, radius * 0.45).count(12),
        shape::up(at, 0.5),
        Tier::Show,
    );
    let _ = (at, radius, tick);
}
