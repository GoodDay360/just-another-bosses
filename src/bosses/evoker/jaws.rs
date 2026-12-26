//! Fang Jaws: the Evoker speaks a corridor of two fang walls across its prey's ground.
//!
//! The corridor is marked jade and follows its prey until it locks bone-white; then the two walls
//! grind inward from both sides and meet in the middle, fangs tearing up along them. Anyone the
//! walls pass over is struck once (physical: a shield facing the Evoker blocks it) and thrown
//! aside. **Run out of the ends of the corridor, or already stand outside it.** Below half health
//! the walls close faster.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{Shockwave, Spikes};
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::{danger, landing, score, windup, JADE, LOCK, NAME};

pub const CONFIG: &str = "\
[fang_jaws]
# Two parallel walls of fangs close inward across a marked corridor centred on the prey, meeting
# in the middle. Physical (a shield facing the Evoker blocks it), once per target: run out of the
# ends of the corridor or already stand outside it.
range = 28.0
length = 12.0
half_width = 5.5
wall_half = 1.05
damage = 13.0
windup_seconds = 1.15
close_seconds = 1.25
";

const OPEN: Score = &[
    hit(0, "entity.evoker.prepare_summon", 0.55, 3.5),
    hit(0, "entity.evoker.ambient", 0.6, 3.0),
    roll(5, "block.bone_block.place", 0.7, 2.8, 4, 4, 0.08),
];
const CLOSE: Score = &[
    hit(0, "entity.evoker.prepare_wololo", 0.5, 3.5),
    hit(0, "entity.evoker_fangs.attack", 0.6, 3.2),
    roll(3, "block.bone_block.break", 0.7, 2.5, 5, 4, 0.07),
    hit(12, "block.anvil.land", 0.6, 3.0),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    length: f64,
    half: f64,
    wall: f64,
    damage: f32,
    windup: i32,
    close: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let seconds = |key: &str, default: f64| -> i32 {
            (v.ranged(key, default, 0.2, 8.0) * 20.0).round() as i32
        };
        let windup = seconds("fang_jaws.windup_seconds", 1.15);
        let close = seconds("fang_jaws.close_seconds", 1.25);
        Self {
            range: v.ranged("fang_jaws.range", 28.0, 6.0, 64.0),
            length: v.ranged("fang_jaws.length", 12.0, 4.0, 26.0),
            half: v.ranged("fang_jaws.half_width", 5.5, 1.5, 12.0),
            wall: v.ranged("fang_jaws.wall_half", 1.05, 0.3, 4.0),
            damage: v.ranged("fang_jaws.damage", 13.0, 0.0, 1000.0) as f32,
            windup: if enraged {
                (windup as f64 * 0.82).round() as i32
            } else {
                windup
            },
            close: if enraged {
                (close as f64 * 0.85).round() as i32
            } else {
                close
            },
        }
    }
}

enum Phase {
    Aim {
        left: i32,
        total: i32,
        center: P,
        axis: [f64; 2],
        warned: bool,
    },
    Close {
        left: i32,
        total: i32,
        center: P,
        axis: [f64; 2],
        hit: Vec<u32>,
    },
    Settle {
        left: i32,
    },
    Done,
}

pub struct FangJaws {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl FangJaws {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let me = cx.position()?;
        let target = landing(cx, cx.aim_at(focus, settings.range * 1.5)?);
        let axis = shape::flat_dir(me, target);
        let total = windup(rng, (settings.windup - 6).max(LOCK + 4), 8, 0.25).max(LOCK + 4);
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
                center: target,
                axis,
                warned: false,
            },
            sound,
        })
    }

    fn corridor(&self, center: P, axis: [f64; 2]) -> Vec<P> {
        let len = self.settings.length * self.k;
        let half = self.settings.half * self.k;
        let from = shape::up(shape::ahead(center, axis, -len / 2.0), 0.12);
        shape::strip(from, axis, len, half, 14, 3)
    }

    fn wall_from(&self, center: P, axis: [f64; 2], offset: f64) -> P {
        let len = self.settings.length * self.k;
        let side = [-axis[1], axis[0]];
        let start = shape::up(shape::ahead(center, axis, -len / 2.0), 0.12);
        shape::ahead(start, side, offset)
    }

    fn burst_spikes(&self, cx: &mut Ctx<'_>, rng: &mut Rng, center: P, axis: [f64; 2], offset: f64) {
        let len = self.settings.length * self.k;
        let n = ((len / 2.2).round() as usize).max(2);
        let from = self.wall_from(center, axis, offset);
        let points: Vec<P> = (0..n)
            .map(|i| shape::ahead(from, axis, len * (i as f64 + 0.5) / n as f64))
            .collect();
        Spikes::erupt(
            cx.host,
            cx.dimension,
            "minecraft:bone_block",
            &points,
            (2.2 * self.k) as f32,
            (0.9 * self.k) as f32,
            2,
            8,
            8,
            rng,
        );
    }
}

