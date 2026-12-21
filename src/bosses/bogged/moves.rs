//! The Bogged Archer's moves.
//!
//! - **Fen Rain**: one arrow loosed straight up; marks bloom one after another around its
//!   target, and each takes an arrow out of the sky (physical; a shield held up holds).
//! - **Rootsnare** (the signature): root arrows into marked circles around its prey. Each root
//!   patch coils around anyone standing still inside it; moving snaps the coils before they bind,
//!   and if you stand still long enough the roots bind you (physical damage + deep slowness).
//! - **Spore Bloom**: a giant mushroom swells out of the ground on its target over a marked
//!   ring, then bursts in a cloud of spores (soul). Two in its second wind.
//! - **Drowning Shot** (second wind only): it draws an arrow as long as a boat, water whirling
//!   into it, along a marked lane; loosed, it tears the lane open in a torrent (physical).
use mod_api::{EntityRef, ServerHost};

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Beam, Column, Debris, Keyframed, Shockwave, Spikes, Vortex};
use crate::common::cine::tell::{self, Mark, Voices};
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::kit::{BILE, FEN_BLAST, MOSS, PALETTE};

pub const CONFIG: &str = "\
[fen_rain]
# Marks bloom around the target, one after another; an arrow falls into each.
range = 30.0
damage = 7.0
arrows = 5
arrows_enraged = 7

[rootsnare]
# The signature: root patches at marked circles around the prey. Roots coil only around anyone
# standing still inside one; moving snaps them. At coil_seconds of stillness the roots bind:
# physical damage and deep slowness. The patches wither after snare_seconds.
range = 30.0
patches = 3
patches_enraged = 4
radius = 2.5
damage = 8.0
coil_seconds = 0.9
coil_seconds_enraged = 0.7
snare_seconds = 4.0
slow_seconds = 1.8
fuse_seconds = 1.0

[spore_bloom]
# A mushroom swells on the target over a marked ring and bursts (two in its second wind).
range = 28.0
damage = 7.0
radius = 4.0

[drowning_shot]
# Second wind only: a giant arrow along a marked lane.
range = 30.0
damage = 13.0
";

fn value(key: &str, default: f64, lo: f64, hi: f64) -> f64 {
    config::current(super::NAME).ranged(key, default, lo, hi)
}

fn ground(cx: &Ctx<'_>, at: P) -> P {
    cx.ground_below(shape::up(at, 1.0), 3.0, 8.0).unwrap_or(at)
}

/// An arrow pointing down (pitch 90) or along its flight: the model lies on a diagonal.
fn arrow_pose(scale: f32) -> Pose {
    Pose::sized(scale).turned(shape::quat([0.0, 0.0, 1.0], -std::f32::consts::FRAC_PI_4))
}

// --- Fen Rain -------------------------------------------------------------------------------

const LOOSE: Score = &[
    hit(0, "item.crossbow.loading_end", 0.5, 3.0),
    hit(6, "entity.skeleton.shoot", 0.5, 4.0),
    hit(6, "item.crossbow.shoot", 0.6, 3.0),
    roll(10, "entity.bogged.ambient", 0.6, 2.0, 2, 14, -0.05),
];
const FALL: Score = &[hit(0, "entity.arrow.hit", 0.5, 3.0), hit(0, "block.mud.place", 0.6, 2.5), hit(1, "entity.generic.splash", 0.8, 1.5)];

struct Falling {
    prop: Option<Prop>,
    at: P,
    t: i32,
}

pub struct FenRain {
    marks: Vec<Mark>,
    to_place: Vec<P>,
    place_in: i32,
    falling: Vec<Falling>,
    damage: f32,
    voices: Voices,
    t: i32,
}

/// Ticks from an arrow's spawn high above to its landing.
const DROP: i32 = 4;

impl FenRain {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let target = cx.aim_at(focus, value("fen_rain.range", 30.0, 4.0, 64.0))?;
        let n = if enraged { value("fen_rain.arrows_enraged", 7.0, 1.0, 16.0) } else { value("fen_rain.arrows", 5.0, 1.0, 16.0) } as usize;
        let centre = ground(cx, target);
        // The first on the target, the rest spiralling out around it.
        let mut to_place = vec![centre];
        for i in 1..n {
            let a = i as f64 * 2.4 + rng.unit() * 0.5;
            let r = 2.4 + i as f64 * 0.55;
            to_place.push(ground(cx, [centre[0] + r * a.cos(), centre[1], centre[2] + r * a.sin()]));
        }
        to_place.reverse();
        let mut voices = Voices::default();
        voices.play(cx.eyes()?, LOOSE);
        Some(Self { marks: Vec::new(), to_place, place_in: 10, falling: Vec::new(), damage: value("fen_rain.damage", 7.0, 0.0, 1000.0) as f32, voices, t: 0 })
    }
}

