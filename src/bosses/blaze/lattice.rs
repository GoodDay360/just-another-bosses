//! Cinder Lattice: the Blaze plants rods into the ground around its target; each rod holds a
//! lane of fire. First one set of parallel lanes is drawn (one through the target) and erupts
//! in walls of flame; then a second set across the first. The safe ground is the squares
//! between: read the lanes, step into a gap, then into a gap of the second set. In its second
//! wind the lanes come closer and the second set turns on a slant.
//!
//! **Smash a rod for a gap**: every lane is anchored by a planted rod (a glowing blaze-rod prop
//! with an `interaction` hitbox, watched by `common::strikes`). Strike a rod before its set
//! locks and the rod shatters: that lane is snuffed out and never erupts — one more gap in the
//! grid. Rods are tracked helpers, removed when broken, when their set erupts, and in
//! `clean_up`.
//!
//! Soul fire: armor and shields don't help; stand off the drawn strips.
use mod_api::{LevelRef, ServerHost, Tag};

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Effect};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::fx;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};
use crate::common::strikes;

use super::kit::{self, FIRE_BLAST, LOCK};

pub const CONFIG: &str = "\
[ember_lattice]
# Cinder Lattice: two sets of burning lanes around the target, one after the other: stand in
# the gaps — or smash one of the planted rods (one per lane) to snuff that lane before it fires.
range = 28.0
damage = 10.5
lanes = 3
lanes_enraged = 4
";

const LENGTH: f64 = 22.0;
const HALF: f64 = 1.15;
const SPACING: f64 = 3.6;
const SPACING_ENRAGED: f64 = 3.1;
/// Ticks from the first set's eruption to the second's.
const SECOND_AFTER: i32 = 17;
/// How long a wall of flame burns (cosmetic; it hurts once, as it rises).
const WALL_TICKS: i32 = 8;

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

/// A planted rod holding one lane of the lattice.
struct Rod {
    lane: usize,
    prop: Option<Prop>,
    hitbox: Option<u32>,
    broken: bool,
}

fn plant_rod(cx: &mut Ctx<'_>, at: P) -> Option<(Option<Prop>, Option<u32>)> {
    let prop = Prop::spawn(
        cx.host,
        cx.dimension,
        Body::Item("minecraft:blaze_rod"),
        shape::up(at, 1.1),
        [0.0, 0.0],
        Pose::sized(1.7),
        Style::glowing(super::kit::EMBER as i32).glide(2),
    );
    let Tag::Compound(hitbox) = fx::compound(vec![
        ("width", fx::float(1.1)),
        ("height", fx::float(1.9)),
        ("response", Tag::Byte(1)),
        ("Tags", Tag::List(vec![fx::string(crate::FX_TAG)])),
    ]) else {
        return Some((prop, None));
    };
    let id = fx::summon_helper(
        cx.host,
        cx.dimension,
        "minecraft:interaction",
        shape::up(at, 0.95),
        hitbox,
    );
    if let Some(id) = id {
        strikes::watch(id);
    }
    Some((prop, id))
}

fn remove_rod(host: &mut dyn ServerHost, rod: &mut Rod) {
    if let Some(prop) = rod.prop.take() {
        prop.remove(host);
    }
    if let Some(id) = rod.hitbox.take() {
        strikes::forget(id);
        fx::discard_helper(host, id);
    }
}

