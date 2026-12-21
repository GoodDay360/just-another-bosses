//! Root Eruption: roots tear out of the ground in a cluster of marks around the mark.
//!
//! Each circle bursts in turn (Physical, blockable facing the Rootkeeper), throwing roots and
//! earth; a fourth mark below half health.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{Look, Pt};
use crate::common::cine::shape;
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Debris, Shockwave, Spikes};
use crate::common::cine::tell::{Mark, Voices, tick_marks};
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};

pub const CONFIG: &str = "\
[root_eruption]
# Roots tear out of the ground in a cluster of marks around the mark (more below half health).
range = 30.0
damage = 8.0
radius = 2.4
count = 3
count_low = 4
weight = 1.0
";

const CALL: Score = &[
    hit(0, "entity.sniffer.ambient", 0.55, 4.0),
    hit(0, "block.rooted_dirt.place", 0.6, 3.5),
    roll(3, "block.mangrove_roots.place", 0.65, 3.0, 4, 3, 0.08),
    hit(12, "item.goat_horn.sound.1", 0.55, 3.5),
];
const BURST: Score = &[
    hit(0, "block.mangrove_roots.break", 0.55, 4.5),
    hit(0, "block.rooted_dirt.break", 0.55, 4.0),
    roll(1, "block.roots.break", 0.6, 3.5, 4, 2, 0.08),
];

const ROOT_BLAST: Blast = Blast {
    radius: 2.8,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:mycelium", 4), ("minecraft:poof", 3)],
    sound: "minecraft:block.mangrove_roots.break",
};

pub struct RootEruption {
    marks: Vec<Mark>,
    radius: f64,
    damage: f32,
    voices: Voices,
    tail: i32,
}

impl RootEruption {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let range = aim::value("root_eruption.range", 30.0, 4.0, 64.0);
        let target = cx.aim_at(focus, range)?;
        let centre = aim::ground(cx, target);
        let radius = aim::value("root_eruption.radius", 2.4, 1.0, 6.0);
        let count = if enraged {
            aim::value("root_eruption.count_low", 4.0, 1.0, 6.0) as usize
        } else {
            aim::value("root_eruption.count", 3.0, 1.0, 6.0) as usize
        };
        let base = aim::windup(rng, 20, 6, 0.15) + PALETTE.lock;
        let mut voices = Voices::default();
        if let Some(eyes) = cx.eyes() {
            voices.play(eyes, CALL);
        }
        let mut marks = Vec::new();
        for i in 0..count {
            let a = i as f64 * 2.2 + rng.unit() * 0.5;
            let r = if i == 0 { 0.0 } else { 2.6 + i as f64 * 0.6 };
            let at = aim::ground(cx, [centre[0] + r * a.cos(), centre[1], centre[2] + r * a.sin()]);
            marks.push(Mark::new(at, radius, base + i as i32 * 7, 0));
        }
        Some(Self {
            marks,
            radius,
            damage: aim::value("root_eruption.damage", 8.0, 0.0, 1000.0) as f32,
            voices,
            tail: 5,
        })
    }
}

impl Attack for RootEruption {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        for mark in tick_marks(cx, &PALETTE, &mut self.marks) {
            let at = mark.at;
            let radius = self.radius;
            let blow = Blow::new(self.damage, Kind::Physical).push(0.6, 0.35);
            // A shield facing the Rootkeeper holds.
            let source = aim::ground(cx, cx.position().unwrap_or(at));
            for (entity, _) in aim::near(cx, at, radius) {
                strike::land(cx, entity, source, blow, None);
            }
            let ring = shape::ring(shape::up(at, 0.0), radius * 0.6, 5, 0.0);
            Spikes::erupt(cx.host, cx.dimension, "minecraft:mangrove_roots", &ring, 1.8, 0.6, 2, 14, 9, rng);
            Debris::burst(cx.host, cx.dimension, "minecraft:rooted_dirt", shape::up(at, 0.4), 5, 0.55, 0.3, rng);
            stage::play(cx.host, cx.dimension, Shockwave::new(at, radius + 1.2, 7, Look::of(Pt::Mycelium).count(2)).trail(Look::of(Pt::Poof)));
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 0.6), &ROOT_BLAST, Tier::Show);
            sound::play(cx.host, cx.level, "block.mangrove_roots.break", shape::up(at, 0.4), 2.8, 0.75, Tier::Danger);
            self.voices.play(shape::up(at, 0.4), BURST);
        }
        self.voices.tick(cx.host, cx.level);
        if self.marks.is_empty() {
            self.tail -= 1;
            if self.tail <= 0 {
                return Progress::Done;
            }
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
