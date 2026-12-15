//! The Pale Creaking's moves.
//!
//! - **Stillbreak**: it goes rigid, twitching, a lane drawn from it to its target; then it is
//!   suddenly at the far end, pale silhouettes left standing where it passed (physical). Twice
//!   in its second wind.
//! - **Rootsquares**: squares of ground under the fight, each crossed corner to corner; roots
//!   burst out of each (physical, thrown up). More squares in its second wind.
//! - **Heartbeat**: its chest flares; a ring of force rolls out from it, ankle high: jump it
//!   (soul). Three beats.
//! - **Pale Grove** (second wind only): it roots itself and the grove answers, trunks tearing up
//!   out of marked squares all around, many on the fighters.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Debris, Keyframed, Shockwave, Spikes};
use crate::common::cine::tell::{self, Voices};
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::kit::{BARK, HEART, LOG, PALETTE, SPLINTER};

pub const CONFIG: &str = "\
[stillbreak]
# It goes still, then is suddenly at the end of a marked lane (twice in its second wind).
range = 18.0
damage = 11.0

[rootsquares]
# Roots burst from marked squares under the fight.
range = 28.0
damage = 8.0
squares = 3
squares_enraged = 5

[heartbeat]
# Rings of force roll out from it, ankle high: jump them.
damage = 6.0
beats = 3

[pale_grove]
# Second wind only: trunks tear up out of marked squares all around.
damage = 9.0
trunks = 10
";

fn value(key: &str, default: f64, lo: f64, hi: f64) -> f64 {
    config::current(super::NAME).ranged(key, default, lo, hi)
}

fn ground(cx: &Ctx<'_>, at: P) -> P {
    cx.ground_below(shape::up(at, 1.0), 3.0, 8.0).unwrap_or(at)
}

/// A square of `half` blocks each way around `at`, along `dir`, crossed corner to corner.
fn square_points(at: P, dir: [f64; 2], half: f64) -> Vec<P> {
    let from = shape::ahead(at, dir, -half);
    let mut pts = shape::strip(shape::up(from, 0.12), dir, half * 2.0, half, (half * 4.0) as usize + 3, (half * 4.0) as usize + 3);
    let side = shape::turn(dir, std::f64::consts::FRAC_PI_2);
    let c = |a: f64, b: f64| shape::up(shape::ahead(shape::ahead(at, dir, a * half), side, b * half), 0.12);
    pts.extend(shape::line(c(-1.0, -1.0), c(1.0, 1.0), (half * 3.0) as usize + 3));
    pts.extend(shape::line(c(-1.0, 1.0), c(1.0, -1.0), (half * 3.0) as usize + 3));
    pts
}

// --- Stillbreak -----------------------------------------------------------------------------

const LUNGE_LENGTH: f64 = 15.0;
const LUNGE_HALF: f64 = 1.1;
const DASH: i32 = 4;

const STILL: Score = &[hit(0, "entity.creaking.freeze", 0.5, 4.0), roll(2, "entity.creaking.twitch", 0.5, 3.0, 6, 4, 0.06)];
const BREAK: Score = &[
    hit(0, "entity.creaking.unfreeze", 0.5, 5.0),
    hit(0, "entity.creaking.attack", 0.5, 4.0),
    hit(2, "block.wood.break", 0.5, 4.0),
    hit(3, "entity.player.attack.knockback", 0.5, 3.0),
];

pub struct Stillbreak {
    focus: Option<u32>,
    from: P,
    dir: [f64; 2],
    left: i32,
    dash: i32,
    lunges: i32,
    damage: f32,
    voices: Voices,
}

impl Stillbreak {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        cx.aim_at(focus, value("stillbreak.range", 18.0, 4.0, 48.0) * 1.5)?;
        let mut voices = Voices::default();
        voices.play(cx.position()?, STILL);
        Some(Self { focus, from: cx.position()?, dir: [0.0, 1.0], left: tell::windup(rng, 18, 10, 0.3) + PALETTE.lock, dash: -1, lunges: if enraged { 2 } else { 1 }, damage: value("stillbreak.damage", 11.0, 0.0, 1000.0) as f32, voices })
    }
}

