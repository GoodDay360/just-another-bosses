//! The Fuse Creeper's moves.
//!
//! - **Fuse**: it lights its own fuse and swells: a ring closes around its whole body, then a
//!   quick self-blast (physical; a shield facing it holds). Its own blast feeds its fuse.
//! - **Chain Blast**: a zigzag of gunpowder is drawn on the ground toward its target; a spark
//!   runs along it and each stretch goes off a beat after the spark passes (physical), each
//!   blast feeding its fuse.
//! - **Shrapnel Bloom**: it hisses, swelling; wedges fan out from it (gaps between them), and
//!   it blasts stone along each (physical). Five wedges in its second wind.
//! - **The Last Fuse** (second wind only): it climbs on a column of smoke, lightning finds
//!   marked rings under the fighters, then it drops into a marked crater with everything it has.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Score, hit, roll};
use crate::common::cine::stage::{self, Column, Debris, Shockwave};
use crate::common::cine::tell::{self, Mark, Voices};
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::fuse;
use super::kit::{BIG_BOOM, BOOM, CHARGE, FLASH, GREEN, PALETTE};

pub const CONFIG: &str = "\
[fuse]
# A quick self-detonation: a ring closes around its body, then a blast (physical, blockable).
damage = 16.0
radius = 7.5
# Its own fuse: how long it burns, how much its own blasts shorten it, and the blast when it runs out.
seconds = 6.0
charge_seconds = 1.5
grace_seconds = 0.5
knockback_speed = 0.32
detonate_damage = 15.0
detonate_radius = 9.5

[chain_blast]
# A spark runs along a marked zigzag of powder; each stretch goes off as it passes.
range = 26.0
damage = 11.0

[shrapnel_bloom]
# Stone blasted along wedges fanned around it; stand in a gap.
damage = 13.0
reach = 13.5

[last_fuse]
# Second wind only: lightning on marked rings under the fighters, then a crater it drops into.
lightning_damage = 10.0
damage = 16.0
radius = 8.5
";

fn value(key: &str, default: f64, lo: f64, hi: f64) -> f64 {
    config::current(super::NAME).ranged(key, default, lo, hi)
}

fn ground(cx: &Ctx<'_>, at: P) -> P {
    cx.ground_below(shape::up(at, 1.0), 3.0, 8.0).unwrap_or(at)
}

// --- Fuse -----------------------------------------------------------------------------------

const LIGHT_FUSE: Score = &[
    hit(0, "entity.creeper.primed", 0.5, 5.0),
    roll(0, "entity.tnt.primed", 0.5, 3.5, 4, 5, 0.12),
    hit(12, "item.goat_horn.sound.1", 0.55, 3.5),
];
const FUSE_BOOM: Score = &[
    hit(0, "entity.generic.explode", 0.5, 5.5),
    hit(0, "block.stone.break", 0.5, 4.0),
    roll(2, "block.gravel.break", 0.5, 3.5, 5, 2, 0.08),
];

pub struct FuseBlast {
    center: P,
    radius: f64,
    damage: f32,
    left: i32,
    total: i32,
    locked: bool,
    voices: Voices,
    tail: i32,
    done: bool,
    tick: i32,
}

impl FuseBlast {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng) -> Option<Self> {
        let center = ground(cx, cx.position()?);
        let left = tell::windup(rng, 15, 5, 0.2) + PALETTE.lock;
        let mut voices = Voices::default();
        voices.play(shape::up(center, 1.0), LIGHT_FUSE);
        Some(Self {
            center,
            radius: value("fuse.radius", 7.5, 2.5, 12.0),
            damage: value("fuse.damage", 16.0, 0.0, 1000.0) as f32,
            left,
            total: left,
            locked: false,
            voices,
            tail: 4,
            done: false,
            tick: 0,
        })
    }
}

