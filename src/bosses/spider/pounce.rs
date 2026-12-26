//! Silk Reel: the Widow snaps a wide lash of silk in front of her.
//!
//! A broad arc (150° wide, 5.4 blocks) is drawn on the ground before her as she reels back,
//! following her mark until it locks (silk-white, then soul-green for the last seven ticks). The
//! whole arc is the danger zone: whoever stands in it is lashed (Physical; a raised shield facing
//! her stops it) and dragged toward her by the silk. Get behind her or out of the arc, or hold
//! your shield up. Below half health she reels twice, the second lash quicker on where the mark
//! has moved to.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave};
use crate::common::cine::tell::Voices;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};

pub const CONFIG: &str = "\
[silk_reel]
# She lashes a wide silk arc in front of her; whoever it catches is hurt (physical; a raised
# shield facing her stops it) and dragged toward her. Below half health she reels twice.
range = 30.0
radius = 5.4
damage = 16.0
# Total angle of the lash, in degrees.
angle = 150.0
pull = 0.65
weight = 1.0
";

const CALL: Score = &[
    hit(0, "entity.spider.step", 0.5, 4.0),
    hit(0, "entity.spider.ambient", 0.55, 3.5),
    roll(4, "entity.spider.step", 0.5, 3.0, 4, 3, 0.1),
    hit(10, "entity.spider.hiss", 0.65, 3.5),
];
const WHIP: Score = &[
    hit(0, "block.cobweb.place", 0.6, 4.5),
    hit(0, "entity.spider.hiss", 0.8, 3.5),
    hit(1, "entity.player.attack.sweep", 0.55, 4.0),
];

const LASH_BLAST: Blast = Blast {
    radius: 3.0,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:poof", 4), ("minecraft:cobweb", 2)],
    sound: "minecraft:block.cobweb.place",
};

/// The outline of the lash arc: a wedge from her, with a closing inner arc.
fn arc_points(apex: P, dir: [f64; 2], reach: f64, half: f64, close: f64) -> Vec<P> {
    let width = half * 2.0;
    let mut pts = shape::wedge(shape::up(apex, 0.12), dir, reach, width, 30);
    if close < 0.999 {
        pts.extend(shape::arc(
            shape::up(apex, 0.12),
            reach * close.clamp(0.08, 1.0),
            dir,
            width,
            12,
        ));
    }
    pts
}

pub struct SilkReel {
    apex: P,
    dir: [f64; 2],
    range: f64,
    reach: f64,
    half: f64,
    damage: f32,
    pull: f64,
    focus: Option<u32>,
    left: i32,
    total: i32,
    lashes_left: u8,
    locked: bool,
    struck: Vec<u32>,
    voices: Voices,
    tail: i32,
}

impl SilkReel {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let range = aim::value("silk_reel.range", 30.0, 4.0, 64.0);
        let target = cx.aim_at(focus, range)?;
        let apex = aim::ground(cx, cx.position()?);
        let dir = shape::flat_dir(apex, target);
        let left = aim::windup(rng, 16, 5, 0.3) + PALETTE.lock;
        let mut voices = Voices::default();
        if let Some(eyes) = cx.eyes() {
            voices.play(eyes, CALL);
        }
        Some(Self {
            apex,
            dir,
            range,
            reach: aim::value("silk_reel.radius", 5.4, 1.5, 10.0),
            half: aim::value("silk_reel.angle", 150.0, 40.0, 200.0).to_radians() * 0.5,
            damage: aim::value("silk_reel.damage", 16.0, 0.0, 1000.0) as f32,
            pull: aim::value("silk_reel.pull", 0.65, 0.0, 3.0),
            focus,
            left,
            total: left,
            lashes_left: if enraged { 2 } else { 1 },
            locked: false,
            struck: Vec::new(),
            voices,
            tail: 5,
        })
    }

    /// The lash itself: everyone in the arc, shielded at her, dragged toward her.
    fn lash(&mut self, cx: &mut Ctx<'_>) {
        let (apex, dir, reach, half) = (self.apex, self.dir, self.reach, self.half);
        let cos_half = half.cos();
        let blow = Blow::new(self.damage, Kind::Physical);
        for (entity, at) in aim::near(cx, apex, reach) {
            let dx = at[0] - apex[0];
            let dz = at[2] - apex[2];
            let d = (dx * dx + dz * dz).sqrt();
            let in_arc = d < 0.7 || (dx * dir[0] + dz * dir[1]) / d.max(0.01) >= cos_half;
            if d > reach || !in_arc {
                continue;
            }
            if !self.struck.contains(&entity.id()) {
                self.struck.push(entity.id());
            }
            if strike::land(cx, entity, apex, blow, None) {
                // The silk hooks in and drags them toward her.
                if let Some(pos) = entity.position(&*cx.host) {
                    let to = shape::flat_dir(pos, apex);
                    entity.push(cx.host, [to[0] * self.pull, 0.15, to[1] * self.pull]);
                }
            }
        }
        let arc = arc_points(apex, dir, reach, half, 1.0);
        look::draw(cx.host, cx.level, &Look::dust(aim::LOCKED, 1.7), &arc, Tier::Show);
        let mid = shape::up(shape::ahead(apex, dir, reach * 0.6), 0.6);
        impact::blast(cx.host, cx.level, Some(cx.entity), mid, &LASH_BLAST, Tier::Show);
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(apex, reach, 8, Look::dust(aim::AIM, 1.4)).trail(Look::of(Pt::Poof)),
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::dust(aim::AIM, 1.6).spread(reach * 0.3, 0.25, reach * 0.3).count(16),
            shape::up(shape::ahead(apex, dir, reach * 0.6), 0.5),
            Tier::Show,
        );
        sound::play(
            cx.host,
            cx.level,
            "block.cobweb.place",
            shape::up(apex, 0.8),
            3.0,
            0.7,
            Tier::Danger,
        );
        self.voices.play(shape::up(apex, 0.8), WHIP);
    }
}

impl Attack for SilkReel {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        if self.left > 0 {
            if let Some(at) = cx.position() {
                self.apex = aim::ground(cx, at);
            }
            if self.left > PALETTE.lock
                && let Some(target) = cx.aim_at(self.focus, self.range)
            {
                self.dir = shape::flat_dir(self.apex, target);
            }
            let close = 1.0 - self.left as f64 / self.total.max(1) as f64;
            let pts = arc_points(self.apex, self.dir, self.reach, self.half, close);
            PALETTE.draw(cx, &pts, self.left);
            if self.left == PALETTE.lock && !self.locked {
                self.locked = true;
                cx.entity.set_rotation(cx.host, shape::yaw_of(self.dir), 0.0);
                sound::play(
                    cx.host,
                    cx.level,
                    "entity.spider.hiss",
                    shape::up(self.apex, 0.8),
                    2.6,
                    1.15,
                    Tier::Danger,
                );
            }
            self.left -= 1;
            if self.left == 0 {
                self.lash(cx);
                if self.lashes_left > 1 {
                    self.lashes_left -= 1;
                    self.struck.clear();
                    if let Some(target) = cx.aim_at(self.focus, self.range) {
                        self.dir = shape::flat_dir(self.apex, target);
                    }
                    self.left = aim::windup(rng, 9, 4, 0.25) + PALETTE.lock;
                    self.total = self.left;
                    self.locked = false;
                } else {
                    self.tail = 5;
                }
            }
        } else {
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
