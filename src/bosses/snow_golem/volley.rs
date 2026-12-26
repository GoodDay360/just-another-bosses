//! Snowball Volley: a spread of snowballs packed onto marks around the mark.
//!
//! Each mark blooms in turn, and a snowball drops out of the sky onto it (Physical; a shield
//! raised overhead holds). Small hits, many of them: keep moving off the cloud of marks.
//! Below half health the volley is larger.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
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
[snowball_volley]
# Snowballs dropped on marks scattered around the mark (more below half health).
range = 30.0
damage = 7.5
radius = 2.1
count = 6
count_low = 9
weight = 1.0
";

const CALL: Score = &[
    hit(0, "entity.snow_golem.ambient", 0.6, 4.0),
    hit(0, "entity.snowball.throw", 0.55, 3.5),
    roll(3, "entity.snowball.throw", 0.65, 3.0, 5, 2, 0.07),
    hit(12, "item.goat_horn.sound.4", 0.55, 3.5),
];
const FALL: Score = &[
    hit(0, "block.snow.break", 0.65, 3.5),
    hit(0, "entity.snowball.throw", 0.85, 2.5),
    hit(1, "block.powder_snow.break", 0.7, 2.5),
];

pub struct Volley {
    marks: Vec<Mark>,
    radius: f64,
    damage: f32,
    voices: Voices,
    tail: i32,
}

impl Volley {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let range = aim::value("snowball_volley.range", 30.0, 4.0, 64.0);
        let target = cx.aim_at(focus, range)?;
        let centre = aim::ground(cx, target);
        let radius = aim::value("snowball_volley.radius", 2.1, 0.8, 5.0);
        let count = if enraged {
            aim::value("snowball_volley.count_low", 9.0, 1.0, 16.0) as usize
        } else {
            aim::value("snowball_volley.count", 6.0, 1.0, 16.0) as usize
        };
        let base = aim::windup(rng, 17, 5, 0.2) + PALETTE.lock;
        let mut voices = Voices::default();
        voices.play(cx.eyes()?, CALL);
        let mut marks = Vec::new();
        for i in 0..count {
            // Golden-angle scatter: every mark sits clear of its neighbours, so one fighter is
            // caught by at most one mark of the volley.
            let a = i as f64 * 2.399963 + rng.unit() * 0.4;
            let r = if i == 0 { 0.0 } else { radius * 1.35 * (i as f64).sqrt() };
            let at = aim::ground(cx, [centre[0] + r * a.cos(), centre[1], centre[2] + r * a.sin()]);
            marks.push(Mark::new(at, radius, base + i as i32 * 5, 0));
        }
        Some(Self {
            marks,
            radius,
            damage: aim::value("snowball_volley.damage", 7.5, 0.0, 1000.0) as f32,
            voices,
            tail: 4,
        })
    }
}

impl Attack for Volley {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        for mark in tick_marks(cx, &PALETTE, &mut self.marks) {
            let at = mark.at;
            let radius = self.radius;
            let blow = Blow::new(self.damage, Kind::Physical).push(0.3, 0.15);
            // Snowballs fall from above: a shield raised overhead holds.
            let from = shape::up(at, 8.0);
            for (entity, _) in aim::near(cx, at, radius) {
                strike::land(cx, entity, from, blow, None);
            }
            look::puff(cx.host, cx.level, &Look::of(Pt::ItemSnowball).spread(0.5, 0.3, 0.5).speed(0.15).count(12), shape::up(at, 0.4), Tier::Show);
            look::puff(cx.host, cx.level, &Look::of(Pt::Snowflake).spread(0.4, 0.3, 0.4).count(8), shape::up(at, 0.5), Tier::Show);
            stage::play(cx.host, cx.dimension, Shockwave::new(at, radius + 0.6, 4, Look::of(Pt::Snowflake).count(1)));
            sound::play(cx.host, cx.level, "block.snow.break", shape::up(at, 0.4), 2.4, 0.85, Tier::Danger);
            self.voices.play(shape::up(at, 0.4), FALL);
            let _ = &rng;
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