impl Attack for FuseBlast {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        if self.done {
            self.tail -= 1;
            self.voices.tick(cx.host, cx.level);
            if self.tail <= 0 {
                return Progress::Done;
            }
            return Progress::Running;
        }
        if let Some(me) = cx.position() {
            self.center = ground(cx, me);
        }
        let pts = crate::common::cine::shape::ring(shape::up(self.center, 0.12), self.radius, 34, 0.0);
        let grow = 1.0 - (self.left - 1).max(0) as f64 / self.total.max(1) as f64;
        let mut ring = pts;
        ring.extend(crate::common::cine::shape::ring(shape::up(self.center, 0.12), (self.radius * grow).max(0.25), 20, self.left as f64 * 0.12));
        PALETTE.draw(cx, &ring, self.left);
        if self.tick % 3 == 0 {
            look::puff(cx.host, cx.level, &Look::dust(FLASH, 2.2).spread(0.5, 0.8, 0.5).count(6), shape::up(self.center, 1.0), Tier::Show);
        }
        if self.left == PALETTE.lock && !self.locked {
            self.locked = true;
            crate::common::cine::sound::play(cx.host, cx.level, "entity.creeper.primed", shape::up(self.center, 1.0), 3.0, 1.3, Tier::Danger);
        }
        self.left -= 1;
        if self.left <= 0 {
            self.done = true;
            self.tail = 4;
            let blow = Blow::new(self.damage, Kind::Physical).push(1.5, 0.5);
            strike::disc(cx, self.center, self.radius, 4.0, blow, 0.55, None);
            impact::flash(cx.host, cx.level, shape::up(self.center, 1.0), FLASH, Tier::Show);
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(self.center, 0.6), &BIG_BOOM, Tier::Show);
            stage::play(cx.host, cx.dimension, Shockwave::new(self.center, self.radius + 4.0, 13, Look::of(Pt::LargeSmoke).speed(0.03)).trail(Look::block("minecraft:coarse_dirt").count(2)));
            stage::play(cx.host, cx.dimension, Shockwave::new(self.center, self.radius + 1.5, 9, Look::dust(GREEN, 2.2)));
            Debris::burst(cx.host, cx.dimension, "minecraft:mossy_cobblestone", shape::up(self.center, 0.5), 8, 0.7, 0.42, rng);
            crate::common::cine::sound::play(cx.host, cx.level, "entity.generic.explode", shape::up(self.center, 0.5), 3.8, 0.6, Tier::Danger);
            self.voices.play(shape::up(self.center, 0.5), FUSE_BOOM);
            // Its own blast feeds its fuse.
            fuse::charge(cx, fuse::charge_ticks());
        }
        self.voices.tick(cx.host, cx.level);
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}

// --- Chain Blast ----------------------------------------------------------------------------

const LINE_HALF: f64 = 1.3;
const SPARK_SPEED: f64 = 1.05;
/// Ticks between the spark passing a stretch and the stretch going off.
const FUSE_DELAY: i32 = 5;

const LIGHT: Score = &[hit(0, "item.flintandsteel.use", 0.5, 4.0), hit(0, "entity.tnt.primed", 0.5, 3.0), roll(2, "block.fire.ambient", 0.8, 2.0, 8, 4, 0.05)];

struct Stretch {
    from: P,
    dir: [f64; 2],
    length: f64,
    /// Ticks to its blast once the spark has passed (None while it hasn't).
    fuse: Option<i32>,
}

pub struct ChainBlast {
    stretches: Vec<Stretch>,
    left: i32,
    spark: f64,
    damage: f32,
    voices: Voices,
}

impl ChainBlast {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let target = cx.aim_at(focus, value("chain_blast.range", 26.0, 4.0, 64.0))?;
        let me = cx.position()?;
        let toward = shape::flat_dir(me, target);
        let total = shape::flat_distance(me, target) + 6.0;
        let n = if enraged { 6 } else { 4 };
        let mut at = ground(cx, me);
        let mut stretches = Vec::new();
        for i in 0..n {
            let swing = if i % 2 == 0 { 0.55 } else { -0.55 } + rng.range(-0.15, 0.15);
            let dir = shape::turn(toward, swing);
            let length = total / n as f64 / swing.cos();
            stretches.push(Stretch { from: at, dir, length, fuse: None });
            at = ground(cx, shape::ahead(at, dir, length));
        }
        let mut voices = Voices::default();
        voices.play(me, LIGHT);
        Some(Self { stretches, left: tell::windup(rng, 18, 7, 0.0) + PALETTE.lock, spark: 0.0, damage: value("chain_blast.damage", 11.0, 0.0, 1000.0) as f32, voices })
    }
}

