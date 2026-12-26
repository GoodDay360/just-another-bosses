//! Undertow Pull: the Captain drives his trident into the ground and a surging undercurrent tears
//! back along a wide cone in front of him (9 blocks, 100° wide, its bearing following his prey
//! until it locks brass). Everyone in the cone takes soul damage (armour does not help; 70% at
//! the far arc) and is dragged toward him, setting up his anchor and trident. Step out of the
//! cone's angle. Below half health it charges faster.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::stage;
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::{danger, ground_at, landing, score, warn_sound, BRASS, LOCK, NAME};

pub const CONFIG: &str = "\
[undertow_pull]
# A wide cone (length, half-angle degrees) surging back toward the Captain: soul damage (falloff
# to edge_share) and a drag toward him.
range = 44.0
length = 11.0
half_angle_degrees = 57.5
damage = 10.0
edge_share = 0.7
windup_seconds = 0.9
pull = 1.1
lift = 0.25
";

const OPEN: Score = &[
    hit(0, "entity.drowned.ambient_water", 0.6, 4.0),
    hit(0, "block.bubble_column.upwards_inside", 0.7, 3.0),
    roll(4, "entity.drowned.ambient", 0.8, 2.5, 2, 5, 0.06),
];
const SURGE: Score = &[
    hit(0, "entity.generic.splash", 0.6, 4.5),
    hit(0, "entity.drowned.shoot", 0.7, 3.5),
    hit(1, "block.bubble_column.whirlpool_inside", 0.7, 3.5),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    length: f64,
    half: f64,
    damage: f32,
    edge: f32,
    windup: i32,
    pull: f64,
    lift: f64,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let windup = (v.ranged("undertow_pull.windup_seconds", 0.9, 0.2, 10.0) * 20.0).round() as i32;
        Self {
            range: v.ranged("undertow_pull.range", 44.0, 8.0, 64.0),
            length: v.ranged("undertow_pull.length", 11.0, 2.0, 20.0),
            half: v.ranged("undertow_pull.half_angle_degrees", 57.5, 10.0, 120.0).to_radians(),
            damage: v.ranged("undertow_pull.damage", 10.0, 0.0, 1000.0) as f32,
            edge: v.ranged("undertow_pull.edge_share", 0.7, 0.0, 1.0) as f32,
            windup: if enraged {
                (windup as f64 * 0.84).round() as i32
            } else {
                windup
            },
            pull: v.ranged("undertow_pull.pull", 1.1, 0.0, 5.0),
            lift: v.ranged("undertow_pull.lift", 0.25, 0.0, 2.0),
        }
    }
}

enum Phase {
    Aim { left: i32, total: i32, dir: [f64; 2], warned: bool },
    Settle { left: i32 },
    Done,
}

pub struct UndertowPull {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    center: P,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl UndertowPull {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let target = landing(cx, cx.aim_at(focus, settings.range * 1.5)?);
        let from = cx.position()?;
        let center = ground_at(cx, from);
        let dir = shape::flat_dir(center, target);
        let total = tell::windup(rng, (settings.windup - 6).max(LOCK + 4), 6, 0.25).max(LOCK + 4);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        Some(Self {
            settings,
            focus,
            k,
            center,
            phase: Phase::Aim {
                left: total,
                total,
                dir,
                warned: false,
            },
            sound,
        })
    }

    fn cone(&self, dir: [f64; 2], left: i32, total: i32) -> Vec<P> {
        let len = self.settings.length * self.k;
        let half = self.settings.half;
        let ground = shape::up(self.center, 0.12);
        let mut points = Vec::new();
        for d in [shape::turn(dir, half), shape::turn(dir, -half)] {
            points.extend(shape::line(ground, shape::ahead(ground, d, len), 8));
        }
        for frac in [0.5, 0.75, 1.0] {
            let r = len * frac;
            for j in 0..9 {
                let a = -half + 2.0 * half * j as f64 / 8.0;
                points.push(shape::ahead(ground, shape::turn(dir, a), r));
            }
        }
        let grow = (1.0 - (left - 1).max(0) as f64 / total.max(1) as f64).clamp(0.05, 1.0);
        for j in 0..9 {
            let a = -half + 2.0 * half * j as f64 / 8.0;
            points.push(shape::ahead(ground, shape::turn(dir, a), len * 0.2 + len * 0.8 * grow));
        }
        points
    }
}

