//! Tail Sweep: the Guardian tucks its shell and swings its armoured tail in a wide arc around its
//! back and flanks (a band 3.0 to 5.8 blocks out, 220° wide, turning with its prey until it locks
//! coral). The arc is the exact hitbox: physical damage and a strong shove outward (a raised
//! shield facing the Guardian blocks it). Just inside the inner edge or beyond the outer edge is
//! safe. After the sweep the shell cracks open for a moment — the eye glints and it can be hit.
use mod_api::ServerHost;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Slash};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::{danger, eye_flag, glint, ground_at, landing, score, set_eye, warn_sound, CORAL, LOCK, NAME};

pub const CONFIG: &str = "\
[tail_sweep]
# An arc band around the Guardian (inner to outer, arc_degrees wide) sweeping around the prey's
# bearing until it locks coral: physical damage and a strong shove outward (a raised shield
# facing the Guardian blocks it). After the sweep the eye opens for open_seconds (a window).
range = 40.0
inner = 3.0
outer = 5.8
arc_degrees = 220.0
damage = 12.0
windup_seconds = 0.95
open_seconds = 0.7
";

const OPEN: Score = &[
    hit(0, "entity.guardian.ambient", 0.6, 4.0),
    hit(0, "block.bubble_column.upwards_inside", 0.8, 2.5),
    roll(4, "entity.guardian.attack", 0.9, 2.5, 2, 4, 0.08),
];
const LASH: Score = &[
    hit(0, "entity.guardian.attack", 0.55, 4.5),
    hit(0, "entity.player.attack.sweep", 0.8, 4.0),
    hit(1, "entity.guardian.hurt", 0.75, 3.0),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    inner: f64,
    outer: f64,
    arc: f64,
    damage: f32,
    windup: i32,
    open: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let ticks = |key: &str, default: f64| -> i32 {
            (v.ranged(key, default, 0.05, 20.0) * 20.0).round() as i32
        };
        let windup = ticks("tail_sweep.windup_seconds", 0.95);
        Self {
            range: v.ranged("tail_sweep.range", 40.0, 8.0, 64.0),
            inner: v.ranged("tail_sweep.inner", 3.0, 1.0, 10.0),
            outer: v.ranged("tail_sweep.outer", 5.8, 1.5, 12.0),
            arc: v.ranged("tail_sweep.arc_degrees", 220.0, 40.0, 360.0).to_radians(),
            damage: v.ranged("tail_sweep.damage", 12.0, 0.0, 1000.0) as f32,
            windup: if enraged {
                (windup as f64 * 0.84).round() as i32
            } else {
                windup
            },
            open: ticks("tail_sweep.open_seconds", 0.7),
        }
    }
}

enum Phase {
    Aim { left: i32, total: i32, dir: [f64; 2], warned: bool },
    Open { left: i32 },
    Done,
}

pub struct TailSweep {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    eye: Arc<AtomicBool>,
    center: P,
    tick: i32,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl TailSweep {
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
        let total = tell::windup(rng, (settings.windup - 6).max(LOCK + 4), 8, 0.25).max(LOCK + 4);
        let eye = eye_flag(cx);
        set_eye(&eye, false);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        Some(Self {
            settings,
            focus,
            k,
            eye,
            center,
            tick: 0,
            phase: Phase::Aim {
                left: total,
                total,
                dir,
                warned: false,
            },
            sound,
        })
    }

    fn half(&self) -> f64 {
        self.settings.arc * 0.5
    }

    fn arc_points(&self, dir: [f64; 2]) -> Vec<P> {
        let inner = self.settings.inner * self.k;
        let outer = self.settings.outer * self.k;
        let half = self.half();
        let ground = shape::up(self.center, 0.12);
        let mut points = shape::arc(ground, inner, dir, self.settings.arc, 13);
        points.extend(shape::arc(ground, outer, dir, self.settings.arc, 14));
        for side in [half, -half] {
            let d = shape::turn(dir, side);
            points.extend(shape::line(
                shape::ahead(ground, d, inner),
                shape::ahead(ground, d, outer),
                3,
            ));
        }
        points
    }
}

impl Attack for TailSweep {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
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
                let points = self.arc_points(dir);
                danger(cx, &points, left);
                if !warned && left <= LOCK {
                    warned = true;
                    warn_sound(cx, "entity.guardian.attack", shape::up(self.center, 0.8), 1.8, 1.4);
                }
                if left <= 1 {
                    let inner = self.settings.inner * self.k;
                    let outer = self.settings.outer * self.k;
                    let half = self.half();
                    let cos_half = half.cos();
                    let blow = Blow::new(self.settings.damage, Kind::Physical).push(1.2, 0.5);
                    for (entity, at) in strike::within(cx, self.center, outer, 4.5 * self.k) {
                        let d = shape::flat_distance(at, self.center);
                        if d < inner || d > outer {
                            continue;
                        }
                        let bearing = shape::flat_dir(self.center, at);
                        if bearing[0] * dir[0] + bearing[1] * dir[1] < cos_half {
                            continue;
                        }
                        let _ = strike::land(cx, entity, self.center, blow, None);
                    }
                    // The tail whips across the arc.
                    let mid_r = (inner + outer) * 0.5;
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Slash {
                            center: shape::up(self.center, 0.35),
                            radius: mid_r,
                            from: shape::turn(dir, -half),
                            sweep: self.settings.arc,
                            ticks: 6,
                            look: Look::dust(CORAL, 1.8),
                            depth: 3,
                            t: 0,
                        },
                    );
                    let n = 12;
                    let puffs: Vec<P> = (0..n)
                        .map(|j| {
                            let me = (j as f64 / (n - 1) as f64 - 0.5) * self.settings.arc;
                            shape::up(shape::ahead(self.center, shape::turn(dir, me), mid_r), 0.4)
                        })
                        .collect();
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Splash).spread(0.2, 0.2, 0.2).count(2),
                        &puffs,
                        Tier::Show,
                    );
                    impact::flash(cx.host, cx.level, shape::up(self.center, 0.9), CORAL, Tier::Show);
                    score(&mut self.sound, shape::up(self.center, 0.7), LASH);
                    // The shell cracks open: the eye is exposed for a moment.
                    set_eye(&self.eye, true);
                    Phase::Open {
                        left: self.settings.open,
                    }
                } else {
                    Phase::Aim {
                        left: left - 1,
                        total,
                        dir,
                        warned,
                    }
                }
            }
            Phase::Open { left } => {
                glint(cx, self.k, self.tick);
                if left <= 1 {
                    Phase::Done
                } else {
                    Phase::Open { left: left - 1 }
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

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {
        set_eye(&self.eye, false);
    }
}
