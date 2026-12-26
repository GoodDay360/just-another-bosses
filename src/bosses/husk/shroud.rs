//! Sand Shroud: the Dune Husk melts into a spinning vortex of sand and hunts its prey across the
//! ground.
//!
//! It winds up as a marked ring of sand at its feet (ochre while it still turns after you,
//! bleached once locked), then the shroud forms and drifts after its prey at a steady pace —
//! turning toward them every tick for a few seconds. Anyone the vortex touches is struck once
//! (physical, a shield facing it blocks it) and loses moisture to the Drought; the shroud then
//! passes on through them. Outrun it, step out of the marked cloud, or keep something between you
//! and it. The danger ring drawn around the Husk is exactly its hitbox.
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

use super::hit::{self, LOCK, SAND};
use super::thirst;
use super::NAME;

pub const CONFIG: &str = "\
[sand_shroud]
# Sand Shroud: it becomes a moving vortex of sand (radius in humanoid heights, times bulk) that
# hunts its prey for `seconds`, turning after them at `speed` blocks per tick (times bulk). Anyone
# it touches once is struck and drained; the vortex passes on. Outrun it or step out of the ring.
range = 40.0
radius = 1.7
speed = 0.125
seconds = 3.2
damage = 13.0
drain = 20.0
windup_seconds = 0.85
";

struct Settings {
    range: f64,
    radius: f64,
    speed: f64,
    ticks: i32,
    damage: f32,
    drain: f32,
    windup: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let windup = (v.ranged("sand_shroud.windup_seconds", 0.85, 0.2, 5.0) * 20.0).round() as i32;
        let seconds = v.ranged("sand_shroud.seconds", 3.2, 1.0, 8.0);
        Self {
            range: v.ranged("sand_shroud.range", 40.0, 8.0, 64.0),
            radius: v.ranged("sand_shroud.radius", 1.7, 0.6, 4.0),
            speed: v.ranged("sand_shroud.speed", 0.125, 0.03, 0.5),
            ticks: ((seconds + if enraged { 0.8 } else { 0.0 }) * 20.0).round() as i32,
            damage: v.ranged("sand_shroud.damage", 13.0, 0.0, 1000.0) as f32,
            drain: v.ranged("sand_shroud.drain", 20.0, 0.0, 200.0) as f32,
            windup: if enraged {
                (windup as f64 * 0.85).round() as i32
            } else {
                windup
            },
        }
    }
}

const CALL: Score = &[
    hit(0, "entity.husk.ambient", 0.5, 3.0),
    roll(0, "entity.breeze.charge", 0.55, 2.8, 5, 4, 0.08),
    hit(10, "item.goat_horn.sound.2", 0.6, 3.0),
];
const RUN: Score = &[
    hit(0, "entity.breeze.wind_burst", 0.6, 2.0),
    roll(0, "entity.husk.step", 0.55, 2.2, 5, 3, 0.06),
    hit(1, "block.sand.break", 0.5, 2.0),
];
const CATCH: Score = &[
    hit(0, "block.sand.break", 0.55, 3.0),
    hit(0, "entity.husk.attack", 0.55, 3.2),
    hit(1, "entity.breeze.wind_burst", 0.6, 2.6),
];

enum Step {
    Wind {
        left: i32,
        total: i32,
        dir: [f64; 2],
        warned: bool,
    },
    Hunt {
        left: i32,
        dir: [f64; 2],
        hit: Vec<u32>,
    },
    Settle {
        left: i32,
    },
}

pub struct SandShroud {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl SandShroud {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let me = cx.position()?;
        let aim = cx.aim_at(focus, settings.range)?;
        let dir = shape::flat_dir(me, aim);
        let k = hit::bulk(cx);
        let total = tell::windup(rng, (settings.windup - 4).max(LOCK + 3), 5, 0.25).max(LOCK + 3);
        let mut sound = Vec::new();
        sound.push((shape::up(me, 1.2 * k), Playing::new(CALL)));
        Some(Self {
            settings,
            k,
            focus,
            step: Step::Wind {
                left: total,
                total,
                dir,
                warned: false,
            },
            sound,
            tick: 0,
        })
    }

    fn ground(cx: &Ctx<'_>, spot: P) -> P {
        cx.ground_below(shape::up(spot, 0.5), 2.0, 8.0)
            .unwrap_or([spot[0], spot[1], spot[2]])
    }

    fn mark_points(at: P, radius: f64, left: i32, total: i32) -> Vec<P> {
        let ground = shape::up(at, 0.12);
        let n = ((radius * 7.0) as usize).clamp(12, 56);
        let mut points = shape::ring(ground, radius, n, 0.0);
        let grow = 1.0 - (left - 1).max(0) as f64 / total.max(1) as f64;
        let inner = (radius * grow).max(0.22);
        points.extend(shape::ring(
            ground,
            inner,
            ((n as f64) * grow) as usize + 4,
            left as f64 * 0.15,
        ));
        points
    }