impl Attack for FenRain {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.t += 1;
        if self.t == 7
            && let Some(eyes) = cx.eyes()
        {
            // The arrow loosed into the sky, a streak of green.
            stage::play(cx.host, cx.dimension, Beam { from: eyes, to: shape::up(eyes, 18.0), ticks: 5, look: Look::dust(MOSS, 1.2), density: 2.0, t: 0 });
            look::puff(cx.host, cx.level, &Look::of(Pt::Splash).spread(0.3, 0.3, 0.3).count(12), eyes, Tier::Show);
        }
        self.place_in -= 1;
        if self.place_in <= 0
            && let Some(at) = self.to_place.pop()
        {
            let wind = tell::windup(rng, 22, 6, 0.0) + PALETTE.lock;
            self.marks.push(Mark::new(at, 1.8, wind, 0));
            sound::play(cx.host, cx.level, "block.moss.place", at, 2.0, 0.5, Tier::Danger);
            self.place_in = 5;
        }
        // An arrow appears high above each mark in its last ticks, and falls in.
        for mark in &self.marks {
            if mark.left == DROP + 1 {
                let high = shape::up(mark.at, 14.0);
                let prop = Prop::spawn(cx.host, cx.dimension, Body::Item("minecraft:arrow"), high, [0.0, 90.0], arrow_pose(2.2), Style::glowing(BILE as i32).glide(DROP));
                self.falling.push(Falling { prop, at: mark.at, t: 0 });
            }
        }
        for f in &mut self.falling {
            f.t += 1;
            if f.t == 1
                && let Some(p) = &f.prop
            {
                p.glide(cx.host, shape::up(f.at, 0.9), Some([0.0, 90.0]));
            }
            look::puff(cx.host, cx.level, &Look::dust(MOSS, 1.0).spread(0.05, 0.6, 0.05).count(3), shape::up(f.at, 14.0 - 3.0 * f.t as f64), Tier::Ambient);
        }
        for mark in tell::tick_marks(cx, &PALETTE, &mut self.marks) {
            let blow = Blow::new(self.damage, Kind::Physical).push(0.5, 0.2);
            // From above: a shield raised overhead holds.
            let from = shape::up(mark.at, 10.0);
            for (entity, _) in near(cx, mark.at, mark.radius) {
                strike::land(cx, entity, from, blow, None);
            }
            look::puff(cx.host, cx.level, &Look::block("minecraft:mud").spread(0.6, 0.1, 0.6).speed(0.2).count(14), mark.at, Tier::Show);
            look::puff(cx.host, cx.level, &Look::of(Pt::Splash).spread(0.6, 0.2, 0.6).count(16), shape::up(mark.at, 0.2), Tier::Show);
            look::puff(cx.host, cx.level, &Look::of(Pt::Crit).spread(0.3, 0.3, 0.3).speed(0.4).count(10), shape::up(mark.at, 0.5), Tier::Show);
            stage::play(cx.host, cx.dimension, Shockwave::new(mark.at, 2.4, 5, Look::of(Pt::SporeAir)));
            self.voices.play(mark.at, FALL);
            // The arrow stays planted a moment, then crumbles.
            if let Some(i) = self.falling.iter().position(|f| shape::flat_distance(f.at, mark.at) < 0.01)
                && let Some(p) = self.falling.remove(i).prop
            {
                stage::later(cx.host, cx.dimension, 0, Keyframed::new(p, vec![(14, arrow_pose(2.2)), (8, arrow_pose(0.01))], 0));
            }
            let _ = rng;
        }
        self.voices.tick(cx.host, cx.level);
        if self.to_place.is_empty() && self.marks.is_empty() {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for f in self.falling.drain(..) {
            if let Some(p) = f.prop {
                p.remove(host);
            }
        }
    }
}

