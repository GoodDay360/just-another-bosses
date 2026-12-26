//! Rod Grid: the Timekeeper plants copper lightning rods in a ring around the mark.
//!
//! Each rod grows out of the ground with a crackle (Soul spark on the marked circle, through
//! armor) and then stands as a conductor: every beat of the storm it carries its own lightning
//! mark, so fighting near the grid is dangerous. The rods are strike hitboxes: **break them**
//! (or wait for them to cool) to pull the grid's teeth.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave};
use crate::common::cine::tell::Voices;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};
use super::storm;

pub const CONFIG: &str = "\
[rod_grid]
# Copper rods planted in a ring around the mark; each is a conductor the storm uses every beat.
# A rod erupting catches everyone inside spark_radius for Soul damage (through armor).
range = 30.0
ring = 4.4
count = 4
spark_radius = 2.0
damage = 8.5
wind_up_ticks = 18
wind_up_jitter = 5
weight = 1.0
";

const CALL: Score = &[
    hit(0, "block.copper_bulb.turn_on", 0.6, 4.0),
    hit(0, "entity.lightning_bolt.thunder", 0.6, 3.5),
    roll(3, "block.copper_grate.place", 0.65, 3.0, 4, 3, 0.08),
    hit(12, "item.goat_horn.sound.4", 0.55, 3.5),
];
const PLANT: Score = &[
    hit(0, "block.copper_grate.place", 0.6, 4.0),
    hit(0, "entity.lightning_bolt.impact", 0.7, 3.5),
    roll(2, "block.copper_bulb.turn_on", 0.7, 3.0, 3, 2, 0.1),
];

pub struct RodGrid {
    owner: u32,
    spots: Vec<P>,
    mark_radius: f64,
    damage: f32,
    left: i32,
    total: i32,
    planted: bool,
    locked: bool,
    voices: Voices,
    tail: i32,
    tick: i32,
}

impl RodGrid {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>) -> Option<Self> {
        let range = aim::value("rod_grid.range", 30.0, 4.0, 64.0);
        let target = cx.aim_at(focus, range)?;
        let centre = aim::ground(cx, target);
        let ring = aim::value("rod_grid.ring", 4.4, 2.0, 8.0);
        let count = aim::value("rod_grid.count", 4.0, 1.0, 6.0) as usize;
        let mut spots = Vec::new();
        for i in 0..count {
            let a = i as f64 / count.max(1) as f64 * std::f64::consts::TAU + rng.unit() * 0.4;
            spots.push(aim::ground(cx, [centre[0] + ring * a.cos(), centre[1], centre[2] + ring * a.sin()]));
        }
        let left = aim::windup(
            rng,
            aim::value("rod_grid.wind_up_ticks", 18.0, 4.0, 200.0) as i32,
            aim::value("rod_grid.wind_up_jitter", 5.0, 0.0, 100.0) as i32,
            0.15,
        ) + PALETTE.lock;
        let mut voices = Voices::default();
        if let Some(eyes) = cx.eyes() {
            voices.play(eyes, CALL);
        }
        let owner = cx.entity.id();
        Some(Self {
            owner,
            spots,
            mark_radius: aim::value("rod_grid.spark_radius", 2.0, 0.8, 6.0),
            damage: aim::value("rod_grid.damage", 8.5, 0.0, 1000.0) as f32,
            left,
            total: left,
            planted: false,
            locked: false,
            voices,
            tail: 6,
            tick: 0,
        })
    }
}

impl Attack for RodGrid {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        if !self.planted {
            if self.left > 0 {
                for at in &self.spots {
                    let pts = aim::circle_points(*at, self.mark_radius, self.left, self.total);
                    PALETTE.draw(cx, &pts, self.left);
                }
                if self.left == PALETTE.lock && !self.locked {
                    self.locked = true;
                    let here = aim::ground(cx, cx.position().unwrap_or(self.spots[0]));
                    sound::play(cx.host, cx.level, "block.copper_bulb.turn_on", shape::up(here, 1.0), 3.0, 1.2, Tier::Danger);
                }
                self.left -= 1;
                if self.left <= 0 {
                    self.planted = true;
                    let spots = self.spots.clone();
                    for at in spots {
                        storm::plant_rod(cx, self.owner, at);
                        let blow = Blow::new(self.damage, Kind::Soul).push(0.5, 0.25);
                        for (entity, _) in aim::near(cx, at, self.mark_radius) {
                            strike::land(cx, entity, at, blow, None);
                        }
                        look::puff(cx.host, cx.level, &Look::of(Pt::ElectricSpark).spread(0.4, 0.6, 0.4).count(14), shape::up(at, 0.8), Tier::Show);
                        stage::play(cx.host, cx.dimension, Shockwave::new(at, 2.4, 6, Look::of(Pt::ElectricSpark).count(1)));
                        sound::play(cx.host, cx.level, "entity.lightning_bolt.impact", shape::up(at, 0.8), 2.6, 0.9, Tier::Danger);
                        sound::play(cx.host, cx.level, "block.copper_grate.place", shape::up(at, 0.5), 2.6, 0.8, Tier::Danger);
                        self.voices.play(shape::up(at, 0.8), PLANT);
                    }
                }
            }
        } else {
            self.tail -= 1;
            if self.tail <= 0 {
                self.voices.tick(cx.host, cx.level);
                let _ = rng;
                return Progress::Done;
            }
        }
        self.voices.tick(cx.host, cx.level);
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