impl Attack for UndertowPull {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Aim {
                left,
                total,
                mut dir,
                mut warned,
            } => {
                if left > LOCK
                    && let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5)
                {
                    dir = shape::flat_dir(self.center, landing(cx, target));
                }
                let points = self.cone(dir, left, total);
                danger(cx, &points, left);
                if !warned && left <= LOCK {
                    warned = true;
                    warn_sound(cx, "entity.drowned.shoot", shape::up(self.center, 1.2), 1.8, 1.3);
                }
                if left <= 1 {
                    let len = self.settings.length * self.k;
                    let half = self.settings.half;
                    let cos_half = half.cos();
                    for (entity, at) in strike::within(cx, self.center, len, 4.0 * self.k) {
                        let d = shape::flat_distance(at, self.center);
                        if d > len || d < 0.15 {
                            continue;
                        }
                        let bearing = shape::flat_dir(self.center, at);
                        if bearing[0] * dir[0] + bearing[1] * dir[1] < cos_half {
                            continue;
                        }
                        let fall = 1.0 - (1.0 - self.settings.edge) * (d / len) as f32;
                        let blow = Blow::new(self.settings.damage * fall, Kind::Soul).push(0.0, 0.0);
                        let _ = strike::land(cx, entity, self.center, blow, None);
                        // Drag toward the Captain.
                        let to = shape::flat_dir(at, self.center);
                        let f = self.settings.pull * (0.6 + 0.4 * (1.0 - d / len));
                        entity.push(cx.host, [to[0] * f, self.settings.lift, to[1] * f]);
                    }
                    // The undercurrent rushes back toward him.
                    let n = 9;
                    let mut wash = Vec::new();
                    for j in 0..n {
                        let a = -half + 2.0 * half * j as f64 / (n - 1) as f64;
                        let d = shape::turn(dir, a);
                        wash.extend(shape::line(
                            shape::up(shape::ahead(self.center, d, len), 0.3),
                            shape::up(shape::ahead(self.center, d, 1.2), 0.3),
                            5,
                        ));
                    }
                    look::draw(cx.host, cx.level, &Look::of(Pt::Splash).spread(0.2, 0.25, 0.2).count(2), &wash, Tier::Show);
                    look::draw(cx.host, cx.level, &Look::dust(BRASS, 1.7), &self.cone(dir, 1, 1), Tier::Show);
                    impact::flash(cx.host, cx.level, shape::up(self.center, 0.8), BRASS, Tier::Show);
                    impact::blast(
                        cx.host,
                        cx.level,
                        Some(cx.entity),
                        shape::up(shape::ahead(self.center, dir, len * 0.5), 0.4),
                        &super::BRINE_BLAST,
                        Tier::Show,
                    );
                    stage::play(
                        cx.host,
                        cx.dimension,
                        stage::Shockwave::new(
                            shape::up(self.center, 0.08),
                            len,
                            10,
                            Look::dust(super::BRINE, 1.6),
                        )
                        .trail(Look::of(Pt::Bubble)),
                    );
                    score(&mut self.sound, shape::up(self.center, 0.9), SURGE);
                    Phase::Settle { left: 7 }
                } else {
                    Phase::Aim {
                        left: left - 1,
                        total,
                        dir,
                        warned,
                    }
                }
            }
            Phase::Settle { left } => {
                if left <= 1 {
                    Phase::Done
                } else {
                    Phase::Settle { left: left - 1 }
                }
            }
            Phase::Done => Phase::Done,
        };
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
        if matches!(self.phase, Phase::Done) {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