/// Everyone the boss may hit standing within `radius` of `at`.
fn near(cx: &Ctx<'_>, at: P, radius: f64) -> Vec<(EntityRef, P)> {
    let min = [at[0] - radius, at[1] - 1.0, at[2] - radius];
    let max = [at[0] + radius, at[1] + 3.0, at[2] + radius];
    cx.level
        .entities_in(&*cx.host, min, max)
        .unwrap_or_default()
        .into_iter()
        .filter(|e| cx.hits(*e))
        .filter_map(|e| Some((e, e.position(&*cx.host)?)))
        .filter(|(_, p)| shape::flat_distance(*p, at) <= radius)
        .collect()
}

// --- Rootsnare ------------------------------------------------------------------------------

const SNARE_CALL: Score = &[
    hit(0, "entity.bogged.ambient", 0.5, 3.5),
    roll(0, "block.roots.place", 0.5, 3.0, 5, 4, 0.08),
    hit(12, "item.goat_horn.sound.0", 0.6, 2.5),
];
const SNARE_BIND: Score = &[
    hit(0, "block.roots.break", 0.5, 4.5),
    hit(0, "block.mangrove_roots.break", 0.5, 3.5),
    hit(1, "block.mud.break", 0.6, 3.0),
    hit(2, "entity.bogged.ambient", 0.8, 2.5),
];
const SNARE_SNAP: Score = &[
    hit(0, "block.roots.break", 1.0, 2.0),
    hit(1, "block.mangrove_roots.break", 1.0, 1.6),
];

/// Blocks a player must move in one tick to count as moving (roughly 0.9 blocks a second).
const STILL_LIMIT: f64 = 0.045;

struct Patch {
    at: P,
    active: bool,
    active_left: i32,
}

struct Coil {
    id: u32,
    last: P,
    coil: i32,
    bound: bool,
}

pub struct Rootsnare {
    patches: Vec<Patch>,
    coils: Vec<Coil>,
    focus: Option<u32>,
    left: i32,
    warned: bool,
    damage: f32,
    radius: f64,
    coil_ticks: i32,
    snare_ticks: i32,
    slow_ticks: i32,
    voices: Voices,
    tick: i32,
}

impl Rootsnare {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let range = value("rootsnare.range", 30.0, 4.0, 64.0);
        let target = ground(cx, cx.aim_at(focus, range)?);
        let n = if enraged {
            value("rootsnare.patches_enraged", 4.0, 1.0, 8.0)
        } else {
            value("rootsnare.patches", 3.0, 1.0, 8.0)
        } as usize;
        let mut patches = Vec::new();
        let base = rng.range(0.0, std::f64::consts::TAU);
        for i in 0..n.max(1) {
            let at = if i == 0 {
                target
            } else {
                let a = base + i as f64 / n.max(1) as f64 * std::f64::consts::TAU;
                let raw = [target[0] + 3.8 * a.cos(), target[1], target[2] + 3.8 * a.sin()];
                ground(cx, raw)
            };
            patches.push(Patch {
                at,
                active: false,
                active_left: 0,
            });
        }
        let total = tell::windup(rng, (value("rootsnare.fuse_seconds", 1.0, 0.2, 10.0) * 20.0) as i32 - 4, 6, 0.25).max(PALETTE.lock + 4);
        let coil_ticks = if enraged {
            value("rootsnare.coil_seconds_enraged", 0.7, 0.2, 10.0)
        } else {
            value("rootsnare.coil_seconds", 0.9, 0.2, 10.0)
        };
        let mut voices = Voices::default();
        voices.play(cx.position()?, SNARE_CALL);
        Some(Self {
            patches,
            coils: Vec::new(),
            focus,
            left: total,
            warned: false,
            damage: value("rootsnare.damage", 8.0, 0.0, 1000.0) as f32,
            radius: value("rootsnare.radius", 2.5, 1.0, 8.0),
            coil_ticks: ((coil_ticks * 20.0).round() as i32).max(4),
            snare_ticks: ((value("rootsnare.snare_seconds", 4.0, 0.5, 20.0) * 20.0).round() as i32).max(10),
            slow_ticks: ((value("rootsnare.slow_seconds", 1.8, 0.1, 10.0) * 20.0).round() as i32).max(5),
            voices,
            tick: 0,
        })
    }

    fn track(&mut self, cx: &Ctx<'_>) {
        let Some(target) = cx.aim_at(self.focus, 40.0) else { return };
        let at = ground(cx, target);
        if let Some(first) = self.patches.first_mut() {
            first.at = at;
        }
    }

    fn active_patches(&self) -> impl Iterator<Item = &Patch> {
        self.patches.iter().filter(|p| p.active && p.active_left > 0)
    }

    fn bind(&self, cx: &mut Ctx<'_>, entity: EntityRef, at: P, rng: &mut Rng) {
        let _ = Kind::Physical.hurt(cx.host, entity, self.damage, Some(cx.entity), Some(cx.entity));
        if let Some(key) = cx.host.effect_key("minecraft:slowness")
            && let Some(living) = cx.host.living(entity)
        {
            let active = mod_api::ActiveEffect::new(key, self.slow_ticks, 2, false, true, true);
            living.add_effect(cx.host, &active);
        }
        let _ = rng;
        Spikes::erupt(cx.host, cx.dimension, "minecraft:mangrove_roots", &[at], 2.2, 0.55, 2, 14, 10, rng);
        look::puff(
            cx.host,
            cx.level,
            &Look::block("minecraft:mud").spread(0.5, 0.25, 0.5).speed(0.2).count(12),
            shape::up(at, 0.3),
            Tier::Show,
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::SporeAir).spread(0.5, 0.8, 0.5).count(6),
            shape::up(at, 0.8),
            Tier::Show,
        );
    }
}

