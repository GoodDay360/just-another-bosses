//! Wololo: the Evoker raises its totem and speaks the word in a wide wedge in front of it. The
//! wedge is drawn on the floor in jade while the aim follows its prey, then turns bone-white
//! for the last ticks; when spoken, the word rolls out across the wedge and strikes everyone
//! inside it (soul damage, more at the apex, and a spell of nausea — milk lifts it).
//!
//! **The arena matters:** the word travels in clear air. The drawn wedge is clipped to what the
//! Evoker can actually see from its mouth — walls, pillars and corners cut holes in it — and
//! anyone behind cover is never struck. Hide, or step out of the wedge's angle.
use mod_api::{EntityRef, ServerHost};

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage;
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::{clear_line, danger, hex, score, LOCK, NAME};

pub const CONFIG: &str = "\
[wololo]
# The word is spoken in a wedge this long and this wide (half-angle in degrees, each side).
# Soul damage at the apex down to edge_share at the far arc. Walls and cover stop it: the drawn
# wedge is clipped to what the Evoker can see, and anyone behind cover is safe.
range = 11.0
half_angle_degrees = 48.0
damage = 8.0
edge_share = 0.6
windup_seconds = 1.4
# Seconds the spoken word takes to roll out to its range.
roll_seconds = 0.45
";

const OPEN: Score = &[
    hit(0, "entity.evoker.prepare_wololo", 0.5, 4.0),
    hit(0, "entity.evoker.cast_spell", 0.6, 3.0),
    roll(8, "entity.illusioner.cast_spell", 0.6, 2.5, 3, 6, 0.06),
];
const RELEASE: Score = &[
    hit(0, "entity.evoker.prepare_wololo", 0.55, 4.5),
    hit(0, "block.beacon.activate", 0.5, 4.0),
    hit(1, "entity.illusioner.cast_spell", 0.5, 3.5),
    hit(3, "entity.evoker.cast_spell", 0.5, 4.0),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    half_angle: f64,
    damage: f32,
    edge: f32,
    windup: i32,
    roll: i32,
}

impl Settings {
    fn load(_enraged: bool) -> Self {
        let v = config::current(NAME);
        let ticks = |key: &str, default: f64| -> i32 {
            (v.ranged(key, default, 0.05, 10.0) * 20.0).round() as i32
        };
        Self {
            range: v.ranged("wololo.range", 11.0, 3.0, 30.0),
            half_angle: v
                .ranged("wololo.half_angle_degrees", 48.0, 15.0, 120.0)
                .to_radians(),
            damage: v.ranged("wololo.damage", 8.0, 0.0, 1000.0) as f32,
            edge: v.ranged("wololo.edge_share", 0.6, 0.0, 1.0) as f32,
            windup: ticks("wololo.windup_seconds", 1.4).max(LOCK + 4),
            roll: ticks("wololo.roll_seconds", 0.45).max(4),
        }
    }
}

/// The wedge outline: two edges and three arcs across it.
fn wedge_points(apex: P, dir: [f64; 2], range: f64, half: f64) -> Vec<P> {
    let ground = shape::up(apex, 0.12);
    let mut points = Vec::new();
    for d in [shape::turn(dir, half), shape::turn(dir, -half)] {
        for j in 1..=8 {
            let r = range * j as f64 / 8.0;
            points.push([ground[0] + d[0] * r, ground[1], ground[2] + d[1] * r]);
        }
    }
    for frac in [0.45, 0.72, 1.0] {
        let r = range * frac;
        let n = 9;
        for j in 0..n {
            let a = -half + 2.0 * half * j as f64 / (n - 1) as f64;
            let d = shape::turn(dir, a);
            points.push([ground[0] + d[0] * r, ground[1], ground[2] + d[1] * r]);
        }
    }
    points
}

enum Phase {
    /// Aiming the word: `left` ticks to speaking.
    Aim {
        left: i32,
        total: i32,
        dir: [f64; 2],
        warned: bool,
        mask: Vec<bool>,
        mask_in: i32,
    },
    /// Spoken: the word rolls out across the wedge.
    Roll { left: i32, total: i32, dir: [f64; 2] },
    Done,
}

pub struct Wololo {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl Wololo {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        _enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(_enraged);
        let from = cx.position()?;
        let aim = cx.aim_at(focus, settings.range * 2.0)?;
        let dir = shape::flat_dir(from, aim);
        let total = tell::windup(rng, settings.windup - 6, 8, 0.3).max(LOCK + 2);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        Some(Self {
            settings,
            focus,
            k,
            phase: Phase::Aim {
                left: total,
                total,
                dir,
                warned: false,
                mask: Vec::new(),
                mask_in: 0,
            },
            sound,
        })
    }

