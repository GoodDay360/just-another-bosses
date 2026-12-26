//! The Gale Breeze's moves.
//!
//! - **Cyclone Lanes** (the signature — **Wind Currents**): lanes are drawn across its target,
//!   then a tornado tears down each one. Its gust **launches** whoever it touches upward and
//!   **marks where they will land**: a ring appears on the ground where the victim stood and
//!   bursts a moment later (physical, blockable) — steer off the mark in the air or raise a
//!   shield. Two tornadoes (three in its second wind).
//! - **Downburst**: a ring under each fighter; the sky slams down into it (physical; a shield
//!   held up holds).
//! - **Gale Crescents**: a wedge of ground from the Breeze toward its target; a crescent of wind
//!   rolls out across it (physical). Three wedges, fanned, in its second wind.
//! - **Eye of the Storm** (second wind only): it rises into a storm that drags the fight toward
//!   it, lightning walking the edge, over a marked ring around it; then the storm bursts.
//!   Walk out against the wind.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Beam, Column, Debris, Shockwave, Slash};
use crate::common::cine::tell::{self, Mark, Voices};
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::kit::{PALETTE, SKY, STORM, WIND_BLAST};

pub const CONFIG: &str = "\
[cyclone_lanes]
# Tornadoes tear down marked lanes across the target (three in its second wind). A tornado
# launches whoever it touches upward (`updraft`) and marks their landing spot: a ring that
# bursts after `land_wait_ticks` for `land_damage` physical.
range = 28.0
damage = 9.0
updraft = 1.3
land_radius = 2.3
land_damage = 10.0
land_wait_ticks = 20

[downburst]
# The sky slams into a ring under each fighter.
range = 32.0
damage = 11.5
radius = 3.3

[gale_crescents]
# A crescent of wind rolls across a marked wedge (three wedges in its second wind).
range = 18.0
damage = 10.5

[eye_of_the_storm]
# Second wind only: it drags the fight in, then bursts. Walk out of the ring.
damage = 15.0
radius = 7.5
";

fn value(key: &str, default: f64, lo: f64, hi: f64) -> f64 {
    config::current(super::NAME).ranged(key, default, lo, hi)
}

fn ground(cx: &Ctx<'_>, at: P) -> P {
    cx.ground_below(shape::up(at, 1.0), 3.0, 8.0).unwrap_or(at)
}

/// A tornado's body at `at` (its foot), for `tick` (it turns).
fn draw_tornado(cx: &mut Ctx<'_>, at: P, radius: f64, tick: i32) {
    let spin = tick as f64 * 0.7;
    let mut pts = Vec::new();
    for k in 0..3 {
        let phase = spin + k as f64 * 2.09;
        for i in 0..10 {
            let h = i as f64 * 0.55;
            let r = radius * (0.35 + h / 5.5);
            let a = phase + h * 1.3;
            pts.push([at[0] + r * a.cos(), at[1] + h, at[2] + r * a.sin()]);
        }
    }
    look::draw(cx.host, cx.level, &Look::of(Pt::Cloud), &pts, Tier::Show);
    let core = shape::helix(at, radius * 0.3, 5.0, 2.0, -spin, 10);
    look::draw(cx.host, cx.level, &Look::dust(STORM, 1.5), &core, Tier::Show);
    look::puff(cx.host, cx.level, &Look::of(Pt::Gust).spread(0.5, 0.1, 0.5), at, Tier::Show);
    look::puff(cx.host, cx.level, &Look::block("minecraft:tuff").spread(radius * 0.6, 0.1, radius * 0.6).speed(0.2).count(4), at, Tier::Ambient);
}

// --- Cyclone Lanes --------------------------------------------------------------------------

const CYCLONE_LENGTH: f64 = 19.0;
const CYCLONE_RADIUS: f64 = 2.05;
/// Blocks a tornado travels each tick.
const CYCLONE_SPEED: f64 = 0.55;

