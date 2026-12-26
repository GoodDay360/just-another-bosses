//! Pack Circle: the Grey Alpha's signature. She sits back and the pack circles her prey.
//!
//! Three wolf-shadows ride a ring around the mark, closing nothing but the distance in the
//! prey's head. When they strike, each shadow lunges **only if its prey's back is turned to
//! it** and there is no wall between them: keep every shadow in front of you, or put your
//! back to a wall, and they cannot reach. A shadow that is watched (or walled off) simply
//! fades. Each lunging shadow marks a short lane to the prey for the last ticks before it
//! springs; step off the lane or face it to block. Below half health the ring spins and
//! lunges twice.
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
[pack_circle]
# Wolf-shadows circle the mark; a shadow lunges only when your back is to it and no wall
# stands between you. Below half health the ring lunges twice.
range = 34.0
radius = 6.5
damage = 12.0
width = 1.5
# Seconds the pack circles before the first lunge.
circle_seconds = 1.8
weight = 1.3
";

const CALL: Score = &[
    hit(0, "entity.wolf.growl", 0.55, 4.0),
    roll(2, "entity.wolf.step", 0.6, 3.0, 6, 4, 0.05),
    hit(10, "entity.wolf.howl", 0.75, 3.5),
    roll(14, "entity.wolf.pant", 0.8, 3.0, 3, 5, 0.06),
];
const LUNGE: Score = &[
    hit(0, "entity.wolf.growl", 0.5, 5.0),
    hit(0, "entity.wolf.attack", 0.6, 4.0),
    hit(1, "item.mace.smash_ground", 0.65, 3.5),
];
const DENY: Score = &[
    hit(0, "entity.wolf.whine", 0.9, 3.0),
    hit(1, "block.snow.break", 0.8, 2.5),
];

const BITE_BLAST: Blast = Blast {
    radius: 2.4,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:poof", 4), ("minecraft:crit", 3)],
    sound: "minecraft:entity.wolf.attack",
};

/// How many shadows ride the ring.
const SHADOWS: usize = 3;
/// Ticks a lunge lane is telegraphed.
const LUNGE_TELL: i32 = 10;

struct Shadow {
    /// Where this shadow was when the ring broke.
    from: P,
    /// Whether it will spring (false: watched or walled off).
    lunges: bool,
    /// The lunge lane.
    dir: [f64; 2],
    length: f64,
    struck: bool,
}

enum Phase {
    Circle,
    Tell,
    Tail,
}

pub struct PackCircle {
    center: P,
    radius: f64,
    half: f64,
    damage: f32,
    range: f64,
    focus: Option<u32>,
    angle: f64,
    speed: f64,
    left: i32,
    total: i32,
    passes: u8,
    phase: Phase,
    shadows: Vec<Shadow>,
    voices: Voices,
    tail: i32,
    tick: i32,
}

impl PackCircle {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let range = aim::value("pack_circle.range", 34.0, 4.0, 64.0);
        let target = cx.pick_target(rng, range, focus)?;
        let center = aim::ground(cx, target.position(&*cx.host)?);
        let left = (aim::value("pack_circle.circle_seconds", 1.8, 0.5, 6.0) * 20.0).round() as i32;
        let mut voices = Voices::default();
        if let Some(eyes) = cx.eyes() {
            voices.play(eyes, CALL);
        }
        Some(Self {
            center,
            radius: aim::value("pack_circle.radius", 6.5, 2.5, 10.0),
            half: aim::value("pack_circle.width", 1.5, 0.4, 3.0) * 0.5,
            damage: aim::value("pack_circle.damage", 12.0, 0.0, 1000.0) as f32,
            range,
            focus: Some(target.id()),
            angle: rng.unit() * std::f64::consts::TAU,
            speed: if enraged { 0.085 } else { 0.06 },
            left: left.max(12),
            total: left.max(12),
            passes: if enraged { 2 } else { 1 },
            phase: Phase::Circle,
            shadows: Vec::new(),
            voices,
            tail: 6,
            tick: 0,
        })
    }

    fn shadow_pos(&self, k: usize) -> P {
        let a = self.angle + k as f64 / SHADOWS as f64 * std::f64::consts::TAU;
        [self.center[0] + self.radius * a.cos(), self.center[1], self.center[2] + self.radius * a.sin()]
    }

    fn break_ring(&mut self, cx: &mut Ctx<'_>) {
        let mut shadows = Vec::new();
        let prey = self.focus.and_then(|id| cx.host.entity(id));
        let Some(prey) = prey else {
            self.shadows.clear();
            self.phase = Phase::Tail;
            return;
        };
        let Some(prey_at) = prey.position(&*cx.host) else {
            self.shadows.clear();
            self.phase = Phase::Tail;
            return;
        };
        if !cx.hits(prey) {
            self.shadows.clear();
            self.phase = Phase::Tail;
            self.tail = 4;
            return;
        }
        for k in 0..SHADOWS {
            let from = self.shadow_pos(k);
            let dir = shape::flat_dir(from, prey_at);
            let clear = aim::path_clear(cx, from, prey_at);
            let watched = aim::watching(cx, prey, from);
            let lunges = clear && !watched;
            shadows.push(Shadow {
                from,
                lunges,
                dir,
                length: shape::flat_distance(from, prey_at) + self.half,
                struck: false,
            });
            if !lunges {
                let at = shape::up(from, 0.6);
                look::puff(cx.host, cx.level, &Look::of(Pt::Poof).spread(0.3, 0.3, 0.3).count(8), at, Tier::Show);
                sound::play(cx.host, cx.level, if clear { "entity.wolf.whine" } else { "block.snow.break" }, at, 1.8, if clear { 1.0 } else { 0.7 }, Tier::Show);
            }
        }
        if !shadows.iter().any(|s| s.lunges) {
            self.voices.play(self.center, DENY);
        }
        self.shadows = shadows;
        self.left = LUNGE_TELL;
        self.phase = Phase::Tell;
    }
}

