//! Rime Field: a cold circle blooms on the ground under the mark, bursts once, then stays
//! frozen for a few seconds.
//!
//! The burst is the blow (Soul: it goes through armour and ignores a shield). The lingering
//! field deals no damage at all: it only keeps feeding the rime meter to anyone who stays
//! inside it, so the way out is to step out. Below half health two fields bloom.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Spikes};
use crate::common::cine::tell::{Mark, Voices, tick_marks};
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};
use super::cold::{self, Queue};

pub const CONFIG: &str = "\
[rime]
# A rime circle blooms under the mark, bursts once, then lingers and feeds the rime meter.
range = 28.0
damage = 9.0
radius = 5.5
# Seconds the frozen ground lingers after the burst.
seconds = 4.5
";

const CALL: Score = &[
    hit(0, "entity.stray.ambient", 0.5, 4.0),
    roll(0, "block.powder_snow.place", 0.5, 3.0, 6, 4, 0.05),
    hit(12, "item.goat_horn.sound.3", 0.55, 3.0),
];
const BURST: Score = &[
    hit(0, "block.glass.break", 0.5, 5.0),
    hit(0, "block.snow.break", 0.55, 4.0),
    roll(1, "entity.generic.explode", 0.8, 3.0, 2, 5, -0.1),
    roll(6, "block.powder_snow.step", 0.6, 3.0, 4, 5, -0.04),
];

const ICE_BLAST: Blast = Blast {
    radius: 3.2,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:snowflake", 4), ("minecraft:poof", 3), ("minecraft:large_smoke", 1)],
    sound: "minecraft:block.glass.break",
};

struct Field {
    at: P,
    radius: f64,
    mark: Mark,
    burst: bool,
    linger: i32,
    tick: i32,
}

pub struct RimeField {
    fields: Vec<Field>,
    damage: f32,
    duration: i32,
    voices: Voices,
    queue: Queue,
    tick: i32,
}

impl RimeField {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool, queue: Queue) -> Option<Self> {
        let range = aim::value("rime.range", 28.0, 4.0, 64.0);
        let radius = aim::value("rime.radius", 5.5, 1.5, 10.0);
        let first = cx.aim_at(focus, range)?;
        let mut spots = vec![aim::ground(cx, first)];
        if enraged {
            let other = cx
                .fighters(range)
                .into_iter()
                .find(|p| shape::flat_distance(*p, first) > radius * 1.6)
                .unwrap_or_else(|| {
                    let a = rng.unit() * std::f64::consts::TAU;
                    [first[0] + 7.5 * a.cos(), first[1], first[2] + 7.5 * a.sin()]
                });
            spots.push(aim::ground(cx, other));
        }
        let mut voices = Voices::default();
        let mut fields = Vec::new();
        for (i, at) in spots.into_iter().enumerate() {
            let wind = aim::windup(rng, 22, 6, 0.15) + PALETTE.lock + i as i32 * 10;
            voices.play(at, CALL);
            fields.push(Field {
                at,
                radius,
                mark: Mark::new(at, radius, wind, 0),
                burst: false,
                linger: 0,
                tick: 0,
            });
        }
        let duration = (aim::value("rime.seconds", 4.5, 0.5, 15.0) * 20.0).round() as i32;
        Some(Self {
            fields,
            damage: aim::value("rime.damage", 9.0, 0.0, 1000.0) as f32,
            duration,
            voices,
            queue,
            tick: 0,
        })
    }

    fn burst(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, index: usize) {
        let (at, radius, duration) = {
            let f = &self.fields[index];
            (f.at, f.radius, self.duration)
        };
        let blow = Blow::new(self.damage, Kind::Soul).push(0.6, 0.4);
        for entity in strike::disc(cx, at, radius, 4.0, blow, 0.5, None) {
            cold::chill(&self.queue, entity.id(), 1);
        }
        impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 1.0), &ICE_BLAST, Tier::Show);
        stage::play(
            cx.host,
            cx.dimension,
            stage::Shockwave::new(at, radius + 1.5, 10, Look::of(Pt::Snowflake).count(2))
                .trail(Look::dust(aim::AIM, 1.4)),
        );
        stage::play(
            cx.host,
            cx.dimension,
            stage::Column::new(at, 7.0, radius * 0.55, 6, 12, Look::of(Pt::Snowflake).spread(0.6, 0.3, 0.6).count(2)),
        );
        let ring = shape::ring(shape::up(at, 0.2), radius * 0.6, 7, 0.0);
        Spikes::erupt(cx.host, cx.dimension, "minecraft:blue_ice", &ring, 1.9, 0.6, 2, 16, 9, rng);
        look::puff(
            cx.host,
            cx.level,
            &Look::dust(aim::LOCKED, 2.2).spread(radius * 0.6, 0.8, radius * 0.6).count(26),
            shape::up(at, 1.0),
            Tier::Show,
        );
        self.voices.play(at, BURST);
        let f = &mut self.fields[index];
        f.burst = true;
        f.linger = duration;
        f.tick = 0;
    }
}

impl Attack for RimeField {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        let mut bursts = Vec::new();
        for index in 0..self.fields.len() {
            let f = &mut self.fields[index];
            if f.burst {
                if f.linger > 0 {
                    let at = f.at;
                    let radius = f.radius;
                    // The frozen ground: its exact edge, and only inside it.
                    if f.tick % 2 == 0 {
                        let phase = f.tick as f64 * 0.08;
                        let pts = shape::ring(shape::up(at, 0.14), radius, 30, phase);
                        PALETTE.draw(cx, &pts, 0);
                        let inner = shape::ring(shape::up(at, 0.14), radius * (0.35 + 0.55 * (1.0 - f.linger as f64 / self.duration.max(1) as f64)), 16, -phase);
                        look::draw(cx.host, cx.level, &Look::dust(aim::AIM, 1.1), &inner, Tier::Ambient);
                    }
                    for (entity, _) in strike::within(cx, at, radius, 3.0) {
                        cold::in_field(&self.queue, entity.id());
                    }
                    if f.tick % 6 == 0 && f.tick < 26 {
                        let a = rng.unit() * std::f64::consts::TAU;
                        let pt = [at[0] + radius * 0.7 * a.cos(), at[1] + 0.15, at[2] + radius * 0.7 * a.sin()];
                        look::puff(cx.host, cx.level, &Look::of(Pt::Snowflake).spread(0.4, 0.05, 0.4).count(4), pt, Tier::Ambient);
                    }
                    if f.tick == 10 || f.tick % 24 == 0 {
                        sound::play(cx.host, cx.level, "block.powder_snow.step", shape::up(at, 0.3), 1.6, 0.6, Tier::Ambient);
                    }
                    f.linger -= 1;
                    f.tick += 1;
                }
            } else {
                let mut one = vec![f.mark];
                let landed = tick_marks(cx, &PALETTE, &mut one);
                if let Some(mark) = one.pop() {
                    f.mark = mark;
                }
                if !landed.is_empty() {
                    bursts.push(index);
                } else if f.mark.left % 5 == 0 {
                    let at = f.at;
                    let pts = shape::ring(shape::up(at, 0.2), f.radius * 0.3, 8, self.tick as f64 * 0.1);
                    look::draw(cx.host, cx.level, &Look::of(Pt::Snowflake), &pts, Tier::Ambient);
                }
            }
        }
        for index in bursts {
            self.burst(cx, rng, index);
        }
        self.voices.tick(cx.host, cx.level);
        if self.fields.iter().all(|f| f.burst && f.linger <= 0) {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
