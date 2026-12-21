//! Ice Lance: a wave of ice spikes tears along the ground from the archer's feet through its
//! mark, following the terrain it crosses.
//!
//! The lane is traced along the ground while aimed: a rise of more than a block and a half (a
//! wall, a cliff, a built barricade) stops the wave there and the telegraph shows exactly where
//! it will stop. Below half health three fanned lances peel out one after another.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::Spikes;
use crate::common::cine::tell::Voices;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};
use super::cold::{self, Queue};

pub const CONFIG: &str = "\
[icicle_fall]
# A wave of ice spikes rushes along the ground from the archer through its mark. Cover stops it.
range = 32.0
damage = 9.0
# Half-width of the lane.
width = 1.1
# Blocks the wave moves each tick.
speed = 1.3
# How tall the spikes rise.
spike_height = 2.2
";

const CALL: Score = &[
    hit(0, "block.glass.place", 0.5, 4.0),
    roll(0, "entity.stray.ambient", 0.55, 3.0, 2, 10, 0.05),
    roll(4, "block.snow.place", 0.5, 3.0, 5, 5, 0.1),
    hit(14, "item.goat_horn.sound.0", 0.55, 3.0),
];
const ERUPT: Score = &[
    hit(0, "block.glass.break", 0.5, 5.0),
    roll(0, "block.snow.break", 0.5, 4.0, 8, 2, 0.06),
    roll(2, "entity.stray.ambient", 0.6, 3.0, 2, 8, 0.08),
];

/// Distance between traced ground points.
const STEP: f64 = 0.75;

struct Lane {
    fan: f64,
    dir: [f64; 2],
    path: Vec<P>,
    delay: i32,
    head: f64,
    spawned: usize,
    tail: i32,
}

impl Lane {
    fn length(&self) -> f64 {
        (self.path.len().saturating_sub(1)) as f64 * STEP
    }
}

/// Trace a lane along the ground under `dir`, stopping at walls, drops, or `max` blocks out.
fn trace(cx: &Ctx<'_>, from: P, dir: [f64; 2], max: f64) -> Vec<P> {
    let mut path = vec![from];
    let mut y = from[1];
    let mut d = STEP;
    while d <= max {
        let flat = shape::ahead(from, dir, d);
        let Some(g) = cx.ground_below([flat[0], y + 1.9, flat[2]], 3.4, 4.5) else { break };
        if (g[1] - y).abs() > 1.6 {
            break;
        }
        path.push(g);
        y = g[1];
        d += STEP;
    }
    path
}

pub struct IceLance {
    from: P,
    lanes: Vec<Lane>,
    left: i32,
    range: f64,
    half: f64,
    damage: f32,
    speed: f64,
    spike_height: f32,
    focus: Option<u32>,
    struck: Vec<u32>,
    voices: Voices,
    queue: Queue,
    erupting: bool,
    tick: i32,
}

impl IceLance {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool, queue: Queue) -> Option<Self> {
        let range = aim::value("icicle_fall.range", 32.0, 4.0, 64.0);
        let target = cx.aim_at(focus, range)?;
        let from = aim::ground(cx, cx.position()?);
        let base = shape::flat_dir(from, target);
        let fans: &[f64] = if enraged { &[-0.36, 0.0, 0.36] } else { &[0.0] };
        let mut lanes: Vec<Lane> = fans
            .iter()
            .enumerate()
            .map(|(i, fan)| {
                let dir = shape::turn(base, *fan);
                Lane {
                    fan: *fan,
                    dir,
                    path: trace(cx, from, dir, range),
                    delay: i as i32 * 5,
                    head: 0.0,
                    spawned: 0,
                    tail: 0,
                }
            })
            .collect();
        // A fan that hits a wall right at the start is a dud lane; keep the others.
        lanes.retain(|l| l.path.len() >= 3);
        if lanes.is_empty() {
            return None;
        }
        let mut voices = Voices::default();
        voices.play(from, CALL);
        Some(Self {
            from,
            lanes,
            left: aim::windup(rng, 24, 9, 0.3) + PALETTE.lock,
            range,
            half: aim::value("icicle_fall.width", 1.1, 0.4, 4.0) * 0.5,
            damage: aim::value("icicle_fall.damage", 9.0, 0.0, 1000.0) as f32,
            speed: aim::value("icicle_fall.speed", 1.3, 0.4, 4.0),
            spike_height: aim::value("icicle_fall.spike_height", 2.2, 0.5, 5.0) as f32,
            focus,
            struck: Vec::new(),
            voices,
            queue,
            erupting: false,
            tick: 0,
        })
    }

    fn aim(&mut self, cx: &Ctx<'_>, target: P) {
        let from = self.from;
        let base = shape::flat_dir(from, target);
        for lane in &mut self.lanes {
            lane.dir = shape::turn(base, lane.fan);
            lane.path = trace(cx, from, lane.dir, self.range);
        }
        self.lanes.retain(|l| l.path.len() >= 3);
    }

    fn hit_segment(&mut self, cx: &mut Ctx<'_>, index: usize, a: f64, b: f64) {
        let mut hits: Vec<u32> = Vec::new();
        {
            let lane = &self.lanes[index];
            let from = self.from;
            let dir = lane.dir;
            let half = self.half;
            let mid = shape::ahead(from, dir, (a + b) / 2.0);
            let reach = (b - a) / 2.0 + half + 1.2;
            let min = [mid[0] - reach, from[1] - 2.0, mid[2] - reach];
            let max = [mid[0] + reach, from[1] + 4.5, mid[2] + reach];
            for entity in cx.level.entities_in(&*cx.host, min, max).unwrap_or_default() {
                if !cx.hits(entity) || self.struck.contains(&entity.id()) {
                    continue;
                }
                let Some(p) = entity.position(&*cx.host) else { continue };
                let dx = p[0] - from[0];
                let dz = p[2] - from[2];
                let along = dx * dir[0] + dz * dir[1];
                let across = (dz * dir[0] - dx * dir[1]).abs();
                if along < a - 0.2 || along > b + 0.2 || across > half {
                    continue;
                }
                let gi = ((along.max(0.0) / STEP).round() as usize).min(lane.path.len().saturating_sub(1));
                let gy = lane.path.get(gi).map_or(from[1], |q| q[1]);
                if p[1] < gy - 1.5 || p[1] > gy + 3.0 {
                    continue;
                }
                hits.push(entity.id());
            }
        }
        let blow = Blow::new(self.damage, Kind::Physical).push(0.35, 0.55);
        for id in hits {
            if self.struck.contains(&id) {
                continue;
            }
            self.struck.push(id);
            if let Some(entity) = cx.host.entity(id) {
                strike::land(cx, entity, self.from, blow, None);
                cold::chill(&self.queue, id, 1);
            }
        }
    }
}