impl Attack for FangJaws {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Aim {
                left,
                total,
                mut center,
                mut axis,
                mut warned,
            } => {
                if left > LOCK
                    && let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5)
                {
                    center = landing(cx, target);
                    if let Some(me) = cx.position() {
                        axis = shape::flat_dir(me, center);
                    }
                }
                let points = self.corridor(center, axis);
                danger(cx, &points, left);
                if !warned && left <= LOCK {
                    warned = true;
                    sound::play(
                        cx.host,
                        cx.level,
                        "entity.evoker.cast_spell",
                        shape::up(center, 0.8),
                        1.6,
                        1.5,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    score(&mut self.sound, shape::up(center, 0.8), CLOSE);
                    self.burst_spikes(cx, rng, center, axis, self.settings.half * self.k);
                    self.burst_spikes(cx, rng, center, axis, -self.settings.half * self.k);
                    Phase::Close {
                        left: self.settings.close,
                        total: self.settings.close,
                        center,
                        axis,
                        hit: Vec::new(),
                    }
                } else {
                    Phase::Aim {
                        left: left - 1,
                        total,
                        center,
                        axis,
                        warned,
                    }
                }
            }
            Phase::Close {
                left,
                total,
                center,
                axis,
                mut hit,
            } => {
                let len = self.settings.length * self.k;
                let half = self.settings.half * self.k;
                let wall = self.settings.wall * self.k;
                let side = [-axis[1], axis[0]];
                let progress = 1.0 - (left - 1).max(0) as f64 / total.max(1) as f64;
                let w = half * (1.0 - progress);
                let mut pts = Vec::new();
                let mut from_left = self.wall_from(center, axis, w);
                from_left[1] = 0.12 + center[1];
                let mut from_right = self.wall_from(center, axis, -w);
                from_right[1] = 0.12 + center[1];
                pts.extend(shape::strip(from_left, axis, len, wall, 12, 3));
                pts.extend(shape::strip(from_right, axis, len, wall, 12, 3));
                // Locked look throughout the close.
                danger(cx, &pts, 0);
                if left % 2 == 0 {
                    for sign in [1.0, -1.0] {
                        let base = self.wall_from(center, axis, sign * w);
                        let line = shape::line(
                            shape::up(base, 0.25),
                            shape::up(shape::ahead(base, axis, len), 0.25),
                            8,
                        );
                        look::draw(
                            cx.host,
                            cx.level,
                            &Look::dust(0xFFF2C2, 1.3).spread(0.12, 0.2, 0.12).count(1),
                            &line,
                            Tier::Ambient,
                        );
                    }
                }
                // The moving walls strike whoever they pass over, once each.
                let bound = ((len * len / 4.0) + (half + wall + 2.0).powi(2)).sqrt();
                let from = cx.position().unwrap_or(center);
                let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.5, 0.35);
                for (entity, at) in strike::within(cx, center, bound, 3.4 * self.k) {
                    let id = entity.id();
                    if hit.contains(&id) {
                        continue;
                    }
                    let rel = [at[0] - center[0], at[2] - center[2]];
                    let along = rel[0] * axis[0] + rel[1] * axis[1];
                    let across = rel[0] * side[0] + rel[1] * side[1];
                    if along.abs() > len / 2.0 {
                        continue;
                    }
                    if (across - w).abs() > wall && (across + w).abs() > wall {
                        continue;
                    }
                    let took = strike::land(cx, entity, from, blow, None);
                    hit.push(id);
                    if took {
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::Enchant).spread(0.3, 0.3, 0.3).count(6),
                            shape::up(at, 1.0),
                            Tier::Show,
                        );
                    }
                }
                if left <= 1 {
                    impact::flash(cx.host, cx.level, shape::up(center, 1.0), 0xFFF2C2, Tier::Show);
                    let mut meet = Vec::new();
                    let n = ((len / 1.8).round() as usize).max(3);
                    for i in 0..n {
                        let f = (i as f64 + 0.5) / n as f64 * len;
                        meet.push(shape::up(shape::ahead(center, axis, f - len / 2.0), 0.05));
                    }
                    Spikes::erupt(
                        cx.host,
                        cx.dimension,
                        "minecraft:bone_block",
                        &meet,
                        (2.4 * self.k) as f32,
                        (1.0 * self.k) as f32,
                        2,
                        8,
                        8,
                        rng,
                    );
                    crate::common::cine::stage::play(
                        cx.host,
                        cx.dimension,
                        Shockwave::new(
                            shape::up(center, 0.08),
                            half + 1.0,
                            9,
                            Look::dust(JADE, 1.8),
                        )
                        .trail(Look::of(Pt::Enchant)),
                    );
                    Phase::Settle { left: 8 }
                } else {
                    Phase::Close {
                        left: left - 1,
                        total,
                        center,
                        axis,
                        hit,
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