impl Attack for ChainBlast {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        // The powder trail: each stretch drawn until it goes off.
        for s in &self.stretches {
            if s.fuse.is_some_and(|f| f <= 0) {
                continue;
            }
            let left = s.fuse.unwrap_or(self.left.max(PALETTE.lock + 1));
            let pts = shape::strip(shape::up(s.from, 0.12), s.dir, s.length, LINE_HALF, (s.length * 1.4) as usize + 3, 3);
            PALETTE.draw(cx, &pts, left);
        }
        if self.left > 0 {
            self.left -= 1;
        } else {
            // The spark runs.
            let mut walked = 0.0;
            for s in &mut self.stretches {
                let start = walked;
                walked += s.length;
                if s.fuse.is_none() && self.spark >= start {
                    s.fuse = Some(((s.length / SPARK_SPEED) as i32).max(1) + FUSE_DELAY);
                }
                if self.spark >= start && self.spark < walked {
                    let at = shape::ahead(s.from, s.dir, self.spark - start);
                    look::puff(cx.host, cx.level, &Look::of(Pt::Flame).spread(0.1, 0.1, 0.1).count(4), shape::up(at, 0.2), Tier::Show);
                    look::puff(cx.host, cx.level, &Look::of(Pt::ElectricSpark).spread(0.2, 0.2, 0.2).count(3), shape::up(at, 0.3), Tier::Show);
                    look::puff(cx.host, cx.level, &Look::of(Pt::Smoke).spread(0.1, 0.2, 0.1).speed(0.02).count(2), shape::up(at, 0.4), Tier::Ambient);
                }
            }
            self.spark += SPARK_SPEED;
            let blow = Blow::new(self.damage, Kind::Physical).push(0.7, 0.7);
            for s in &mut self.stretches {
                if let Some(f) = &mut s.fuse
                    && *f > 0
                {
                    *f -= 1;
                    if *f == 0 {
                        strike::lane(cx, s.from, s.dir, s.length, LINE_HALF, 3.0, blow, None);
                        for k in 0..3 {
                            let at = shape::ahead(s.from, s.dir, s.length * (k as f64 + 0.5) / 3.0);
                            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 0.4), &crate::common::cine::impact::Blast { radius: 2.0, ..BOOM }, Tier::Show);
                        }
                        look::puff(cx.host, cx.level, &Look::block("minecraft:coarse_dirt").spread(s.length * 0.3, 0.3, s.length * 0.3).speed(0.3).count(20), shape::ahead(s.from, s.dir, s.length / 2.0), Tier::Show);
                        Debris::burst(cx.host, cx.dimension, "minecraft:coarse_dirt", shape::ahead(s.from, s.dir, s.length / 2.0), 2, 0.45, 0.3, rng);
                        fuse::charge(cx, fuse::charge_ticks() / 2);
                    }
                }
            }
        }
        self.voices.tick(cx.host, cx.level);
        if self.stretches.iter().all(|s| s.fuse == Some(0)) {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}

// --- Shrapnel Bloom -------------------------------------------------------------------------

const WEDGE: f64 = 0.85;

const HISS: Score = &[hit(0, "entity.creeper.primed", 0.5, 5.0), roll(0, "entity.tnt.primed", 0.5, 3.0, 3, 8, 0.15)];
const BLOOM: Score = &[hit(0, "entity.generic.explode", 0.5, 5.0), hit(0, "block.stone.break", 0.5, 4.0), roll(2, "block.gravel.break", 0.5, 3.0, 4, 2, 0.1)];

pub struct ShrapnelBloom {
    focus: Option<u32>,
    apex: P,
    dirs: Vec<[f64; 2]>,
    count: usize,
    reach: f64,
    left: i32,
    damage: f32,
    voices: Voices,
    after: i32,
}

impl ShrapnelBloom {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let reach = value("shrapnel_bloom.reach", 13.5, 3.0, 24.0);
        cx.aim_at(focus, reach * 2.0)?;
        let mut voices = Voices::default();
        voices.play(cx.position()?, HISS);
        let mut me = Self { focus, apex: cx.position()?, dirs: Vec::new(), count: if enraged { 5 } else { 3 }, reach, left: tell::windup(rng, 18, 7, 0.2) + PALETTE.lock, damage: value("shrapnel_bloom.damage", 13.0, 0.0, 1000.0) as f32, voices, after: 7 };
        me.aim(cx);
        Some(me)
    }

    fn aim(&mut self, cx: &Ctx<'_>) {
        let (Some(me), Some(target)) = (cx.position(), cx.aim_at(self.focus, 48.0)) else { return };
        self.apex = ground(cx, me);
        let toward = shape::flat_dir(me, target);
        let step = std::f64::consts::TAU / self.count as f64;
        self.dirs = (0..self.count).map(|i| shape::turn(toward, i as f64 * step)).collect();
    }
}