impl Attack for Stillbreak {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        if self.left > 0 {
            if self.left > PALETTE.lock
                && let (Some(me), Some(target)) = (cx.position(), cx.aim_at(self.focus, 48.0))
            {
                self.from = ground(cx, me);
                self.dir = shape::flat_dir(me, target);
                cx.entity.set_rotation(cx.host, shape::yaw_of(self.dir), 0.0);
            }
            let pts = shape::strip(shape::up(self.from, 0.12), self.dir, LUNGE_LENGTH, LUNGE_HALF, 16, 4);
            PALETTE.draw(cx, &pts, self.left);
            if self.left % 5 == 0 {
                // Its stillness: eyes blazing, splinters cracking off.
                look::puff(cx.host, cx.level, &Look::dust(HEART, 1.4).spread(0.2, 0.1, 0.2).count(4), shape::up(self.from, 2.6), Tier::Show);
                look::puff(cx.host, cx.level, &Look::block(LOG).spread(0.4, 0.8, 0.4).speed(0.1).count(4), shape::up(self.from, 1.5), Tier::Ambient);
            }
            self.left -= 1;
            if self.left == 0 {
                self.dash = 0;
                self.voices.play(self.from, BREAK);
                let blow = Blow::new(self.damage, Kind::Physical).push(1.3, 0.45);
                strike::lane(cx, self.from, self.dir, LUNGE_LENGTH, LUNGE_HALF, 3.5, blow, None);
            }
        } else if self.dash >= 0 {
            let k = shape::ease_out((self.dash + 1) as f64 / DASH as f64);
            let at = shape::ahead(self.from, self.dir, (LUNGE_LENGTH - 1.0) * k);
            let spot = ground(cx, at);
            cx.entity.teleport_to(cx.host, spot, Some([shape::yaw_of(self.dir), 0.0]));
            // A pale silhouette left standing where it passed, crumbling.
            if let Some(p) = Prop::spawn(cx.host, cx.dimension, Body::Block("minecraft:pale_oak_wood"), at, [shape::yaw_of(self.dir), 0.0], Pose::block([0.8, 2.6, 0.5]), Style::glowing(BARK as i32)) {
                stage::play(cx.host, cx.dimension, Keyframed::new(p, vec![(10, Pose::block([0.8, 2.6, 0.5])), (12, Pose::block([0.01, 2.6, 0.01]))], 0));
            }
            look::puff(cx.host, cx.level, &Look::of(Pt::PaleLeaves).spread(0.6, 1.0, 0.6).speed(0.1).count(10), shape::up(at, 1.2), Tier::Show);
            look::puff(cx.host, cx.level, &Look::block(LOG).spread(0.4, 0.2, 0.4).speed(0.2).count(8), at, Tier::Show);
            self.dash += 1;
            if self.dash >= DASH {
                let end = shape::ahead(self.from, self.dir, LUNGE_LENGTH - 1.0);
                impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(end, 0.8), &SPLINTER, Tier::Show);
                stage::play(cx.host, cx.dimension, Shockwave::new(end, 4.0, 6, Look::of(Pt::PaleLeaves).count(2)));
                self.dash = -1;
                self.lunges -= 1;
                if self.lunges > 0 {
                    self.left = tell::windup(rng, 10, 6, 0.3) + PALETTE.lock;
                    self.voices.play(end, STILL);
                } else {
                    self.left = -12;
                }
            }
        } else {
            self.left += 1;
            if self.left >= 0 {
                return Progress::Done;
            }
        }
        self.voices.tick(cx.host, cx.level);
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}

// --- Rootsquares ----------------------------------------------------------------------------

const SQUARE_HALF: f64 = 1.6;

const ROOT_CALL: Score = &[hit(0, "entity.creaking.ambient", 0.5, 4.0), roll(0, "block.roots.place", 0.5, 3.0, 5, 4, 0.06), hit(8, "block.creaking_heart.idle", 0.5, 3.0)];
const ROOT_BURST: Score = &[hit(0, "block.roots.break", 0.5, 4.0), hit(0, "block.wood.break", 0.6, 3.0), hit(1, "block.rooted_dirt.break", 0.5, 3.0)];