    fn draw_vortex(&self, cx: &mut Ctx<'_>, at: P, radius: f64) {
        let ground = shape::up(at, 0.12);
        let outer = shape::ring(ground, radius, 24, self.tick as f64 * 0.12);
        hit::danger(cx, &outer, true);
        let inner = shape::ring(ground, radius * 0.52, 14, -self.tick as f64 * 0.3);
        look::draw(
            cx.host,
            cx.level,
            &Look::dust(super::hit::GLOW as u32, 1.2),
            &inner,
            Tier::Ambient,
        );
    }
}

impl Attack for SandShroud {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let Some(me) = cx.position() else {
            return Progress::Done;
        };
        let k = self.k;
        let radius = self.settings.radius * k;
        let step = std::mem::replace(&mut self.step, Step::Settle { left: 0 });
        self.step = match step {
            Step::Wind {
                left,
                total,
                mut dir,
                mut warned,
            } => {
                if left > LOCK
                    && let Some(aim) = cx.aim_at(self.focus, self.settings.range * 1.5)
                {
                    dir = shape::flat_dir(me, aim);
                    cx.entity
                        .set_rotation(cx.host, shape::yaw_of(dir), 0.0);
                }
                let at = Self::ground(cx, me);
                let points = Self::mark_points(at, radius, left, total);
                hit::danger(cx, &points, left <= LOCK);
                if self.tick % 2 == 0 {
                    let ring = shape::ring(shape::up(at, 0.25), radius * 0.86, 16, self.tick as f64 * 0.3);
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Poof).spread(0.1, 0.1, 0.1).count(1),
                        &ring,
                        Tier::Ambient,
                    );
                }
                if !warned && left <= LOCK {
                    warned = true;
                    sound::play(
                        cx.host,
                        cx.level,
                        "entity.breeze.charge",
                        shape::up(at, 1.2),
                        1.8,
                        1.1,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    self.sound.push((shape::up(at, 1.0), Playing::new(RUN)));
                    Step::Hunt {
                        left: self.settings.ticks,
                        dir,
                        hit: Vec::new(),
                    }
                } else {
                    Step::Wind {
                        left: left - 1,
                        total,
                        dir,
                        warned,
                    }
                }
            }
            Step::Hunt {
                left,
                mut dir,
                mut hit,
            } => {
                let target = cx.aim_at(self.focus, self.settings.range * 1.5);
                if let Some(t) = target {
                    dir = shape::flat_dir(me, t);
                }
                let pace = self.settings.speed * k;
                let step_len = match target {
                    Some(t) => shape::flat_distance(me, t).min(pace),
                    None => pace,
                };
                let moved = shape::ahead(me, dir, step_len);
                let at = Self::ground(cx, moved);
                cx.entity
                    .teleport_to(cx.host, at, Some([shape::yaw_of(dir), 0.0]));
                self.draw_vortex(cx, at, radius);
                look::puff(
                    cx.host,
                    cx.level,
                    &SAND,
                    shape::up(at, 0.5),
                    Tier::Ambient,
                );
                if self.tick % 2 == 0 {
                    let swirl = shape::ring(
                        shape::up(at, 0.35),
                        radius * 0.8,
                        14,
                        self.tick as f64 * 0.36,
                    );
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Poof).spread(0.12, 0.1, 0.12).count(1),
                        &swirl,
                        Tier::Ambient,
                    );
                }
                let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.6, 0.45);
                for (entity, _) in strike::within(cx, at, radius, 2.8 * k) {
                    let id = entity.id();
                    if hit.contains(&id) {
                        continue;
                    }
                    let took = strike::land(cx, entity, at, blow, None);
                    hit.push(id);
                    if took {
                        thirst::drain(cx, entity, self.settings.drain);
                        hit::hit_sparks(cx, at);
                        self.sound.push((shape::up(at, 0.8), Playing::new(CATCH)));
                    }
                }
                if left <= 1 {
                    Step::Settle { left: 12 }
                } else {
                    Step::Hunt {
                        left: left - 1,
                        dir,
                        hit,
                    }
                }
            }
            Step::Settle { left } => {
                if left % 4 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &SAND,
                        shape::up(me, 0.2),
                        Tier::Ambient,
                    );
                }
                if left <= 1 {
                    self.sound
                        .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
                    return Progress::Done;
                }
                Step::Settle { left: left - 1 }
            }
        };
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
