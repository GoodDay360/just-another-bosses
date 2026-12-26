//! Sweeping Beam: the Ancient Guardian's eye swells and a wide sector (17 blocks out, 165° wide)
//! is scored faintly on the floor; its base bearing follows its prey while it charges. Then the
//! beam fires from the eye and **sweeps** across the whole sector from one edge to the other over
//! about a second: the moving ray (1.4 blocks wide each side, drawn bright as it travels) is the
//! danger — soul damage to anyone it crosses, once per sweep, more near the Elder. Read the
//! direction of the sweep and get out of its arc, or slip behind the ray.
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

use super::{danger, ground_at, landing, score, warn_sound, ABYSS, CURSE, GLINT, LOCK, NAME};

pub const CONFIG: &str = "\
[sweeping_beam]
# A sector (length, arc_degrees) whose base bearing tracks the prey while charging; then a beam
# ray sweeps from one edge to the other over sweep_seconds: soul damage on the ray (falloff to
# edge_share near the far end), each target once per sweep.
range = 40.0
length = 17.0
width = 1.4
arc_degrees = 165.0
damage = 11.0
edge_share = 0.6
charge_seconds = 0.5
sweep_seconds = 1.0
";

const OPEN: Score = &[
    hit(0, "entity.elder_guardian.ambient", 0.6, 4.5),
    hit(0, "block.conduit.activate", 0.85, 3.0),
    roll(4, "entity.guardian.ambient", 0.9, 2.5, 2, 5, 0.07),
];
const SWEEP: Score = &[
    hit(0, "entity.elder_guardian.ambient_land", 0.7, 4.5),
    hit(0, "block.conduit.attack.target", 0.7, 4.0),
    roll(2, "entity.guardian.attack", 0.9, 3.0, 2, 6, 0.05),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    length: f64,
    width: f64,
    arc: f64,
    damage: f32,
    edge: f32,
    charge: i32,
    sweep: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let ticks = |key: &str, default: f64| -> i32 {
            (v.ranged(key, default, 0.1, 10.0) * 20.0).round() as i32
        };
        let charge = ticks("sweeping_beam.charge_seconds", 0.5);
        let sweep = ticks("sweeping_beam.sweep_seconds", 1.0);
        Self {
            range: v.ranged("sweeping_beam.range", 40.0, 8.0, 64.0),
            length: v.ranged("sweeping_beam.length", 17.0, 4.0, 32.0),
            width: v.ranged("sweeping_beam.width", 1.4, 0.4, 4.0),
            arc: v.ranged("sweeping_beam.arc_degrees", 165.0, 30.0, 320.0).to_radians(),
            damage: v.ranged("sweeping_beam.damage", 11.0, 0.0, 1000.0) as f32,
            edge: v.ranged("sweeping_beam.edge_share", 0.6, 0.0, 1.0) as f32,
            charge: if enraged {
                (charge as f64 * 0.85).round() as i32
            } else {
                charge
            },
            sweep: if enraged {
                (sweep as f64 * 0.88).round() as i32
            } else {
                sweep
            },
        }
    }
}

enum Phase {
    Charge { left: i32, base: [f64; 2], warned: bool },
    Sweep { left: i32, total: i32, base: [f64; 2] },
    Settle { left: i32 },
    Done,
}

pub struct SweepingBeam {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    center: P,
    struck: Vec<u32>,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl SweepingBeam {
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
        let base = shape::flat_dir(center, target);
        let total = tell::windup(rng, (settings.charge - 4).max(LOCK + 4), 6, 0.25).max(LOCK + 4);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        Some(Self {
            settings,
            focus,
            k,
            center,
            struck: Vec::new(),
            phase: Phase::Charge {
                left: total,
                base,
                warned: false,
            },
            sound,
        })
    }

    fn sector(&self, base: [f64; 2]) -> Vec<P> {
        let len = self.settings.length * self.k;
        let half = self.settings.arc * 0.5;
        let ground = shape::up(self.center, 0.12);
        let mut points = shape::arc(ground, len, base, self.settings.arc, 16);
        for d in [shape::turn(base, half), shape::turn(base, -half)] {
            points.extend(shape::line(ground, shape::ahead(ground, d, len), 10));
        }
        // Faint ribs every few degrees so the sweep's range reads at a glance.
        for i in 1..5 {
            let a = -half + self.settings.arc * i as f64 / 5.0;
            let d = shape::turn(base, a);
            points.extend(shape::line(
                shape::ahead(ground, d, 2.0),
                shape::ahead(ground, d, len),
                5,
            ));
        }
        points
    }

