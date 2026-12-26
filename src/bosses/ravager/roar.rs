//! Roar: the Unyoked Ravager throws its head back and bellows, and a ring of force rolls out
//! along the ground from its feet.
//!
//! The whole annulus the roar will sweep is marked around it (road dust, pale road-bone locked);
//! then the front rolls from `ring_start` to `ring_end` over `ticks`. Only the moving band
//! hurts: hug the Ravager inside the inner edge, or stand past the outer edge. Physical and
//! blockable (a shield facing him holds). Then it drops its head: a short opening.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::hit::{self, LOCK};
use super::REACH;

pub const CONFIG: &str = "\
[roar]
# Roar: a ring of force rolls out from its feet between ring_start and ring_end; only the band
# hurts. Physical, blockable.
damage = 11.0
push = 1.6
lift = 0.3
ring_start = 0.5
ring_end = 5.0
band = 0.65
ticks = 16
wind_up_ticks = 16
wind_up_jitter = 5
";

struct Settings {
    damage: f32,
    push: f64,
    lift: f64,
    start: f64,
    end: f64,
    band: f64,
    ticks: i32,
    wind: i32,
    jitter: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(super::NAME);
        Self {
            damage: v.ranged("roar.damage", 11.0, 0.0, 500.0) as f32,
            push: v.ranged("roar.push", 1.6, 0.0, 10.0),
            lift: v.ranged("roar.lift", 0.3, 0.0, 4.0),
            start: v.ranged("roar.ring_start", 0.5, 0.0, 10.0),
            end: v.ranged("roar.ring_end", 5.0, 0.5, 14.0),
            band: v.ranged("roar.band", 0.65, 0.1, 4.0),
            ticks: v.ranged("roar.ticks", 16.0, 4.0, 80.0) as i32,
            wind: v.ranged("roar.wind_up_ticks", 16.0, 4.0, 200.0) as i32,
            jitter: v.ranged("roar.wind_up_jitter", 5.0, 0.0, 100.0) as i32,
        }
    }
}

const CUE: Score = &[
    hit(0, "entity.ravager.roar", 0.5, 4.5),
    roll(3, "entity.ravager.ambient", 0.55, 3.5, 3, 4, 0.04),
    hit(10, "item.goat_horn.sound.2", 0.55, 4.0),
];
const ROLL: Score = &[
    hit(0, "entity.ravager.roar", 0.6, 4.0),
    roll(0, "entity.iron_golem.step", 0.5, 3.5, 4, 3, 0.04),
    hit(2, "entity.generic.explode", 0.6, 3.0),
];

enum Step {
    Wind {
        left: i32,
    },
    Ring {
        t: i32,
    },
    Leave {
        left: i32,
    },
}

pub struct Roar {
    settings: Settings,
    k: f64,
    me: P,
    enraged: bool,
    hit_ids: Vec<u32>,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl Roar {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, enraged: bool) -> Option<Self> {
        let me = cx.position()?;
        cx.aim_at(None, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let wind = tell::windup(rng, settings.wind, settings.jitter, 0.2).max(LOCK + 2);
        let mut roar = Self {
            settings,
            k,
            me,
            enraged,
            hit_ids: Vec::new(),
            step: Step::Wind { left: wind },
            sound: Vec::new(),
            tick: 0,
        };
        roar.sound
            .push((shape::up(me, 1.6 * k), Playing::new(CUE)));
        Some(roar)
    }

    fn annulus(&self) -> (f64, f64) {
        let boost = if self.enraged { 1.1 } else { 1.0 };
        (
            self.settings.start * self.k,
            self.settings.end * self.k * boost,
        )
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for Roar {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let k = self.k;
        let (inner, outer) = self.annulus();
        let band = self.settings.band * k;
        let step = std::mem::replace(&mut self.step, Step::Leave { left: 1 });
        match step {
            Step::Wind { left } => {
                let locked = left <= LOCK;
                let ground = shape::up(self.me, 0.12);
                let mut pts = shape::ring(ground, outer, 36, 0.0);
                pts.extend(shape::ring(ground, inner, 16, 0.0));
                pts.extend(shape::ring(
                    ground,
                    (inner + outer) * 0.5,
                    24,
                    self.tick as f64 * 0.1,
                ));
                hit::danger(cx, &pts, locked);
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.bell.resonate",
                        shape::up(self.me, 1.4 * k),
                        1.8,
                        0.55,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    self.sound
                        .push((shape::up(self.me, 1.4 * k), Playing::new(ROLL)));
                    self.hit_ids.clear();
                    self.step = Step::Ring { t: 0 };
                } else {
                    self.step = Step::Wind { left: left - 1 };
                }
            }
            Step::Ring { t } => {
                let ticks = self.settings.ticks.max(4);
                let p = shape::ease_out((t + 1) as f64 / ticks as f64);
                let r = inner + (outer - inner) * p;
                let ground = shape::up(self.me, 0.15);
                let ring = shape::ring(ground, r, 32, 0.0);
                look::draw(cx.host, cx.level, &hit::LOCKED, &ring, Tier::Danger);
                let back = shape::ring(ground, (r - band * 0.7).max(0.1), 22, 0.0);
                look::draw(cx.host, cx.level, &hit::AIM, &back, Tier::Ambient);
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::LargeSmoke).spread(0.2, 0.1, 0.2).count(4),
                    shape::up(shape::ahead(self.me, [1.0, 0.0], r), 0.3),
                    Tier::Ambient,
                );
                let blow = Blow::new(self.settings.damage, Kind::Physical)
                    .push(self.settings.push, self.settings.lift);
                for (entity, at) in hit::around(cx, self.me, outer + band, 2.6 * k) {
                    if self.hit_ids.contains(&entity.id()) {
                        continue;
                    }
                    let d = shape::flat_distance(at, self.me);
                    if (d - r).abs() <= band {
                        self.hit_ids.push(entity.id());
                        if strike::land(cx, entity, self.me, blow, None) {
                            hit::hit_sparks(cx, at);
                        }
                    }
                }
                if t + 1 >= ticks {
                    self.step = Step::Leave { left: 10 };
                } else {
                    self.step = Step::Ring { t: t + 1 };
                }
            }
            Step::Leave { left } => {
                if left <= 1 {
                    self.tick_sounds(cx);
                    return Progress::Done;
                }
                self.step = Step::Leave { left: left - 1 };
            }
        }
        self.tick_sounds(cx);
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
