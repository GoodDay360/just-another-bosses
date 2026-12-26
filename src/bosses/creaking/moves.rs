//! The Pale Creaking's moves — the Watcher's hands.
//!
//! It only moves when it is not looked at (`watcher`): every move below holds still under a
//! stare (outright while it still has its heart, every other tick once the heart is gone).
//! - **Stillness Advance**: it goes rigid, twitching, a lane drawn from it to its target; then
//!   it is suddenly at the far end, pale silhouettes left standing where it passed (physical).
//!   Twice in its second wind.
//! - **Root Snare**: squares of ground under the fight, each crossed corner to corner; roots
//!   burst out (physical) and snare (Slowness) whoever they catch. More squares in its second
//!   wind.
//! - **Trunk Slam**: it raises a bough and brings it down along a lane in front of it
//!   (physical, blockable), pale splinters flying; a short settle after.
//! - **Pale Grove** (second wind only): it roots itself and the grove answers, trunks tearing up
//!   out of marked squares all around, many on the fighters.
use mod_api::ActiveEffect;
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
use super::watcher;

pub const CONFIG: &str = "\
[watcher]
# The Watcher: while a player looks straight at it (within glare_cone_degrees of their look, up
# to glare_range blocks, with line of sight) it freezes in its heart phase — it does not start
# or advance moves and its heart is open; unobserved, its bark soaks unobserved_soak of each
# hit. Once the heart is gone a stare only halves its speed and nothing is soaked.
glare_cone_degrees = 50
glare_range = 24
unobserved_soak = 0.5

[stillness_advance]
# It goes still, then is suddenly at the end of a marked lane (twice in its second wind).
range = 18.0
damage = 14.0

[root_snare]
# Roots burst from marked squares under the fight, damage and snare (Slowness) those caught.
range = 28.0
damage = 10.0
squares = 3
squares_enraged = 5
snare_seconds = 2.0

[trunk_slam]
# A bough brought down along a lane in front of it. Physical, blockable.
damage = 16.0
push = 0.9
lift = 0.4
length = 3.5
half_width = 1.5

[pale_grove]
# Second wind only: trunks tear up out of marked squares all around.
damage = 12.0
trunks = 12
";

fn value(key: &str, default: f64, lo: f64, hi: f64) -> f64 {
    config::current(super::NAME).ranged(key, default, lo, hi)
}

fn ground(cx: &Ctx<'_>, at: P) -> P {
    cx.ground_below(shape::up(at, 1.0), 3.0, 8.0).unwrap_or(at)
}

fn bulk(cx: &Ctx<'_>) -> f64 {
    let h = cx.entity.dimensions(&*cx.host).map(|d| d[1]).unwrap_or(1.95);
    (h / 1.95).clamp(0.6, 4.0)
}

fn phase_of(cx: &Ctx<'_>) -> usize {
    crate::common::phases::saved_phase(&*cx.host, cx.entity).unwrap_or(0)
}

/// The little tell that it is being watched and holding still.
fn frozen_mist(cx: &mut Ctx<'_>, at: P, k: f64) {
    look::puff(
        cx.host,
        cx.level,
        &Look::of(Pt::WhiteAsh).spread(0.4 * k, 0.9 * k, 0.4 * k).count(2),
        shape::up(at, 1.6 * k),
        Tier::Ambient,
    );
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

// --- Stillness Advance ----------------------------------------------------------------------

const LUNGE_LENGTH: f64 = 12.5;
const LUNGE_HALF: f64 = 1.65;
const DASH: i32 = 4;

const STILL: Score = &[hit(0, "entity.creaking.freeze", 0.5, 4.0), roll(2, "entity.creaking.twitch", 0.5, 3.0, 6, 4, 0.06)];
const BREAK: Score = &[
    hit(0, "entity.creaking.unfreeze", 0.5, 5.0),
    hit(0, "entity.creaking.attack", 0.5, 4.0),
    hit(2, "block.wood.break", 0.5, 4.0),
    hit(3, "entity.player.attack.knockback", 0.5, 3.0),
];

pub struct StillnessAdvance {
    focus: Option<u32>,
    from: P,
    dir: [f64; 2],
    left: i32,
    dash: i32,
    lunges: i32,
    damage: f32,
    voices: Voices,
    tick: i32,
}

impl StillnessAdvance {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        cx.aim_at(focus, value("stillness_advance.range", 18.0, 4.0, 48.0) * 1.5)?;
        let mut voices = Voices::default();
        voices.play(cx.position()?, STILL);
        Some(Self { focus, from: cx.position()?, dir: [0.0, 1.0], left: tell::windup(rng, 15, 8, 0.3) + PALETTE.lock, dash: -1, lunges: if enraged { 2 } else { 1 }, damage: value("stillness_advance.damage", 14.0, 0.0, 1000.0) as f32, voices, tick: 0 })
    }
}

