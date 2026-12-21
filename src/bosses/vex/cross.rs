//! Cross Step: two (three below half health) broad slash lanes cross at its prey's spot, drawn as
//! strips on the floor. The Vex steps to the start of the first arm, turns **solid** (golden
//! glint — the swing window), and dashes down the arm when it locks amber: physical damage on the
//! strip (a raised shield facing the arm's start blocks it). Then it blinks to the next arm and
//! repeats — the second arm crosses the first at a right angle, the third (enraged) runs diagonal.
use mod_api::ServerHost;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit};
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::{danger, landing, score, set_solid, solid, warn_sound, BLUE, LOCK, NAME, SOLID};

pub const CONFIG: &str = "\
[cross_step]
# Lanes crossing at the prey's spot: the Vex steps to an arm's start, turns SOLID (the swing
# window), and dashes down the arm when it locks amber: physical damage on the strip (a raised
# shield facing the arm's start blocks it). Below half health a third, diagonal arm joins.
range = 32.0
arm = 5.0
half_width = 0.9
damage = 8.0
arms = 2
arms_enraged = 3
prep_ticks = 8
window_ticks = 14
";

const IN: Score = &[
    hit(0, "entity.enderman.teleport", 0.85, 3.0),
    hit(0, "entity.vex.ambient", 1.15, 2.5),
];
const DASH: Score = &[
    hit(0, "entity.vex.attack", 0.6, 4.0),
    hit(0, "entity.player.attack.sweep", 0.85, 3.5),
    hit(1, "entity.vex.charge", 0.75, 2.5),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    arm: f64,
    half: f64,
    damage: f32,
    arms: usize,
    prep: i32,
    window: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let key = if enraged { "cross_step.arms_enraged" } else { "cross_step.arms" };
        Self {
            range: v.ranged("cross_step.range", 32.0, 6.0, 48.0),
            arm: v.ranged("cross_step.arm", 5.0, 2.0, 12.0),
            half: v.ranged("cross_step.half_width", 0.9, 0.3, 4.0),
            damage: v.ranged("cross_step.damage", 8.0, 0.0, 1000.0) as f32,
            arms: v.ranged(key, if enraged { 3.0 } else { 2.0 }, 1.0, 4.0) as usize,
            prep: v.ranged("cross_step.prep_ticks", 8.0, 2.0, 40.0) as i32,
            window: v.ranged("cross_step.window_ticks", 14.0, LOCK as f64 + 2.0, 60.0) as i32,
        }
    }
}

enum Phase {
    /// Setting up for `arm`: `left` ticks to its dash; solid once `left <= window`.
    Step {
        arm: usize,
        left: i32,
        at_start: bool,
        warned: bool,
    },
    /// Dashing down the arm (show only; the strip was struck as it began).
    Dash { arm: usize, left: i32 },
    Settle { left: i32 },
    Done,
}