impl Attack for ShrapnelBloom {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        if self.left > 0 {
            if self.left > PALETTE.lock {
                self.aim(cx);
            }
            for d in self.dirs.clone() {
                PALETTE.draw(cx, &shape::wedge(shape::up(self.apex, 0.12), d, self.reach, WEDGE, 24), self.left);
            }
            if self.left % 4 < 2 {
                look::puff(cx.host, cx.level, &Look::dust(FLASH, 2.4).spread(0.6, 1.0, 0.6).count(10), shape::up(self.apex, 1.2), Tier::Show);
            }
            self.left -= 1;
            if self.left == 0 {
                let blow = Blow::new(self.damage, Kind::Physical).push(1.3, 0.5);
                for d in self.dirs.clone() {
                    for (entity, at) in strike::within(cx, self.apex, self.reach, 3.5) {
                        let to = shape::flat_dir(self.apex, at);
                        if (to[0] * d[0] + to[1] * d[1]).clamp(-1.0, 1.0).acos() <= WEDGE / 2.0 {
                            strike::land(cx, entity, self.apex, blow, None);
                        }
                    }
                    for k in 0..4 {
                        let a = shape::turn(d, rng.range(-WEDGE / 2.0, WEDGE / 2.0));
                        let v = [a[0] * 0.75, 0.25 + 0.1 * k as f64, a[1] * 0.75];
                        Debris::fling(cx.host, cx.dimension, "minecraft:cobblestone", shape::up(self.apex, 0.8), v, self.apex[1], 0.35, rng);
                    }
                    let mut line = shape::arc(shape::up(self.apex, 0.6), self.reach * 0.5, d, WEDGE, 6);
                    line.extend(shape::arc(shape::up(self.apex, 0.6), self.reach, d, WEDGE, 9));
                    look::draw(cx.host, cx.level, &Look::of(Pt::Crit).speed(0.3).count(3), &line, Tier::Show);
                    look::draw(cx.host, cx.level, &Look::block("minecraft:cobblestone").speed(0.2).count(3), &line, Tier::Show);
                }
                impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(self.apex, 1.0), &BIG_BOOM, Tier::Show);
                self.voices.play(self.apex, BLOOM);
                fuse::charge(cx, fuse::charge_ticks());
            }
        } else {
            self.after -= 1;
            if self.after <= 0 {
                return Progress::Done;
            }
        }
        self.voices.tick(cx.host, cx.level);
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}

// --- The Last Fuse --------------------------------------------------------------------------

const CLIMB: i32 = 12;
const HIGH: f64 = 6.0;

const ASCEND: Score = &[
    hit(0, "entity.creeper.primed", 0.5, 5.0),
    hit(0, "item.goat_horn.sound.0", 0.5, 4.0),
    roll(4, "entity.tnt.primed", 0.5, 3.0, 6, 8, 0.1),
    roll(10, "block.beacon.power_select", 0.6, 2.5, 4, 10, 0.15),
];
const STRIKE: Score = &[hit(0, "entity.lightning_bolt.impact", 0.6, 4.0)];
const CRATER: Score = &[
    hit(0, "entity.generic.explode", 0.5, 6.0),
    hit(0, "entity.lightning_bolt.thunder", 0.5, 4.0),
    hit(1, "item.mace.smash_ground_heavy", 0.5, 5.0),
    roll(4, "block.stone.break", 0.5, 3.0, 5, 3, 0.05),
];

pub struct LastFuse {
    ground: P,
    t: i32,
    bolts: Vec<Mark>,
    crater: Mark,
    bolts_left: i32,
    lightning: f32,
    damage: f32,
    voices: Voices,
    fall: i32,
}

impl LastFuse {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>) -> Option<Self> {
        let target = cx.aim_at(focus, 36.0)?;
        let me = cx.position()?;
        let land = ground(cx, shape::lerp(me, target, 0.5));
        let ground = ground(cx, me);
        // It comes down between itself and its target.
        let radius = value("last_fuse.radius", 8.5, 2.0, 14.0);
        let mut voices = Voices::default();
        voices.play(shape::up(ground, 2.0), ASCEND);
        stage::play(cx.host, cx.dimension, Column::new(ground, HIGH, 0.8, CLIMB, 40, Look::of(Pt::LargeSmoke).spread(0.3, 0.4, 0.3).speed(0.02)));
        let crater = Mark::new(land, radius, CLIMB + 70 + tell::windup(rng, 0, 10, 0.0), 0);
        Some(Self { ground, t: 0, bolts: Vec::new(), crater, bolts_left: 3, lightning: value("last_fuse.lightning_damage", 10.0, 0.0, 1000.0) as f32, damage: value("last_fuse.damage", 16.0, 0.0, 1000.0) as f32, voices, fall: -1 })
    }
}