impl Attack for IceLance {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        if self.left > 0 {
            if self.left > PALETTE.lock
                && let Some(target) = cx.aim_at(self.focus, self.range)
            {
                self.aim(cx, target);
            }
            for lane in &self.lanes {
                let pts = aim::path_points(&lane.path, lane.dir, self.half);
                PALETTE.draw(cx, &pts, self.left);
            }
            if self.left == PALETTE.lock {
                sound::play(cx.host, cx.level, "block.glass.place", shape::up(self.from, 1.0), 2.6, 1.5, Tier::Danger);
            }
            self.left -= 1;
            if self.left == 0 {
                self.erupting = true;
                self.voices.play(self.from, ERUPT);
            }
        } else if self.erupting {
            let mut busy = false;
            for index in 0..self.lanes.len() {
                if self.lanes[index].delay > 0 {
                    self.lanes[index].delay -= 1;
                    busy = true;
                    continue;
                }
                let total = self.lanes[index].length();
                if self.lanes[index].head < total {
                    busy = true;
                    let prev = self.lanes[index].head;
                    let next = (prev + self.speed).min(total);
                    self.lanes[index].head = next;
                    // Spikes rise as the wave passes each traced point.
                    let from = self.from;
                    let dir = self.lanes[index].dir;
                    let upto = ((next / STEP).floor() as usize).min(self.lanes[index].path.len() - 1);
                    while self.lanes[index].spawned < upto {
                        self.lanes[index].spawned += 1;
                        if self.lanes[index].spawned % 2 == 0 {
                            let pt = self.lanes[index].path[self.lanes[index].spawned];
                            let side = [-dir[1], dir[0]];
                            let off = rng.range(-0.35, 0.35);
                            let at = [pt[0] + side[0] * off, pt[1], pt[2] + side[1] * off];
                            Spikes::erupt(
                                cx.host,
                                cx.dimension,
                                "minecraft:packed_ice",
                                &[at],
                                self.spike_height,
                                0.7,
                                2,
                                18,
                                9,
                                rng,
                            );
                            if self.tick % 3 == 0 {
                                look::puff(
                                    cx.host,
                                    cx.level,
                                    &Look::of(Pt::Snowflake).spread(0.3, 0.4, 0.3).count(4),
                                    shape::up(at, 0.6),
                                    Tier::Ambient,
                                );
                            }
                        }
                    }
                    let head_pos = shape::ahead(from, dir, next);
                    if self.tick % 2 == 0 {
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::dust(aim::LOCKED, 1.3).spread(0.4, 0.3, 0.4).count(4),
                            shape::up(self.lanes[index].path.get(self.lanes[index].spawned).copied().unwrap_or(head_pos), 0.4),
                            Tier::Show,
                        );
                    }
                    self.hit_segment(cx, index, prev, next);
                } else if self.lanes[index].tail < 8 {
                    self.lanes[index].tail += 1;
                    busy = true;
                }
            }
            if !busy {
                self.erupting = false;
            }
        }
        self.voices.tick(cx.host, cx.level);
        if !self.erupting && self.left <= 0 {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
