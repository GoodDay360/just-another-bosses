//! Ice Bloom: the archer looses a heavy frozen bolt into a marked circle at its target, and
//! when it lands lances of ice burst outward in a star of spokes.
//!
//! The circle tracks the target until it locks; the spokes are drawn with it, each cut short
//! by walls and high ground (the telegraph shows the exact reach). On impact everything in the
//! centre circle or on a spoke takes physical damage (a shield facing the archer holds) and
//! takes a rime charge. Below half health the star opens to eight spokes. Stand between the
//! spokes, or out of the star.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Spikes};
use crate::common::cine::tell::{Mark, Voices};
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};
use super::cold::{self, Queue};

pub const CONFIG: &str = "\
[ice_bloom]
# Ice Bloom: a frozen bolt lands on the marked circle; lances of ice burst out from it in a
# star of spokes, each stopped by walls. Physical, blockable; below half health eight spokes.
range = 30.0
damage = 12.0
core_radius = 2.0
spoke_length = 7.5
# Full width of each ice spoke.
spoke_width = 2.2
wind_up_ticks = 20
wind_up_jitter = 6
";

const CALL: Score = &[
    hit(0, "entity.stray.ambient", 0.55, 4.2),
    hit(0, "item.crossbow.loading_start", 0.5, 3.5),
    roll(4, "block.snow.place", 0.5, 3.0, 5, 5, 0.1),
    hit(14, "item.goat_horn.sound.0", 0.55, 3.0),
];
const ERUPT: Score = &[
    hit(0, "block.glass.break", 0.55, 5.0),
    hit(1, "entity.player.attack.sweep", 0.55, 4.5),
    roll(0, "block.snow.break", 0.5, 4.0, 8, 2, 0.06),
    roll(2, "entity.stray.ambient", 0.6, 3.0, 2, 8, 0.08),
];

const TAIL: i32 = 8;

pub struct IceBloom {
    at: P,
    range: f64,
    focus: Option<u32>,
    core_radius: f64,
    spoke_length: f64,
    half: f64,
    damage: f32,
    spokes: usize,
    left: i32,
    locked: bool,
    erupted: bool,
    tail: i32,
    voices: Voices,
    queue: Queue,
}

impl IceBloom {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool, queue: Queue) -> Option<Self> {
        let range = aim::value("ice_bloom.range", 30.0, 4.0, 64.0);
        let target = cx.aim_at(focus, range)?;
        let at = aim::ground(cx, target);
        let left = aim::windup(rng, 20, 6, 0.25) + PALETTE.lock;
        let mut voices = Voices::default();
        voices.play(shape::up(at, 0.5), CALL);
        Some(Self {
            at,
            range,
            focus,
            core_radius: aim::value("ice_bloom.core_radius", 2.0, 0.8, 5.0),
            spoke_length: aim::value("ice_bloom.spoke_length", 7.5, 3.0, 14.0),
            half: aim::value("ice_bloom.spoke_width", 2.2, 0.6, 5.0) * 0.5,
            damage: aim::value("ice_bloom.damage", 12.0, 0.0, 1000.0) as f32,
            spokes: if enraged { 8 } else { 4 },
            left,
            locked: false,
            erupted: false,
            tail: TAIL,
            voices,
            queue,
        })
    }

    fn dirs(&self) -> Vec<[f64; 2]> {
        let n = self.spokes.max(4);
        (0..n)
            .map(|i| {
                let a = i as f64 / n as f64 * std::f64::consts::TAU + std::f64::consts::FRAC_PI_4;
                [a.cos(), a.sin()]
            })
            .collect()
    }

    fn spoke_reach(&self, cx: &Ctx<'_>, dir: [f64; 2]) -> f64 {
        aim::lane_cover(cx, self.at, dir, self.spoke_length, 2.0).max(1.5)
    }

    fn telegraph(&mut self, cx: &mut Ctx<'_>) {
        let mark = Mark::new(self.at, self.core_radius, self.left.max(1), 0);
        let mut pts = mark.points();
        for dir in self.dirs() {
            let len = self.spoke_reach(cx, dir);
            pts.extend(aim::lane_points(self.at, dir, len, self.half));
        }
        PALETTE.draw(cx, &pts, self.left);
    }

    fn erupt(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let dirs = self.dirs();
        let reaches: Vec<f64> = dirs.iter().map(|d| self.spoke_reach(cx, *d)).collect();
        let blow = Blow::new(self.damage, Kind::Physical).push(0.45, 0.55);
        let core = self.core_radius;
        let half = self.half;
        let mut victims = Vec::new();
        for (entity, at) in strike::within(cx, self.at, self.spoke_length, 3.2) {
            let d = shape::flat_distance(at, self.at);
            let mut inside = d <= core;
            if !inside {
                for (dir, len) in dirs.iter().zip(&reaches) {
                    let dx = at[0] - self.at[0];
                    let dz = at[2] - self.at[2];
                    let along = dx * dir[0] + dz * dir[1];
                    let across = (dz * dir[0] - dx * dir[1]).abs();
                    if along >= 0.0 && along <= *len && across <= half {
                        inside = true;
                        break;
                    }
                }
            }
            if inside && !victims.contains(&entity.id()) {
                victims.push(entity.id());
                strike::land(cx, entity, self.at, blow, None);
                cold::chill(&self.queue, entity.id(), 1);
            }
        }
        for (dir, len) in dirs.iter().zip(&reaches) {
            let mut points = Vec::new();
            let mut d = 1.2;
            while d <= *len {
                points.push(shape::ahead(self.at, *dir, d));
                d += 1.1;
            }
            if !points.is_empty() {
                Spikes::erupt(cx.host, cx.dimension, "minecraft:packed_ice", &points, 2.2, 0.7, 2, 16, 8, rng);
            }
        }
        stage::play(cx.host, cx.dimension, Shockwave::new(self.at, core + 2.5, 10, Look::of(Pt::Snowflake).count(3)).trail(Look::dust(aim::AIM, 1.2)));
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Snowflake).spread(core * 0.8, 0.6, core * 0.8).speed(0.12).count(24),
            shape::up(self.at, 0.6),
            Tier::Show,
        );
        sound::play(cx.host, cx.level, "block.glass.break", shape::up(self.at, 0.6), 3.0, 0.8, Tier::Danger);
        self.voices.play(self.at, ERUPT);
    }
}

impl Attack for IceBloom {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        if self.erupted {
            self.tail -= 1;
            self.voices.tick(cx.host, cx.level);
            if self.tail <= 0 {
                return Progress::Done;
            }
            return Progress::Running;
        }
        if self.left > 0 {
            if self.left > PALETTE.lock
                && let Some(target) = cx.aim_at(self.focus, self.range)
            {
                self.at = aim::ground(cx, target);
            }
            self.telegraph(cx);
            if self.left == PALETTE.lock && !self.locked {
                self.locked = true;
                sound::play(cx.host, cx.level, "block.glass.place", shape::up(self.at, 1.0), 2.6, 1.5, Tier::Danger);
            }
            self.left -= 1;
            if self.left == 0 {
                self.erupt(cx, rng);
                self.erupted = true;
                self.tail = TAIL;
            }
        }
        self.voices.tick(cx.host, cx.level);
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
