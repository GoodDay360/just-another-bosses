//! Ember Lattice: the Blaze burns a grid into the ground around its target. First one set of
//! parallel lanes is drawn (one through the target), and erupts in walls of flame; then a
//! second set across the first. The safe ground is the squares between: read the lanes, step
//! into a gap, then into a gap of the second set. In its second wind the lanes come closer and
//! the second set turns on a slant.
//!
//! Soul fire: armor and shields don't help; stand off the drawn strips.
use mod_api::{LevelRef, ServerHost};

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Effect};
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::kit::{self, FIRE_BLAST, LOCK};

pub const CONFIG: &str = "\
[ember_lattice]
# Two sets of burning lanes around the target, one after the other: stand in the gaps.
range = 28.0
damage = 8.0
lanes = 3
lanes_enraged = 4
";

const LENGTH: f64 = 20.0;
const HALF: f64 = 0.9;
const SPACING: f64 = 4.2;
const SPACING_ENRAGED: f64 = 3.7;
/// Ticks from the first set's eruption to the second's.
const SECOND_AFTER: i32 = 22;
/// How long a wall of flame burns (cosmetic; it hurts once, as it rises).
const WALL_TICKS: i32 = 10;

const CALL: Score = &[
    hit(0, "entity.blaze.burn", 0.5, 4.0),
    roll(0, "block.respawn_anchor.charge", 0.5, 2.5, 3, 7, 0.15),
    hit(4, "item.goat_horn.sound.2", 0.6, 2.5),
];
const ERUPT: Score = &[
    hit(0, "item.firecharge.use", 0.5, 4.0),
    hit(0, "entity.blaze.shoot", 0.5, 3.0),
    roll(2, "block.fire.ambient", 0.5, 3.0, 4, 2, 0.1),
    hit(3, "entity.generic.explode", 0.6, 2.0),
];

struct Set {
    /// Each lane's start (one end) and the shared direction.
    starts: Vec<P>,
    dir: [f64; 2],
    /// Ticks to its eruption.
    left: i32,
    /// It is drawn from this many ticks before its eruption.
    shown: i32,
    erupted: bool,
}

pub struct EmberLattice {
    sets: Vec<Set>,
    damage: f32,
    sound: Vec<(P, Playing)>,
    after: i32,
    tick: i32,
}

impl EmberLattice {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let v = config::current(super::NAME);
        let range = v.ranged("ember_lattice.range", 28.0, 4.0, 64.0);
        let lanes = if enraged {
            v.ranged("ember_lattice.lanes_enraged", 4.0, 1.0, 9.0)
        } else {
            v.ranged("ember_lattice.lanes", 3.0, 1.0, 9.0)
        } as usize;
        let target = cx.aim_at(focus, range)?;
        let ground = cx.ground_below(shape::up(target, 0.5), 2.0, 6.0).unwrap_or(target);
        let spacing = if enraged { SPACING_ENRAGED } else { SPACING };
        let angle = rng.unit() * std::f64::consts::PI;
        let first = [angle.cos(), angle.sin()];
        let turn = if enraged { std::f64::consts::FRAC_PI_4 * 1.5 } else { std::f64::consts::FRAC_PI_2 };
        let second = shape::turn(first, turn);
        let wind = kit::windup(rng, 26, 10, 0.0) + LOCK;
        // The first set has a lane through the target; the second is offset half a gap, so its
        // gaps are never the first set's lanes.
        let set = |dir: [f64; 2], shift: f64, left: i32, shown: i32| {
            let across = shape::turn(dir, std::f64::consts::FRAC_PI_2);
            let starts = (0..lanes)
                .map(|i| {
                    let off = (i as f64 - (lanes - 1) as f64 / 2.0) * spacing + shift;
                    let mid = shape::ahead(ground, across, off);
                    shape::up(shape::ahead(mid, dir, -LENGTH / 2.0), 0.1)
                })
                .collect();
            Set {
                starts,
                dir,
                left,
                shown,
                erupted: false,
            }
        };
        let shift = if lanes % 2 == 0 { spacing / 2.0 } else { 0.0 };
        let sets = vec![set(first, shift, wind, i32::MAX),
            // The second set shows as the first locks: one thing to read at a time.
            set(second, spacing / 2.0 + shift, wind + SECOND_AFTER, SECOND_AFTER + LOCK + 6),
        ];
        Some(Self {
            sets,
            damage: v.ranged("ember_lattice.damage", 8.0, 0.0, 1000.0) as f32,
            sound: vec![(cx.eyes()?, Playing::new(CALL))],
            after: 6,
            tick: 0,
        })
    }
}