impl Attack for Rootsnare {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        // The fuse: patches are marked and the first one follows its prey until locked.
        if self.left > 0 {
            if self.left > PALETTE.lock {
                self.track(cx);
            }
            let radius = self.radius * 1.0;
            for patch in &self.patches {
                let pts = Mark::new(patch.at, radius, self.left, 0).points();
                PALETTE.draw(cx, &pts, self.left);
            }
            if !self.warned && self.left <= PALETTE.lock {
                self.warned = true;
                if let Some(first) = self.patches.first() {
                    sound::play(cx.host, cx.level, "block.roots.place", shape::up(first.at, 0.6), 2.0, 1.0, Tier::Danger);
                }
            }
            self.left -= 1;
            if self.left <= 0 {
                if let Some(first) = self.patches.first() {
                    let at = first.at;
                    self.voices.play(at, SNARE_CALL);
                }
                for patch in &mut self.patches {
                    patch.active = true;
                    patch.active_left = self.snare_ticks;
                }
            }
            self.voices.tick(cx.host, cx.level);
            return Progress::Running;
        }
        // Active patches: roots coil around whoever stands still inside them.
        let radius = self.radius;
        let active: Vec<P> = self.active_patches().map(|p| p.at).collect();
        if active.is_empty() {
            if self.patches.iter().any(|p| p.active) {
                return Progress::Done;
            }
            return Progress::Done;
        }
        // Draw the roots that are out: their ring is the patch boundary.
        for at in &active {
            let ring = shape::ring(shape::up(*at, 0.12), radius, 22, self.tick as f64 * 0.02);
            look::draw(cx.host, cx.level, &PALETTE.locked, &ring, Tier::Danger);
            if self.tick % 3 == 0 {
                for _ in 0..2 {
                    let p = shape::in_disc(*at, radius * 0.8, rng);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::block("minecraft:mud").spread(0.1, 0.05, 0.1).count(1),
                        shape::up(p, 0.15),
                        Tier::Ambient,
                    );
                }
            }
        }
        let fighters: Vec<(EntityRef, P)> = cx
            .fighter_entities(64.0)
            .into_iter()
            .filter_map(|e| Some((e, e.position(&*cx.host)?)))
            .collect();
        // Drop coils for anyone who left every patch.
        self.coils.retain(|coil| {
            fighters.iter().any(|(e, p)| {
                e.id() == coil.id
                    && active.iter().any(|at| {
                        shape::flat_distance(*p, *at) <= radius && (p[1] - at[1]).abs() <= 2.5
                    })
            })
        });
        for (entity, pos) in &fighters {
            let inside = active.iter().any(|at| {
                shape::flat_distance(*pos, *at) <= radius && (pos[1] - at[1]).abs() <= 2.5
            });
            if !inside {
                continue;
            }
            let index = if let Some(i) = self.coils.iter().position(|c| c.id == entity.id()) {
                i
            } else {
                self.coils.push(Coil {
                    id: entity.id(),
                    last: *pos,
                    coil: 0,
                    bound: false,
                });
                self.coils.len() - 1
            };
            let moved = shape::flat_distance(self.coils[index].last, *pos) > STILL_LIMIT;
            self.coils[index].last = *pos;
            if moved {
                if self.coils[index].coil > 0 && self.coils[index].bound {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::block("minecraft:mangrove_roots").spread(0.35, 0.15, 0.35).speed(0.1).count(8),
                        shape::up(*pos, 0.3),
                        Tier::Show,
                    );
                    self.voices.play(shape::up(*pos, 0.3), SNARE_SNAP);
                }
                self.coils[index].coil = 0;
                self.coils[index].bound = false;
            } else {
                self.coils[index].coil += 1;
                let frac = (self.coils[index].coil as f64 / self.coil_ticks as f64).clamp(0.0, 1.0);
                // Roots closing visibly around their feet.
                let ring = shape::ring(shape::up(*pos, 0.14), 1.5 * frac + 0.25, 12, self.tick as f64 * 0.15);
                look::draw(cx.host, cx.level, &PALETTE.locked, &ring, Tier::Danger);
                if self.coils[index].coil >= self.coil_ticks && !self.coils[index].bound {
                    self.coils[index].bound = true;
                    self.bind(cx, *entity, *pos, rng);
                    self.voices.play(shape::up(*pos, 0.4), SNARE_BIND);
                }
            }
        }
        // The patches wither.
        let mut any = false;
        for patch in &mut self.patches {
            if patch.active && patch.active_left > 0 {
                patch.active_left -= 1;
                any = true;
            }
        }
        self.voices.tick(cx.host, cx.level);
        if any {
            Progress::Running
        } else {
            Progress::Done
        }
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}