const CYCLONE_CALL: Score = &[
    hit(0, "entity.breeze.inhale", 0.5, 4.0),
    roll(0, "entity.breeze.whirl", 0.6, 3.0, 6, 5, 0.06),
    hit(10, "item.goat_horn.sound.0", 0.7, 2.5),
];
const CYCLONE_GO: Score = &[hit(0, "entity.breeze.wind_burst", 0.6, 3.0), roll(0, "item.elytra.flying", 0.7, 1.5, 1, 1, 0.0)];

struct Cyclone {
    from: P,
    dir: [f64; 2],
    left: i32,
    /// Distance travelled along the lane once released (from `CYCLONE_RADIUS`).
    along: f64,
    struck: Vec<u32>,
}

/// A wind current's landing mark: where a launched fighter will come down.
struct Landing {
    at: P,
    left: i32,
}

pub struct CycloneLanes {
    cyclones: Vec<Cyclone>,
    landings: Vec<Landing>,
    damage: f32,
    updraft: f64,
    land_radius: f64,
    land_damage: f32,
    land_wait: i32,
    voices: Voices,
    tick: i32,
}

impl CycloneLanes {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let target = cx.aim_at(focus, value("cyclone_lanes.range", 28.0, 4.0, 64.0))?;
        let me = cx.position()?;
        let toward = shape::flat_dir(me, target);
        let n = if enraged { 3 } else { 2 };
        let mut cyclones = Vec::new();
        for i in 0..n {
            // Across the line to the target, each at its own slant, crossing near the target.
            let slant = std::f64::consts::FRAC_PI_2 + rng.range(-0.5, 0.5) + i as f64 * 0.9;
            let dir = shape::turn(toward, slant);
            let mid = shape::ahead(target, toward, rng.range(-2.0, 2.0));
            let from = ground(cx, shape::ahead(mid, dir, -CYCLONE_LENGTH / 2.0));
            let left = tell::windup(rng, 18, 5, 0.0) + PALETTE.lock + i * 12;
            cyclones.push(Cyclone { from, dir, left, along: CYCLONE_RADIUS, struck: Vec::new() });
        }
        let mut voices = Voices::default();
        voices.play(cx.eyes()?, CYCLONE_CALL);
        Some(Self {
            cyclones,
            landings: Vec::new(),
            damage: value("cyclone_lanes.damage", 9.0, 0.0, 1000.0) as f32,
            updraft: value("cyclone_lanes.updraft", 1.3, 0.0, 4.0),
            land_radius: value("cyclone_lanes.land_radius", 2.3, 0.5, 6.0),
            land_damage: value("cyclone_lanes.land_damage", 10.0, 0.0, 1000.0) as f32,
            land_wait: value("cyclone_lanes.land_wait_ticks", 20.0, 6.0, 80.0) as i32,
            voices,
            tick: 0,
        })
    }
}

