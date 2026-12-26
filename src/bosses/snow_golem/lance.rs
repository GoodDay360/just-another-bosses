//! Ice Lance: a lane of ice spikes tears out of the snow from the Guardian's feet through its
//! mark. Cover stops the lane short, and the telegraph shows exactly where it will stop.
//!
//! Below half health it is a wide frozen avenue: two lanes side by side.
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

pub const CONFIG: &str = "\
[ice_lance]
# A cover-limited lane of ice spikes from the Guardian through the mark; two below half health.
range = 28.0
damage = 12.5
length = 15.0
width = 2.0
weight = 1.0
";

const CALL: Score = &[
    hit(0, "block.glass.place", 0.5, 4.0),
    hit(0, "entity.snow_golem.ambient", 0.55, 4.0),
    roll(4, "block.snow.place", 0.55, 3.0, 5, 3, 0.09),
    hit(14, "item.goat_horn.sound.1", 0.55, 3.5),
];
const FIRE: Score = &[
    hit(0, "block.glass.break", 0.5, 5.0),
    roll(0, "block.snow.break", 0.55, 4.0, 6, 2, 0.07),
    hit(1, "entity.snow_golem.ambient", 0.6, 4.0),
];

pub struct IceLance {
    from: P,
    dir: [f64; 2],
    length: f64,
    half: f64,
    damage: f32,
    max_len: f64,
    range: f64,
    focus: Option<u32>,
    left: i32,
    offsets: Vec<f64>,
    locked: bool,
    voices: Voices,
    tail: i32,
    done: bool,
}

impl IceLance {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let range = aim::value("ice_lance.range", 28.0, 4.0, 64.0);
        let target = cx.aim_at(focus, range)?;
        let from = aim::ground(cx, cx.position()?);
        let dir = shape::flat_dir(from, target);
        let max_len = aim::value("ice_lance.length", 15.0, 4.0, 26.0);
        let length = aim::lane_cover(cx, from, dir, max_len, 2.2).max(3.0);
        let left = aim::windup(rng, 18, 6, 0.2) + PALETTE.lock;
        let mut voices = Voices::default();
        if let Some(eyes) = cx.eyes() {
            voices.play(eyes, CALL);
        }
        Some(Self {
            from,
            dir,
            length,
            half: aim::value("ice_lance.width", 2.0, 0.6, 4.0) * 0.5,
            damage: aim::value("ice_lance.damage", 12.5, 0.0, 1000.0) as f32,
            max_len,
            range,
            focus,
            left,
            offsets: if enraged { vec![-1.9, 1.9] } else { vec![0.0] },
            locked: false,
            voices,
            tail: 6,
            done: false,
        })
    }

    fn lane_starts(&self) -> Vec<P> {
        let side = [-self.dir[1], self.dir[0]];
        self.offsets
            .iter()
            .map(|o| [self.from[0] + side[0] * o, self.from[1], self.from[2] + side[1] * o])
            .collect()
    }
}

impl Attack for IceLance {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        if self.done {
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
                if let Some(me) = cx.position() {
                    self.from = aim::ground(cx, me);
                }
                self.dir = shape::flat_dir(self.from, target);
                self.length = aim::lane_cover(cx, self.from, self.dir, self.max_len, 2.2).max(3.0);
            }
            for start in self.lane_starts() {
                let pts = aim::lane_points(start, self.dir, self.length, self.half);
                PALETTE.draw(cx, &pts, self.left);
            }
            if self.left == PALETTE.lock && !self.locked {
                self.locked = true;
                sound::play(cx.host, cx.level, "block.glass.place", shape::up(self.from, 0.8), 2.8, 1.3, Tier::Danger);
            }
            self.left -= 1;
            if self.left <= 0 {
                self.done = true;
                self.tail = 6;
                let blow = Blow::new(self.damage, Kind::Physical).push(0.8, 0.4);
                for start in self.lane_starts() {
                    strike::lane(cx, start, self.dir, self.length, self.half, 2.6, blow, None);
                    let mut d = 0.8;
                    let mut i = 0;
                    while d < self.length {
                        let at = shape::ahead(start, self.dir, d);
                        if i % 2 == 0 {
                            Spikes::erupt(cx.host, cx.dimension, if i % 4 == 0 { "minecraft:packed_ice" } else { "minecraft:blue_ice" }, &[at], 1.7, 0.5, 2, 14, 8, rng);
                        }
                        look::puff(cx.host, cx.level, &Look::of(Pt::Snowflake).spread(0.3, 0.2, 0.3).count(3), shape::up(at, 0.4), Tier::Ambient);
                        d += 1.1;
                        i += 1;
                    }
                    look::puff(cx.host, cx.level, &Look::dust(aim::LOCKED, 1.6).spread(self.length * 0.4, 0.3, self.half).count(16), shape::up(shape::ahead(start, self.dir, self.length * 0.5), 0.4), Tier::Show);
                    sound::play(cx.host, cx.level, "block.glass.break", shape::up(start, 0.5), 3.2, 0.65, Tier::Danger);
                    sound::play(cx.host, cx.level, "block.snow.break", shape::up(start, 0.5), 3.0, 0.7, Tier::Danger);
                    self.voices.play(shape::up(start, 0.5), FIRE);
                }
            }
        } else {
            self.tail -= 1;
        }
        self.voices.tick(cx.host, cx.level);
        if self.done && self.tail <= 0 {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