impl Attack for StillnessAdvance {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        let phase = phase_of(cx);
        if watcher::stalled(cx, self.tick, phase) {
            frozen_mist(cx, self.from, 2.6);
            return Progress::Running;
        }
        self.tick += 1;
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
                    self.left = tell::windup(rng, 9, 5, 0.3) + PALETTE.lock;
                    self.voices.play(end, STILL);
                } else {
                    self.left = -9;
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

// --- Root Snare -----------------------------------------------------------------------------

const SQUARE_HALF: f64 = 2.0;

const ROOT_CALL: Score = &[hit(0, "entity.creaking.ambient", 0.5, 4.0), roll(0, "block.roots.place", 0.5, 3.0, 5, 4, 0.06), hit(8, "block.creaking_heart.idle", 0.5, 3.0)];
const ROOT_BURST: Score = &[hit(0, "block.roots.break", 0.5, 4.0), hit(0, "block.wood.break", 0.6, 3.0), hit(1, "block.rooted_dirt.break", 0.5, 3.0)];

struct Square {
    at: P,
    dir: [f64; 2],
    left: i32,
}

pub struct RootSnare {
    squares: Vec<Square>,
    damage: f32,
    snare: i32,
    voices: Voices,
    after: i32,
    tick: i32,
}

impl RootSnare {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let range = value("root_snare.range", 28.0, 4.0, 64.0);
        let first = cx.aim_at(focus, range)?;
        let n = if enraged { value("root_snare.squares_enraged", 5.0, 1.0, 12.0) } else { value("root_snare.squares", 3.0, 1.0, 12.0) } as usize;
        let mut spots = vec![first];
        spots.extend(cx.fighters(range).into_iter().filter(|p| shape::flat_distance(*p, first) > SQUARE_HALF * 2.5));
        while spots.len() < n {
            let a = rng.unit() * std::f64::consts::TAU;
            let r = rng.range(SQUARE_HALF * 2.5, SQUARE_HALF * 4.0);
            spots.push([first[0] + r * a.cos(), first[1], first[2] + r * a.sin()]);
        }
        spots.truncate(n);
        let me = cx.position()?;
        let squares = spots
            .into_iter()
            .enumerate()
            .map(|(i, p)| Square { at: ground(cx, p), dir: shape::flat_dir(me, p), left: tell::windup(rng, 20, 5, 0.0) + PALETTE.lock + i as i32 * 5 })
            .collect();
        let mut voices = Voices::default();
        voices.play(me, ROOT_CALL);
        Some(Self {
            squares,
            damage: value("root_snare.damage", 10.0, 0.0, 1000.0) as f32,
            snare: (value("root_snare.snare_seconds", 2.0, 0.0, 20.0) * 20.0).round() as i32,
            voices,
            after: 6,
            tick: 0,
        })
    }
}

