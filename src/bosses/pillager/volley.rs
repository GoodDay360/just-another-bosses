//! Raider Volley: a cascade of bolts loosed in a high arc onto marks around the target.
//!
//! Each mark blooms in turn and takes an arrow out of the sky (physical; a shield raised
//! overhead holds). Below half health a second wave falls on wherever the target has moved to.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Keyframed, Shockwave};
use crate::common::cine::tell::{Mark, Voices, tick_marks};
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};

pub const CONFIG: &str = "\
[volley]
# A cascade of bolts loosed in a high arc onto marks around the target.
range = 36.0
damage = 10.0
radius = 2.5
# Marks per wave, above and below half health (a second wave falls below half health).
marks = 4
marks_low = 6
";

const DRAW: Score = &[
    hit(0, "item.crossbow.loading_middle", 0.5, 4.0),
    hit(0, "entity.pillager.ambient", 0.6, 3.5),
    roll(4, "item.crossbow.loading_middle", 0.5, 3.0, 2, 6, 0.1),
    hit(12, "item.goat_horn.sound.4", 0.55, 3.5),
];
const LOOSE: Score = &[
    hit(0, "item.crossbow.shoot", 0.5, 5.0),
    hit(1, "entity.arrow.shoot", 0.6, 4.0),
    roll(3, "entity.arrow.shoot", 0.55, 3.5, 3, 2, 0.08),
];
const FALL: Score = &[
    hit(0, "entity.arrow.hit", 0.5, 3.5),
    hit(0, "block.wood.break", 0.65, 2.5),
    hit(1, "entity.pillager.ambient", 0.8, 1.6),
];

const DROP: i32 = 4;

struct Falling {
    prop: Option<Prop>,
    at: P,
    t: i32,
}

pub struct Volley {
    marks: Vec<Mark>,
    to_place: Vec<(P, i32)>,
    place_in: i32,
    falling: Vec<Falling>,
    damage: f32,
    radius: f64,
    range: f64,
    waves_left: u8,
    wave_size: usize,
    focus: Option<u32>,
    voices: Voices,
    tick: i32,
}

impl Volley {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let range = aim::value("volley.range", 36.0, 4.0, 64.0);
        let target = cx.aim_at(focus, range)?;
        let size = if enraged {
            aim::value("volley.marks_low", 6.0, 1.0, 12.0) as usize
        } else {
            aim::value("volley.marks", 4.0, 1.0, 12.0) as usize
        };
        let mut me = Self {
            marks: Vec::new(),
            to_place: Vec::new(),
            place_in: 0,
            falling: Vec::new(),
            damage: aim::value("volley.damage", 10.0, 0.0, 1000.0) as f32,
            radius: aim::value("volley.radius", 2.5, 0.8, 6.0),
            range,
            waves_left: if enraged { 2 } else { 1 },
            wave_size: size,
            focus,
            voices: Voices::default(),
            tick: 0,
        };
        me.queue_wave(target, rng, 0);
        if let Some(eyes) = cx.eyes() {
            me.voices.play(eyes, DRAW);
        }
        Some(me)
    }

    fn queue_wave(&mut self, target: P, rng: &mut Rng, stagger_wind: i32) {
        let centre = shape::up(target, 0.0);
        let n = self.wave_size;
        let mut spots = vec![(centre, 0)];
        for i in 1..n {
            let a = i as f64 * 2.3 + rng.unit() * 0.4;
            let r = 2.1 + i as f64 * 0.35;
            spots.push(([centre[0] + r * a.cos(), centre[1], centre[2] + r * a.sin()], i as i32 * 3));
        }
        let _ = stagger_wind;
        // Pop the nearest-last so the centre mark lands first.
        for (at, delay) in spots.into_iter().rev() {
            self.to_place.push((at, delay));
        }
    }
}

