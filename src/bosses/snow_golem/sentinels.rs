//! Snowbound Sentinels: the Guardian builds snow-and-pumpkin sentinels on marked circles
//! around its prey. They swell out of the snow for a beat, then burst in a frost shove.
//!
//! Each sentinel's circle is marked in turn; standing in one when it bursts costs a small
//! Physical hit and a shove (blockable facing the sentinel).
use mod_api::ServerHost;

use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Spikes};
use crate::common::cine::tell::{Mark, Voices, tick_marks};
use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};

pub const CONFIG: &str = "\
[snowbound_sentinels]
# Snow sentinels swell on marked circles around the mark and burst; one more below half health.
range = 30.0
damage = 9.5
radius = 3.1
count = 3
count_low = 4
weight = 1.0
";

const CALL: Score = &[
    hit(0, "entity.snow_golem.ambient", 0.6, 4.0),
    hit(0, "block.snow.place", 0.6, 3.5),
    roll(4, "block.powder_snow.place", 0.6, 3.0, 5, 3, 0.08),
    hit(14, "item.goat_horn.sound.5", 0.55, 3.5),
];
const BURST: Score = &[
    hit(0, "block.snow.break", 0.55, 4.5),
    hit(0, "entity.snowball.throw", 0.9, 3.5),
    roll(1, "block.glass.break", 0.55, 4.0, 3, 2, 0.08),
];

const SENTINEL_BLAST: Blast = Blast {
    radius: 3.2,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:snowflake", 5), ("minecraft:poof", 3)],
    sound: "minecraft:block.snow.break",
};

/// Distance of each sentinel from the mark: far enough that their circles do not overlap.
const RING: f64 = 5.0;

struct Sentinel {
    spot: P,
    mark: Mark,
    body: Option<Prop>,
    head: Option<Prop>,
    grown: bool,
    burst: bool,
}

pub struct Sentinels {
    sentinels: Vec<Sentinel>,
    radius: f64,
    damage: f32,
    voices: Voices,
    tail: i32,
    tick: i32,
}

impl Sentinels {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let range = aim::value("snowbound_sentinels.range", 30.0, 4.0, 64.0);
        let target = cx.aim_at(focus, range)?;
        let centre = aim::ground(cx, target);
        let radius = aim::value("snowbound_sentinels.radius", 3.1, 1.2, 6.0);
        let count = if enraged {
            aim::value("snowbound_sentinels.count_low", 4.0, 1.0, 6.0) as usize
        } else {
            aim::value("snowbound_sentinels.count", 3.0, 1.0, 6.0) as usize
        };
        let base = aim::windup(rng, 20, 5, 0.1) + PALETTE.lock;
        let mut voices = Voices::default();
        if let Some(eyes) = cx.eyes() {
            voices.play(eyes, CALL);
        }
        let mut sentinels = Vec::new();
        for i in 0..count {
            let a = i as f64 / count.max(1) as f64 * std::f64::consts::TAU;
            let at = aim::ground(cx, [centre[0] + RING * a.cos(), centre[1], centre[2] + RING * a.sin()]);
            let body = Prop::spawn(
                cx.host,
                cx.dimension,
                Body::Block("minecraft:snow_block"),
                shape::up(at, 0.1),
                [rng.range(0.0, 360.0) as f32, 0.0],
                Pose::block_centred([0.2, 0.2, 0.2]).moved([0.0, 0.65, 0.0]),
                Style::glowing(aim::LOCKED as i32).glide(2),
            );
            let head = Prop::spawn(
                cx.host,
                cx.dimension,
                Body::Block("minecraft:carved_pumpkin"),
                shape::up(at, 1.6),
                [rng.range(0.0, 360.0) as f32, 0.0],
                Pose::block_centred([0.15; 3]),
                Style::glowing(aim::LOCKED as i32).glide(2),
            );
            sentinels.push(Sentinel {
                spot: at,
                mark: Mark::new(at, radius, base + i as i32 * 5, 0),
                body,
                head,
                grown: false,
                burst: false,
            });
        }
        Some(Self {
            sentinels,
            radius,
            damage: aim::value("snowbound_sentinels.damage", 9.5, 0.0, 1000.0) as f32,
            voices,
            tail: 6,
            tick: 0,
        })
    }
}

impl Attack for Sentinels {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        let mut bursts = Vec::new();
        for index in 0..self.sentinels.len() {
            let s = &mut self.sentinels[index];
            if s.burst {
                continue;
            }
            if !s.grown {
                s.grown = true;
                let total = s.mark.total.min(59);
                if let Some(b) = &mut s.body {
                    b.pose(cx.host, Pose::block_centred([0.8, 1.3, 0.8]).moved([0.0, 0.65, 0.0]), total, Tier::Show);
                }
                if let Some(h) = &mut s.head {
                    h.pose(cx.host, Pose::block_centred([0.55; 3]), total, Tier::Show);
                }
            }
            let mut one = vec![s.mark];
            let landed = tick_marks(cx, &PALETTE, &mut one);
            if let Some(m) = one.pop() {
                s.mark = m;
            }
            if !landed.is_empty() {
                bursts.push(index);
            } else if s.mark.left % 3 == 0 {
                look::puff(cx.host, cx.level, &Look::of(Pt::Snowflake).spread(0.4, 0.6, 0.4).count(3), shape::up(s.spot, 1.0), Tier::Ambient);
            }
        }
        for index in bursts {
            let at = self.sentinels[index].spot;
            let radius = self.radius;
            self.sentinels[index].burst = true;
            if let Some(b) = self.sentinels[index].body.take() {
                b.remove(cx.host);
            }
            if let Some(h) = self.sentinels[index].head.take() {
                h.remove(cx.host);
            }
            let blow = Blow::new(self.damage, Kind::Physical).push(0.5, 0.25);
            for (entity, _) in aim::near(cx, at, radius) {
                strike::land(cx, entity, at, blow, None);
            }
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 0.6), &SENTINEL_BLAST, Tier::Show);
            stage::play(cx.host, cx.dimension, Shockwave::new(at, radius + 1.4, 7, Look::of(Pt::Snowflake).count(2)).trail(Look::of(Pt::Poof)));
            let ring = shape::ring(shape::up(at, 0.0), radius * 0.55, 5, 0.0);
            Spikes::erupt(cx.host, cx.dimension, "minecraft:snow_block", &ring, 1.3, 0.55, 2, 10, 7, rng);
            sound::play(cx.host, cx.level, "block.snow.break", shape::up(at, 0.5), 2.8, 0.8, Tier::Danger);
            self.voices.play(shape::up(at, 0.5), BURST);
        }
        self.voices.tick(cx.host, cx.level);
        if self.sentinels.iter().all(|s| s.burst) {
            self.tail -= 1;
            if self.tail <= 0 {
                return Progress::Done;
            }
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for s in &mut self.sentinels {
            if let Some(b) = s.body.take() {
                b.remove(host);
            }
            if let Some(h) = s.head.take() {
                h.remove(host);
            }
        }
    }
}
