//! Skitter: the Nest lines up a short, low rush down a lane, mandibles first — and it is only
//! a skitter, not a stampede. Any hit that lands on it while it winds up breaks the rush and
//! leaves it dazed and open.
//!
//! The lane follows the mark while aimed and is cut short by solid cover, locks in the last
//! ticks, then it skitters from one end to the other (Physical; a shield facing it stops it).
//! Below half health it skitters straight back in on a second, shorter dash.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::tell::Voices;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};

pub const CONFIG: &str = "\
[skitter]
# A short lane dash. Any hit on the Nest while it winds up breaks the rush and dazes it.
range = 26.0
length = 7.0
damage = 11.0
width = 1.3
wind_up_ticks = 13
wind_up_jitter = 4
# Ticks it lies dazed and open when a hit interrupts the wind-up.
daze_ticks = 30
";

const CALL: Score = &[
    hit(0, "entity.silverfish.ambient", 0.55, 4.0),
    roll(0, "entity.silverfish.step", 0.65, 3.0, 5, 2, 0.1),
    hit(6, "block.stone.hit", 0.75, 3.0),
    hit(12, "item.goat_horn.sound.0", 0.55, 3.5),
];
const RUSH: Score = &[
    hit(0, "entity.silverfish.ambient", 0.5, 5.0),
    roll(0, "entity.silverfish.step", 0.6, 4.0, 6, 1, 0.1),
    hit(1, "entity.player.attack.sweep", 0.65, 4.0),
];
const BROKEN: Score = &[
    hit(0, "entity.silverfish.hurt", 0.55, 4.0),
    hit(0, "block.stone.break", 0.6, 3.5),
    roll(2, "block.gravel.break", 0.55, 3.0, 4, 3, 0.05),
    hit(4, "item.goat_horn.sound.4", 0.5, 4.0),
];

const SPEED: f64 = 2.4;

enum Phase {
    Aim,
    Rush,
    Dazed { left: i32 },
    Tail,
}

pub struct Skitter {
    from: P,
    dir: [f64; 2],
    length: f64,
    half: f64,
    damage: f32,
    range: f64,
    max_len: f64,
    focus: Option<u32>,
    left: i32,
    total: i32,
    phase: Phase,
    dashes_left: u8,
    head: f64,
    struck: Vec<u32>,
    locked: bool,
    start_health: f32,
    daze_ticks: i32,
    voices: Voices,
    tail: i32,
}

impl Skitter {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let range = aim::value("skitter.range", 26.0, 4.0, 64.0);
        let target = cx.aim_at(focus, range)?;
        let from = aim::ground(cx, cx.position()?);
        let dir = shape::flat_dir(from, target);
        let max_len = aim::value("skitter.length", 7.0, 3.0, 18.0);
        let length = aim::lane_cover(cx, from, dir, max_len, 2.0).max(3.0);
        let left = aim::windup(rng, 13, 4, 0.25) + PALETTE.lock;
        let mut voices = Voices::default();
        if let Some(eyes) = cx.eyes() {
            voices.play(eyes, CALL);
        }
        Some(Self {
            from,
            dir,
            length,
            half: aim::value("skitter.width", 1.3, 0.4, 3.0) * 0.5,
            damage: aim::value("skitter.damage", 11.0, 0.0, 1000.0) as f32,
            range,
            max_len,
            focus,
            left,
            total: left,
            phase: Phase::Aim,
            dashes_left: if enraged { 2 } else { 1 },
            head: 0.0,
            struck: Vec::new(),
            locked: false,
            start_health: cx.living.health(&*cx.host).unwrap_or(0.0),
            daze_ticks: aim::value("skitter.daze_ticks", 30.0, 10.0, 80.0) as i32,
            voices,
            tail: 5,
        })
    }
}

