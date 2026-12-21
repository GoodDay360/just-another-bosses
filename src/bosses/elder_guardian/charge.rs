//! Phantom Charge: the Ancient Guardian turns half-spectral (ghost-light streams off it) and lines
//! up a broad charge lane from itself toward its prey — 2.4 blocks wide and 14 long, the strip
//! drawn sea-blue and locking curse-violet, its bearing following the prey until locked. When it
//! locks the Elder rockets down the lane in a ghost-trailed rush: physical damage to everyone on
//! the strip (a raised shield facing the charge's start blocks it), then it settles at the far
//! end for a breath — the opening. Step off the lane.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::{danger, ground_at, landing, score, warn_sound, GLINT, LOCK, NAME};

pub const CONFIG: &str = "\
[phantom_charge]
# A broad lane from the Elder toward its prey that it charges down, half-spectral: physical
# damage on the strip (a raised shield facing the lane's start blocks it). Step off the lane.
range = 40.0
length = 14.0
half_width = 1.2
damage = 12.0
windup_seconds = 1.2
dash_ticks = 8
";

const OPEN: Score = &[
    hit(0, "entity.guardian.ambient", 0.55, 4.5),
    hit(0, "block.conduit.ambient", 0.75, 3.0),
    roll(4, "entity.elder_guardian.ambient", 0.65, 3.0, 2, 6, 0.05),
];
const DASH: Score = &[
    hit(0, "entity.guardian.attack", 0.6, 4.5),
    hit(0, "entity.generic.splash", 0.8, 3.5),
    hit(0, "entity.player.attack.sweep", 0.9, 3.5),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    length: f64,
    half: f64,
    damage: f32,
    windup: i32,
    dash: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let windup = (v.ranged("phantom_charge.windup_seconds", 1.2, 0.2, 10.0) * 20.0).round() as i32;
        Self {
            range: v.ranged("phantom_charge.range", 40.0, 8.0, 64.0),
            length: v.ranged("phantom_charge.length", 14.0, 4.0, 30.0),
            half: v.ranged("phantom_charge.half_width", 1.2, 0.4, 5.0),
            damage: v.ranged("phantom_charge.damage", 12.0, 0.0, 1000.0) as f32,
            windup: if enraged {
                (windup as f64 * 0.84).round() as i32
            } else {
                windup
            },
            dash: v.ranged("phantom_charge.dash_ticks", 8.0, 2.0, 30.0) as i32,
        }
    }
}

enum Phase {
    Aim { left: i32, total: i32, dir: [f64; 2], warned: bool },
    Dash { left: i32, total: i32, dir: [f64; 2] },
    Settle { left: i32 },
    Done,
}

pub struct PhantomCharge {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    start: P,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl PhantomCharge {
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
        let start = ground_at(cx, from);
        let dir = shape::flat_dir(start, target);
        let total = tell::windup(rng, (settings.windup - 6).max(LOCK + 4), 8, 0.25).max(LOCK + 4);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        Some(Self {
            settings,
            focus,
            k,
            start,
            phase: Phase::Aim {
                left: total,
                total,
                dir,
                warned: false,
            },
            sound,
        })
    }

    fn strip(&self, dir: [f64; 2], left: i32, total: i32) -> Vec<P> {
        let len = self.settings.length * self.k;
        let half = self.settings.half * self.k;
        let from = shape::up(self.start, 0.12);
        let mut points = shape::strip(from, dir, len, half, 13, 3);
        let grow = (1.0 - (left - 1).max(0) as f64 / total.max(1) as f64).clamp(0.05, 1.0);
        points.extend(shape::line(
            from,
            shape::up(shape::ahead(self.start, dir, len * grow), 0.12),
            9,
        ));
        points
    }
}

impl Attack for PhantomCharge {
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
                    dir = shape::flat_dir(self.start, landing(cx, target));
                }
                let points = self.strip(dir, left, total);
                danger(cx, &points, left);
                if self.tick_ghost(cx) {
                    // spectral wisps at its body while it charges
                }
                if !warned && left <= LOCK {
                    warned = true;
                    warn_sound(cx, "entity.elder_guardian.curse", shape::up(self.start, 1.2), 1.8, 1.3);
                }
                if left <= 1 {
                    let len = self.settings.length * self.k;
                    let half = self.settings.half * self.k;
                    let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.9, 0.5);
                    let _ = strike::lane(cx, self.start, dir, len, half, 3.5 * self.k, blow, None);
                    score(&mut self.sound, shape::up(self.start, 1.0), DASH);
                    Phase::Dash {
                        left: self.settings.dash,
                        total: self.settings.dash,
                        dir,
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
            Phase::Dash { left, total, dir } => {
                let len = self.settings.length * self.k;
                let progress = 1.0 - (left - 1).max(0) as f64 / total.max(1) as f64;
                let pos = shape::ahead(self.start, dir, len * progress);
                cx.entity.teleport_to(cx.host, shape::up(pos, 0.2), Some([shape::yaw_of(dir), 0.0]));
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Soul).spread(0.5 * self.k, 0.6 * self.k, 0.5 * self.k).count(4),
                    shape::up(pos, 1.4 * self.k),
                    Tier::Show,
                );
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::LargeSmoke).spread(0.5 * self.k, 0.5 * self.k, 0.5 * self.k).count(3),
                    shape::up(pos, 1.0 * self.k),
                    Tier::Ambient,
                );
                if left % 2 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::dust(GLINT, 1.6).spread(0.4 * self.k, 0.5 * self.k, 0.4 * self.k).count(3),
                        shape::up(pos, 1.2 * self.k),
                        Tier::Show,
                    );
                }
                if left <= 1 {
                    impact::flash(cx.host, cx.level, shape::up(pos, 1.0), GLINT, Tier::Show);
                    impact::blast(
                        cx.host,
                        cx.level,
                        Some(cx.entity),
                        shape::up(pos, 0.6),
                        &super::DEEP_BLAST,
                        Tier::Show,
                    );
                    Phase::Settle { left: 14 }
                } else {
                    Phase::Dash {
                        left: left - 1,
                        total,
                        dir,
                    }
                }
            }
            Phase::Settle { left } => {
                if left % 3 == 0
                    && let Some(feet) = cx.position()
                {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Bubble).spread(0.4 * self.k, 0.3 * self.k, 0.4 * self.k).count(2),
                        shape::up(feet, 1.0),
                        Tier::Ambient,
                    );
                }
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

impl PhantomCharge {
    fn tick_ghost(&mut self, cx: &mut Ctx<'_>) -> bool {
        if let Some(eyes) = cx.eyes() {
            look::puff(
                cx.host,
                cx.level,
                &Look::dust(GLINT, 1.3).spread(0.6 * self.k, 0.6 * self.k, 0.6 * self.k).count(2),
                eyes,
                Tier::Ambient,
            );
        }
        true
    }
}