impl Attack for CycloneLanes {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let blow = Blow::new(self.damage, Kind::Physical).push(0.4, self.updraft);
        let mut go = Vec::new();
        let mut launched: Vec<P> = Vec::new();
        for c in &mut self.cyclones {
            if c.left > 0 {
                if c.left < 50 {
                    let pts = shape::strip(shape::up(c.from, 0.1), c.dir, CYCLONE_LENGTH, CYCLONE_RADIUS, 16, 4);
                    PALETTE.draw(cx, &pts, c.left);
                }
                c.left -= 1;
                if c.left == 0 {
                    go.push(c.from);
                }
                continue;
            }
            if c.along > CYCLONE_LENGTH - CYCLONE_RADIUS {
                continue;
            }
            let at = shape::ahead(c.from, c.dir, c.along);
            draw_tornado(cx, at, CYCLONE_RADIUS, self.tick);
            for (entity, _) in strike::within(cx, at, CYCLONE_RADIUS, 5.0) {
                if !c.struck.contains(&entity.id()) {
                    c.struck.push(entity.id());
                    if strike::land(cx, entity, at, blow, None)
                        && let Some(pos) = entity.position(&*cx.host)
                    {
                        // The gust takes it off the ground: mark where it will land.
                        launched.push(ground(cx, pos));
                    }
                }
            }
            if self.tick % 5 == 0 {
                sound::play(cx.host, cx.level, "entity.breeze.whirl", at, 2.5, 0.6, Tier::Show);
            }
            c.along += CYCLONE_SPEED;
        }
        for at in go {
            self.voices.play(at, CYCLONE_GO);
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 0.5), &WIND_BLAST, Tier::Show);
        }
        for at in launched {
            self.landings.push(Landing {
                at,
                left: self.land_wait.max(6),
            });
        }
        // The landing marks: where the current will set them down.
        let mut burst = Vec::new();
        for landing in &mut self.landings {
            let ring = shape::ring(shape::up(landing.at, 0.12), self.land_radius, 20, self.tick as f64 * 0.08);
            PALETTE.draw(cx, &ring, landing.left);
            let inner = shape::ring(shape::up(landing.at, 0.12), 0.4, 8, -(self.tick as f64) * 0.1);
            look::draw(cx.host, cx.level, &Look::dust(STORM, 1.4), &inner, Tier::Show);
            landing.left -= 1;
            if landing.left <= 0 {
                burst.push(landing.at);
            }
        }
        self.landings.retain(|l| l.left > 0);
        for at in burst {
            let blow = Blow::new(self.land_damage, Kind::Physical).push(0.5, 0.3);
            strike::disc(cx, at, self.land_radius, 3.0, blow, 0.5, None);
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 0.4), &WIND_BLAST, Tier::Show);
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::Cloud).spread(self.land_radius * 0.6, 0.4, self.land_radius * 0.6).count(10),
                shape::up(at, 0.4),
                Tier::Show,
            );
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::Gust).spread(self.land_radius * 0.6, 0.2, self.land_radius * 0.6).speed(0.1).count(8),
                shape::up(at, 0.3),
                Tier::Show,
            );
            sound::play(cx.host, cx.level, "entity.breeze.wind_burst", shape::up(at, 0.5), 2.2, 0.7, Tier::Danger);
        }
        self.voices.tick(cx.host, cx.level);
        if self.cyclones.iter().all(|c| c.left == 0 && c.along > CYCLONE_LENGTH - CYCLONE_RADIUS)
            && self.landings.is_empty()
        {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}

// --- Downburst ------------------------------------------------------------------------------

const BURST_CALL: Score = &[
    hit(0, "entity.breeze.charge", 0.5, 4.0),
    roll(4, "entity.breeze.idle_air", 0.6, 3.0, 4, 5, 0.1),
    hit(18, "item.trident.thunder", 0.8, 2.0),
];
const BURST_HIT: Score = &[hit(0, "entity.wind_charge.wind_burst", 0.5, 4.0), hit(0, "entity.breeze.land", 0.5, 3.0), hit(1, "block.tuff.break", 0.5, 3.0)];

pub struct Downburst {
    marks: Vec<Mark>,
    damage: f32,
    voices: Voices,
    after: i32,
}

impl Downburst {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let range = value("downburst.range", 32.0, 4.0, 64.0);
        let radius = value("downburst.radius", 3.3, 1.0, 6.0);
        let first = cx.aim_at(focus, range)?;
        let mut spots = vec![first];
        spots.extend(cx.fighters(range).into_iter().filter(|p| shape::flat_distance(*p, first) > radius * 2.0).take(2));
        if enraged {
            for _ in 0..2 {
                let a = rng.unit() * std::f64::consts::TAU;
                spots.push([first[0] + 6.0 * a.cos(), first[1], first[2] + 6.0 * a.sin()]);
            }
        }
        let marks = spots
            .into_iter()
            .enumerate()
            .map(|(i, p)| Mark::new(ground(cx, p), radius, tell::windup(rng, 20, 5, 0.2) + PALETTE.lock + i as i32 * 4, 0))
            .collect();
        let mut voices = Voices::default();
        voices.play(cx.eyes()?, BURST_CALL);
        Some(Self { marks, damage: value("downburst.damage", 11.5, 0.0, 1000.0) as f32, voices, after: 4 })
    }
}