impl Attack for Volley {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        self.place_in -= 1;
        if self.place_in <= 0
            && let Some((at, delay)) = self.to_place.pop()
        {
            let ground = aim::ground(cx, at);
            let wind = aim::windup(rng, 17, 5, 0.2) + PALETTE.lock + delay;
            self.marks.push(Mark::new(ground, self.radius, wind, 0));
            sound::play(cx.host, cx.level, "item.crossbow.loading_start", shape::up(ground, 0.4), 1.8, 0.5, Tier::Danger);
            let _ = &self.focus;
            self.place_in = 4;
        }
        // An arrow appears high above each mark just before it lands.
        for mark in &self.marks {
            if mark.left == DROP + 1 {
                let high = shape::up(mark.at, 15.0);
                let prop = Prop::spawn(
                    cx.host,
                    cx.dimension,
                    Body::Item("minecraft:arrow"),
                    high,
                    [0.0, 90.0],
                    aim::arrow_pose(2.0),
                    Style::glowing(aim::LOCKED as i32).glide(DROP),
                );
                self.falling.push(Falling { prop, at: mark.at, t: 0 });
            }
        }
        for f in &mut self.falling {
            f.t += 1;
            if f.t == 1
                && let Some(p) = &f.prop
            {
                p.glide(cx.host, shape::up(f.at, 0.9), Some([0.0, 90.0]));
            }
            if f.t < DROP {
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::dust(aim::LOCKED, 1.0).spread(0.05, 0.5, 0.05).count(2),
                    shape::up(f.at, 15.0 - 3.6 * f.t as f64),
                    Tier::Ambient,
                );
            }
        }
        for mark in tick_marks(cx, &PALETTE, &mut self.marks) {
            let blow = Blow::new(self.damage, Kind::Physical).push(0.3, 0.15);
            // Arrows fall from above: a shield raised overhead holds.
            let from = shape::up(mark.at, 10.0);
            for (entity, _) in aim::near(cx, mark.at, mark.radius) {
                strike::land(cx, entity, from, blow, None);
            }
            look::puff(
                cx.host,
                cx.level,
                &Look::dust(aim::AIM, 1.6).spread(0.6, 0.15, 0.6).speed(0.15).count(10),
                mark.at,
                Tier::Show,
            );
            look::puff(
                cx.host,
                cx.level,
                &Look::block("minecraft:coarse_dirt").spread(0.5, 0.1, 0.5).speed(0.2).count(10),
                mark.at,
                Tier::Show,
            );
            stage::play(cx.host, cx.dimension, Shockwave::new(mark.at, 2.2, 5, Look::of(Pt::Poof).count(2)));
            self.voices.play(mark.at, FALL);
            if let Some(i) = self.falling.iter().position(|f| shape::flat_distance(f.at, mark.at) < 0.01)
                && let Some(p) = self.falling.remove(i).prop
            {
                stage::later(
                    cx.host,
                    cx.dimension,
                    0,
                    Keyframed::new(p, vec![(12, aim::arrow_pose(2.0)), (6, aim::arrow_pose(0.01))], 0),
                );
            }
        }
        // Below half health: a second wave falls where the mark has moved to now.
        if self.to_place.is_empty() && self.marks.is_empty() && self.falling.is_empty() && self.waves_left > 1 {
            self.waves_left -= 1;
            if let Some(target) = cx.aim_at(self.focus, self.range) {
                self.wave_size = (self.wave_size as i32 / 2 + 2) as usize;
                self.queue_wave(target, rng, 0);
                if let Some(eyes) = cx.eyes() {
                    self.voices.play(eyes, LOOSE);
                }
                self.place_in = 6;
            }
        }
        self.voices.tick(cx.host, cx.level);
        if self.to_place.is_empty() && self.marks.is_empty() && self.falling.is_empty() && self.waves_left <= 1 {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for f in self.falling.drain(..) {
            if let Some(prop) = f.prop {
                prop.remove(host);
            }
        }
    }
}
