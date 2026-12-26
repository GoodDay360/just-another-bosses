//! Web Burst: below half health, her silk snaps out in a ring around her body.
//!
//! Anyone hugging her gets lashed and thrown back; the ring sits on the ground around her for a
//! full second before it snaps, so back off is the answer.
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

pub const CONFIG: &str = "\
[web_burst]
# Below half health: a ring of silk snaps out around her, shoving away what stands there.
radius = 9.4
damage = 13.0
weight = 1.1
";

const CALL: Score = &[
    hit(0, "entity.spider.hiss", 0.5, 4.0),
    roll(0, "block.cobweb.place", 0.6, 3.5, 5, 3, 0.1),
    hit(14, "item.goat_horn.sound.1", 0.55, 3.5),
];
const SNAP: Score = &[
    hit(0, "block.cobweb.break", 0.5, 5.0),
    hit(0, "entity.generic.explode", 0.65, 4.0),
    roll(1, "entity.spider.step", 0.5, 4.0, 4, 2, 0.08),
];

const BURST_BLAST: Blast = Blast {
    radius: 4.0,
    centre: "minecraft:explosion_emitter",
    scatter: &[("minecraft:poof", 4), ("minecraft:cobweb", 2)],
    sound: "minecraft:block.cobweb.break",
};

pub struct WebBurst {
    center: P,
    left: i32,
    total: i32,
    radius: f64,
    damage: f32,
    locked: bool,
    voices: Voices,
    tail: i32,
    done: bool,
}

impl WebBurst {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, enraged: bool) -> Option<Self> {
        if !enraged {
            return None;
        }
        let center = aim::ground(cx, cx.position()?);
        let left = aim::windup(rng, 15, 6, 0.25) + PALETTE.lock;
        let mut voices = Voices::default();
        voices.play(shape::up(center, 0.5), CALL);
        Some(Self {
            center,
            left,
            total: left,
            radius: aim::value("web_burst.radius", 9.4, 2.0, 14.0),
            damage: aim::value("web_burst.damage", 13.0, 0.0, 1000.0) as f32,
            locked: false,
            voices,
            tail: 5,
            done: false,
        })
    }
}

impl Attack for WebBurst {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        if !self.done {
            if self.left > 0 {
                if let Some(at) = cx.position() {
                    self.center = aim::ground(cx, at);
                }
                let pts = aim::circle_points(self.center, self.radius, self.left, self.total);
                PALETTE.draw(cx, &pts, self.left);
                if self.left % 3 == 0 {
                    let a = self.left as f64 * 0.4;
                    for k in 0..6 {
                        let dir = [ (a + k as f64 * 1.047).cos(), (a + k as f64 * 1.047).sin() ];
                        let from = shape::up(self.center, 0.25);
                        let to = shape::ahead(from, dir, self.radius * 0.8);
                        look::draw(cx.host, cx.level, &Look::dust(aim::AIM, 1.1), &shape::line(from, to, 8), Tier::Ambient);
                    }
                }
                if self.left == PALETTE.lock && !self.locked {
                    self.locked = true;
                    sound::play(cx.host, cx.level, "entity.spider.hiss", shape::up(self.center, 0.5), 2.8, 1.2, Tier::Danger);
                }
                self.left -= 1;
                if self.left == 0 {
                    self.done = true;
                    self.tail = 5;
                    let blow = Blow::new(self.damage, Kind::Physical).push(1.2, 0.4);
                    strike::disc(cx, self.center, self.radius, 3.5, blow, 0.65, None);
                    let ring = shape::ring(shape::up(self.center, 0.0), self.radius * 0.7, 10, 0.0);
                    Spikes::erupt(cx.host, cx.dimension, "minecraft:white_wool", &ring, 1.8, 0.6, 2, 12, 8, rng);
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Shockwave::new(self.center, self.radius + 2.0, 9, Look::dust(aim::LOCKED, 1.5)).trail(Look::of(Pt::Poof)),
                    );
                    impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(self.center, 0.8), &BURST_BLAST, Tier::Show);
                    look::puff(cx.host, cx.level, &Look::dust(aim::AIM, 1.8).spread(self.radius * 0.5, 0.4, self.radius * 0.5).count(26), shape::up(self.center, 0.5), Tier::Show);
                    sound::play(cx.host, cx.level, "block.cobweb.break", shape::up(self.center, 0.5), 3.2, 0.6, Tier::Danger);
                    self.voices.play(shape::up(self.center, 0.5), SNAP);
                }
            }
        } else {
            self.tail -= 1;
        }
        self.voices.tick(cx.host, cx.level);
        if self.done && self.tail <= 0 {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