    fn ray_dir(&self, base: [f64; 2], progress: f64) -> [f64; 2] {
        let half = self.settings.arc * 0.5;
        let angle = -half + self.settings.arc * progress.clamp(0.0, 1.0);
        shape::turn(base, angle)
    }
}

impl Attack for SweepingBeam {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Charge {
                left,
                mut base,
                mut warned,
            } => {
                if left > LOCK
                    && let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5)
                {
                    base = shape::flat_dir(self.center, landing(cx, target));
                }
                let points = self.sector(base);
                // Drawn in the aim colour while it forms; warn on the lock.
                look::draw(
                    cx.host,
                    cx.level,
                    &Look::dust(if left <= LOCK { CURSE } else { ABYSS }, 1.35),
                    &points,
                    Tier::Danger,
                );
                if !warned && left <= LOCK {
                    warned = true;
                    warn_sound(cx, "entity.elder_guardian.curse", shape::up(self.center, 1.2), 1.9, 1.4);
                }
                if left <= 1 {
                    self.struck.clear();
                    if let Some(eyes) = cx.eyes() {
                        score(&mut self.sound, eyes, SWEEP);
                    }
                    danger(cx, &self.sector(base), 1);
                    Phase::Sweep {
                        left: self.settings.sweep,
                        total: self.settings.sweep,
                        base,
                    }
                } else {
                    Phase::Charge {
                        left: left - 1,
                        base,
                        warned,
                    }
                }
            }
            Phase::Sweep { left, total, base } => {
                let progress = (1.0 - left as f64 / total.max(1) as f64).clamp(0.0, 1.0);
                let dir = self.ray_dir(base, progress);
                let len = self.settings.length * self.k;
                let half = self.settings.width * self.k;
                // The ray is the danger; the rest of the sector is fading.
                let ray = shape::line(
                    shape::up(self.center, 0.25),
                    shape::up(shape::ahead(self.center, dir, len), 0.25),
                    (len * 0.8) as usize + 2,
                );
                look::draw(cx.host, cx.level, &Look::of(Pt::Bubble).spread(0.2, 0.3, 0.2).count(2), &ray, Tier::Danger);
                look::draw(cx.host, cx.level, &Look::dust(GLINT, 1.8), &ray, Tier::Danger);
                self.sector_soft(cx, base);
                // Strike whoever the ray crosses (once each).
                for (entity, at) in strike::within(cx, self.center, len + half, 4.0 * self.k) {
                    if self.struck.contains(&entity.id()) {
                        continue;
                    }
                    if !strike::on_lane(self.center, dir, len, half, at) {
                        continue;
                    }
                    let d = shape::flat_distance(at, self.center);
                    let fall = 1.0 - (1.0 - self.settings.edge) * (d / len).min(1.0) as f32;
                    let blow = Blow::new(self.settings.damage * fall, Kind::Soul).push(0.4, 0.3);
                    if strike::land(cx, entity, self.center, blow, None) {
                        self.struck.push(entity.id());
                    }
                }
                if left % 4 == 0 {
                    let head = shape::ahead(self.center, dir, len * 0.85);
                    impact::flash(cx.host, cx.level, shape::up(head, 0.8), GLINT, Tier::Show);
                }
                if left <= 1 {
                    Phase::Settle { left: 10 }
                } else {
                    Phase::Sweep {
                        left: left - 1,
                        total,
                        base,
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

impl SweepingBeam {
    fn sector_soft(&self, cx: &mut Ctx<'_>, base: [f64; 2]) {
        let len = self.settings.length * self.k;
        let half = self.settings.arc * 0.5;
        let ground = shape::up(self.center, 0.12);
        let mut points = shape::arc(ground, len, base, self.settings.arc, 12);
        for d in [shape::turn(base, half), shape::turn(base, -half)] {
            points.extend(shape::line(ground, shape::ahead(ground, d, len), 8));
        }
        look::draw(cx.host, cx.level, &Look::dust(ABYSS, 1.1), &points, Tier::Show);
    }
}