impl Attack for Downburst {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        for m in &self.marks {
            if m.left == 5 {
                stage::play(cx.host, cx.dimension, Beam { from: shape::up(m.at, 18.0), to: shape::up(m.at, 0.2), ticks: 5, look: Look::of(Pt::Cloud).spread(0.3, 0.3, 0.3).count(2), density: 2.0, t: 0 });
            }
            if m.left % 3 == 0 {
                look::puff(cx.host, cx.level, &Look::of(Pt::Gust), shape::up(m.at, 6.0 + m.left as f64 * 0.3), Tier::Ambient);
            }
        }
        for m in tell::tick_marks(cx, &PALETTE, &mut self.marks) {
            let blow = Blow::new(self.damage, Kind::Physical).push(1.2, 0.15);
            let from = shape::up(m.at, 8.0);
            for (entity, _) in strike::within(cx, m.at, m.radius, 4.0) {
                strike::land(cx, entity, from, blow, None);
            }
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(m.at, 0.3), &WIND_BLAST, Tier::Show);
            stage::play(cx.host, cx.dimension, Shockwave::new(m.at, m.radius + 2.5, 7, Look::of(Pt::Cloud).count(2)).trail(Look::block("minecraft:tuff").count(2)));
            look::puff(cx.host, cx.level, &Look::dust(SKY, 2.0).spread(m.radius * 0.5, 0.2, m.radius * 0.5).count(20), shape::up(m.at, 0.3), Tier::Show);
            Debris::burst(cx.host, cx.dimension, "minecraft:tuff", m.at, 3, 0.45, 0.35, rng);
            self.voices.play(m.at, BURST_HIT);
        }
        self.voices.tick(cx.host, cx.level);
        if self.marks.is_empty() {
            self.after -= 1;
            if self.after <= 0 {
                return Progress::Done;
            }
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}

// --- Gale Crescents -------------------------------------------------------------------------

const WEDGE_WIDTH: f64 = 1.5;
const CRESCENT_TICKS: i32 = 6;

const CRESCENT_CALL: Score = &[hit(0, "entity.breeze.charge", 0.6, 3.5), roll(0, "entity.breeze.whirl", 0.8, 2.5, 4, 4, 0.1)];
const CRESCENT_GO: Score = &[
    hit(0, "entity.player.attack.sweep", 0.5, 4.0),
    hit(0, "entity.breeze.shoot", 0.5, 4.0),
    hit(2, "entity.wind_charge.wind_burst", 0.7, 3.0),
];

pub struct GaleCrescents {
    focus: Option<u32>,
    apex: P,
    dirs: Vec<[f64; 2]>,
    offsets: Vec<f64>,
    reach: f64,
    left: i32,
    t: i32,
    struck: Vec<u32>,
    damage: f32,
    voices: Voices,
}

impl GaleCrescents {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let reach = value("gale_crescents.range", 18.0, 4.0, 40.0);
        cx.aim_at(focus, reach * 1.6)?;
        let offsets = if enraged { vec![-1.65, 0.0, 1.65] } else { vec![0.0] };
        let mut voices = Voices::default();
        voices.play(cx.eyes()?, CRESCENT_CALL);
        let mut me = Self { focus, apex: cx.position()?, dirs: Vec::new(), offsets, reach, left: tell::windup(rng, 17, 7, 0.25) + PALETTE.lock, t: -1, struck: Vec::new(), damage: value("gale_crescents.damage", 10.5, 0.0, 1000.0) as f32, voices };
        me.aim(cx);
        Some(me)
    }

    fn aim(&mut self, cx: &Ctx<'_>) {
        let (Some(me), Some(target)) = (cx.position(), cx.aim_at(self.focus, self.reach * 2.0)) else { return };
        self.apex = ground(cx, me);
        let toward = shape::flat_dir(me, target);
        self.dirs = self.offsets.iter().map(|o| shape::turn(toward, *o)).collect();
    }
}