impl Attack for PackCircle {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        match self.phase {
            Phase::Circle => {
                // The prey stays the centre; the ring turns around it.
                if let Some(at) = cx.aim_at(self.focus, self.range) {
                    self.center = aim::ground(cx, at);
                }
                self.angle += self.speed;
                let center = self.center;
                let ring = shape::ring(shape::up(center, 0.12), self.radius, 36, self.angle);
                look::draw(cx.host, cx.level, &Look::dust(aim::AIM, 1.0), &ring, Tier::Danger);
                let k = 1.0 - self.left as f64 / self.total.max(1) as f64;
                let closing = shape::ring(shape::up(center, 0.12), self.radius * (1.0 - 0.25 * k), 24, -self.angle);
                look::draw(cx.host, cx.level, &Look::dust(aim::AIM, 0.8), &closing, Tier::Ambient);
                for s in 0..SHADOWS {
                    let from = self.shadow_pos(s);
                    let pts = shape::ring(shape::up(from, 0.15), 0.85, 10, -self.angle * 2.0);
                    look::draw(cx.host, cx.level, &Look::dust(aim::LOCKED, 1.4), &pts, Tier::Danger);
                    if self.tick % 2 == 0 {
                        look::puff(cx.host, cx.level, &Look::of(Pt::LargeSmoke).spread(0.25, 0.25, 0.25).count(2), shape::up(from, 0.6), Tier::Ambient);
                    }
                }
                self.left -= 1;
                if self.left <= 0 || self.focus.and_then(|id| cx.host.entity(id)).is_none() {
                    self.break_ring(cx);
                }
            }
            Phase::Tell => {
                // The lanes of every shadow that is springing, locked for the last ticks.
                for s in 0..self.shadows.len() {
                    let (from, lunges, dir, length) = {
                        let sh = &self.shadows[s];
                        (sh.from, sh.lunges, sh.dir, sh.length)
                    };
                    if lunges {
                        let pts = aim::lane_points(from, dir, length, self.half);
                        PALETTE.draw(cx, &pts, self.left);
                    } else {
                        let pts = shape::ring(shape::up(from, 0.15), 0.85, 10, 0.0);
                        look::draw(cx.host, cx.level, &Look::dust(aim::AIM, 1.0), &pts, Tier::Ambient);
                    }
                }
                if self.left == PALETTE.lock {
                    sound::play(cx.host, cx.level, "entity.wolf.howl", self.center, 2.8, 1.05, Tier::Danger);
                }
                self.left -= 1;
                if self.left <= 0 {
                    let blow = Blow::new(self.damage, Kind::Physical).push(0.6, 0.25);

                    for s in 0..self.shadows.len() {
                        if !self.shadows[s].lunges || self.shadows[s].struck {
                            continue;
                        }
                        let (from, dir, length) = (self.shadows[s].from, self.shadows[s].dir, self.shadows[s].length);
                        let from_ground = aim::ground(cx, from);
                        let start = shape::up(from_ground, 0.0);
                        strike::lane(cx, start, dir, length, self.half, 2.6, blow, None);
                        let tip = shape::ahead(shape::up(from_ground, 0.6), dir, length);
                        look::puff(cx.host, cx.level, &Look::of(Pt::LargeSmoke).spread(0.3, 0.3, 0.3).count(8), shape::up(from_ground, 0.6), Tier::Show);
                        look::puff(cx.host, cx.level, &Look::dust(aim::LOCKED, 1.5).spread(0.3, 0.2, 0.3).count(10), tip, Tier::Show);
                        impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(from_ground, 0.4), &BITE_BLAST, Tier::Show);
                        let end_at = shape::ahead(from_ground, dir, length);
                        stage::play(
                            cx.host,
                            cx.dimension,
                            Shockwave::new([end_at[0], from_ground[1], end_at[2]], 2.6, 6, Look::of(Pt::Poof)),
                        );
                        self.voices.play(shape::up(from_ground, 0.5), LUNGE);
                        self.shadows[s].struck = true;
                    }
                    let _ = rng;
                    if self.passes > 1 {
                        self.passes -= 1;
                        self.phase = Phase::Circle;
                        self.left = 24;
                        self.total = 24;
                        self.shadows.clear();
                    } else {
                        self.phase = Phase::Tail;
                        self.tail = 6;
                    }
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