// --- Spore Bloom ----------------------------------------------------------------------------

const BLOOM_CALL: Score = &[
    hit(0, "block.fungus.place", 0.5, 3.0),
    roll(0, "block.shroomlight.place", 0.5, 2.5, 6, 5, 0.06),
    roll(16, "block.bubble_column.bubble_pop", 0.5, 3.0, 6, 3, 0.1),
];
const BLOOM_BURST: Score = &[
    hit(0, "block.honey_block.break", 0.5, 4.0),
    hit(0, "entity.generic.explode", 0.7, 3.0),
    hit(1, "block.mud.break", 0.5, 3.0),
    roll(3, "entity.bogged.ambient", 0.7, 2.0, 2, 6, 0.1),
];

struct Bloom {
    mark: Mark,
    cap: Option<Prop>,
    stem: Option<Prop>,
    grown: bool,
}

pub struct SporeBloom {
    blooms: Vec<Bloom>,
    damage: f32,
    voices: Voices,
    after: i32,
}

impl SporeBloom {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let range = value("spore_bloom.range", 28.0, 4.0, 64.0);
        let radius = value("spore_bloom.radius", 4.0, 1.5, 10.0);
        let first = cx.aim_at(focus, range)?;
        let mut spots = vec![ground(cx, first)];
        if enraged {
            let other = cx.fighters(range).into_iter().find(|p| shape::flat_distance(*p, first) > radius * 2.0).unwrap_or_else(|| {
                let a = rng.unit() * std::f64::consts::TAU;
                [first[0] + 7.0 * a.cos(), first[1], first[2] + 7.0 * a.sin()]
            });
            spots.push(ground(cx, other));
        }
        let mut voices = Voices::default();
        let mut blooms = Vec::new();
        for (i, at) in spots.into_iter().enumerate() {
            let wind = tell::windup(rng, 30, 8, 0.0) + PALETTE.lock + i as i32 * 12;
            voices.play(at, BLOOM_CALL);
            let stem = Prop::spawn(cx.host, cx.dimension, Body::Block("minecraft:mushroom_stem"), at, [rng.range(0.0, 90.0) as f32, 0.0], Pose::block([0.6, 0.01, 0.6]), Style::plain());
            let cap = Prop::spawn(cx.host, cx.dimension, Body::Block("minecraft:red_mushroom_block"), shape::up(at, 0.2), [rng.range(0.0, 90.0) as f32, 0.0], Pose::block([0.2, 0.1, 0.2]), Style::glowing(BILE as i32));
            blooms.push(Bloom { mark: Mark::new(at, radius, wind, 0), cap, stem, grown: false });
        }
        Some(Self { blooms, damage: value("spore_bloom.damage", 7.0, 0.0, 1000.0) as f32, voices, after: 10 })
    }
}

