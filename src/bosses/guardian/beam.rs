//! Watchful Beam — the Tide Guardian's signature: **The Watchful Eye**.
//!
//! It opens its eye (the shell parts: a bright eye glints at its face — this is the only time it
//! can be hurt) and charges a wide beam wedge locked on its prey: a 16.5-block wedge, 128° wide,
//! drawn sea-cyan and turning coral for the last ticks as its bearing follows the prey. When it
//! fires, everyone in the wedge takes soul damage (full near the eye, 60% at the far arc — armour
//! does not help; sidestep the wedge or get behind it). Afterwards the eye **stays open** while
//! the Guardian recovers — the best window in the fight. Below half health it charges faster.
use mod_api::ServerHost;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::{danger, eye_flag, glint, landing, score, set_eye, warn_sound, GLINT, LOCK, NAME, TIDE_BLAST};

pub const CONFIG: &str = "\
[watchful_beam]
# Eye open (vulnerable) while it charges a wedge and while it recovers after. The wedge (length,
# half-angle in degrees) is the exact hitbox: soul damage, full near the eye to edge_share at the
# far arc. Sidestep the wedge.
range = 40.0
length = 16.5
half_angle_degrees = 64.0
damage = 12.0
edge_share = 0.6
window_seconds = 1.2
recoil_seconds = 1.1
";

const OPEN: Score = &[
    hit(0, "entity.guardian.attack", 0.55, 4.5),
    hit(0, "block.conduit.activate", 0.6, 3.0),
    roll(6, "entity.guardian.ambient", 0.7, 3.0, 3, 6, 0.06),
];
const FIRE: Score = &[
    hit(0, "entity.guardian.attack", 0.5, 5.0),
    hit(0, "block.conduit.attack.target", 0.6, 4.0),
    hit(1, "entity.generic.explode", 0.8, 2.5),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    length: f64,
    half: f64,
    damage: f32,
    edge: f32,
    window: i32,
    recoil: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let ticks = |key: &str, default: f64| -> i32 {
            (v.ranged(key, default, 0.1, 20.0) * 20.0).round() as i32
        };
        let window = ticks("watchful_beam.window_seconds", 1.2);
        Self {
            range: v.ranged("watchful_beam.range", 40.0, 8.0, 64.0),
            length: v.ranged("watchful_beam.length", 16.5, 4.0, 30.0),
            half: v.ranged("watchful_beam.half_angle_degrees", 64.0, 15.0, 120.0).to_radians(),
            damage: v.ranged("watchful_beam.damage", 12.0, 0.0, 1000.0) as f32,
            edge: v.ranged("watchful_beam.edge_share", 0.6, 0.0, 1.0) as f32,
            window: if enraged {
                (window as f64 * 0.84).round() as i32
            } else {
                window
            },
            recoil: ticks("watchful_beam.recoil_seconds", 1.1),
        }
    }
}

enum Phase {
    Charge { left: i32, total: i32, dir: [f64; 2], warned: bool },
    Recoil { left: i32 },
    Done,
}

pub struct WatchfulBeam {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    eye: Arc<AtomicBool>,
    tick: i32,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl WatchfulBeam {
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
        let total = tell::windup(rng, (settings.window - 6).max(LOCK + 6), 8, 0.25).max(LOCK + 5);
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

    fn wedge(&self, apex: P, dir: [f64; 2], left: i32, total: i32) -> Vec<P> {
        let len = self.settings.length * self.k;
        let half = self.settings.half;
        let ground = shape::up(apex, 0.12);
        let mut points = Vec::new();
        for d in [shape::turn(dir, half), shape::turn(dir, -half)] {
            points.extend(shape::line(ground, shape::ahead(ground, d, len), 10));
        }
        for frac in [0.5, 0.75, 1.0] {
            let r = len * frac;
            let n = 9;
            for j in 0..n {
                let a = -half + 2.0 * half * j as f64 / (n - 1) as f64;
                let d = shape::turn(dir, a);
                points.push(shape::ahead(ground, d, r));
            }
        }
        // A filling arc that reaches the far edge as the beam is about to fire.
        let grow = (1.0 - (left - 1).max(0) as f64 / total.max(1) as f64).clamp(0.05, 1.0);
        let n = 9;
        for j in 0..n {
            let a = -half + 2.0 * half * j as f64 / (n - 1) as f64;
            let d = shape::turn(dir, a);
            points.push(shape::ahead(ground, d, len * 0.25 + len * 0.75 * grow));
        }
        points
    }

    fn fire(&mut self, cx: &mut Ctx<'_>, dir: [f64; 2]) {
        let Some(apex) = cx.position() else { return };
        let len = self.settings.length * self.k;
        let half = self.settings.half;
        let cos_half = half.cos();
        let players = cx.fighter_entities(64.0);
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
            let blow = Blow::new(self.settings.damage * fall, Kind::Soul).push(0.6, 0.4);
            let _ = strike::land(cx, entity, apex, blow, None);
        }
        // The beam itself: bright lines from the eye to the far arc.
        let len_k = len;
        let ground = shape::up(apex, 0.9 * self.k);
        let rays = 7;
        let mut points = Vec::new();
        for j in 0..rays {
            let a = -half + 2.0 * half * j as f64 / (rays - 1) as f64;
            let d = shape::turn(dir, a);
            points.extend(shape::line(ground, shape::ahead(shape::up(apex, 0.9 * self.k), d, len_k), 8));
        }
        look::draw(cx.host, cx.level, &Look::dust(GLINT, 1.8), &points, Tier::Show);
        impact::flash(cx.host, cx.level, ground, GLINT, Tier::Show);
        let mid = shape::ahead(shape::up(apex, 0.3), dir, len * 0.55);
        impact::blast(
            cx.host,
            cx.level,
            Some(cx.entity),
            mid,
            &TIDE_BLAST,
            Tier::Show,
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(mid, 4.0 * self.k, 9, Look::dust(super::TIDE, 1.7)).trail(Look::of(Pt::Bubble)),
        );
        score(&mut self.sound, ground, FIRE);
    }
}

impl Attack for WatchfulBeam {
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
                let points = self.wedge(apex, dir, left, total);
                danger(cx, &points, left);
                if self.tick % 2 == 0 {
                    glint(cx, self.k, self.tick);
                }
                if !warned && left <= LOCK {
                    warned = true;
                    warn_sound(cx, "entity.guardian.attack", shape::up(apex, 0.8), 1.9, 1.4);
                }
                if left <= 1 {
                    self.fire(cx, dir);
                    let health = cx.living.health(&*cx.host).unwrap_or(0.0);
                    let _ = health;
                    Phase::Recoil {
                        left: self.settings.recoil,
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
            Phase::Recoil { left } => {
                // The eye stays open through the recoil: the punish window.
                glint(cx, self.k, self.tick);
                if let Some(eyes) = cx.eyes() {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Bubble).spread(0.4 * self.k, 0.3 * self.k, 0.4 * self.k).count(2),
                        eyes,
                        Tier::Ambient,
                    );
                }
                if left <= 1 {
                    Phase::Done
                } else {
                    Phase::Recoil { left: left - 1 }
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
