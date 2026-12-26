//! Spike Ring: the Guardian's shell seals shut (the eye is not exposed) and a ring band around it
//! — 3.0 to 5.2 blocks out, its own body inside the safe centre, open ground beyond the outer
//! edge — fills with prismarine spikes. Both rings are drawn sea-cyan and lock coral for the last
//! ticks; when they close, spikes erupt all round the band: physical damage and a launch upward
//! (a raised shield facing the Guardian blocks it). Then the shell cracks open and the eye glints
//! for a moment: the opening. Below half health it erupts faster.
use mod_api::ServerHost;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Spikes};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::{danger, eye_flag, glint, ground_at, score, set_eye, warn_sound, LOCK, NAME};

pub const CONFIG: &str = "\
[spike_ring]
# A ring band around the Guardian (inner to outer) erupts in prismarine spikes: physical damage
# and a launch (a raised shield facing the Guardian blocks it). The centre and beyond the outer
# edge are safe. After the eruption the eye opens for open_seconds (a window).
range = 40.0
inner = 3.0
outer = 5.2
damage = 11.5
windup_seconds = 1.0
open_seconds = 0.7
";

const OPEN: Score = &[
    hit(0, "block.conduit.ambient", 0.6, 3.5),
    hit(0, "entity.guardian.ambient", 0.6, 3.0),
    roll(4, "block.bubble_column.upwards_inside", 0.6, 3.0, 2, 4, 0.06),
];
const ERUPT: Score = &[
    hit(0, "entity.guardian.attack", 0.6, 4.5),
    hit(0, "item.mace.smash_ground", 0.7, 3.0),
    hit(1, "block.stone.break", 0.65, 3.0),
];

#[derive(Clone, Copy)]
struct Settings {
    inner: f64,
    outer: f64,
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
        let windup = ticks("spike_ring.windup_seconds", 1.0);
        Self {
            inner: v.ranged("spike_ring.inner", 3.0, 1.0, 10.0),
            outer: v.ranged("spike_ring.outer", 5.2, 1.5, 12.0),
            damage: v.ranged("spike_ring.damage", 11.5, 0.0, 1000.0) as f32,
            windup: if enraged {
                (windup as f64 * 0.84).round() as i32
            } else {
                windup
            },
            open: ticks("spike_ring.open_seconds", 0.7),
        }
    }
}

enum Phase {
    Aim { left: i32, total: i32, warned: bool },
    Peek { left: i32 },
    Done,
}

pub struct SpikeRing {
    settings: Settings,
    k: f64,
    eye: Arc<AtomicBool>,
    center: P,
    tick: i32,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl SpikeRing {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        _focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let from = cx.position()?;
        let center = ground_at(cx, from);
        let total = tell::windup(rng, (settings.windup - 6).max(LOCK + 4), 8, 0.25).max(LOCK + 4);
        let eye = eye_flag(cx);
        set_eye(&eye, false);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        Some(Self {
            settings,
            k,
            eye,
            center,
            tick: 0,
            phase: Phase::Aim {
                left: total,
                total,
                warned: false,
            },
            sound,
        })
    }

    fn rings(&self, left: i32, total: i32) -> Vec<P> {
        let inner = self.settings.inner * self.k;
        let outer = self.settings.outer * self.k;
        let grow = (1.0 - (left - 1).max(0) as f64 / total.max(1) as f64).clamp(0.05, 1.0);
        let mid = inner + (outer - inner) * grow;
        let ground = shape::up(self.center, 0.12);
        let mut points = shape::ring(ground, outer, 28, 0.0);
        points.extend(shape::ring(ground, inner, 22, 0.0));
        points.extend(shape::ring(ground, mid, 18, left as f64 * 0.12));
        points
    }
}

impl Attack for SpikeRing {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Aim {
                left,
                total,
                mut warned,
            } => {
                let points = self.rings(left, total);
                danger(cx, &points, left);
                if !warned && left <= LOCK {
                    warned = true;
                    warn_sound(cx, "entity.guardian.ambient", shape::up(self.center, 0.8), 1.8, 1.4);
                }
                if left <= 1 {
                    let inner = self.settings.inner * self.k;
                    let outer = self.settings.outer * self.k;
                    let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.5, 0.55);
                    let _ = strike::band(cx, self.center, inner, outer, 4.0 * self.k, blow, None);
                    let mid = (inner + outer) * 0.5;
                    let n = 12;
                    let spikes: Vec<P> = (0..n)
                        .map(|j| {
                            let a = j as f64 / n as f64 * std::f64::consts::TAU + left as f64 * 0.1;
                            [self.center[0] + mid * a.cos(), self.center[1], self.center[2] + mid * a.sin()]
                        })
                        .collect();
                    Spikes::erupt(
                        cx.host,
                        cx.dimension,
                        "minecraft:prismarine_bricks",
                        &spikes,
                        (2.6 * self.k) as f32,
                        (1.0 * self.k) as f32,
                        3,
                        10,
                        10,
                        rng,
                    );
                    impact::flash(cx.host, cx.level, shape::up(self.center, 0.8), super::CORAL, Tier::Show);
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Shockwave::new(shape::up(self.center, 0.08), outer + 1.6, 9, Look::dust(super::TIDE, 1.7))
                            .trail(Look::of(Pt::Bubble)),
                    );
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Splash).spread(0.2, 0.25, 0.2).count(2),
                        &shape::ring(shape::up(self.center, 0.3), mid, 16, 0.0),
                        Tier::Show,
                    );
                    score(&mut self.sound, shape::up(self.center, 0.7), ERUPT);
                    // The shell cracks open: a peek window.
                    set_eye(&self.eye, true);
                    Phase::Peek {
                        left: self.settings.open,
                    }
                } else {
                    Phase::Aim {
                        left: left - 1,
                        total,
                        warned,
                    }
                }
            }
            Phase::Peek { left } => {
                glint(cx, self.k, self.tick);
                if left <= 1 {
                    Phase::Done
                } else {
                    Phase::Peek { left: left - 1 }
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
