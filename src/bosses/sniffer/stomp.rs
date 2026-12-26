//! Ancient Stomp: the Rootkeeper rears up on its hind legs and brings its whole weight down.
//!
//! A ring around its body marks the crush (Physical, blockable facing it; a hard shove out).
//! Then it is slow to turn for a beat — the opening to punish it. Below half health the stomp
//! reaches further.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Debris, Shockwave, Spikes};
use crate::common::cine::tell::Voices;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};

pub const CONFIG: &str = "\
[ancient_stomp]
# A heavy stomp in a ring around its body (Physical, blockable facing it), then a slow turn.
radius = 6.8
damage = 13.5
weight = 1.0
";

const CALL: Score = &[
    hit(0, "entity.sniffer.ambient", 0.5, 4.5),
    hit(0, "entity.ravager.step", 0.55, 4.0),
    roll(3, "block.rooted_dirt.step", 0.6, 3.0, 4, 3, 0.08),
    hit(12, "item.goat_horn.sound.0", 0.55, 3.5),
];
const STOMP: Score = &[
    hit(0, "item.mace.smash_ground", 0.5, 5.0),
    hit(0, "entity.ravager.step", 0.5, 4.5),
    roll(1, "block.rooted_dirt.break", 0.55, 4.0, 4, 2, 0.08),
];

const STOMP_BLAST: Blast = Blast {
    radius: 5.0,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:mycelium", 5), ("minecraft:large_smoke", 2)],
    sound: "minecraft:item.mace.smash_ground",
};

/// Ticks it is slow to turn after the slam: the opening.
const OPENING: i32 = 10;

pub struct AncientStomp {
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

impl AncientStomp {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, enraged: bool) -> Option<Self> {
        let center = aim::ground(cx, cx.position()?);
        let left = aim::windup(rng, 20, 6, 0.2) + PALETTE.lock;
        let mut voices = Voices::default();
        voices.play(shape::up(center, 0.8), CALL);
        Some(Self {
            center,
            radius: aim::value("ancient_stomp.radius", 6.8, 2.5, 10.0) + if enraged { 0.7 } else { 0.0 },
            damage: aim::value("ancient_stomp.damage", 13.5, 0.0, 1000.0) as f32,
            left,
            total: left,
            locked: false,
            voices,
            tail: OPENING,
            done: false,
            tick: 0,
        })
    }
}

impl Attack for AncientStomp {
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
            self.center = aim::ground(cx, me);
        }
        let pts = aim::circle_points(self.center, self.radius, self.left.max(1), self.total.max(1));
        PALETTE.draw(cx, &pts, self.left);
        if self.left % 3 == 0 {
            look::puff(cx.host, cx.level, &Look::of(Pt::DustPlume).spread(self.radius * 0.4, 0.1, self.radius * 0.4).count(3), shape::up(self.center, 0.15), Tier::Ambient);
        }
        if self.left == PALETTE.lock && !self.locked {
            self.locked = true;
            sound::play(cx.host, cx.level, "entity.ravager.roar", shape::up(self.center, 1.2), 2.8, 0.65, Tier::Danger);
        }
        self.left -= 1;
        if self.left <= 0 {
            self.done = true;
            self.tail = OPENING;
            let blow = Blow::new(self.damage, Kind::Physical).push(1.8, 0.7);
            strike::disc(cx, self.center, self.radius, 3.0, blow, 0.65, None);
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(self.center, 0.6), &STOMP_BLAST, Tier::Show);
            stage::play(cx.host, cx.dimension, Shockwave::new(self.center, self.radius + 2.5, 10, Look::of(Pt::Mycelium).count(2)).trail(Look::of(Pt::Poof)));
            let ring = shape::ring(shape::up(self.center, 0.0), self.radius * 0.55, 8, 0.0);
            Spikes::erupt(cx.host, cx.dimension, "minecraft:mangrove_roots", &ring, 1.6, 0.6, 2, 14, 9, rng);
            Debris::burst(cx.host, cx.dimension, "minecraft:rooted_dirt", shape::up(self.center, 0.4), 8, 0.6, 0.34, rng);
            sound::play(cx.host, cx.level, "item.mace.smash_ground", shape::up(self.center, 0.4), 3.4, 0.6, Tier::Danger);
            sound::play(cx.host, cx.level, "block.rooted_dirt.break", shape::up(self.center, 0.4), 3.0, 0.65, Tier::Danger);
            self.voices.play(shape::up(self.center, 0.4), STOMP);
        }
        self.voices.tick(cx.host, cx.level);
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
