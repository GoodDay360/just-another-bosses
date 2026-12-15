//! The Fuse Creeper's moves.
//!
//! - **Minefield**: it scatters TNT around the fight, each on a marked ring, fuses fizzing;
//!   they go off one after another in a ripple out from the first (physical; a shield toward
//!   the charge holds). More of them in its second wind.
//! - **Fuse Line**: a zigzag of gunpowder is drawn on the ground toward its target; a spark
//!   runs along it and each stretch goes off a beat after the spark passes (physical).
//! - **Shrapnel Bloom**: it hisses, swelling; wedges fan out from it (gaps between them), and
//!   it blasts stone along each (physical). Five wedges in its second wind.
//! - **The Last Fuse** (second wind only): it climbs on a column of smoke, lightning finds
//!   marked rings under the fighters, then it drops into a marked crater with everything it has.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Score, hit, roll};
use crate::common::cine::stage::{self, Column, Debris, Shockwave};
use crate::common::cine::tell::{self, Mark, Voices};
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::kit::{BIG_BOOM, BOOM, CHARGE, FLASH, GREEN, PALETTE};

pub const CONFIG: &str = "\
[minefield]
# TNT on marked rings around the fight, going off in a ripple.
range = 28.0
damage = 9.0
radius = 2.8
mines = 6
mines_enraged = 9

[fuse_line]
# A spark runs along a marked zigzag of powder; each stretch goes off as it passes.
range = 26.0
damage = 8.0

[shrapnel_bloom]
# Stone blasted along wedges fanned around it; stand in a gap.
damage = 10.0
reach = 11.0

[last_fuse]
# Second wind only: lightning on marked rings under the fighters, then a crater it drops into.
lightning_damage = 7.0
damage = 13.0
radius = 7.0
";

fn value(key: &str, default: f64, lo: f64, hi: f64) -> f64 {
    config::current(super::NAME).ranged(key, default, lo, hi)
}

fn ground(cx: &Ctx<'_>, at: P) -> P {
    cx.ground_below(shape::up(at, 1.0), 3.0, 8.0).unwrap_or(at)
}

// --- Minefield ------------------------------------------------------------------------------

const SCATTER: Score = &[hit(0, "entity.creeper.primed", 0.6, 4.0), roll(2, "block.sand.place", 0.5, 3.0, 6, 2, 0.08), roll(4, "entity.tnt.primed", 0.6, 2.5, 3, 6, 0.1)];

struct Mine {
    mark: Mark,
    prop: Option<Prop>,
}

pub struct Minefield {
    mines: Vec<Mine>,
    damage: f32,
    voices: Voices,
    after: i32,
}

impl Minefield {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let range = value("minefield.range", 28.0, 4.0, 64.0);
        let radius = value("minefield.radius", 2.8, 1.0, 6.0);
        let first = cx.aim_at(focus, range)?;
        let n = if enraged { value("minefield.mines_enraged", 9.0, 1.0, 20.0) } else { value("minefield.mines", 6.0, 1.0, 20.0) } as usize;
        let origin = ground(cx, first);
        let me = cx.eyes()?;
        let mut spots = vec![origin];
        for i in 1..n {
            let a = i as f64 * 2.39996 + rng.unit() * 0.4;
            let r = radius * 1.6 * (i as f64).sqrt() + rng.unit();
            spots.push(ground(cx, [origin[0] + r * a.cos(), origin[1], origin[2] + r * a.sin()]));
        }
        let mut mines = Vec::new();
        for at in spots {
            // Ripples out from the first: further mines later.
            let wait = tell::windup(rng, 30, 4, 0.0) + PALETTE.lock + (shape::flat_distance(at, origin) * 2.2) as i32;
            let prop = Prop::spawn(cx.host, cx.dimension, Body::Block("minecraft:tnt"), shape::up(me, 0.5), [rng.range(0.0, 90.0) as f32, 0.0], Pose::block([0.8; 3]), Style::lit().glide(8));
            if let Some(p) = &prop {
                p.glide(cx.host, at, None);
            }
            mines.push(Mine { mark: Mark::new(at, radius, wait, 0), prop });
        }
        let mut voices = Voices::default();
        voices.play(me, SCATTER);
        Some(Self { mines, damage: value("minefield.damage", 9.0, 0.0, 1000.0) as f32, voices, after: 10 })
    }
}

