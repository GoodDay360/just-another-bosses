//! Swoop Pass: the Phantom lines up a broad lane from where it hangs toward its prey and sweeps
//! down it at low height. The lane is drawn on the floor (dusk, locking moon-white for the last
//! ticks) and is the exact hitbox: a 2.2-block-wide strip, physical (a raised shield facing the
//! lane's start — the Phantom's side — blocks it). Below half health it wheels at the far end and
//! sweeps back a second time.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit};
use crate::common::cine::stage::{self, Shockwave};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::{danger, landing, score, soar, warn_sound, DUSK, LOCK, MOON, NAME};

pub const CONFIG: &str = "\
[swoop_pass]
# A broad lane from the Phantom toward its prey that it sweeps down at low height: the drawn
# strip is the hitbox. Physical (a raised shield facing the lane's start blocks it). Below half
# health it sweeps twice, the second pass back from the far end.
range = 44.0
length_extra = 7.0
half_width = 1.1
damage = 10.0
windup_seconds = 1.2
";

const OPEN: Score = &[
    hit(0, "entity.phantom.flap", 0.55, 4.5),
    hit(0, "entity.phantom.ambient", 0.8, 3.0),
    hit(2, "entity.phantom.swoop", 0.75, 3.0),
];
const PASS: Score = &[
    hit(0, "entity.phantom.swoop", 0.5, 5.0),
    hit(0, "entity.player.attack.sweep", 0.8, 4.0),
    hit(1, "entity.phantom.bite", 0.6, 3.5),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    extra: f64,
    half: f64,
    damage: f32,
    windup: i32,
    passes: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let windup = (v.ranged("swoop_pass.windup_seconds", 1.2, 0.2, 5.0) * 20.0).round() as i32;
        Self {
            range: v.ranged("swoop_pass.range", 44.0, 8.0, 64.0),
            extra: v.ranged("swoop_pass.length_extra", 7.0, 2.0, 16.0),
            half: v.ranged("swoop_pass.half_width", 1.1, 0.4, 4.0),
            damage: v.ranged("swoop_pass.damage", 10.0, 0.0, 1000.0) as f32,
            windup: if enraged {
                (windup as f64 * 0.82).round() as i32
            } else {
                windup
            },
            passes: if enraged { 2 } else { 1 },
        }
    }
}

enum Phase {
    Aim {
        left: i32,
        total: i32,
        start: P,
        dir: [f64; 2],
        length: f64,
        warned: bool,
    },
    Dash {
        left: i32,
        total: i32,
        start: P,
        dir: [f64; 2],
        length: f64,
    },
    Settle { left: i32 },
    Done,
}

pub struct SwoopPass {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    passes_left: i32,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl SwoopPass {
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
        let start = cx
            .ground_below(shape::up(from, 0.6), 1.5, 8.0)
            .unwrap_or([from[0], from[1], from[2]]);
        let dir = shape::flat_dir(start, target);
        let length = shape::flat_distance(start, target) + settings.extra * k;
        let total = tell::windup(rng, (settings.windup - 6).max(LOCK + 4), 8, 0.25).max(LOCK + 4);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        Some(Self {
            settings,
            focus,
            k,
            passes_left: settings.passes,
            phase: Phase::Aim {
                left: total,
                total,
                start,
                dir,
                length,
                warned: false,
            },
            sound,
        })
    }

    fn lane_points(&self, start: P, dir: [f64; 2], length: f64) -> Vec<P> {
        let half = self.settings.half * self.k;
        let mut points = shape::strip(shape::up(start, 0.12), dir, length, half, 12, 3);
        // A chevron at the far end shows the direction of the sweep.
        let tip = shape::ahead(start, dir, length);
        for side in [1.0, -1.0] {
            let back = shape::turn(dir, std::f64::consts::PI + side * 0.5);
            points.extend(shape::line(
                shape::up(tip, 0.12),
                shape::up(shape::ahead(tip, back, half * 1.6), 0.12),
                3,
            ));
        }
        points
    }
}

