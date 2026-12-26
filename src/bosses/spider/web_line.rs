//! Web Line: the Widow's signature. She shoots silk to the tops of the two anchors nearest
//! her mark and climbs up onto the bridge between them.
//!
//! While she sits on the bridge, the two anchors supporting it glow green: cut either one
//! (strike its hitbox at the base) and the bridge gives way — she falls to the ground and is
//! left stunned for three seconds. If the bridge holds, silk gathers over her mark and she
//! drops from the bridge onto that marked circle.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Spikes};
use crate::common::cine::tell::Voices;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};
use super::web::{self, Perch};

pub const CONFIG: &str = "\
[web_line]
# She climbs onto the bridge between two anchors; cut a supporting anchor to drop her.
range = 40.0
# Damage of the drop from the bridge if the bridge holds.
damage = 18.0
# Radius of the marked circle she drops onto.
radius = 5.4
weight = 1.1
";

const CLIMB: Score = &[
    hit(0, "entity.spider.hiss", 0.55, 4.0),
    roll(0, "entity.spider.step", 0.5, 3.0, 5, 3, 0.08),
    roll(4, "block.cobweb.place", 0.65, 3.0, 4, 3, 0.08),
    hit(14, "item.goat_horn.sound.2", 0.55, 3.5),
];
const WALK: Score = &[
    hit(0, "entity.spider.ambient", 0.6, 3.5),
    roll(4, "entity.spider.step", 0.55, 3.0, 4, 6, 0.05),
];
const FALL: Score = &[
    hit(0, "block.cobweb.break", 0.5, 5.0),
    hit(0, "entity.spider.hurt", 0.5, 4.5),
    hit(1, "block.stone.place", 0.6, 4.0),
    hit(2, "item.mace.smash_ground", 0.6, 4.0),
];
const DROP: Score = &[
    hit(0, "entity.spider.hiss", 0.5, 5.0),
    hit(0, "entity.arrow.shoot", 0.6, 4.0),
    hit(1, "block.cobweb.break", 0.5, 4.0),
    hit(2, "item.mace.smash_ground", 0.6, 4.0),
];

const DROP_BLAST: Blast = Blast {
    radius: 4.0,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:poof", 4), ("minecraft:cobweb", 2)],
    sound: "minecraft:item.mace.smash_ground",
};

/// Ticks she sits on the bridge before dropping.
const PERCH: i32 = 72;
/// How long the marked drop circle is telegraphed while she sits on the bridge.
const MARK: i32 = 26;

enum Phase {
    Climb,
    Perch,
    Stagger,
    Leap,
    Tail,
}

pub struct WebLine {
    owner: u32,
    top: [P; 2],
    perch: P,
    left: i32,
    total: i32,
    phase: Phase,
    perch_left: i32,
    strike_left: i32,
    strike_at: P,
    leap_left: i32,
    leap_from: P,
    leap_total: i32,
    radius: f64,
    damage: f32,
    range: f64,
    focus: Option<u32>,
    enraged: bool,
    tail: i32,
    tick: i32,
    locked: bool,
    voices: Voices,
}

impl WebLine {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let owner = cx.entity.id();
        let (anchors, _, _) = web::snapshot(owner)?;
        let alive: Vec<(usize, P)> = anchors.iter().filter(|(_, _, ok)| *ok).map(|(i, at, _)| (*i, *at)).collect();
        if alive.len() < 2 {
            return None;
        }
        let range = aim::value("web_line.range", 40.0, 4.0, 64.0);
        let target = cx.pick_target(rng, range, focus)?;
        let target_at = target.position(&*cx.host)?;
        // The pair of standing anchors whose bridge runs closest to the mark.
        let mut best: Option<(usize, usize, f64)> = None;
        for i in 0..alive.len() {
            for j in (i + 1)..alive.len() {
                let mid = shape::lerp(web::strand_top(alive[i].1), web::strand_top(alive[j].1), 0.5);
                let d = shape::flat_distance(mid, target_at);
                if best.is_none_or(|b| d < b.2) {
                    best = Some((alive[i].0, alive[j].0, d));
                }
            }
        }
        let (i, j, _) = best?;
        let top_a = web::strand_top(anchors.iter().find(|a| a.0 == i)?.1);
        let top_b = web::strand_top(anchors.iter().find(|a| a.0 == j)?.1);
        let mut perch = shape::lerp(top_a, top_b, 0.5);
        perch[1] -= 0.65;
        let left = aim::windup(rng, 22, 6, 0.2) + PALETTE.lock;
        let mut voices = Voices::default();
        if let Some(eyes) = cx.eyes() {
            voices.play(eyes, CLIMB);
        }
        web::set_perch(owner, Some(Perch { support: [i, j], at: perch, cut: false }));
        Some(Self {
            owner,
            top: [top_a, top_b],
            perch,
            left,
            total: left,
            phase: Phase::Climb,
            perch_left: PERCH + (rng.unit() * 10.0) as i32,
            strike_left: 0,
            strike_at: aim::ground(cx, target_at),
            leap_left: 0,
            leap_from: perch,
            leap_total: 12,
            radius: aim::value("web_line.radius", 5.4, 1.5, 10.0),
            damage: aim::value("web_line.damage", 18.0, 0.0, 1000.0) as f32,
            range,
            focus: Some(target.id()),
            enraged,
            tail: 6,
            tick: 0,
            locked: false,
            voices,
        })
    }

    fn clear_perch(&self) {
        web::set_perch(self.owner, None);
    }
}