    fn speak(&mut self, cx: &mut Ctx<'_>, dir: [f64; 2]) {
        let Some(origin) = cx.position() else { return };
        let Some(mouth) = cx.eyes() else { return };
        let range = self.settings.range * self.k;
        let half = self.settings.half_angle;
        let cos_half = half.cos();
        let players: Vec<EntityRef> = cx.fighter_entities(64.0);
        let mut struck = Vec::new();
        for entity in players {
            let Some(at) = entity.position(&*cx.host) else { continue };
            let dx = at[0] - origin[0];
            let dz = at[2] - origin[2];
            let d = (dx * dx + dz * dz).sqrt();
            if d > range || d < 0.01 {
                continue;
            }
            if (dx / d) * dir[0] + (dz / d) * dir[1] < cos_half {
                continue;
            }
            if at[1] < origin[1] - 1.5 || at[1] > origin[1] + 3.2 * self.k {
                continue;
            }
            // The word needs a clear line from the mouth; cover stops it.
            let torso = [at[0], at[1] + 1.0, at[2]];
            if !clear_line(cx, mouth, torso) {
                continue;
            }
            let k = 1.0 - (1.0 - self.settings.edge) * (d / range) as f32;
            let blow = Blow {
                damage: self.settings.damage * k,
                ..Blow::new(self.settings.damage, Kind::Soul).push(0.6, 0.4)
            };
            if strike::land(cx, entity, origin, blow, None) {
                struck.push(entity);
            }
        }
        hex(cx, &struck, &[("minecraft:nausea", 80, 0)]);
        // The spoken word bursts out across the front of the wedge.
        let front = shape::ahead(origin, dir, range * 0.55);
        impact::flash(cx.host, cx.level, shape::up(front, 1.3), 0xFFF2C2, Tier::Show);
        let front_arc: Vec<P> = (0..13)
            .map(|j| {
                let a = -half + 2.0 * half * j as f64 / 12.0;
                let d = shape::turn(dir, a);
                [origin[0] + d[0] * range * 0.55, origin[1] + 1.3, origin[2] + d[1] * range * 0.55]
            })
            .collect();
        look::draw(
            cx.host,
            cx.level,
            &Look::of(Pt::Enchant).spread(0.2, 0.3, 0.2).count(2),
            &front_arc,
            Tier::Show,
        );
        stage::play(
            cx.host,
            cx.dimension,
            stage::Column::new(
                shape::up(front, 0.05),
                3.5 * self.k,
                0.8 * self.k,
                5,
                6,
                Look::dust(super::JADE, 1.8).spread(0.3, 0.4, 0.3),
            ),
        );
        score(&mut self.sound, shape::up(mouth, 0.0), RELEASE);
    }
}

impl Attack for Wololo {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Aim {
                left,
                total,
                mut dir,
                mut warned,
                mut mask,
                mut mask_in,
            } => {
                let apex = cx.position().unwrap_or([0.0; 3]);
                let range = self.settings.range * self.k;
                let half = self.settings.half_angle;
                if left > LOCK
                    && let Some(aim) = cx.aim_at(self.focus, self.settings.range * 2.0)
                {
                    dir = shape::flat_dir(apex, aim);
                }
                let points = wedge_points(apex, dir, range, half);
                if mask.len() != points.len() || mask_in <= 0 {
                    seed_mask(cx, &points, &mut mask);
                    mask_in = 2;
                } else {
                    mask_in -= 1;
                }
                let visible: Vec<P> = points
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| mask.get(*i).copied().unwrap_or(true))
                    .map(|(_, p)| *p)
                    .collect();
                danger(cx, &visible, left);
                if !warned && left <= LOCK {
                    warned = true;
                    sound::play(
                        cx.host,
                        cx.level,
                        "entity.evoker.cast_spell",
                        shape::up(apex, 1.5 * self.k),
                        1.6,
                        1.6,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    self.speak(cx, dir);
                    Phase::Roll {
                        left: self.settings.roll,
                        total: self.settings.roll,
                        dir,
                    }
                } else {
                    Phase::Aim {
                        left: left - 1,
                        total,
                        dir,
                        warned,
                        mask,
                        mask_in,
                    }
                }
            }
            Phase::Roll { left, total, dir } => {
                let apex = cx.position().unwrap_or([0.0; 3]);
                let range = self.settings.range * self.k;
                let half = self.settings.half_angle;
                let progress = 1.0 - (left - 1).max(0) as f64 / total.max(1) as f64;
                let radius = range * shape::ease_out(progress);
                // The word's front rolls outward across the wedge (clipped by cover).
                let arc: Vec<P> = (0..11)
                    .map(|j| {
                        let a = -half + 2.0 * half * j as f64 / 10.0;
                        let d = shape::turn(dir, a);
                        [apex[0] + d[0] * radius, apex[1] + 0.15, apex[2] + d[1] * radius]
                    })
                    .collect();
                let mouth = cx.eyes().unwrap_or([apex[0], apex[1] + 1.5, apex[2]]);
                let shown: Vec<P> = arc
                    .into_iter()
                    .filter(|p| clear_line(cx, mouth, shape::up(*p, 0.8)))
                    .collect();
                look::draw(cx.host, cx.level, &Look::dust(0xFFF2C2, 1.9), &shown, Tier::Show);
                if left % 2 == 0 {
                    let shouts: Vec<P> = shown
                        .iter()
                        .step_by(2)
                        .map(|p| shape::up(*p, 0.6))
                        .collect();
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Enchant).spread(0.15, 0.3, 0.15).count(1),
                        &shouts,
                        Tier::Ambient,
                    );
                }
                if left <= 1 {
                    Phase::Done
                } else {
                    Phase::Roll {
                        left: left - 1,
                        total,
                        dir,
                    }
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

/// Marks which wedge points have a clear line from the Evoker's mouth.
fn seed_mask(cx: &Ctx<'_>, points: &[P], mask: &mut Vec<bool>) {
    mask.clear();
    let Some(mouth) = cx.eyes() else {
        mask.resize(points.len(), true);
        return;
    };
    for p in points {
        mask.push(clear_line(cx, mouth, shape::up(*p, 0.6)));
    }
}