struct Square {
    at: P,
    dir: [f64; 2],
    left: i32,
}

pub struct Rootsquares {
    squares: Vec<Square>,
    damage: f32,
    voices: Voices,
    after: i32,
}

impl Rootsquares {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let range = value("rootsquares.range", 28.0, 4.0, 64.0);
        let first = cx.aim_at(focus, range)?;
        let n = if enraged { value("rootsquares.squares_enraged", 5.0, 1.0, 12.0) } else { value("rootsquares.squares", 3.0, 1.0, 12.0) } as usize;
        let mut spots = vec![first];
        spots.extend(cx.fighters(range).into_iter().filter(|p| shape::flat_distance(*p, first) > 3.5));
        while spots.len() < n {
            let a = rng.unit() * std::f64::consts::TAU;
            let r = rng.range(3.5, 6.0);
            spots.push([first[0] + r * a.cos(), first[1], first[2] + r * a.sin()]);
        }
        spots.truncate(n);
        let me = cx.position()?;
        let squares = spots
            .into_iter()
            .enumerate()
            .map(|(i, p)| Square { at: ground(cx, p), dir: shape::flat_dir(me, p), left: tell::windup(rng, 24, 6, 0.0) + PALETTE.lock + i as i32 * 5 })
            .collect();
        let mut voices = Voices::default();
        voices.play(me, ROOT_CALL);
        Some(Self { squares, damage: value("rootsquares.damage", 8.0, 0.0, 1000.0) as f32, voices, after: 8 })
    }
}