impl Attack for RootSnare {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        let phase = phase_of(cx);
        if watcher::stalled(cx, self.tick, phase) {
            for s in &self.squares {
                PALETTE.draw(cx, &square_points(s.at, s.dir, SQUARE_HALF), s.left.max(1));
            }
            if let Some(s) = self.squares.first() {
                frozen_mist(cx, s.at, 1.0);
            }
            return Progress::Running;
        }
        self.tick += 1;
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
            let blow = Blow::new(self.damage, Kind::Physical).push(0.2, 0.4);
            let caught = strike::lane(cx, shape::ahead(at, dir, -SQUARE_HALF), dir, SQUARE_HALF * 2.0, SQUARE_HALF, 3.5, blow, None);
            if self.snare > 0
                && let Some(key) = cx.host.effect_key("minecraft:slowness")
            {
                for victim in caught {
                    if let Some(living) = cx.host.living(victim) {
                        living.add_effect(cx.host, &ActiveEffect::new(key, self.snare, 3, false, true, true));
                    }
                }
            }
            let side = shape::turn(dir, std::f64::consts::FRAC_PI_2);
            let mut pts = vec![at];
            for (a, b) in [(-0.7, -0.7), (0.7, 0.7), (-0.7, 0.7), (0.7, -0.7)] {
                pts.push(shape::ahead(shape::ahead(at, dir, a * SQUARE_HALF), side, b * SQUARE_HALF));
            }
            Spikes::erupt(cx.host, cx.dimension, LOG, &pts, 2.6, 0.5, 3, 22, 10, rng);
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

// --- Trunk Slam -----------------------------------------------------------------------------

const SLAM_WIND: i32 = 20;
const SETTLE: i32 = 9;

const TRUNK_CALL: Score = &[
    hit(0, "entity.creaking.ambient", 0.5, 4.0),
    roll(2, "block.wood.hit", 0.5, 3.0, 3, 4, 0.05),
    hit(10, "entity.creaking.attack", 0.5, 3.5),
];
const TRUNK_HIT: Score = &[
    hit(0, "block.wood.break", 0.5, 4.5),
    hit(0, "block.creaking_heart.hurt", 0.5, 4.0),
    hit(1, "block.roots.break", 0.5, 3.5),
    roll(2, "entity.player.attack.knockback", 0.5, 3.0, 2, 3, -0.04),
];

enum SlamStep {
    Wind {
        left: i32,
        dir: [f64; 2],
    },
    Settle {
        left: i32,
    },
}

pub struct TrunkSlam {
    focus: Option<u32>,
    k: f64,
    step: SlamStep,
    damage: f32,
    voices: Voices,
    tick: i32,
}

impl TrunkSlam {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>) -> Option<Self> {
        let me = cx.position()?;
        let aim = cx.aim_at(focus, 28.0)?;
        let dir = shape::flat_dir(me, aim);
        let mut voices = Voices::default();
        voices.play(me, TRUNK_CALL);
        Some(Self {
            focus,
            k: bulk(cx),
            step: SlamStep::Wind {
                left: tell::windup(rng, SLAM_WIND, 6, 0.25).max(PALETTE.lock + 2),
                dir,
            },
            damage: value("trunk_slam.damage", 16.0, 0.0, 1000.0) as f32,
            voices,
            tick: 0,
        })
    }

    fn cut(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, me: P, dir: [f64; 2]) {
        let k = self.k;
        let len = value("trunk_slam.length", 3.5, 0.5, 10.0) * k;
        let half = value("trunk_slam.half_width", 1.5, 0.2, 5.0) * k;
        let push = value("trunk_slam.push", 0.9, 0.0, 10.0);
        let lift = value("trunk_slam.lift", 0.4, 0.0, 4.0);
        let blow = Blow::new(self.damage, Kind::Physical).push(push, lift);
        strike::lane(cx, me, dir, len, half, 3.5 * k, blow, None);
        let start = shape::ahead(me, dir, 0.4);
        let n = ((len / 1.4) as usize).max(3);
        let roots: Vec<P> = (0..n)
            .map(|i| ground(cx, shape::ahead(start, dir, len * (i as f64 + 0.5) / n as f64)))
            .collect();
        Spikes::erupt(cx.host, cx.dimension, LOG, &roots, 1.8, 0.5, 3, 16, 8, rng);
        let trail = shape::line(shape::up(me, 1.2 * k), shape::up(shape::ahead(me, dir, len), 0.8 * k), 10);
        look::draw(cx.host, cx.level, &Look::of(Pt::PaleLeaves).spread(0.25, 0.25, 0.25).count(3), &trail, Tier::Show);
        look::puff(
            cx.host,
            cx.level,
            &Look::block("minecraft:rooted_dirt").spread(half * 0.7, 0.2, half * 0.7).speed(0.15).count(18),
            shape::up(shape::ahead(me, dir, len * 0.8), 0.3),
            Tier::Show,
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::LargeSmoke).spread(half * 0.5, 0.3, half * 0.5).speed(0.05).count(10),
            shape::up(shape::ahead(me, dir, len * 0.8), 0.5),
            Tier::Show,
        );
        impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(shape::ahead(me, dir, len * 0.8), 0.5), &Blast { radius: 2.5, ..SPLINTER }, Tier::Show);
        self.voices.play(shape::up(me, 0.8), TRUNK_HIT);
    }
}

