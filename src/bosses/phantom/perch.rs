//! Perch: the Night Phantom comes down to a low hover in the open and rests there for a couple of
//! seconds — the bait. **Hit it while it is low** and it is knocked out of the air, crashing to
//! the ground dazed for the long opening and cancelling everything that follows.
//!
//! If it is left alone, the hover ends in a close wing-shriek (a small 3.8-block gust; the marked
//! circle grows under it while it is low, locking moon-white for the last ticks) and it
//! immediately slides a shadow out from under itself for a quick Shadow Dive onto its prey.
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
use crate::common::strike::Blow;

use super::{
    danger, daze, descend, hit_disc, knock_down, landing, mark_points, score, soar, struck, vanish,
    warn_sound, HOVER, LOCK, MOON, NAME, NIGHT_BLAST, SHADE,
};

pub const CONFIG: &str = "\
[perch]
# The bait: it hovers low and open for perch_seconds. Hit it there and it is knocked down and the
# rest is cancelled. Left alone it shrieks (radius, physical damage) and follows with a quick dive
# (dive_radius, physical damage; a raised shield blocks both). Below half health it perches less.
range = 44.0
radius = 3.8
damage = 10.0
dive_radius = 3.4
dive_damage = 13.0
perch_seconds = 2.3
hover_seconds = 0.5
dive_fuse_seconds = 1.05
";

/// Ticks the shriek ring is visible before it goes off (also the lock lead-in).
const SHRIEK_LEAD: i32 = 15;
const DOWN_TICKS: i32 = 44;

const OPEN: Score = &[
    hit(0, "entity.phantom.ambient", 0.7, 4.0),
    hit(0, "entity.phantom.flap", 0.8, 3.0),
    hit(4, "entity.phantom.bite", 0.8, 2.0),
];
const SHRIEK: Score = &[
    hit(0, "entity.phantom.swoop", 0.6, 4.5),
    hit(0, "entity.phantom.bite", 0.55, 4.0),
    hit(2, "item.goat_horn.sound.3", 0.7, 2.5),
    hit(4, "entity.phantom.ambient", 0.8, 3.0),
];
const IMPACT: Score = &[
    hit(0, "entity.phantom.swoop", 0.5, 4.5),
    hit(0, "entity.phantom.bite", 0.6, 4.0),
    hit(1, "entity.phantom.hurt", 0.78, 3.0),
];
const KNOCK: Score = &[
    hit(0, "entity.phantom.hurt", 0.5, 4.5),
    hit(0, "item.mace.smash_ground", 0.65, 3.5),
    hit(2, "entity.phantom.death", 0.92, 2.5),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    radius: f64,
    damage: f32,
    dive_radius: f64,
    dive_damage: f32,
    perch: i32,
    dive_fuse: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let ticks = |key: &str, default: f64| -> i32 {
            (v.ranged(key, default, 0.1, 20.0) * 20.0).round() as i32
        };
        let perch = ticks("perch.perch_seconds", 2.3);
        Self {
            range: v.ranged("perch.range", 44.0, 8.0, 64.0),
            radius: v.ranged("perch.radius", 3.8, 1.0, 8.0),
            damage: v.ranged("perch.damage", 10.0, 0.0, 1000.0) as f32,
            dive_radius: v.ranged("perch.dive_radius", 3.4, 1.0, 8.0),
            dive_damage: v.ranged("perch.dive_damage", 13.0, 0.0, 1000.0) as f32,
            perch: if enraged {
                (perch as f64 * 0.82).round() as i32
            } else {
                perch
            },
            dive_fuse: ticks("perch.dive_fuse_seconds", 1.05).max(LOCK + 6),
        }
    }
}

enum Phase {
    Hover { left: i32, total: i32, at: P, start: f32, warned: bool },
    Dive { left: i32, total: i32, at: P, warned: bool },
    Down { left: i32 },
    Settle { left: i32 },
    Done,
}

pub struct Perch {
    settings: Settings,
    focus: Option<u32>,
    boss: u32,
    k: f64,
    hidden: bool,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl Perch {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let target = landing(cx, cx.aim_at(focus, settings.range * 1.5)?);
        let total = tell::windup(rng, (settings.perch - 8).max(LOCK + 8), 6, 0.25).max(LOCK + 6);
        // It comes down to a low hover right over its prey.
        descend(cx, shape::up(target, HOVER));
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        Some(Self {
            settings,
            focus,
            boss: cx.entity.id(),
            k,
            hidden: false,
            phase: Phase::Hover {
                left: total,
                total,
                at: target,
                start: cx.living.health(&*cx.host).unwrap_or(0.0),
                warned: false,
            },
            sound,
        })
    }
}

