//! Seed Pods: a scatter of old seed pods lobbed onto marked circles around the mark.
//!
//! Each pod lands with a puff and bursts a beat later (Soul; through armour), throwing spores
//! and splinters; more of them below half health.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape;
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave};
use crate::common::cine::tell::{Mark, Voices, tick_marks};
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};

pub const CONFIG: &str = "\
[seed_pods]
# Seed pods thrown onto marks around the mark burst when they land (more below half health).
range = 28.0
damage = 9.5
radius = 3.25
count = 4
count_low = 6
weight = 1.0
";

const CALL: Score = &[
    hit(0, "entity.sniffer.happy", 0.6, 4.0),
    hit(0, "block.mangrove_roots.place", 0.55, 3.5),
    roll(3, "block.pitcher_crop.place", 0.7, 3.0, 4, 3, 0.08),
    hit(12, "item.goat_horn.sound.5", 0.55, 3.5),
];
const POP: Score = &[
    hit(0, "block.mangrove_roots.break", 0.6, 4.0),
    hit(0, "entity.sniffer.happy", 0.8, 3.5),
    roll(1, "block.roots.break", 0.65, 3.5, 3, 2, 0.08),
];

const POD_BLAST: Blast = Blast {
    radius: 3.4,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:spore_blossom_air", 4), ("minecraft:poof", 3)],
    sound: "minecraft:block.mangrove_roots.break",
};

pub struct SeedPods {
    marks: Vec<Mark>,
    radius: f64,
    damage: f32,
    voices: Voices,
    tail: i32,
}

impl SeedPods {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let range = aim::value("seed_pods.range", 28.0, 4.0, 64.0);
        let target = cx.aim_at(focus, range)?;
        let centre = aim::ground(cx, target);
        let radius = aim::value("seed_pods.radius", 3.25, 1.2, 6.0);
        let count = if enraged {
            aim::value("seed_pods.count_low", 6.0, 1.0, 10.0) as usize
        } else {
            aim::value("seed_pods.count", 4.0, 1.0, 10.0) as usize
        };
        let base = aim::windup(rng, 19, 5, 0.15) + PALETTE.lock;
        let mut voices = Voices::default();
        voices.play(cx.eyes()?, CALL);
        let mut marks = Vec::new();
        let spin = rng.unit() * std::f64::consts::TAU;
        for i in 0..count {
            // Golden-angle scatter: pods sit clear of one another and land in turn.
            let a = spin + i as f64 * 2.399963;
            let r = if i == 0 { 0.0 } else { radius * 1.35 * (i as f64).sqrt() };
            let at = aim::ground(cx, [centre[0] + r * a.cos(), centre[1], centre[2] + r * a.sin()]);
            marks.push(Mark::new(at, radius, base + i as i32 * 6, 0));
        }
        Some(Self {
            marks,
            radius,
            damage: aim::value("seed_pods.damage", 9.5, 0.0, 1000.0) as f32,
            voices,
            tail: 5,
        })
    }
}

impl Attack for SeedPods {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        for mark in tick_marks(cx, &PALETTE, &mut self.marks) {
            let at = mark.at;
            let radius = self.radius;
            let blow = Blow::new(self.damage, Kind::Soul).push(0.4, 0.25);
            for (entity, _) in aim::near(cx, at, radius) {
                strike::land(cx, entity, at, blow, None);
            }
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 0.6), &POD_BLAST, Tier::Show);
            stage::play(cx.host, cx.dimension, Shockwave::new(at, radius + 1.2, 7, Look::of(Pt::SporeAir).count(2)).trail(Look::of(Pt::Poof)));
            look::puff(cx.host, cx.level, &Look::of(Pt::SporeAir).spread(radius * 0.5, 0.5, radius * 0.5).speed(0.1).count(14), shape::up(at, 0.6), Tier::Show);
            look::puff(cx.host, cx.level, &Look::block("minecraft:rooted_dirt").spread(0.5, 0.2, 0.5).speed(0.2).count(8), shape::up(at, 0.4), Tier::Show);
            sound::play(cx.host, cx.level, "block.mangrove_roots.break", shape::up(at, 0.4), 2.8, 0.8, Tier::Danger);
            self.voices.play(shape::up(at, 0.4), POP);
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