impl Attack for Rootsquares {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        let mut burst = Vec::new();
        for s in &mut self.squares {
            let pts = square_points(s.at, s.dir, SQUARE_HALF);
            PALETTE.draw(cx, &pts, s.left);
            s.left -= 1;
            if s.left <= 0 {
                burst.push((s.at, s.dir));
            }
        }
        self.squares.retain(|s| s.left > 0);
        for (at, dir) in burst {
            let blow = Blow::new(self.damage, Kind::Physical).push(0.4, 1.0);
            strike::lane(cx, shape::ahead(at, dir, -SQUARE_HALF), dir, SQUARE_HALF * 2.0, SQUARE_HALF, 3.5, blow, None);
            let side = shape::turn(dir, std::f64::consts::FRAC_PI_2);
            let mut pts = vec![at];
            for (a, b) in [(-0.7, -0.7), (0.7, 0.7), (-0.7, 0.7), (0.7, -0.7)] {
                pts.push(shape::ahead(shape::ahead(at, dir, a * SQUARE_HALF), side, b * SQUARE_HALF));
            }
            Spikes::erupt(cx.host, cx.dimension, LOG, &pts, 3.0, 0.5, 3, 22, 10, rng);
            look::puff(cx.host, cx.level, &Look::block("minecraft:rooted_dirt").spread(1.0, 0.2, 1.0).speed(0.25).count(24), at, Tier::Show);
            look::puff(cx.host, cx.level, &Look::of(Pt::PaleLeaves).spread(1.0, 1.0, 1.0).count(10), shape::up(at, 1.5), Tier::Show);
            self.voices.play(at, ROOT_BURST);
        }
        self.voices.tick(cx.host, cx.level);
        if self.squares.is_empty() {
            self.after -= 1;
            if self.after <= 0 {
                return Progress::Done;
            }
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}

// --- Heartbeat ------------------------------------------------------------------------------

const RING_FROM: f64 = 1.5;
const RING_TO: f64 = 16.0;
const RING_TICKS: i32 = 14;
const RING_THICK: f64 = 1.2;
/// The ring is this high off the ground: jump it.
const RING_HEIGHT: f64 = 0.9;
const BEAT_TELL: i32 = 12;
const BEAT_GAP: i32 = 20;

const PULSE: Score = &[hit(0, "block.creaking_heart.hurt", 0.5, 4.0), hit(3, "entity.creaking.twitch", 0.5, 3.0)];
const ROLL: Score = &[hit(0, "block.creaking_heart.idle", 0.5, 5.0), hit(0, "entity.generic.explode", 0.7, 2.0), roll(1, "block.wood.hit", 0.5, 2.0, 4, 2, 0.1)];

pub struct Heartbeat {
    ground: P,
    beats: i32,
    t: i32,
    rings: Vec<(i32, Vec<u32>)>,
    damage: f32,
    voices: Voices,
}

impl Heartbeat {
    pub fn start(cx: &mut Ctx<'_>, _rng: &mut Rng) -> Option<Self> {
        if cx.fighters(24.0).is_empty() && cx.target().is_none() {
            return None;
        }
        Some(Self { ground: ground(cx, cx.position()?), beats: value("heartbeat.beats", 3.0, 1.0, 8.0) as i32, t: 0, rings: Vec::new(), damage: value("heartbeat.damage", 6.0, 0.0, 1000.0) as f32, voices: Voices::default() })
    }
}

impl Attack for Heartbeat {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let t = self.t;
        self.t += 1;
        let period = BEAT_TELL + BEAT_GAP;
        let beat = t / period;
        let phase = t % period;
        if beat < self.beats {
            if phase < BEAT_TELL {
                // The tell: the chest flares and the first ring glows at its feet.
                let ring = shape::ring(shape::up(self.ground, 0.15), RING_FROM, 14, 0.0);
                PALETTE.draw(cx, &ring, BEAT_TELL - phase);
                if phase == 0 {
                    self.voices.play(self.ground, PULSE);
                    impact::flash(cx.host, cx.level, shape::up(self.ground, 2.0), HEART, Tier::Show);
                }
            }
            if phase == BEAT_TELL {
                self.rings.push((0, Vec::new()));
                self.voices.play(self.ground, ROLL);
            }
        }
        let blow = Blow::new(self.damage, Kind::Soul).push(0.8, 0.3);
        let ground = self.ground;
        let mut hits = Vec::new();
        for (rt, struck) in &mut self.rings {
            let r0 = RING_FROM + (RING_TO - RING_FROM) * (*rt as f64 / RING_TICKS as f64);
            let r1 = RING_FROM + (RING_TO - RING_FROM) * ((*rt + 1) as f64 / RING_TICKS as f64);
            let n = (r1 * 5.0) as usize + 12;
            look::draw(cx.host, cx.level, &PALETTE.locked, &shape::ring(shape::up(ground, 0.4), r1, n, 0.0), Tier::Danger);
            look::draw(cx.host, cx.level, &Look::of(Pt::PaleLeaves), &shape::ring(shape::up(ground, 0.2), r1, n / 2, 0.3), Tier::Show);
            look::draw(cx.host, cx.level, &Look::block("minecraft:rooted_dirt").speed(0.15), &shape::ring(ground, r1 - 0.3, n / 3, 0.6), Tier::Ambient);
            for (entity, at) in strike::within(cx, ground, r1 + RING_THICK / 2.0, 3.0) {
                let d = shape::flat_distance(at, ground);
                let low = at[1] < ground[1] + RING_HEIGHT;
                if d >= r0 - RING_THICK / 2.0 && low && !struck.contains(&entity.id()) {
                    struck.push(entity.id());
                    hits.push(entity);
                }
            }
            *rt += 1;
        }
        for e in hits {
            strike::land(cx, e, ground, blow, None);
        }
        self.rings.retain(|(rt, _)| *rt < RING_TICKS);
        self.voices.tick(cx.host, cx.level);
        if beat >= self.beats && self.rings.is_empty() {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}

// --- Pale Grove -----------------------------------------------------------------------------

const GROVE_TICKS: i32 = 70;
const TRUNK_HALF: f64 = 1.2;

const GROVE_CALL: Score = &[
    hit(0, "entity.creaking.activate", 0.5, 5.0),
    hit(0, "item.goat_horn.sound.5", 0.5, 4.0),
    roll(6, "block.roots.break", 0.5, 3.0, 10, 7, 0.03),
    roll(10, "block.creaking_heart.idle", 0.5, 3.0, 5, 14, 0.05),
];
const TRUNK: Score = &[hit(0, "block.wood.break", 0.5, 4.0), hit(0, "block.rooted_dirt.break", 0.5, 3.0), hit(2, "block.cherry_wood.place", 0.5, 2.0)];

pub struct PaleGrove {
    ground: P,
    squares: Vec<Square>,
    to_place: i32,
    t: i32,
    damage: f32,
    voices: Voices,
}

impl PaleGrove {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng) -> Option<Self> {
        if cx.fighters(28.0).is_empty() && cx.target().is_none() {
            return None;
        }
        let ground = ground(cx, cx.position()?);
        let mut voices = Voices::default();
        voices.play(ground, GROVE_CALL);
        Spikes::erupt(cx.host, cx.dimension, LOG, &shape::ring(ground, 1.6, 6, rng.unit()), 2.0, 0.45, 8, GROVE_TICKS + 20, 10, rng);
        Some(Self { ground, squares: Vec::new(), to_place: value("pale_grove.trunks", 10.0, 1.0, 30.0) as i32, t: 0, damage: value("pale_grove.damage", 9.0, 0.0, 1000.0) as f32, voices })
    }
}

impl Attack for PaleGrove {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.t += 1;
        let every = (GROVE_TICKS / (self.to_place.max(1) + 1)).max(3);
        if self.to_place > 0 && self.t % every == 0 {
            self.to_place -= 1;
            let fighters = cx.fighters(28.0);
            let spot = if !fighters.is_empty() && rng.unit() < 0.5 {
                fighters[(rng.unit() * fighters.len() as f64) as usize % fighters.len()]
            } else {
                let a = rng.unit() * std::f64::consts::TAU;
                let r = rng.range(3.0, 12.0);
                [self.ground[0] + r * a.cos(), self.ground[1], self.ground[2] + r * a.sin()]
            };
            let a = rng.unit() * std::f64::consts::PI;
            self.squares.push(Square { at: ground(cx, spot), dir: [a.cos(), a.sin()], left: tell::windup(rng, 20, 6, 0.0) + PALETTE.lock });
        }
        if self.t % 4 == 0 {
            look::puff(cx.host, cx.level, &Look::of(Pt::PaleLeaves).spread(10.0, 3.0, 10.0).count(10), shape::up(self.ground, 4.0), Tier::Ambient);
        }
        let mut burst = Vec::new();
        for s in &mut self.squares {
            PALETTE.draw(cx, &square_points(s.at, s.dir, TRUNK_HALF), s.left);
            s.left -= 1;
            if s.left <= 0 {
                burst.push((s.at, s.dir));
            }
        }
        self.squares.retain(|s| s.left > 0);
        for (at, dir) in burst {
            let blow = Blow::new(self.damage, Kind::Physical).push(0.6, 0.8);
            strike::lane(cx, shape::ahead(at, dir, -TRUNK_HALF), dir, TRUNK_HALF * 2.0, TRUNK_HALF, 4.0, blow, None);
            Spikes::erupt(cx.host, cx.dimension, LOG, &[at], 5.5, 1.3, 3, 30, 14, rng);
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 0.5), &Blast { radius: 2.0, ..SPLINTER }, Tier::Show);
            look::puff(cx.host, cx.level, &Look::of(Pt::PaleLeaves).spread(1.2, 2.0, 1.2).count(14), shape::up(at, 4.5), Tier::Show);
            Debris::burst(cx.host, cx.dimension, "minecraft:rooted_dirt", at, 2, 0.4, 0.35, rng);
            self.voices.play(at, TRUNK);
        }
        if self.t % 20 == 0 {
            sound::play(cx.host, cx.level, "block.creaking_heart.idle", self.ground, 3.0, 0.5, Tier::Show);
        }
        self.voices.tick(cx.host, cx.level);
        if self.to_place <= 0 && self.squares.is_empty() {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