impl Attack for EmberLattice {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let mut new_sounds = Vec::new();
        for set in &mut self.sets {
            if set.erupted {
                continue;
            }
            if set.left > set.shown {
                set.left -= 1;
                continue;
            }
            let locked = set.left <= LOCK;
            if self.tick % 2 == 0 || locked {
                for start in &set.starts {
                    let lane = shape::strip(*start, set.dir, LENGTH, HALF, 18, 3);
                    kit::danger(cx, &lane, locked);
                }
            }
            if set.left == LOCK {
                sound::play(cx.host, cx.level, "block.respawn_anchor.set_spawn", set.starts[0], 2.0, 0.6, Tier::Danger);
            }
            set.left -= 1;
            if set.left <= 0 {
                set.erupted = true;
                let blow = Blow::new(self.damage, Kind::Soul).push(0.4, 0.7);
                for start in &set.starts {
                    strike::lane(cx, *start, set.dir, LENGTH, HALF, 3.5, blow, None);
                    stage::play(cx.host, cx.dimension, FireWall { from: *start, dir: set.dir, t: 0 });
                }
                let mid = set.starts[set.starts.len() / 2];
                let centre = shape::ahead(mid, set.dir, LENGTH / 2.0);
                impact::blast(cx.host, cx.level, Some(cx.entity), centre, &FIRE_BLAST, Tier::Show);
                new_sounds.push((centre, Playing::new(ERUPT)));
            }
        }
        self.sound.extend(new_sounds);
        self.sound.retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
        if self.sets.iter().all(|s| s.erupted) {
            self.after -= 1;
            if self.after <= 0 {
                return Progress::Done;
            }
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}

/// A wall of flame along a lane, rising and dying (cosmetic: the lane hurt once already).
struct FireWall {
    from: P,
    dir: [f64; 2],
    t: i32,
}

impl Effect for FireWall {
    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, _: &str, rng: &mut Rng) -> bool {
        let rise = if self.t < 3 { (self.t + 1) as f64 / 3.0 } else { 1.0 - (self.t - 3) as f64 / (WALL_TICKS - 3) as f64 };
        let height = 3.2 * rise.max(0.1);
        let n = crate::common::cine::budget::points(Tier::Show, 26, 8);
        let points: Vec<P> = (0..n)
            .map(|_| {
                let along = shape::ahead(self.from, self.dir, rng.unit() * LENGTH);
                let side = shape::turn(self.dir, std::f64::consts::FRAC_PI_2);
                let off = rng.range(-HALF, HALF) * 0.7;
                [along[0] + side[0] * off, along[1] + rng.unit() * height, along[2] + side[1] * off]
            })
            .collect();
        look::draw(host, level, &Look::of(Pt::Flame).speed(0.02), &points, Tier::Show);
        if self.t == 0 {
            let mut base = shape::line(self.from, shape::ahead(self.from, self.dir, LENGTH), 14);
            for p in &mut base {
                p[1] += 0.2;
            }
            look::draw(host, level, &Look::of(Pt::Lava), &base, Tier::Show);
        }
        if self.t % 3 == 1 {
            let mid = shape::ahead(self.from, self.dir, rng.unit() * LENGTH);
            look::puff(host, level, &Look::of(Pt::LargeSmoke).spread(0.3, 0.4, 0.3).speed(0.04).count(2), shape::up(mid, height), Tier::Ambient);
        }
        self.t += 1;
        self.t < WALL_TICKS
    }
}