impl Attack for SporeBloom {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        let mut burst = Vec::new();
        for b in &mut self.blooms {
            if !b.grown {
                b.grown = true;
                let total = b.mark.total.min(59);
                if let Some(s) = &mut b.stem {
                    s.pose(cx.host, Pose::block([0.9, 2.6, 0.9]), total, Tier::Show);
                }
                if let Some(c) = &mut b.cap {
                    c.pose(cx.host, Pose::block([3.6, 1.2, 3.6]).moved([-1.8, 2.4, -1.8]), total, Tier::Show);
                }
            }
            let mut one = vec![b.mark];
            let landed = tell::tick_marks(cx, &PALETTE, &mut one);
            if let Some(m) = one.pop() {
                b.mark = m;
                if m.left % 4 == 0 {
                    look::puff(cx.host, cx.level, &Look::of(Pt::SporeAir).spread(1.8, 0.4, 1.8).count(6), shape::up(m.at, 3.4), Tier::Ambient);
                }
            }
            if !landed.is_empty() {
                burst.push(b.mark.at);
                b.mark.left = -1;
            }
        }
        for at in burst {
            let i = self.blooms.iter().position(|b| b.mark.left < 0 && b.mark.at == at).unwrap_or(0);
            let b = self.blooms.remove(i);
            let blow = Blow::new(self.damage, Kind::Soul).push(0.9, 0.5);
            strike::disc(cx, at, b.mark.radius, 4.0, blow, 0.55, None);
            for p in [b.cap, b.stem].into_iter().flatten() {
                p.remove(cx.host);
            }
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 2.5), &Blast { radius: 4.5, ..FEN_BLAST }, Tier::Show);
            stage::play(cx.host, cx.dimension, Shockwave::new(at, b.mark.radius + 2.0, 9, Look::of(Pt::SporeAir).count(3)).trail(Look::of(Pt::Composter)));
            stage::play(cx.host, cx.dimension, Column::new(at, 7.0, 1.6, 6, 14, Look::of(Pt::Spore).spread(0.6, 0.4, 0.6).count(2)));
            look::puff(cx.host, cx.level, &Look::dust(BILE, 3.0).spread(2.0, 1.5, 2.0).count(40), shape::up(at, 2.0), Tier::Show);
            Debris::burst(cx.host, cx.dimension, "minecraft:red_mushroom_block", shape::up(at, 2.0), 6, 0.55, 0.5, rng);
            self.voices.play(at, BLOOM_BURST);
        }
        self.voices.tick(cx.host, cx.level);
        if self.blooms.is_empty() {
            self.after -= 1;
            if self.after <= 0 {
                return Progress::Done;
            }
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for b in self.blooms.drain(..) {
            for p in [b.cap, b.stem].into_iter().flatten() {
                p.remove(host);
            }
        }
    }
}

// --- Drowning Shot --------------------------------------------------------------------------

const SHOT_LENGTH: f64 = 26.0;
const SHOT_HALF: f64 = 1.3;

const DRAW: Score = &[
    hit(0, "item.crossbow.loading_start", 0.5, 4.0),
    roll(0, "block.bubble_column.whirlpool_inside", 0.5, 3.0, 8, 4, 0.06),
    roll(8, "item.crossbow.loading_middle", 0.5, 3.0, 3, 8, 0.1),
    hit(14, "item.goat_horn.sound.6", 0.5, 4.0),
];
const LOOSED: Score = &[
    hit(0, "item.crossbow.shoot", 0.5, 5.0),
    hit(0, "item.trident.riptide_3", 0.5, 4.0),
    hit(1, "entity.generic.splash", 0.5, 4.0),
    hit(4, "entity.player.splash.high_speed", 0.5, 4.0),
    hit(6, "block.mud.break", 0.5, 3.0),
];

pub struct DrowningShot {
    focus: Option<u32>,
    arrow: Option<Prop>,
    from: P,
    dir: [f64; 2],
    left: i32,
    flight: i32,
    damage: f32,
    voices: Voices,
}

