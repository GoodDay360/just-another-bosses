//! Venom Spray: a cone of venom spat in front of the Stalker.
//!
//! The cone is drawn on the ground as it aims and follows the mark until it locks; then the
//! whole cone is spat at once (Soul, through armour) and every player in it is bitten with
//! venom. Below half health a second, quicker spray follows on the mark's new position.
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
use super::venom;

pub const CONFIG: &str = "\
[venom_spray]
# A cone of venom in front of the Stalker, through armour; bites with venom.
range = 10.0
damage = 10.0
# Total angle of the cone, in degrees.
angle = 58.0
weight = 1.1
";

const SPIT: Score = &[
    hit(0, "entity.cave_spider.ambient", 0.55, 4.0),
    hit(0, "entity.spider.hiss", 0.9, 3.5),
    roll(3, "block.cobweb.place", 0.8, 3.0, 4, 3, 0.08),
    hit(12, "item.goat_horn.sound.3", 0.55, 3.5),
];
const LOOSE: Score = &[
    hit(0, "entity.spider.hiss", 0.5, 5.0),
    roll(0, "block.bubble_column.upwards_inside", 0.7, 3.0, 5, 2, 0.08),
    hit(1, "entity.spider.ambient", 0.55, 4.0),
];

pub struct VenomSpray {
    owner: u32,
    apex: P,
    dir: [f64; 2],
    range: f64,
    half: f64,
    damage: f32,
    focus: Option<u32>,
    left: i32,
    total: i32,
    sweeps_left: u8,
    locked: bool,
    voices: Voices,
    tail: i32,
    tick: i32,
}

impl VenomSpray {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let range = aim::value("venom_spray.range", 10.0, 3.0, 16.0);
        let target = cx.aim_at(focus, range * 1.9)?;
        let apex = aim::ground(cx, cx.position()?);
        let dir = shape::flat_dir(apex, target);
        let left = aim::windup(rng, 19, 6, 0.25) + PALETTE.lock;
        let mut voices = Voices::default();
        if let Some(eyes) = cx.eyes() {
            voices.play(eyes, SPIT);
        }
        Some(Self {
            owner: cx.entity.id(),
            apex,
            dir,
            range,
            half: aim::value("venom_spray.angle", 58.0, 10.0, 140.0).to_radians() * 0.5,
            damage: aim::value("venom_spray.damage", 10.0, 0.0, 1000.0) as f32,
            focus,
            left,
            total: left,
            sweeps_left: if enraged { 2 } else { 1 },
            locked: false,
            voices,
            tail: 5,
            tick: 0,
        })
    }

    fn spray(&mut self, cx: &mut Ctx<'_>) {
        let (apex, dir, range, half) = (self.apex, self.dir, self.range, self.half);
        let blow = Blow::new(self.damage, Kind::Soul).push(0.4, 0.2);
        for (entity, at) in aim::near(cx, apex, range) {
            if aim::in_cone(apex, dir, range, half, at) && strike::land(cx, entity, apex, blow, None) {
                venom::bite(self.owner, entity.id());
            }
        }
        let level = shape::up(apex, 1.0);
        for k in 0..5 {
            let a = -half + 2.0 * half * k as f64 / 4.0;
            let d = shape::turn(dir, a);
            let pts: Vec<P> = (0..8)
                .map(|i| {
                    let r = range * (i as f64 + 0.5) / 8.0;
                    let p = shape::ahead(level, d, r);
                    [p[0], p[1] + r * 0.08, p[2]]
                })
                .collect();
            look::draw(cx.host, cx.level, &Look::dust(aim::LOCKED, 1.6).count(2), &pts, Tier::Show);
            look::draw(cx.host, cx.level, &Look::of(Pt::SporeAir), &pts, Tier::Show);
        }
        look::puff(cx.host, cx.level, &Look::of(Pt::SporeAir).spread(0.5, 0.5, 0.5).speed(0.12).count(16), level, Tier::Show);
        sound::play(cx.host, cx.level, "entity.spider.hiss", level, 3.0, 0.85, Tier::Danger);
        self.voices.play(level, LOOSE);
    }
}

impl Attack for VenomSpray {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        if self.left > 0 {
            if let Some(at) = cx.position() {
                self.apex = aim::ground(cx, at);
            }
            if self.left > PALETTE.lock
                && let Some(target) = cx.aim_at(self.focus, self.range * 2.4)
            {
                self.dir = shape::flat_dir(self.apex, target);
            }
            let close = 1.0 - self.left as f64 / self.total.max(1) as f64;
            let pts = aim::cone_points(self.apex, self.dir, self.range, self.half * 2.0, close);
            PALETTE.draw(cx, &pts, self.left);
            if self.left == PALETTE.lock && !self.locked {
                self.locked = true;
                sound::play(cx.host, cx.level, "entity.spider.hiss", shape::up(self.apex, 1.0), 2.8, 1.1, Tier::Danger);
            }
            self.left -= 1;
            if self.left == 0 {
                self.spray(cx);
                if self.sweeps_left > 1 {
                    self.sweeps_left -= 1;
                    self.left = aim::windup(rng, 8, 3, 0.2) + PALETTE.lock;
                    self.total = self.left;
                    self.locked = false;
                    if let Some(target) = cx.aim_at(self.focus, self.range * 2.4) {
                        self.dir = shape::flat_dir(self.apex, target);
                    }
                } else {
                    self.tail = 5;
                }
            }
        } else if self.tail > 0 {
            self.tail -= 1;
        }
        self.voices.tick(cx.host, cx.level);
        if self.left <= 0 && self.tail <= 0 {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