impl Attack for TrunkSlam {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        let phase = phase_of(cx);
        if watcher::stalled(cx, self.tick, phase) {
            if let Some(me) = cx.position() {
                frozen_mist(cx, me, 2.6);
            }
            return Progress::Running;
        }
        self.tick += 1;
        let Some(me) = cx.position() else {
            return Progress::Done;
        };
        let k = self.k;
        let len = value("trunk_slam.length", 3.5, 0.5, 10.0) * k;
        let half = value("trunk_slam.half_width", 1.5, 0.2, 5.0) * k;
        let step = std::mem::replace(&mut self.step, SlamStep::Settle { left: 0 });
        self.step = match step {
            SlamStep::Wind { left, mut dir } => {
                if left > PALETTE.lock
                    && let Some(aim) = cx.aim_at(self.focus, 28.0)
                {
                    dir = shape::flat_dir(me, aim);
                }
                let pts = shape::strip(shape::up(me, 0.12), dir, len, half, 14, 4);
                PALETTE.draw(cx, &pts, left);
                if left == PALETTE.lock {
                    sound::play(cx.host, cx.level, "entity.creaking.attack", shape::up(me, 1.6 * k), 2.0, 0.6, Tier::Danger);
                }
                if left <= 1 {
                    self.cut(cx, rng, me, dir);
                    SlamStep::Settle { left: SETTLE }
                } else {
                    SlamStep::Wind { left: left - 1, dir }
                }
            }
            SlamStep::Settle { left } => {
                if left % 4 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::WhiteAsh).spread(0.6 * k, 0.2, 0.6 * k).speed(0.02).count(2),
                        shape::up(me, 0.4),
                        Tier::Ambient,
                    );
                }
                if left <= 1 {
                    self.voices.tick(cx.host, cx.level);
                    return Progress::Done;
                }
                SlamStep::Settle { left: left - 1 }
            }
        };
        self.voices.tick(cx.host, cx.level);
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}

// --- Pale Grove -----------------------------------------------------------------------------

const GROVE_TICKS: i32 = 58;
const TRUNK_HALF: f64 = 1.5;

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
        Some(Self { ground, squares: Vec::new(), to_place: value("pale_grove.trunks", 12.0, 1.0, 30.0) as i32, t: 0, damage: value("pale_grove.damage", 12.0, 0.0, 1000.0) as f32, voices })
    }
}

impl Attack for PaleGrove {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        let phase = phase_of(cx);
        if watcher::stalled(cx, self.t, phase) {
            for s in &self.squares {
                PALETTE.draw(cx, &square_points(s.at, s.dir, TRUNK_HALF), s.left.max(1));
            }
            frozen_mist(cx, self.ground, 2.6);
            return Progress::Running;
        }
        self.t += 1;
        let every = (GROVE_TICKS / (self.to_place.max(1) + 1)).max(3);
        if self.to_place > 0 && self.t % every == 0 {
            self.to_place -= 1;
            let fighters = cx.fighters(28.0);
            let spot = if !fighters.is_empty() && rng.unit() < 0.5 {
                fighters[(rng.unit() * fighters.len() as f64) as usize % fighters.len()]
            } else {
                let a = rng.unit() * std::f64::consts::TAU;
                let r = rng.range(3.0, 13.0);
                [self.ground[0] + r * a.cos(), self.ground[1], self.ground[2] + r * a.sin()]
            };
            let a = rng.unit() * std::f64::consts::PI;
            self.squares.push(Square { at: ground(cx, spot), dir: [a.cos(), a.sin()], left: tell::windup(rng, 17, 5, 0.0) + PALETTE.lock });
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