impl Attack for Skitter {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        match self.phase {
            Phase::Aim => {
                // A hit during the wind-up breaks the rush: it lies dazed and open.
                let now = cx.living.health(&*cx.host).unwrap_or(self.start_health);
                if now < self.start_health - 1e-3 {
                    let left = self.daze_ticks.max(10);
                    if let Some(at) = cx.position() {
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::Crit).spread(0.4, 0.4, 0.4).count(8),
                            shape::up(at, 0.6),
                            Tier::Show,
                        );
                        self.voices.play(shape::up(at, 0.5), BROKEN);
                    }
                    self.phase = Phase::Dazed { left };
                    self.voices.tick(cx.host, cx.level);
                    return Progress::Running;
                }
                if self.left > PALETTE.lock
                    && let Some(target) = cx.aim_at(self.focus, self.range)
                {
                    if let Some(at) = cx.position() {
                        self.from = aim::ground(cx, at);
                        self.dir = shape::flat_dir(self.from, target);
                        self.length = aim::lane_cover(cx, self.from, self.dir, self.max_len, 2.0).max(3.0);
                    }
                }
                let pts = aim::lane_points(self.from, self.dir, self.length, self.half);
                PALETTE.draw(cx, &pts, self.left);
                if self.left == PALETTE.lock && !self.locked {
                    self.locked = true;
                    sound::play(cx.host, cx.level, "entity.silverfish.ambient", shape::up(self.from, 0.5), 2.6, 1.2, Tier::Danger);
                }
                self.left -= 1;
                if self.left == 0 {
                    self.phase = Phase::Rush;
                    self.head = 0.0;
                    self.voices.play(shape::up(self.from, 0.4), RUSH);
                }
            }
            Phase::Rush => {
                let prev = self.head;
                self.head = (self.head + SPEED).min(self.length);
                let seg_from = shape::ahead(self.from, self.dir, prev);
                let seg_to = shape::ahead(self.from, self.dir, self.head);
                let mid = shape::lerp(seg_from, seg_to, 0.5);
                let blow = Blow::new(self.damage, Kind::Physical).push(0.6, 0.2);
                for (entity, at) in aim::near(cx, mid, (self.head - prev) * 0.5 + self.half + 1.2) {
                    if self.struck.contains(&entity.id()) {
                        continue;
                    }
                    let dx = at[0] - self.from[0];
                    let dz = at[2] - self.from[2];
                    let along = dx * self.dir[0] + dz * self.dir[1];
                    let across = (dz * self.dir[0] - dx * self.dir[1]).abs();
                    if across <= self.half
                        && along >= prev - 0.15
                        && along <= self.head + 0.15
                        && at[1] >= self.from[1] - 1.0
                        && at[1] <= self.from[1] + 3.0
                    {
                        self.struck.push(entity.id());
                        strike::land(cx, entity, self.from, blow, None);
                    }
                }
                let pos = shape::ahead(self.from, self.dir, self.head);
                cx.entity.teleport_to(cx.host, pos, None);
                if self.head % 1.2 < SPEED {
                    look::puff(cx.host, cx.level, &Look::dust(aim::LOCKED, 1.4).spread(0.25, 0.15, 0.25).count(4), shape::up(pos, 0.4), Tier::Show);
                    look::puff(cx.host, cx.level, &Look::of(Pt::Poof).spread(0.2, 0.1, 0.2).count(2), shape::up(pos, 0.1), Tier::Ambient);
                }
                if self.head >= self.length {
                    if self.dashes_left > 1 {
                        self.dashes_left -= 1;
                        let _ = rng;
                        self.struck.clear();
                        self.from = aim::ground(cx, pos);
                        let dir = cx
                            .aim_at(self.focus, self.range)
                            .map(|t| shape::flat_dir(self.from, t))
                            .unwrap_or([-self.dir[0], -self.dir[1]]);
                        self.dir = dir;
                        self.max_len = (self.max_len * 0.7).max(3.0);
                        self.length = aim::lane_cover(cx, self.from, self.dir, self.max_len, 2.0).max(3.0);
                        self.left = aim::windup(rng, 8, 4, 0.25) + PALETTE.lock;
                        self.total = self.left;
                        self.locked = false;
                        self.start_health = cx.living.health(&*cx.host).unwrap_or(0.0);
                        self.phase = Phase::Aim;
                    } else {
                        self.phase = Phase::Tail;
                        self.tail = 5;
                    }
                }
            }
            Phase::Dazed { left } => {
                if let Some(at) = cx.position() {
                    if left % 4 == 0 {
                        let ring = shape::ring(shape::up(at, 0.25), 0.9, 10, left as f64 * 0.3);
                        look::draw(cx.host, cx.level, &Look::of(Pt::Crit), &ring, Tier::Ambient);
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::LargeSmoke).spread(0.3, 0.25, 0.3).speed(0.02).count(2),
                            shape::up(at, 0.5),
                            Tier::Ambient,
                        );
                    }
                }
                if left <= 1 {
                    self.phase = Phase::Tail;
                    self.tail = 5;
                } else {
                    self.phase = Phase::Dazed { left: left - 1 };
                }
            }
            Phase::Tail => {
                self.tail -= 1;
                if self.tail <= 0 {
                    return Progress::Done;
                }
            }
        }
        self.voices.tick(cx.host, cx.level);
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
