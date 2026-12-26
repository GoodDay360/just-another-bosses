//! Blinding Flash: the Guardian parts its shell (the eye glints — vulnerable while it charges and
//! briefly after) and aims a short, bright cone at its prey (9.5 blocks, 96° wide). The cone is
//! the exact hitbox: 9 soul (70% at the far arc) and **Blindness** for 3 s (milk lifts it). Step out
//! of the cone, or out of the eye's sight. Below half health it charges faster.
use mod_api::ServerHost;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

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

use super::{
    apply_effect, danger, eye_flag, glint, landing, score, set_eye, warn_sound, GLINT, LOCK, NAME,
};

pub const CONFIG: &str = "\
[blinding_flash]
# Eye open (vulnerable) while it aims a short cone and while it recovers. The cone (length,
# half-angle in degrees) is the exact hitbox: soul damage plus blindness (milk lifts it).
range = 40.0
length = 9.5
half_angle_degrees = 48.0
damage = 9.0
edge_share = 0.7
window_seconds = 0.65
blind_seconds = 3.0
after_seconds = 0.4
";

const OPEN: Score = &[
    hit(0, "entity.guardian.ambient", 0.8, 4.0),
    hit(0, "block.conduit.activate", 1.3, 2.5),
    roll(4, "entity.guardian.ambient", 1.0, 2.5, 2, 4, 0.08),
];
const FLASH: Score = &[
    hit(0, "entity.guardian.hurt", 0.7, 4.0),
    hit(0, "block.conduit.deactivate", 0.8, 3.5),
    hit(1, "block.glass.break", 0.85, 2.5),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    length: f64,
    half: f64,
    damage: f32,
    edge: f32,
    window: i32,
    blind: i32,
    after: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let ticks = |key: &str, default: f64| -> i32 {
            (v.ranged(key, default, 0.05, 20.0) * 20.0).round() as i32
        };
        let window = ticks("blinding_flash.window_seconds", 0.65);
        Self {
            range: v.ranged("blinding_flash.range", 40.0, 8.0, 64.0),
            length: v.ranged("blinding_flash.length", 9.5, 2.0, 20.0),
            half: v.ranged("blinding_flash.half_angle_degrees", 48.0, 10.0, 100.0).to_radians(),
            damage: v.ranged("blinding_flash.damage", 9.0, 0.0, 1000.0) as f32,
            edge: v.ranged("blinding_flash.edge_share", 0.7, 0.0, 1.0) as f32,
            window: if enraged {
                (window as f64 * 0.84).round() as i32
            } else {
                window
            },
            blind: ticks("blinding_flash.blind_seconds", 3.0),
            after: ticks("blinding_flash.after_seconds", 0.4),
        }
    }
}

enum Phase {
    Charge { left: i32, total: i32, dir: [f64; 2], warned: bool },
    After { left: i32 },
    Done,
}

pub struct BlindingFlash {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    eye: Arc<AtomicBool>,
    tick: i32,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl BlindingFlash {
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
        let dir = shape::flat_dir(from, target);
        let total = tell::windup(rng, (settings.window - 4).max(LOCK + 4), 6, 0.25).max(LOCK + 4);
        let eye = eye_flag(cx);
        set_eye(&eye, true);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        Some(Self {
            settings,
            focus,
            k,
            eye,
            tick: 0,
            phase: Phase::Charge {
                left: total,
                total,
                dir,
                warned: false,
            },
            sound,
        })
    }

    fn cone(&self, apex: P, dir: [f64; 2], left: i32, total: i32) -> Vec<P> {
        let len = self.settings.length * self.k;
        let half = self.settings.half;
        let ground = shape::up(apex, 0.12);
        let mut points = Vec::new();
        for d in [shape::turn(dir, half), shape::turn(dir, -half)] {
            points.extend(shape::line(ground, shape::ahead(ground, d, len), 7));
        }
        for frac in [0.5, 1.0] {
            let r = len * frac;
            for j in 0..7 {
                let a = -half + 2.0 * half * j as f64 / 6.0;
                points.push(shape::ahead(ground, shape::turn(dir, a), r));
            }
        }
        let grow = (1.0 - (left - 1).max(0) as f64 / total.max(1) as f64).clamp(0.05, 1.0);
        for j in 0..7 {
            let a = -half + 2.0 * half * j as f64 / 6.0;
            points.push(shape::ahead(ground, shape::turn(dir, a), len * 0.2 + len * 0.8 * grow));
        }
        points
    }

    fn flash(&mut self, cx: &mut Ctx<'_>, dir: [f64; 2]) {
        let Some(apex) = cx.position() else { return };
        let len = self.settings.length * self.k;
        let half = self.settings.half;
        let cos_half = half.cos();
        let players = cx.fighter_entities(64.0);
        let mut struck = Vec::new();
        for entity in players {
            let Some(at) = entity.position(&*cx.host) else { continue };
            let dx = at[0] - apex[0];
            let dz = at[2] - apex[2];
            let d = (dx * dx + dz * dz).sqrt();
            if d > len || d < 0.15 {
                continue;
            }
            if (dx / d) * dir[0] + (dz / d) * dir[1] < cos_half {
                continue;
            }
            if at[1] < apex[1] - 2.5 * self.k || at[1] > apex[1] + 4.0 * self.k {
                continue;
            }
            let fall = 1.0 - (1.0 - self.settings.edge) * (d / len) as f32;
            let blow = Blow::new(self.settings.damage * fall, Kind::Soul).push(0.3, 0.3);
            if strike::land(cx, entity, apex, blow, None) {
                struck.push(entity);
            }
        }
        apply_effect(cx, &struck, "minecraft:blindness", self.settings.blind, 0);
        let eyes = cx.eyes().unwrap_or(apex);
        impact::flash(cx.host, cx.level, eyes, GLINT, Tier::Show);
        let rays: Vec<P> = (0..5)
            .map(|j| {
                let a = -half + 2.0 * half * j as f64 / 4.0;
                shape::ahead(shape::up(apex, 0.7 * self.k), shape::turn(dir, a), len)
            })
            .collect();
        look::draw(cx.host, cx.level, &Look::dust(GLINT, 1.8), &rays, Tier::Show);
        look::draw(
            cx.host,
            cx.level,
            &Look::of(Pt::Glow).spread(0.25, 0.25, 0.25).count(2),
            &rays,
            Tier::Show,
        );
        score(&mut self.sound, eyes, FLASH);
    }
}

impl Attack for BlindingFlash {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Charge {
                left,
                total,
                mut dir,
                mut warned,
            } => {
                let Some(apex) = cx.position() else {
                    return Progress::Done;
                };
                if left > LOCK
                    && let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5)
                {
                    dir = shape::flat_dir(apex, landing(cx, target));
                }
                let points = self.cone(apex, dir, left, total);
                danger(cx, &points, left);
                if self.tick % 2 == 0 {
                    glint(cx, self.k, self.tick);
                }
                if !warned && left <= LOCK {
                    warned = true;
                    warn_sound(cx, "entity.guardian.ambient", shape::up(apex, 0.8), 1.8, 1.5);
                }
                if left <= 1 {
                    self.flash(cx, dir);
                    Phase::After {
                        left: self.settings.after,
                    }
                } else {
                    Phase::Charge {
                        left: left - 1,
                        total,
                        dir,
                        warned,
                    }
                }
            }
            Phase::After { left } => {
                glint(cx, self.k, self.tick);
                if left <= 1 {
                    Phase::Done
                } else {
                    Phase::After { left: left - 1 }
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