impl Attack for Minefield {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        let mut gone = Vec::new();
        for (i, mine) in self.mines.iter_mut().enumerate() {
            let mut one = vec![mine.mark];
            let landed = tell::tick_marks(cx, &PALETTE, &mut one);
            if let Some(m) = one.pop() {
                mine.mark = m;
                if m.left % 3 == 0 {
                    look::puff(cx.host, cx.level, &Look::of(Pt::Smoke).spread(0.05, 0.1, 0.05).speed(0.02), shape::up(m.at, 1.0), Tier::Ambient);
                    look::puff(cx.host, cx.level, &Look::of(Pt::SmallFlame).spread(0.05, 0.05, 0.05), shape::up(m.at, 0.95), Tier::Ambient);
                }
                if m.left <= PALETTE.lock && m.left % 3 == 0 {
                    look::puff(cx.host, cx.level, &Look::dust(FLASH, 2.5).spread(0.3, 0.3, 0.3).count(6), shape::up(m.at, 0.5), Tier::Show);
                }
            }
            if !landed.is_empty() {
                gone.push(i);
            }
        }
        for i in gone.into_iter().rev() {
            let mine = self.mines.remove(i);
            let at = mine.mark.at;
            if let Some(p) = mine.prop {
                p.remove(cx.host);
            }
            let blow = Blow::new(self.damage, Kind::Physical).push(1.0, 0.6);
            strike::disc(cx, at, mine.mark.radius, 3.0, blow, 0.6, None);
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 0.5), &BOOM, Tier::Show);
            stage::play(cx.host, cx.dimension, Shockwave::new(at, mine.mark.radius + 1.5, 6, Look::of(Pt::LargeSmoke).speed(0.02)));
            look::puff(cx.host, cx.level, &Look::block("minecraft:coarse_dirt").spread(1.0, 0.3, 1.0).speed(0.3).count(20), at, Tier::Show);
            Debris::burst(cx.host, cx.dimension, "minecraft:coarse_dirt", at, 2, 0.45, 0.3, rng);
        }
        self.voices.tick(cx.host, cx.level);
        if self.mines.is_empty() {
            self.after -= 1;
            if self.after <= 0 {
                return Progress::Done;
            }
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for m in self.mines.drain(..) {
            if let Some(p) = m.prop {
                p.remove(host);
            }
        }
    }
}

// --- Fuse Line ------------------------------------------------------------------------------

const LINE_HALF: f64 = 1.0;
const SPARK_SPEED: f64 = 0.9;
/// Ticks between the spark passing a stretch and the stretch going off.
const FUSE_DELAY: i32 = 7;

const LIGHT: Score = &[hit(0, "item.flintandsteel.use", 0.5, 4.0), hit(0, "entity.tnt.primed", 0.5, 3.0), roll(2, "block.fire.ambient", 0.8, 2.0, 8, 4, 0.05)];

struct Stretch {
    from: P,
    dir: [f64; 2],
    length: f64,
    /// Ticks to its blast once the spark has passed (None while it hasn't).
    fuse: Option<i32>,
}

pub struct FuseLine {
    stretches: Vec<Stretch>,
    left: i32,
    spark: f64,
    damage: f32,
    voices: Voices,
}

impl FuseLine {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let target = cx.aim_at(focus, value("fuse_line.range", 26.0, 4.0, 64.0))?;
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
        Some(Self { stretches, left: tell::windup(rng, 22, 8, 0.0) + PALETTE.lock, spark: 0.0, damage: value("fuse_line.damage", 8.0, 0.0, 1000.0) as f32, voices })
    }
}

impl Attack for FuseLine {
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

const WEDGE: f64 = 0.7;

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
        let reach = value("shrapnel_bloom.reach", 11.0, 3.0, 24.0);
        cx.aim_at(focus, reach * 2.0)?;
        let mut voices = Voices::default();
        voices.play(cx.position()?, HISS);
        let mut me = Self { focus, apex: cx.position()?, dirs: Vec::new(), count: if enraged { 5 } else { 3 }, reach, left: tell::windup(rng, 22, 8, 0.2) + PALETTE.lock, damage: value("shrapnel_bloom.damage", 10.0, 0.0, 1000.0) as f32, voices, after: 10 };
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

const CLIMB: i32 = 16;
const HIGH: f64 = 7.0;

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
        let radius = value("last_fuse.radius", 7.0, 2.0, 14.0);
        let mut voices = Voices::default();
        voices.play(shape::up(ground, 2.0), ASCEND);
        stage::play(cx.host, cx.dimension, Column::new(ground, HIGH, 0.8, CLIMB, 40, Look::of(Pt::LargeSmoke).spread(0.3, 0.4, 0.3).speed(0.02)));
        let crater = Mark::new(land, radius, CLIMB + 70 + tell::windup(rng, 0, 10, 0.0), 0);
        Some(Self { ground, t: 0, bolts: Vec::new(), crater, bolts_left: 3, lightning: value("last_fuse.lightning_damage", 7.0, 0.0, 1000.0) as f32, damage: value("last_fuse.damage", 13.0, 0.0, 1000.0) as f32, voices, fall: -1 })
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
                self.bolts.push(Mark::new(ground(cx, p), 2.2, tell::windup(rng, 16, 4, 0.0) + PALETTE.lock, 0));
            }
        }
        for m in tell::tick_marks(cx, &PALETTE, &mut self.bolts) {
            cx.level.strike_lightning(cx.host, m.at, true);
            let blow = Blow::new(self.lightning, Kind::Soul).push(0.5, 0.4);
            strike::disc(cx, m.at, m.radius, 3.0, blow, 1.0, None);
            look::puff(cx.host, cx.level, &Look::dust(CHARGE, 2.2).spread(1.0, 0.4, 1.0).count(20), shape::up(m.at, 0.5), Tier::Show);
            stage::play(cx.host, cx.dimension, Shockwave::new(m.at, 3.0, 5, Look::of(Pt::ElectricSpark)));
            self.voices.play(m.at, STRIKE);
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
            if self.fall > 30 {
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