impl Attack for Perch {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Hover {
                left,
                total,
                at,
                start,
                mut warned,
            } => {
                // The bait: a low hit knocks it down and cancels everything after.
                if struck(cx, start) {
                    let landed = knock_down(cx, rng);
                    score(&mut self.sound, shape::up(landed, 0.6), KNOCK);
                    Phase::Down {
                        left: DOWN_TICKS,
                    }
                } else {
                    let radius = self.settings.radius * self.k;
                    // A soft shadow marks the low hover; the shriek's circle grows under it near the end.
                    let soft = shape::ring(shape::up(at, 0.12), 1.8 * self.k, 16, left as f64 * 0.08);
                    look::draw(cx.host, cx.level, &Look::dust(SHADE, 1.8), &soft, Tier::Ambient);
                    if left <= SHRIEK_LEAD {
                        let shrink = left.max(1);
                        let points = mark_points(at, radius, shrink, SHRIEK_LEAD);
                        danger(cx, &points, shrink);
                    }
                    if !warned && left <= LOCK {
                        warned = true;
                        warn_sound(cx, "entity.phantom.bite", shape::up(at, 0.8), 1.7, 1.5);
                    }
                    if left <= 1 {
                        // Left alone: it shrieks, then dives.
                        let blow = Blow::new(self.settings.damage, Kind::Physical).push(1.0, 0.4);
                        let _ = hit_disc(cx, at, radius, 4.0 * self.k, shape::up(at, 8.0), blow, 0.5);
                        impact::flash(cx.host, cx.level, shape::up(at, 1.0), MOON, Tier::Show);
                        impact::blast(
                            cx.host,
                            cx.level,
                            Some(cx.entity),
                            shape::up(at, 0.5),
                            &NIGHT_BLAST,
                            Tier::Show,
                        );
                        stage::play(
                            cx.host,
                            cx.dimension,
                            Shockwave::new(shape::up(at, 0.08), radius + 1.6, 9, Look::dust(super::DUSK, 1.8))
                                .trail(Look::of(Pt::Ash)),
                        );
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::LargeSmoke).spread(0.8, 0.5, 0.8).speed(0.06).count(18),
                            shape::up(at, 1.0),
                            Tier::Show,
                        );
                        score(&mut self.sound, shape::up(at, 0.8), SHRIEK);
                        // It takes back to the dark for the follow-up dive.
                        let pos = cx.position().unwrap_or(shape::up(at, HOVER));
                        vanish(cx);
                        self.hidden = true;
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::Ash).spread(0.7, 0.5, 0.7).count(12),
                            shape::up(pos, 0.5),
                            Tier::Show,
                        );
                        let next_at = cx
                            .aim_at(self.focus, self.settings.range * 1.5)
                            .map(|t| landing(cx, t))
                            .unwrap_or(at);
                        let fuse = self.settings.dive_fuse;
                        Phase::Dive {
                            left: fuse,
                            total: fuse,
                            at: next_at,
                            warned: false,
                        }
                    } else {
                        Phase::Hover {
                            left: left - 1,
                            total,
                            at,
                            start,
                            warned,
                        }
                    }
                }
            }
            Phase::Dive {
                left,
                total,
                mut at,
                mut warned,
            } => {
                let radius = self.settings.dive_radius * self.k;
                if left > LOCK
                    && let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5)
                {
                    let to = landing(cx, target);
                    let d = shape::flat_distance(at, to);
                    if d > 0.01 {
                        let dir = shape::flat_dir(at, to);
                        let step = (6.0 / 20.0 * self.k).min(d);
                        let moved = [at[0] + dir[0] * step, at[1], at[2] + dir[1] * step];
                        at = cx
                            .ground_below(shape::up(moved, 1.0), 2.0, 6.0)
                            .unwrap_or(moved);
                    }
                }
                let shade = shape::ring(shape::up(at, 0.1), radius * 0.82, 18, left as f64 * 0.03);
                look::draw(cx.host, cx.level, &Look::dust(SHADE, 2.1), &shade, Tier::Danger);
                let points = mark_points(at, radius, left, total);
                danger(cx, &points, left);
                if !warned && left <= LOCK {
                    warned = true;
                    warn_sound(cx, "entity.phantom.swoop", shape::up(at, 0.8), 1.8, 1.35);
                }
                if left <= 1 {
                    let blow = Blow::new(self.settings.dive_damage, Kind::Physical).push(0.5, 0.45);
                    let _ = hit_disc(cx, at, radius, 3.4 * self.k, shape::up(at, 10.0), blow, 0.45);
                    let streak = shape::line(shape::up(at, 1.0), shape::up(at, 13.0), 13);
                    look::draw(cx.host, cx.level, &Look::dust(MOON, 1.6), &streak, Tier::Show);
                    self.hidden = false;
                    descend(cx, shape::up(at, HOVER));
                    impact::flash(cx.host, cx.level, shape::up(at, 1.0), MOON, Tier::Show);
                    impact::blast(
                        cx.host,
                        cx.level,
                        Some(cx.entity),
                        shape::up(at, 0.5),
                        &NIGHT_BLAST,
                        Tier::Show,
                    );
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Shockwave::new(shape::up(at, 0.08), radius + 1.6, 9, Look::dust(super::DUSK, 1.8))
                            .trail(Look::of(Pt::Ash)),
                    );
                    score(&mut self.sound, shape::up(at, 0.8), IMPACT);
                    Phase::Settle { left: 7 }
                } else {
                    Phase::Dive {
                        left: left - 1,
                        total,
                        at,
                        warned,
                    }
                }
            }
            Phase::Down { left } => {
                daze(cx, left);
                if left <= 1 {
                    if let Some(feet) = cx.position() {
                        soar(cx, feet);
                    }
                    Phase::Done
                } else {
                    Phase::Down { left: left - 1 }
                }
            }
            Phase::Settle { left } => {
                if left <= 1 {
                    if let Some(feet) = cx.position() {
                        soar(cx, feet);
                    }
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

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if self.hidden {
            if let Some(entity) = host.entity(self.boss) {
                entity.set_invisible(host, false);
            }
        }
        self.hidden = false;
    }
}
