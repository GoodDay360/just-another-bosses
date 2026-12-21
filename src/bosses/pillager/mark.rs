//! Raider's Mark: a reticle settles on the target and stops; a heartbeat later a heavy
//! javelin comes down through the ring.
//!
//! The reticle follows the mark for a moment, stops (the moment to dodge — or to be caught by
//! the hold), and turns gold in its last ticks before the stab. The javelin comes from above:
//! a shield raised overhead holds. Below half health a second reticle settles on the spot right
//! after the first, chasing the target a little before it locks.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Debris, Keyframed, Shockwave};
use crate::common::cine::tell::Voices;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};

pub const CONFIG: &str = "\
[raiders_mark]
# A reticle tracks the target, locks, then a heavy javelin stabs down through it.
range = 36.0
damage = 12.0
radius = 2.6
# Chance the locked reticle is held 10 to 18 more ticks before the javelin falls.
hold_chance = 0.45
";

const CALL: Score = &[
    hit(0, "entity.pillager.ambient", 0.55, 4.0),
    hit(0, "item.crossbow.loading_start", 0.5, 3.5),
    roll(4, "block.wood.step", 0.8, 2.5, 4, 5, 0.08),
    hit(16, "item.goat_horn.sound.1", 0.55, 3.5),
];
const CLACK: Score = &[
    hit(0, "item.crossbow.loading_end", 0.5, 4.0),
    hit(1, "block.iron_trapdoor.close", 0.6, 3.0),
];
const STAB: Score = &[
    hit(0, "entity.arrow.shoot", 0.5, 5.0),
    hit(0, "entity.player.attack.strong", 0.6, 4.0),
    hit(1, "block.wood.break", 0.5, 4.0),
    hit(2, "entity.arrow.hit", 0.5, 4.5),
];

const MARK_BLAST: Blast = Blast {
    radius: 3.5,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:poof", 3), ("minecraft:large_smoke", 2)],
    sound: "minecraft:entity.arrow.hit",
};

const DROP: i32 = 4;

pub struct RaiderMark {
    at: P,
    radius: f64,
    range: f64,
    damage: f32,
    focus: Option<u32>,
    left: i32,
    total: i32,
    hold: i32,
    stopped: bool,
    tracking: bool,
    second: bool,
    do_second: bool,
    javelin: Option<Prop>,
    voices: Voices,
    after: i32,
    tick: i32,
}

impl RaiderMark {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let range = aim::value("raiders_mark.range", 36.0, 4.0, 64.0);
        let target = cx.aim_at(focus, range)?;
        let at = aim::ground(cx, target);
        let aim_ticks = aim::windup(rng, 26, 8, 0.0);
        let hold = if rng.unit() < aim::value("raiders_mark.hold_chance", 0.45, 0.0, 1.0) {
            10 + (rng.unit() * 8.0) as i32
        } else {
            0
        };
        let left = aim_ticks + hold + PALETTE.lock;
        let mut voices = Voices::default();
        if let Some(eyes) = cx.eyes() {
            voices.play(eyes, CALL);
        }
        Some(Self {
            at,
            radius: aim::value("raiders_mark.radius", 2.6, 1.0, 6.0),
            range,
            damage: aim::value("raiders_mark.damage", 12.0, 0.0, 1000.0) as f32,
            focus,
            left,
            total: left,
            hold,
            stopped: false,
            tracking: true,
            second: false,
            do_second: enraged,
            javelin: None,
            voices,
            after: 0,
            tick: 0,
        })
    }

    fn stab(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let blow = Blow::new(self.damage, Kind::Physical).push(0.7, 0.3);
        // From above: a shield raised overhead holds.
        let from = shape::up(self.at, 10.0);
        for (entity, _) in aim::near(cx, self.at, self.radius) {
            strike::land(cx, entity, from, blow, None);
        }
        impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(self.at, 1.0), &MARK_BLAST, Tier::Show);
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(self.at, self.radius + 2.0, 9, Look::dust(aim::AIM, 1.4)).trail(Look::of(Pt::Poof)),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(self.at, 6.0, 0.7, 5, 8, Look::dust(aim::LOCKED, 1.4).spread(0.3, 0.3, 0.3).count(2)),
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::dust(aim::AIM, 1.8).spread(0.8, 0.3, 0.8).speed(0.2).count(18),
            shape::up(self.at, 0.5),
            Tier::Show,
        );
        Debris::burst(cx.host, cx.dimension, "minecraft:coarse_dirt", self.at, 5, 0.55, 0.3, rng);
        self.voices.play(self.at, STAB);
        if let Some(p) = self.javelin.take() {
            stage::play(cx.host, cx.dimension, Keyframed::new(p, vec![(18, aim::arrow_pose(4.5)), (8, aim::arrow_pose(0.01))], 0));
        }
    }
}

impl Attack for RaiderMark {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        if self.after > 0 {
            self.after -= 1;
            self.voices.tick(cx.host, cx.level);
            if self.after == 0 {
                return Progress::Done;
            }
            return Progress::Running;
        }
        if self.left > 0 {
            let stop_at = self.hold + PALETTE.lock;
            if self.tracking && self.left > stop_at
                && let Some(target) = cx.aim_at(self.focus, self.range)
            {
                self.at = aim::ground(cx, target);
            }
            if !self.stopped && self.left == stop_at {
                self.stopped = true;
                self.tracking = false;
                self.voices.play(self.at, CLACK);
            }
            let pts = aim::reticle(self.at, self.radius, self.left, self.total);
            PALETTE.draw(cx, &pts, self.left);
            if self.left <= PALETTE.lock && self.left % 3 == 0 {
                let inner = shape::ring(shape::up(self.at, 0.14), self.radius * 0.4, 10, self.left as f64 * 0.5);
                look::draw(cx.host, cx.level, &Look::of(Pt::Crit), &inner, Tier::Ambient);
            }
            if self.left == DROP + 1 && self.javelin.is_none() {
                let high = shape::up(self.at, 16.0);
                self.javelin = Prop::spawn(
                    cx.host,
                    cx.dimension,
                    Body::Item("minecraft:arrow"),
                    high,
                    [0.0, 90.0],
                    aim::arrow_pose(4.5),
                    Style::glowing(aim::LOCKED as i32).glide(DROP),
                );
                sound::play(cx.host, cx.level, "entity.arrow.shoot", high, 3.0, 0.6, Tier::Danger);
            }
            if self.left <= DROP
                && let Some(p) = &self.javelin
            {
                let k = 1.0 - self.left as f64 / DROP as f64;
                p.glide(cx.host, shape::lerp(shape::up(self.at, 16.0), shape::up(self.at, 0.9), k), Some([0.0, 90.0]));
            }
            self.left -= 1;
            if self.left == 0 {
                self.stab(cx, rng);
                if self.do_second && !self.second {
                    self.second = true;
                    self.left = aim::windup(rng, 12, 5, 0.0) + PALETTE.lock;
                    self.total = self.left;
                    self.hold = 0;
                    self.stopped = false;
                    self.tracking = true;
                    if let Some(target) = cx.aim_at(self.focus, self.range) {
                        self.at = aim::ground(cx, target);
                    }
                    self.voices.play(self.at, CLACK);
                } else {
                    self.after = 4;
                }
            }
        }
        self.voices.tick(cx.host, cx.level);
        if self.left <= 0 && self.after == 0 {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(p) = self.javelin.take() {
            p.remove(host);
        }
    }
}