pub struct CrossStep {
    settings: Settings,
    k: f64,
    tangible: Arc<AtomicBool>,
    center: P,
    base: [f64; 2],
    tick: i32,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl CrossStep {
    pub fn start(
        cx: &mut Ctx<'_>,
        _rng: &mut Rng,
        focus: u32,
        enraged: bool,
        k: f64,
        tangible: &Arc<AtomicBool>,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let target = landing(cx, cx.aim_at(Some(focus), settings.range * 1.5)?);
        let from = cx.position()?;
        let base = shape::flat_dir(from, target);
        let total = settings.prep + settings.window;
        Some(Self {
            settings,
            k,
            tangible: tangible.clone(),
            center: target,
            base,
            tick: 0,
            phase: Phase::Step {
                arm: 0,
                left: total,
                at_start: false,
                warned: false,
            },
            sound: Vec::new(),
        })
    }

    fn axis(&self, arm: usize) -> [f64; 2] {
        let angle = match arm {
            0 => 0.0,
            1 => std::f64::consts::FRAC_PI_2,
            _ => std::f64::consts::FRAC_PI_4,
        };
        shape::turn(self.base, angle)
    }

    /// The arm's start point, its direction, and its length.
    fn arm_geometry(&self, arm: usize) -> (P, [f64; 2], f64) {
        let d = self.axis(arm);
        let len = self.settings.arm * 2.0 * self.k;
        let start = shape::ahead(self.center, d, -self.settings.arm * self.k);
        (shape::up(start, 0.12), d, len)
    }
}

impl Attack for CrossStep {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Step {
                arm,
                left,
                mut at_start,
                mut warned,
            } => {
                let (start, dir, len) = self.arm_geometry(arm);
                let half = self.settings.half * self.k;
                let window = self.settings.window;
                let strip = shape::strip(start, dir, len, half, 12, 3);
                danger(cx, &strip, left);
                if left <= window {
                    if !at_start {
                        at_start = true;
                        let from = cx.position();
                        if let Some(from) = from {
                            look::puff(
                                cx.host,
                                cx.level,
                                &Look::of(Pt::LargeSmoke).spread(0.4 * self.k, 0.5 * self.k, 0.4 * self.k).speed(0.05).count(12),
                                shape::up(from, 0.9 * self.k),
                                Tier::Show,
                            );
                        }
                        cx.entity.teleport_to(cx.host, shape::up(start, 0.35 * self.k), None);
                        set_solid(&self.tangible, true);
                        if let Some(eyes) = cx.eyes() {
                            score(&mut self.sound, eyes, IN);
                        }
                    }
                    solid(cx, self.k, self.tick);
                    if !warned && left <= LOCK {
                        warned = true;
                        warn_sound(cx, "entity.vex.charge", shape::up(start, 0.8 * self.k), 1.7, 1.5);
                    }
                }
                if left <= 1 {
                    // The dash: the strip is struck as it begins.
                    let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.5, 0.4);
                    let _ = strike::lane(cx, start, dir, len, half, 3.0 * self.k, blow, None);
                    let mid = shape::ahead(start, dir, len * 0.5);
                    impact::flash(cx.host, cx.level, shape::up(mid, 0.8 * self.k), SOLID, Tier::Show);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::dust(BLUE, 1.5).spread(half, 0.3, half).count(8),
                        shape::up(mid, 0.4),
                        Tier::Show,
                    );
                    score(&mut self.sound, shape::up(start, 0.8 * self.k), DASH);
                    set_solid(&self.tangible, false);
                    Phase::Dash { arm, left: 4 }
                } else {
                    Phase::Step {
                        arm,
                        left: left - 1,
                        at_start,
                        warned,
                    }
                }
            }
            Phase::Dash { arm, left } => {
                let (start, dir, len) = self.arm_geometry(arm);
                let total = 4.0;
                let progress = 1.0 - (left - 1).max(0) as f64 / total;
                let pos = shape::ahead(start, dir, len * progress);
                cx.entity.teleport_to(
                    cx.host,
                    shape::up(pos, 0.5 * self.k),
                    Some([shape::yaw_of(dir), 0.0]),
                );
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::LargeSmoke).spread(0.3 * self.k, 0.3 * self.k, 0.3 * self.k).count(2),
                    shape::up(pos, 0.8 * self.k),
                    Tier::Ambient,
                );
                if left <= 1 {
                    if arm + 1 < self.settings.arms {
                        let window = self.settings.window;
                        let prep = 4;
                        Phase::Step {
                            arm: arm + 1,
                            left: prep + window,
                            at_start: false,
                            warned: false,
                        }
                    } else {
                        Phase::Settle { left: 10 }
                    }
                } else {
                    Phase::Dash { arm, left: left - 1 }
                }
            }
            Phase::Settle { left } => {
                if left % 3 == 0
                    && let Some(eyes) = cx.eyes()
                {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::LargeSmoke).spread(0.3 * self.k, 0.2 * self.k, 0.3 * self.k).count(1),
                        eyes,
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

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {
        set_solid(&self.tangible, false);
    }
}
