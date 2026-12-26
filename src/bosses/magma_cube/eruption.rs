//! Eruption: a line of magma geysers tears out of the ground from the Cube toward its mark.
//!
//! Each geyser is marked in turn, one after another along the line (Soul; through armour),
//! and bursts with spikes and a column of flame. Below half health the line is longer.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{Look, Pt};
use crate::common::cine::shape;
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Shockwave, Spikes};
use crate::common::cine::tell::{Mark, Voices, tick_marks};
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};

pub const CONFIG: &str = "\
[eruption]
# A line of staggered geysers from the Cube toward the mark (longer below half health).
range = 30.0
damage = 11.0
radius = 3.0
count = 4
count_low = 5
spacing = 3.0
weight = 1.0
";

const CALL: Score = &[
    hit(0, "entity.magma_cube.squish", 0.55, 4.0),
    roll(0, "block.stone.step", 0.6, 3.0, 5, 3, 0.08),
    hit(10, "block.lava.pop", 0.55, 3.5),
    hit(14, "item.goat_horn.sound.5", 0.55, 3.5),
];
const BURST: Score = &[
    hit(0, "block.lava.pop", 0.5, 5.0),
    hit(0, "entity.blaze.shoot", 0.6, 4.0),
    roll(1, "block.fire.ambient", 0.6, 4.0, 4, 2, 0.06),
];

const GEYSER_BLAST: Blast = Blast {
    radius: 3.2,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:flame", 4), ("minecraft:lava", 1), ("minecraft:large_smoke", 1)],
    sound: "minecraft:block.lava.pop",
};

pub struct Eruption {
    marks: Vec<Mark>,
    radius: f64,
    damage: f32,
    voices: Voices,
    tick: i32,
    tail: i32,
}

impl Eruption {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let range = aim::value("eruption.range", 30.0, 4.0, 64.0);
        let target = cx.aim_at(focus, range)?;
        let from = aim::ground(cx, cx.position()?);
        let dir = shape::flat_dir(from, target);
        let count = aim::value("eruption.count", 4.0, 1.0, 8.0) as usize
            + if enraged { aim::value("eruption.count_low", 5.0, 1.0, 8.0) as usize - 4 } else { 0 };
        let spacing = aim::value("eruption.spacing", 3.0, 1.5, 5.0);
        let radius = aim::value("eruption.radius", 3.0, 1.0, 6.0);
        let base = aim::windup(rng, 15, 5, 0.2) + PALETTE.lock;
        let mut voices = Voices::default();
        voices.play(shape::up(from, 0.5), CALL);
        let mut marks = Vec::new();
        for i in 0..count.max(1) {
            let flat = shape::ahead(from, dir, 2.0 + i as f64 * spacing);
            let at = cx.ground_below([flat[0], flat[1] + 2.0, flat[2]], 3.0, 6.0).unwrap_or(flat);
            marks.push(Mark::new(at, radius, base + i as i32 * 6, 0));
        }
        Some(Self {
            marks,
            radius,
            damage: aim::value("eruption.damage", 11.0, 0.0, 1000.0) as f32,
            voices,
            tick: 0,
            tail: 3,
        })
    }
}

impl Attack for Eruption {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        for mark in tick_marks(cx, &PALETTE, &mut self.marks) {
            let at = mark.at;
            let radius = self.radius;
            let blow = Blow::new(self.damage, Kind::Soul).push(0.6, 0.4);
            for (entity, _) in aim::near(cx, at, radius) {
                strike::land(cx, entity, at, blow, None);
            }
            let ring = shape::ring(shape::up(at, 0.0), radius * 0.55, 6, 0.0);
            Spikes::erupt(cx.host, cx.dimension, "minecraft:magma_block", &ring, 1.8, 0.6, 2, 12, 8, rng);
            stage::play(
                cx.host,
                cx.dimension,
                Column::new(at, 6.0, radius * 0.45, 4, 8, Look::of(Pt::Flame).spread(0.4, 0.4, 0.4).count(2)),
            );
            stage::play(
                cx.host,
                cx.dimension,
                Shockwave::new(at, radius + 1.2, 7, Look::of(Pt::Flame).count(2)).trail(Look::of(Pt::Lava)),
            );
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 0.5), &GEYSER_BLAST, Tier::Show);
            sound::play(cx.host, cx.level, "block.lava.pop", shape::up(at, 0.4), 3.0, 0.7, Tier::Danger);
            sound::play(cx.host, cx.level, "entity.blaze.shoot", shape::up(at, 0.4), 2.8, 0.75, Tier::Danger);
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