impl Attack for WebLine {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        match self.phase {
            Phase::Climb => {
                let from = cx.position().unwrap_or(self.perch);
                let mut pts = shape::line(shape::up(from, 1.0), self.top[0], 9);
                pts.extend(shape::line(shape::up(from, 1.0), self.top[1], 9));
                pts.extend(shape::line(self.top[0], self.top[1], 12));
                pts.extend(shape::ring(shape::up(self.perch, 0.2), 1.4, 14, self.left as f64 * 0.12));
                PALETTE.draw(cx, &pts, self.left);
                if self.left % 3 == 0 {
                    let k = 1.0 - self.left as f64 / self.total.max(1) as f64;
                    let up = shape::lerp(shape::up(from, 1.0), self.perch, k);
                    look::puff(cx.host, cx.level, &Look::dust(aim::AIM, 1.4).spread(0.4, 0.4, 0.4).count(5), up, Tier::Show);
                }
                if self.left == PALETTE.lock && !self.locked {
                    self.locked = true;
                    sound::play(cx.host, cx.level, "block.cobweb.place", self.perch, 2.6, 1.2, Tier::Danger);
                }
                self.left -= 1;
                if self.left == 0 {
                    cx.entity.teleport_to(cx.host, self.perch, None);
                    look::puff(cx.host, cx.level, &Look::dust(aim::AIM, 1.7).spread(0.6, 0.4, 0.6).count(16), self.perch, Tier::Show);
                    look::puff(cx.host, cx.level, &Look::of(Pt::Poof).spread(0.6, 0.3, 0.6).count(8), self.perch, Tier::Show);
                    self.voices.play(self.perch, WALK);
                    self.phase = Phase::Perch;
                }
            }
            Phase::Perch => {
                if web::perch_cut(self.owner) {
                    self.clear_perch();
                    self.drop_off(cx, rng);
                    return Progress::Running;
                }
                self.perch_left -= 1;
                if self.perch_left == MARK {
                    self.strike_left = MARK;
                    if let Some(target) = cx.aim_at(self.focus, self.range) {
                        self.strike_at = aim::ground(cx, target);
                    }
                }
                if self.strike_left > 0 {
                    if self.strike_left > PALETTE.lock
                        && let Some(target) = cx.aim_at(self.focus, self.range)
                    {
                        self.strike_at = aim::ground(cx, target);
                    }
                    let pts = aim::circle_points(self.strike_at, self.radius, self.strike_left, MARK);
                    PALETTE.draw(cx, &pts, self.strike_left);
                    if self.strike_left == PALETTE.lock {
                        sound::play(cx.host, cx.level, "entity.spider.hiss", self.perch, 3.0, 1.1, Tier::Danger);
                    }
                    self.strike_left -= 1;
                }
                // Silk threads gather around her as the drop nears.
                if self.perch_left < MARK && self.tick % 3 == 0 {
                    let pts = shape::helix(shape::up(self.perch, 0.4), 1.4, 2.4, 2.0, self.tick as f64 * 0.3, 14);
                    look::draw(cx.host, cx.level, &Look::dust(aim::AIM, 1.2), &pts, Tier::Ambient);
                }
                if self.perch_left <= 0 {
                    self.clear_perch();
                    self.leap_from = cx.position().unwrap_or(self.perch);
                    self.leap_left = 12;
                    self.leap_total = 12;
                    self.voices.play(self.perch, DROP);
                    self.phase = Phase::Leap;
                }
            }
            Phase::Stagger => {
                // Dazed on the ground: the window to punish her.
                if self.tick % 4 == 0
                    && let Some(at) = cx.eyes()
                {
                    let pts = shape::ring(shape::up(at, 0.9), 0.7, 6, self.tick as f64 * 0.25);
                    look::draw(cx.host, cx.level, &Look::of(Pt::Poof), &pts, Tier::Show);
                }
                self.perch_left -= 1;
                if self.perch_left <= 0 {
                    return Progress::Done;
                }
            }
            Phase::Leap => {
                self.leap_left -= 1;
                let p = 1.0 - (self.leap_left.max(0) as f64 / self.leap_total as f64);
                let mut at = shape::lerp(self.leap_from, self.strike_at, p);
                at[1] += (p * std::f64::consts::PI).sin() * 1.2;
                cx.entity.teleport_to(cx.host, at, None);
                if self.tick % 2 == 0 {
                    look::puff(cx.host, cx.level, &Look::dust(aim::LOCKED, 1.4).spread(0.3, 0.3, 0.3).count(5), at, Tier::Show);
                }
                if self.leap_left <= 0 {
                    cx.entity.teleport_to(cx.host, self.strike_at, None);
                    let blow = Blow::new(self.damage, Kind::Physical).push(0.7, 0.4);
                    strike::disc(cx, self.strike_at, self.radius, 3.5, blow, 0.6, None);
                    let ring = shape::ring(shape::up(self.strike_at, 0.0), self.radius * 0.62, 9, 0.0);
                    Spikes::erupt(cx.host, cx.dimension, "minecraft:white_wool", &ring, 1.6, 0.6, 2, 12, 8, rng);
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Shockwave::new(self.strike_at, self.radius + 2.0, 9, Look::dust(aim::LOCKED, 1.5)).trail(Look::of(Pt::Poof)),
                    );
                    impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(self.strike_at, 0.8), &DROP_BLAST, Tier::Show);
                    look::puff(cx.host, cx.level, &Look::dust(aim::AIM, 1.8).spread(0.9, 0.3, 0.9).speed(0.15).count(22), shape::up(self.strike_at, 0.5), Tier::Show);
                    sound::play(cx.host, cx.level, "item.mace.smash_ground", shape::up(self.strike_at, 0.4), 3.2, 0.6, Tier::Danger);
                    self.phase = Phase::Tail;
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

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {
        web::set_perch(self.owner, None);
    }
}

impl WebLine {
    /// The bridge is cut: she falls to the ground and is left stunned.
    fn drop_off(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let ground = cx
            .ground_below([self.perch[0], self.perch[1], self.perch[2]], 8.0, 20.0)
            .unwrap_or(self.perch);
        let from = cx.position().unwrap_or(self.perch);
        cx.entity.teleport_to(cx.host, ground, None);
        let _ = rng;
        let at = shape::up(ground, 0.6);
        look::puff(cx.host, cx.level, &Look::dust(aim::AIM, 1.8).spread(0.8, 0.6, 0.8).speed(0.15).count(24), at, Tier::Show);
        look::puff(cx.host, cx.level, &Look::of(Pt::LargeSmoke).spread(0.7, 0.4, 0.7).count(14), at, Tier::Show);
        stage::play(cx.host, cx.dimension, Shockwave::new(ground, 4.5, 8, Look::dust(aim::AIM, 1.3)).trail(Look::of(Pt::Poof)));
        look::draw(cx.host, cx.level, &Look::dust(aim::LOCKED, 1.4), &shape::line(from, shape::up(ground, 0.3), 12), Tier::Show);
        sound::play(cx.host, cx.level, "entity.spider.hurt", at, 3.0, 0.6, Tier::Danger);
        sound::play(cx.host, cx.level, "item.mace.smash_ground", shape::up(ground, 0.2), 3.0, 0.55, Tier::Danger);
        self.voices.play(at, FALL);
        self.phase = Phase::Stagger;
        self.perch_left = 60;
        let _ = self.enraged;
    }
}
