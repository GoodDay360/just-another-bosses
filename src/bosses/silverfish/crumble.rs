//! Crumble: the stone under the mark breaks once, then gives way a second time.
//!
//! A circle is marked on the target's ground; when it closes the floor there bursts (Physical).
//! A smaller ring then tightens inside it for a beat and the stones fall in again (Physical) —
//! don't run back in early.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Debris, Shockwave, Spikes};
use crate::common::cine::tell::{Mark, Voices, tick_marks};
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};

pub const CONFIG: &str = "\
[crumble]
# The stones under the mark burst, then fall in a second time a beat later.
range = 30.0
damage = 12.0
second_damage = 14.0
radius = 4.0
weight = 1.0
";

const CALL: Score = &[
    hit(0, "entity.silverfish.ambient", 0.6, 4.0),
    roll(2, "block.stone.step", 0.55, 3.0, 5, 3, 0.08),
    hit(10, "block.stone.place", 0.55, 3.5),
    hit(14, "item.goat_horn.sound.3", 0.55, 3.5),
];
const CRACK: Score = &[
    hit(0, "block.stone.break", 0.5, 5.0),
    hit(0, "entity.generic.explode", 0.7, 4.0),
    roll(1, "block.gravel.break", 0.55, 4.0, 4, 2, 0.06),
];
const GIVE: Score = &[
    hit(0, "block.stone.break", 0.55, 5.0),
    hit(0, "item.mace.smash_ground", 0.6, 4.0),
    roll(1, "block.stone.hit", 0.5, 4.0, 4, 2, 0.08),
];

const CRUMBLE_BLAST: Blast = Blast {
    radius: 3.8,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:poof", 4), ("minecraft:large_smoke", 2)],
    sound: "minecraft:block.stone.break",
};

/// Ticks between the first burst and the second collapse.
const SECOND: i32 = 18;

struct Stage1 {
    at: P,
    radius: f64,
    mark: Mark,
    burst: bool,
    second_left: i32,
    tail: i32,
}

pub struct Crumble {
    spots: Vec<Stage1>,
    damage: f32,
    second_damage: f32,
    voices: Voices,
    tick: i32,
}

impl Crumble {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let range = aim::value("crumble.range", 30.0, 4.0, 64.0);
        let radius = aim::value("crumble.radius", 4.0, 1.2, 8.0);
        let first = cx.aim_at(focus, range)?;
        let mut spots_at = vec![aim::ground(cx, first)];
        if enraged {
            let other = cx
                .fighters(range)
                .into_iter()
                .find(|p| shape::flat_distance(*p, first) > radius * 1.8)
                .unwrap_or_else(|| {
                    let a = rng.unit() * std::f64::consts::TAU;
                    [first[0] + 6.5 * a.cos(), first[1], first[2] + 6.5 * a.sin()]
                });
            spots_at.push(aim::ground(cx, other));
        }
        let mut voices = Voices::default();
        let mut spots = Vec::new();
        for (i, at) in spots_at.into_iter().enumerate() {
            let wind = aim::windup(rng, 17, 6, 0.2) + PALETTE.lock + i as i32 * 8;
            voices.play(at, CALL);
            spots.push(Stage1 {
                at,
                radius,
                mark: Mark::new(at, radius, wind, 0),
                burst: false,
                second_left: 0,
                tail: 0,
            });
        }
        Some(Self {
            spots,
            damage: aim::value("crumble.damage", 12.0, 0.0, 1000.0) as f32,
            second_damage: aim::value("crumble.second_damage", 14.0, 0.0, 1000.0) as f32,
            voices,
            tick: 0,
        })
    }
}

impl Attack for Crumble {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        let mut bursts = Vec::new();
        let mut seconds = Vec::new();
        for index in 0..self.spots.len() {
            let s = &mut self.spots[index];
            if s.tail > 0 {
                s.tail -= 1;
                continue;
            }
            if !s.burst {
                let mut one = vec![s.mark];
                let landed = tick_marks(cx, &PALETTE, &mut one);
                if let Some(m) = one.pop() {
                    s.mark = m;
                }
                if !landed.is_empty() {
                    bursts.push(index);
                }
            } else {
                let at = s.at;
                let radius = s.radius * 0.72;
                let left = s.second_left;
                if left > 0 {
                    // The second ring tightening where the floor already broke.
                    let pts = aim::circle_points(at, radius, left, SECOND);
                    PALETTE.draw(cx, &pts, left);
                    if left == PALETTE.lock {
                        sound::play(cx.host, cx.level, "block.stone.hit", shape::up(at, 0.5), 2.6, 0.7, Tier::Danger);
                    }
                    s.second_left -= 1;
                    if s.second_left <= 0 {
                        seconds.push(index);
                    }
                }
            }
        }
        for index in bursts {
            let (at, radius) = (self.spots[index].at, self.spots[index].radius);
            let blow = Blow::new(self.damage, Kind::Physical).push(0.5, 0.3);
            strike::disc(cx, at, radius, 3.0, blow, 0.6, None);
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 0.6), &CRUMBLE_BLAST, Tier::Show);
            stage::play(cx.host, cx.dimension, Shockwave::new(at, radius + 1.5, 8, Look::block("minecraft:stone")).trail(Look::of(Pt::Poof)));
            let ring = shape::ring(shape::up(at, 0.0), radius * 0.6, 7, 0.0);
            Spikes::erupt(cx.host, cx.dimension, "minecraft:stone", &ring, 1.4, 0.7, 2, 12, 8, rng);
            Debris::burst(cx.host, cx.dimension, "minecraft:stone", shape::up(at, 0.3), 6, 0.5, 0.28, rng);
            sound::play(cx.host, cx.level, "block.stone.break", shape::up(at, 0.5), 3.0, 0.65, Tier::Danger);
            self.voices.play(at, CRACK);
            let s = &mut self.spots[index];
            s.burst = true;
            s.second_left = SECOND;
        }
        for index in seconds {
            let at = self.spots[index].at;
            let radius = self.spots[index].radius * 0.72;
            let blow = Blow::new(self.second_damage, Kind::Physical).push(0.6, 0.35);
            strike::disc(cx, at, radius, 3.0, blow, 0.6, None);
            stage::play(cx.host, cx.dimension, Shockwave::new(at, radius + 1.2, 7, Look::block("minecraft:cobblestone")).trail(Look::of(Pt::Poof)));
            Debris::burst(cx.host, cx.dimension, "minecraft:cobblestone", shape::up(at, 0.4), 7, 0.55, 0.3, rng);
            look::puff(cx.host, cx.level, &Look::of(Pt::LargeSmoke).spread(radius * 0.5, 0.4, radius * 0.5).count(14), shape::up(at, 0.5), Tier::Show);
            sound::play(cx.host, cx.level, "block.deepslate.break", shape::up(at, 0.5), 3.2, 0.6, Tier::Danger);
            sound::play(cx.host, cx.level, "item.mace.smash_ground", shape::up(at, 0.2), 2.6, 0.6, Tier::Danger);
            self.voices.play(at, GIVE);
            self.spots[index].tail = 6;
        }
        self.voices.tick(cx.host, cx.level);
        if self.spots.iter().all(|s| s.burst && s.second_left <= 0 && s.tail <= 0) {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