impl Attack for SwoopPass {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Aim {
                left,
                total,
                start,
                mut dir,
                mut length,
                mut warned,
            } => {
                // The lane follows its prey until it locks.
                if left > LOCK
                    && let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5)
                {
                    let ground = landing(cx, target);
                    dir = shape::flat_dir(start, ground);
                    length = shape::flat_distance(start, ground) + self.settings.extra * self.k;
                }
                let points = self.lane_points(start, dir, length);
                danger(cx, &points, left);
                if !warned && left <= LOCK {
                    warned = true;
                    warn_sound(cx, "entity.phantom.swoop", shape::up(shape::ahead(start, dir, length * 0.5), 0.8), 1.7, 1.4);
                }
                if left <= 1 {
                    // The pass: the lane is struck as the Phantom sweeps down it.
                    let half = self.settings.half * self.k;
                    let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.6, 0.4);
                    let _ = strike::lane(cx, start, dir, length, half, 3.4 * self.k, blow, None);
                    score(&mut self.sound, shape::up(start, 1.0), PASS);
                    let mid = shape::ahead(start, dir, length * 0.5);
                    impact::flash(cx.host, cx.level, shape::up(mid, 0.8), MOON, Tier::Show);
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Shockwave::new(shape::up(mid, 0.08), half + 2.0, 8, Look::dust(DUSK, 1.7))
                            .trail(Look::of(Pt::Ash)),
                    );
                    let sweep = shape::line(
                        shape::up(start, 1.3),
                        shape::up(shape::ahead(start, dir, length), 1.3),
                        14,
                    );
                    look::draw(cx.host, cx.level, &Look::of(Pt::Ash).spread(0.2, 0.3, 0.2).count(2), &sweep, Tier::Show);
                    Phase::Dash {
                        left: 6,
                        total: 6,
                        start,
                        dir,
                        length,
                    }
                } else {
                    Phase::Aim {
                        left: left - 1,
                        total,
                        start,
                        dir,
                        length,
                        warned,
                    }
                }
            }
            Phase::Dash {
                left,
                total,
                start,
                dir,
                length,
            } => {
                // It sweeps visibly down the lane at a low height.
                let done = total - left;
                let k = (done + 1) as f64 / total.max(1) as f64;
                let pos = shape::ahead(start, dir, length * k);
                let at = shape::up(pos, 1.4);
                cx.entity.teleport_to(cx.host, at, Some([shape::yaw_of(dir), 0.0]));
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Ash).spread(0.25, 0.2, 0.25).count(2),
                    at,
                    Tier::Ambient,
                );
                if left <= 1 {
                    self.passes_left -= 1;
                    if self.passes_left > 0 {
                        // Wheel at the far end and line up a second pass back.
                        let end = shape::ahead(start, dir, length);
                        let target = cx
                            .aim_at(self.focus, self.settings.range * 1.5)
                            .map(|t| landing(cx, t))
                            .unwrap_or(end);
                        let from = cx.position().unwrap_or(shape::up(end, 1.4));
                        let next_start = cx
                            .ground_below(shape::up(from, 0.6), 1.5, 8.0)
                            .unwrap_or([from[0], from[1], from[2]]);
                        let next_dir = shape::flat_dir(next_start, target);
                        let next_len =
                            shape::flat_distance(next_start, target) + self.settings.extra * self.k;
                        let next_total = tell::windup(rng, 12, 6, 0.25).max(LOCK + 4);
                        if let Some(eyes) = cx.eyes() {
                            score(&mut self.sound, eyes, OPEN);
                        }
                        Phase::Aim {
                            left: next_total,
                            total: next_total,
                            start: next_start,
                            dir: next_dir,
                            length: next_len,
                            warned: false,
                        }
                    } else {
                        soar(cx, cx.position().unwrap_or([0.0; 3]));
                        Phase::Settle { left: 8 }
                    }
                } else {
                    Phase::Dash {
                        left: left - 1,
                        total,
                        start,
                        dir,
                        length,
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