struct Set {
    /// Each lane's start (one end) and the shared direction.
    starts: Vec<P>,
    dir: [f64; 2],
    /// Ticks to its eruption.
    left: i32,
    /// It is drawn from this many ticks before its eruption.
    shown: i32,
    erupted: bool,
    /// One planted rod per lane: smash it before the set fires to snuff that lane.
    rods: Vec<Rod>,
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
        let wind = kit::windup(rng, 22, 9, 0.0) + LOCK;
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
                rods: Vec::new(),
            }
        };
        let shift = if lanes % 2 == 0 { spacing / 2.0 } else { 0.0 };
        let mut sets = vec![set(first, shift, wind, i32::MAX),
            // The second set shows as the first locks: one thing to read at a time.
            set(second, spacing / 2.0 + shift, wind + SECOND_AFTER, SECOND_AFTER + LOCK + 6),
        ];
        // Plant a rod mid-lane for every lane of both sets.
        for set in &mut sets {
            let half = LENGTH * 0.5;
            for (i, start) in set.starts.iter().enumerate() {
                let at = shape::ahead(*start, set.dir, half);
                if let Some((prop, hitbox)) = plant_rod(cx, at) {
                    set.rods.push(Rod {
                        lane: i,
                        prop,
                        hitbox,
                        broken: false,
                    });
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Flame).spread(0.2, 0.3, 0.2).count(5),
                        shape::up(at, 1.0),
                        Tier::Show,
                    );
                }
            }
        }
        Some(Self {
            sets,
            damage: v.ranged("ember_lattice.damage", 10.5, 0.0, 1000.0) as f32,
            sound: vec![(cx.eyes()?, Playing::new(CALL))],
            after: 4,
            tick: 0,
        })
    }

    /// One rod struck: it shatters and its lane is snuffed out.
    fn shatter(&self, cx: &mut Ctx<'_>, at: P) {
        let center = shape::up(at, 1.0);
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Crit).spread(0.5, 0.5, 0.5).speed(0.1).count(12),
            center,
            Tier::Show,
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::LargeSmoke).spread(0.4, 0.5, 0.4).speed(0.05).count(8),
            center,
            Tier::Show,
        );
        impact::flash(cx.host, cx.level, center, super::kit::WHITE_HOT, Tier::Show);
        sound::play(cx.host, cx.level, "entity.blaze.hurt", center, 2.0, 0.8, Tier::Show);
        sound::play(cx.host, cx.level, "block.glass.break", center, 1.6, 0.9, Tier::Show);
    }
}

impl Attack for EmberLattice {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let mut new_sounds = Vec::new();
        let mut shattered: Vec<P> = Vec::new();
        for set in &mut self.sets {
            if set.erupted {
                continue;
            }
            // A rod struck by a player shatters: its lane is snuffed out.
            for rod in &mut set.rods {
                if rod.broken {
                    continue;
                }
                let struck = rod.hitbox.is_some_and(|id| strikes::take(id));
                if struck {
                    rod.broken = true;
                    let at = rod
                        .prop
                        .as_ref()
                        .and_then(|p| p.position(&*cx.host))
                        .unwrap_or(set.starts[rod.lane]);
                    shattered.push(at);
                    remove_rod(cx.host, rod);
                }
            }
            if set.left > set.shown {
                set.left -= 1;
                continue;
            }
            let locked = set.left <= LOCK;
            if self.tick % 2 == 0 || locked {
                for (i, start) in set.starts.iter().enumerate() {
                    if set.rods.iter().any(|r| r.lane == i && r.broken) {
                        continue;
                    }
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
                for (i, start) in set.starts.iter().enumerate() {
                    if set.rods.iter().any(|r| r.lane == i && r.broken) {
                        continue;
                    }
                    strike::lane(cx, *start, set.dir, LENGTH, HALF, 3.5, blow, None);
                    stage::play(cx.host, cx.dimension, FireWall { from: *start, dir: set.dir, t: 0 });
                }
                for rod in &mut set.rods {
                    remove_rod(cx.host, rod);
                }
                let mid = set.starts[set.starts.len() / 2];
                let centre = shape::ahead(mid, set.dir, LENGTH / 2.0);
                impact::blast(cx.host, cx.level, Some(cx.entity), centre, &FIRE_BLAST, Tier::Show);
                new_sounds.push((centre, Playing::new(ERUPT)));
            }
        }
        for at in shattered {
            self.shatter(cx, at);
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

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for set in &mut self.sets {
            for rod in &mut set.rods {
                remove_rod(host, rod);
            }
        }
    }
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
