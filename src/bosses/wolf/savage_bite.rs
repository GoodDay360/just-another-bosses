//! Savage Bite: the Alpha snaps her jaws in a quick arc in front of her.
//!
//! Two bites in a row (three below half health), each its own short windup aimed at the mark
//! and swept as a fang arc; Physical, and a shield turned to her stops each one.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::Look;
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage;
use crate::common::cine::tell::Voices;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};

pub const CONFIG: &str = "\
[savage_bite]
# A quick fang arc in front of the Alpha; two bites in a row, three below half health.
range = 5.25
damage = 14.0
# Total angle of a bite, in degrees.
angle = 115.0
weight = 1.0
";

const CALL: Score = &[
    hit(0, "entity.wolf.growl", 0.6, 3.5),
    hit(0, "entity.wolf.attack", 0.8, 3.0),
    roll(3, "entity.wolf.pant", 0.9, 2.5, 3, 2, 0.1),
    hit(8, "entity.wolf.growl", 0.5, 3.5),
];
const SNAP: Score = &[
    hit(0, "entity.wolf.attack", 0.55, 4.0),
    hit(1, "entity.wolf.growl", 1.1, 3.5),
];

const SWEEP: i32 = 3;

pub struct SavageBite {
    apex: P,
    dir: [f64; 2],
    range: f64,
    half: f64,
    damage: f32,
    focus: Option<u32>,
    left: i32,
    total: i32,
    bites_left: u8,
    locked: bool,
    sweep: i32,
    struck: Vec<u32>,
    voices: Voices,
    tail: i32,
}

impl SavageBite {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let range = aim::value("savage_bite.range", 5.25, 2.0, 9.0);
        let target = cx.aim_at(focus, range * 3.0)?;
        let apex = aim::ground(cx, cx.position()?);
        let dir = shape::flat_dir(apex, target);
        let left = aim::windup(rng, 10, 5, 0.3) + PALETTE.lock;
        let mut voices = Voices::default();
        if let Some(eyes) = cx.eyes() {
            voices.play(eyes, CALL);
        }
        Some(Self {
            apex,
            dir,
            range,
            half: aim::value("savage_bite.angle", 115.0, 30.0, 180.0).to_radians() * 0.5,
            damage: aim::value("savage_bite.damage", 14.0, 0.0, 1000.0) as f32,
            focus,
            left,
            total: left,
            bites_left: if enraged { 3 } else { 2 },
            locked: false,
            sweep: 0,
            struck: Vec::new(),
            voices,
            tail: 4,
        })
    }
}

impl Attack for SavageBite {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        if self.sweep > 0 {
            let (apex, dir, range, half) = (self.apex, self.dir, self.range, self.half);
            let blow = Blow::new(self.damage, Kind::Physical).push(0.45, 0.2);
            for (entity, at) in aim::near(cx, apex, range) {
                if self.struck.contains(&entity.id()) {
                    continue;
                }
                let dx = at[0] - apex[0];
                let dz = at[2] - apex[2];
                let d = (dx * dx + dz * dz).sqrt();
                let in_arc = d < 0.7 || ((dx * dir[0] + dz * dir[1]) / d.max(0.01)) >= half.cos();
                if d <= range && in_arc && at[1] >= apex[1] - 1.0 && at[1] <= apex[1] + 3.0 {
                    self.struck.push(entity.id());
                    strike::land(cx, entity, apex, blow, None);
                }
            }
            let k = 1.0 - self.sweep as f64 / SWEEP as f64;
            let from = shape::turn(dir, -half);
            stage::play(
                cx.host,
                cx.dimension,
                stage::Slash {
                    center: shape::up(apex, 0.9),
                    radius: range,
                    from,
                    sweep: (half * 2.0 * k).max(0.2),
                    ticks: 3,
                    look: Look::dust(aim::LOCKED, 1.5).count(2),
                    depth: 2,
                    t: 0,
                },
            );
            self.sweep -= 1;
            if self.sweep == 0 {
                if self.bites_left > 1 {
                    self.bites_left -= 1;
                    self.struck.clear();
                    self.left = aim::windup(rng, 7, 3, 0.25) + PALETTE.lock;
                    self.total = self.left;
                    self.locked = false;
                    self.voices.play(shape::up(self.apex, 0.8), SNAP);
                    if let Some(target) = cx.aim_at(self.focus, self.range * 3.0) {
                        self.dir = shape::flat_dir(self.apex, target);
                    }
                } else {
                    self.tail = 4;
                }
            }
            self.voices.tick(cx.host, cx.level);
            return Progress::Running;
        }
        if self.left > 0 {
            if let Some(at) = cx.position() {
                self.apex = aim::ground(cx, at);
            }
            if self.left > PALETTE.lock
                && let Some(target) = cx.aim_at(self.focus, self.range * 3.0)
            {
                self.dir = shape::flat_dir(self.apex, target);
            }
            let close = 1.0 - self.left as f64 / self.total.max(1) as f64;
            let mut pts = shape::wedge(shape::up(self.apex, 0.12), self.dir, self.range, self.half * 2.0, 26);
            pts.extend(shape::arc(shape::up(self.apex, 0.12), self.range * close.clamp(0.1, 1.0), self.dir, self.half * 2.0, 10));
            PALETTE.draw(cx, &pts, self.left);
            if self.left == PALETTE.lock && !self.locked {
                self.locked = true;
                sound::play(cx.host, cx.level, "entity.wolf.growl", shape::up(self.apex, 0.8), 2.6, 1.2, Tier::Danger);
            }
            self.left -= 1;
            if self.left == 0 {
                self.sweep = SWEEP;
                self.voices.play(shape::up(self.apex, 0.8), SNAP);
            }
        } else {
            self.tail -= 1;
        }
        self.voices.tick(cx.host, cx.level);
        if self.left <= 0 && self.sweep <= 0 && self.tail <= 0 {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
