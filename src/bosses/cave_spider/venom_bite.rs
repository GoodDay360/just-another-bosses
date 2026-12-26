//! Venom Bite: a quick arc of fangs in front of the Stalker.
//!
//! Physical (a raised shield facing her stops it) and quick: a short windup with a chance to
//! be held, an arc drawn on the ground in front of her. Anyone bitten takes the blow and a
//! charge of venom. Below half health she snaps twice, the second bite quicker on where the
//! mark has moved to.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::Look;
use crate::common::cine::stage;
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::tell::Voices;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};
use super::venom;

pub const CONFIG: &str = "\
[venom_bite]
# A quick arc of fangs in front of the Stalker; bites with venom. Below half health: two bites.
range = 5.75
damage = 15.0
# Total angle of the bite, in degrees.
angle = 120.0
weight = 1.0
";

const CALL: Score = &[
    hit(0, "entity.cave_spider.ambient", 0.65, 3.5),
    hit(0, "entity.spider.hiss", 1.0, 3.0),
    roll(3, "entity.spider.step", 0.55, 3.0, 3, 2, 0.1),
    hit(8, "entity.player.attack.strong", 1.3, 2.5),
];
const SNAP: Score = &[
    hit(0, "entity.player.attack.strong", 0.55, 4.0),
    hit(0, "entity.cave_spider.ambient", 0.5, 4.0),
    hit(1, "entity.spider.hiss", 0.85, 3.5),
];

/// Ticks the fang arc is swept for.
const SWEEP: i32 = 4;

pub struct VenomBite {
    owner: u32,
    apex: P,
    dir: [f64; 2],
    range: f64,
    half: f64,
    damage: f32,
    focus: Option<u32>,
    left: i32,
    total: i32,
    bites_left: u8,
    enraged: bool,
    locked: bool,
    sweep: i32,
    struck: Vec<u32>,
    voices: Voices,
    tail: i32,
    tick: i32,
}

impl VenomBite {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let range = aim::value("venom_bite.range", 5.75, 2.0, 9.0);
        let target = cx.aim_at(focus, range * 3.0)?;
        let apex = aim::ground(cx, cx.position()?);
        let dir = shape::flat_dir(apex, target);
        let left = aim::windup(rng, 11, 5, 0.3) + PALETTE.lock;
        let mut voices = Voices::default();
        if let Some(eyes) = cx.eyes() {
            voices.play(eyes, CALL);
        }
        Some(Self {
            owner: cx.entity.id(),
            apex,
            dir,
            range,
            half: aim::value("venom_bite.angle", 120.0, 30.0, 180.0).to_radians() * 0.5,
            damage: aim::value("venom_bite.damage", 15.0, 0.0, 1000.0) as f32,
            focus,
            left,
            total: left,
            bites_left: if enraged { 2 } else { 1 },
            enraged,
            locked: false,
            sweep: 0,
            struck: Vec::new(),
            voices,
            tail: 5,
            tick: 0,
        })
    }
}

impl Attack for VenomBite {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        if self.sweep > 0 {
            // The fang arc is sweeping through its few ticks: catch each target once.
            let (apex, dir, range, half) = (self.apex, self.dir, self.range, self.half);
            let blow = Blow::new(self.damage, Kind::Physical).push(0.5, 0.2);
            for (entity, at) in aim::near(cx, apex, range) {
                if self.struck.contains(&entity.id()) {
                    continue;
                }
                if aim::in_cone(apex, dir, range, half, at) {
                    self.struck.push(entity.id());
                    if strike::land(cx, entity, apex, blow, None) {
                        venom::bite(self.owner, entity.id());
                    }
                }
            }
            let k = 1.0 - self.sweep as f64 / SWEEP as f64;
            let from = shape::turn(dir, -half);
            let sweep = half * 2.0 * k;
            stage::play(
                cx.host,
                cx.dimension,
                stage::Slash {
                    center: shape::up(apex, 0.9),
                    radius: range,
                    from,
                    sweep: sweep.max(0.15),
                    ticks: 3,
                    look: Look::dust(aim::LOCKED, 1.5).count(2),
                    depth: 3,
                    t: 0,
                },
            );
            self.sweep -= 1;
            if self.sweep == 0 {
                if self.bites_left > 1 {
                    self.bites_left -= 1;
                    self.struck.clear();
                    self.left = aim::windup(rng, 8, 3, 0.25) + PALETTE.lock;
                    self.total = self.left;
                    self.locked = false;
                    self.voices.play(self.apex, SNAP);
                } else {
                    self.tail = if self.enraged { 6 } else { 2 };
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
            let pts = aim::cone_points(self.apex, self.dir, self.range, self.half * 2.0, close);
            PALETTE.draw(cx, &pts, self.left);
            if self.left == PALETTE.lock && !self.locked {
                self.locked = true;
                sound::play(cx.host, cx.level, "entity.spider.hiss", shape::up(self.apex, 0.8), 2.6, 1.25, Tier::Danger);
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