impl DrowningShot {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>) -> Option<Self> {
        let target = cx.aim_at(focus, value("drowning_shot.range", 30.0, 4.0, 64.0))?;
        let me = cx.position()?;
        let dir = shape::flat_dir(me, target);
        let eyes = cx.eyes()?;
        let arrow = Prop::spawn(cx.host, cx.dimension, Body::Item("minecraft:arrow"), shape::ahead(eyes, dir, 1.5), [shape::yaw_of(dir), 90.0], arrow_pose(0.2), Style::glowing(MOSS as i32).glide(2));
        let mut voices = Voices::default();
        voices.play(eyes, DRAW);
        stage::play(cx.host, cx.dimension, Vortex { center: shape::up(me, 0.5), radius: 4.0, height: 2.0, ticks: 34, arms: 5, inward: true, look: Look::of(Pt::Splash).count(3), t: 0 });
        Some(Self { focus, arrow, from: ground(cx, me), dir, left: tell::windup(rng, 30, 10, 0.2) + PALETTE.lock, flight: -1, damage: value("drowning_shot.damage", 13.0, 0.0, 1000.0) as f32, voices })
    }
}

impl Attack for DrowningShot {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        if self.left > 0 {
            if self.left > PALETTE.lock
                && let (Some(me), Some(target)) = (cx.position(), cx.aim_at(self.focus, 48.0))
            {
                self.dir = shape::flat_dir(me, target);
                self.from = ground(cx, me);
            }
            let pts = shape::strip(shape::up(self.from, 0.1), self.dir, SHOT_LENGTH, SHOT_HALF, 22, 4);
            PALETTE.draw(cx, &pts, self.left);
            if let (Some(a), Some(eyes)) = (&mut self.arrow, cx.eyes()) {
                if self.left % 6 == 0 || self.left == PALETTE.lock {
                    a.pose(cx.host, arrow_pose(5.0), 20, Tier::Show);
                }
                a.glide(cx.host, shape::ahead(eyes, self.dir, 1.6), Some([shape::yaw_of(self.dir), 90.0]));
            }
            if let Some(eyes) = cx.eyes()
                && self.left % 2 == 0
            {
                look::puff(cx.host, cx.level, &Look::of(Pt::Bubble).spread(0.6, 0.6, 0.6).count(6), shape::ahead(eyes, self.dir, 1.6), Tier::Show);
            }
            if self.left == PALETTE.lock {
                sound::play(cx.host, cx.level, "block.conduit.activate", self.from, 3.0, 0.6, Tier::Danger);
            }
            self.left -= 1;
            if self.left == 0 {
                let blow = Blow::new(self.damage, Kind::Physical).push(1.6, 0.6);
                strike::lane(cx, self.from, self.dir, SHOT_LENGTH, SHOT_HALF, 3.0, blow, None);
                let end = shape::ahead(self.from, self.dir, SHOT_LENGTH);
                stage::play(cx.host, cx.dimension, Beam { from: shape::up(self.from, 1.2), to: shape::up(end, 1.2), ticks: 8, look: Look::of(Pt::Splash).spread(0.4, 0.4, 0.4).count(3), density: 3.0, t: 0 });
                stage::play(cx.host, cx.dimension, Beam { from: shape::up(self.from, 1.0), to: shape::up(end, 1.0), ticks: 5, look: Look::dust(BILE, 2.0), density: 2.0, t: 0 });
                for k in 0..6 {
                    let at = shape::ahead(self.from, self.dir, SHOT_LENGTH * (k as f64 + 0.5) / 6.0);
                    stage::later(cx.host, cx.dimension, k, Column::new(at, 4.0, 0.6, 3, 4, Look::of(Pt::Splash).spread(0.2, 0.4, 0.2).count(4)));
                }
                impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(end, 0.5), &Blast { radius: 5.0, centre: "minecraft:explosion_emitter", ..FEN_BLAST }, Tier::Show);
                Debris::burst(cx.host, cx.dimension, "minecraft:mud", end, 6, 0.55, 0.4, rng);
                self.voices.play(self.from, LOOSED);
                self.flight = 0;
            }
        } else if self.flight >= 0 {
            self.flight += 1;
            let k = (self.flight as f64 / 4.0).min(1.0);
            if let Some(a) = &self.arrow {
                a.glide(cx.host, shape::up(shape::ahead(self.from, self.dir, SHOT_LENGTH * k), 1.2), Some([shape::yaw_of(self.dir), 90.0]));
            }
            if self.flight == 16 {
                if let Some(a) = self.arrow.take() {
                    stage::play(cx.host, cx.dimension, Keyframed::new(a, vec![(10, arrow_pose(0.01))], 0));
                }
                return Progress::Done;
            }
        }
        self.voices.tick(cx.host, cx.level);
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(a) = self.arrow.take() {
            a.remove(host);
        }
    }
}