impl Attack for LastFuse {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        let t = self.t;
        self.t += 1;
        if t <= CLIMB {
            let k = shape::ease(t as f64 / CLIMB as f64);
            cx.entity.teleport_to(cx.host, shape::up(self.ground, HIGH * k), None);
        } else if self.fall < 0 {
            cx.entity.teleport_to(cx.host, shape::up(self.ground, HIGH + (t as f64 * 0.2).sin() * 0.2), None);
            if t % 3 == 0 {
                let me = shape::up(self.ground, HIGH + 1.0);
                let a = rng.unit() * std::f64::consts::TAU;
                stage::play(cx.host, cx.dimension, stage::Beam { from: me, to: [me[0] + 3.0 * a.cos(), me[1] - rng.unit() * 3.0, me[2] + 3.0 * a.sin()], ticks: 2, look: Look::of(Pt::ElectricSpark), density: 3.0, t: 0 });
            }
        }
        // Three volleys of lightning on rings under the fighters.
        if t > CLIMB && self.bolts_left > 0 && (t - CLIMB) % 20 == 1 {
            self.bolts_left -= 1;
            for p in cx.fighters(36.0).into_iter().take(4) {
                self.bolts.push(Mark::new(ground(cx, p), 2.7, tell::windup(rng, 14, 4, 0.0) + PALETTE.lock, 0));
            }
        }
        for m in tell::tick_marks(cx, &PALETTE, &mut self.bolts) {
            cx.level.strike_lightning(cx.host, m.at, true);
            let blow = Blow::new(self.lightning, Kind::Soul).push(0.5, 0.4);
            strike::disc(cx, m.at, m.radius, 3.0, blow, 1.0, None);
            look::puff(cx.host, cx.level, &Look::dust(CHARGE, 2.2).spread(1.0, 0.4, 1.0).count(20), shape::up(m.at, 0.5), Tier::Show);
            stage::play(cx.host, cx.dimension, Shockwave::new(m.at, 3.0, 5, Look::of(Pt::ElectricSpark)));
            self.voices.play(m.at, STRIKE);
            fuse::charge(cx, fuse::charge_ticks() / 3);
        }
        // The crater: marked from the climb, the drop at its end.
        if self.crater.left > 0 {
            if self.crater.left == 6 {
                self.fall = 0;
            }
            let mut one = vec![self.crater];
            let landed = tell::tick_marks(cx, &PALETTE, &mut one);
            if let Some(m) = one.pop() {
                self.crater = m;
            }
            if !landed.is_empty() {
                let at = self.crater.at;
                let blow = Blow::new(self.damage, Kind::Physical).push(1.8, 0.8);
                strike::disc(cx, at, self.crater.radius, 4.0, blow, 0.45, None);
                cx.level.strike_lightning(cx.host, at, true);
                impact::flash(cx.host, cx.level, shape::up(at, 1.0), FLASH, Tier::Show);
                impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 0.6), &BIG_BOOM, Tier::Show);
                stage::play(cx.host, cx.dimension, Shockwave::new(at, self.crater.radius + 5.0, 14, Look::of(Pt::LargeSmoke).speed(0.03)).trail(Look::block("minecraft:coarse_dirt").count(2)));
                stage::play(cx.host, cx.dimension, Shockwave::new(at, self.crater.radius + 2.0, 9, Look::dust(GREEN, 2.5)));
                stage::play(cx.host, cx.dimension, Column::new(at, 14.0, 1.4, 6, 24, Look::of(Pt::LargeSmoke).spread(0.5, 0.6, 0.5).speed(0.03)));
                Debris::burst(cx.host, cx.dimension, "minecraft:coarse_dirt", at, 8, 0.8, 0.5, rng);
                Debris::burst(cx.host, cx.dimension, "minecraft:cobblestone", at, 6, 0.7, 0.45, rng);
                self.voices.play(at, CRATER);
                fuse::charge(cx, fuse::charge_ticks() * 2);
            }
        }
        if self.fall >= 0 && self.fall <= 6 {
            let k = shape::ease_in(self.fall as f64 / 6.0);
            let from = shape::up(self.ground, HIGH);
            cx.entity.teleport_to(cx.host, shape::lerp(from, self.crater.at, k), None);
            self.fall += 1;
        }
        self.voices.tick(cx.host, cx.level);
        if self.crater.left <= 0 && self.bolts.is_empty() && self.fall > 6 {
            self.fall += 1;
            if self.fall > 22 {
                return Progress::Done;
            }
        }
        if t > 400 {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