impl Attack for GaleCrescents {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        if self.left > 0 {
            if self.left > PALETTE.lock {
                self.aim(cx);
            }
            for d in self.dirs.clone() {
                let pts = shape::wedge(shape::up(self.apex, 0.1), d, self.reach, WEDGE_WIDTH, 30);
                PALETTE.draw(cx, &pts, self.left);
            }
            self.left -= 1;
            if self.left == 0 {
                self.t = 0;
                self.voices.play(self.apex, CRESCENT_GO);
                for d in self.dirs.clone() {
                    let from = shape::turn(d, -WEDGE_WIDTH / 2.0);
                    for k in 0..3 {
                        stage::play(cx.host, cx.dimension, Slash { center: shape::up(self.apex, 1.0 + k as f64 * 0.4), radius: 3.0 + k as f64 * 4.0, from, sweep: WEDGE_WIDTH, ticks: 3 + k, look: Look::of(Pt::SweepAttack), depth: 1, t: 0 });
                    }
                }
            }
        } else {
            let r0 = 1.0 + (self.reach - 1.0) * (self.t as f64 / CRESCENT_TICKS as f64);
            let r1 = 1.0 + (self.reach - 1.0) * ((self.t + 1) as f64 / CRESCENT_TICKS as f64);
            let blow = Blow::new(self.damage, Kind::Physical).push(1.4, 0.35);
            for d in self.dirs.clone() {
                // The crescent's front this tick.
                let arc = shape::arc(shape::up(self.apex, 0.6), r1, d, WEDGE_WIDTH, (r1 * 1.2) as usize + 5);
                look::draw(cx.host, cx.level, &Look::of(Pt::Cloud).speed(0.01), &arc, Tier::Show);
                look::draw(cx.host, cx.level, &Look::dust(SKY, 2.0), &shape::arc(shape::up(self.apex, 1.2), r1 - 0.4, d, WEDGE_WIDTH, (r1 * 0.8) as usize + 4), Tier::Show);
                for (entity, at) in strike::within(cx, self.apex, r1, 4.0) {
                    let dist = shape::flat_distance(at, self.apex);
                    let off = {
                        let to = shape::flat_dir(self.apex, at);
                        (to[0] * d[0] + to[1] * d[1]).clamp(-1.0, 1.0).acos()
                    };
                    if dist >= r0 - 0.5 && off <= WEDGE_WIDTH / 2.0 && !self.struck.contains(&entity.id()) {
                        self.struck.push(entity.id());
                        strike::land(cx, entity, self.apex, blow, None);
                    }
                }
            }
            self.t += 1;
            if self.t >= CRESCENT_TICKS + 4 {
                return Progress::Done;
            }
        }
        self.voices.tick(cx.host, cx.level);
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}

// --- Eye of the Storm -----------------------------------------------------------------------

const RISE: i32 = 11;
const STORM_TICKS: i32 = 46;
const DRAG: f64 = 0.045;

const STORM_SCORE: Score = &[
    hit(0, "entity.breeze.inhale", 0.5, 5.0),
    hit(0, "item.goat_horn.sound.6", 0.5, 4.0),
    roll(4, "entity.breeze.whirl", 0.5, 4.0, 16, 4, 0.03),
    roll(10, "item.elytra.flying", 0.5, 3.0, 2, 24, 0.2),
    roll(20, "entity.lightning_bolt.thunder", 0.9, 1.5, 3, 12, 0.05),
];
const STORM_BURST: Score = &[
    hit(0, "entity.wind_charge.wind_burst", 0.5, 5.0),
    hit(0, "entity.generic.explode", 0.6, 4.0),
    hit(1, "entity.breeze.wind_burst", 0.5, 5.0),
    hit(2, "entity.lightning_bolt.thunder", 0.6, 3.0),
];

pub struct EyeOfTheStorm {
    ground: P,
    mark: Mark,
    t: i32,
    damage: f32,
    voices: Voices,
}

impl EyeOfTheStorm {
    pub fn start(cx: &mut Ctx<'_>, _rng: &mut Rng) -> Option<Self> {
        if cx.fighters(32.0).is_empty() && cx.target().is_none() {
            return None;
        }
        let ground = ground(cx, cx.position()?);
        let radius = value("eye_of_the_storm.radius", 7.5, 2.0, 14.0);
        let mut voices = Voices::default();
        voices.play(shape::up(ground, 3.0), STORM_SCORE);
        Some(Self { ground, mark: Mark::new(ground, radius, STORM_TICKS, 0), t: 0, damage: value("eye_of_the_storm.damage", 15.0, 0.0, 1000.0) as f32, voices })
    }
}

impl Attack for EyeOfTheStorm {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        let t = self.t;
        self.t += 1;
        let height = 3.0 * shape::ease((t as f64 / RISE as f64).min(1.0));
        if t <= RISE + STORM_TICKS {
            cx.entity.teleport_to(cx.host, shape::up(self.ground, height), None);
        }
        if t >= RISE && self.mark.left > 0 {
            let mut one = vec![self.mark];
            let landed = tell::tick_marks(cx, &PALETTE, &mut one);
            if let Some(m) = one.pop() {
                self.mark = m;
            }
            // The storm: a funnel around it, the fight dragged in.
            if t % 2 == 0 {
                let funnel = shape::helix(self.ground, self.mark.radius * 1.4, 9.0, 3.0, t as f64 * 0.3, 36);
                look::draw(cx.host, cx.level, &Look::of(Pt::Cloud).count(1), &funnel, Tier::Show);
                let inner = shape::helix(self.ground, self.mark.radius * 0.7, 9.0, 3.0, -(t as f64) * 0.4, 20);
                look::draw(cx.host, cx.level, &Look::dust(STORM, 1.8), &inner, Tier::Show);
            }
            for (entity, at) in strike::within(cx, self.ground, 20.0, 8.0) {
                let toward = shape::flat_dir(at, self.ground);
                entity.push(cx.host, [toward[0] * DRAG, 0.0, toward[1] * DRAG]);
            }
            if t % 9 == 0 {
                // Lightning walks the storm's outer edge: flash and thunder, harmless.
                let a = rng.unit() * std::f64::consts::TAU;
                let r = self.mark.radius + 5.0 + rng.unit() * 4.0;
                let at = [self.ground[0] + r * a.cos(), self.ground[1], self.ground[2] + r * a.sin()];
                let spot = ground(cx, at);
                cx.level.strike_lightning(cx.host, spot, true);
            }
            if !landed.is_empty() {
                let blow = Blow::new(self.damage, Kind::Physical).push(2.0, 0.6);
                strike::disc(cx, self.ground, self.mark.radius, 6.0, blow, 0.5, None);
                impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(self.ground, 1.0), &Blast { radius: 8.5, ..WIND_BLAST }, Tier::Show);
                stage::play(cx.host, cx.dimension, Shockwave::new(self.ground, self.mark.radius + 8.0, 14, Look::of(Pt::Cloud).count(3)).trail(Look::of(Pt::Gust)));
                stage::play(cx.host, cx.dimension, Shockwave::new(self.ground, self.mark.radius + 3.0, 9, PALETTE.locked));
                stage::play(cx.host, cx.dimension, Column::new(self.ground, 18.0, 1.2, 4, 10, Look::of(Pt::Cloud).spread(0.4, 0.8, 0.4)));
                Debris::burst(cx.host, cx.dimension, "minecraft:tuff", self.ground, 8, 0.8, 0.45, rng);
                self.voices.play(self.ground, STORM_BURST);
            }
        }
        if self.mark.left <= 0 && t > RISE + STORM_TICKS {
            let k = ((t - RISE - STORM_TICKS) as f64 / 8.0).min(1.0);
            cx.entity.teleport_to(cx.host, shape::up(self.ground, 3.0 * (1.0 - k)), None);
            if t > RISE + STORM_TICKS + 18 {
                return Progress::Done;
            }
        }
        self.voices.tick(cx.host, cx.level);
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
