//! Shadow Dive — the Night Phantom's signature: **Sky Ambush**.
//!
//! The Phantom vanishes into the dark sky. Its **shadow** stays on the ground: a shaded mark that
//! slides toward its prey at a steady pace (you can walk away from your own shadow) and turns
//! moon-white for the last ticks when it locks. Then the Phantom dives straight down onto the
//! marked circle (physical: a raised shield blocks it), rises to a low hover for a moment, and
//! holds there.
//!
//! **Knock it from the air:** while it hovers low after the dive it is in reach — any damage
//! knocks it to the ground, where it lies dazed for the opening. Below half health it dives twice
//! in a row (the second shadow slides anew, quicker).
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Shockwave};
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
[shadow_dive]
# The Sky Ambush: the Phantom vanishes; its shadow slides toward the prey at shadow_speed blocks
# a second, locks, then the Phantom dives onto the marked circle (physical: a raised shield
# blocks it). Below half health it dives twice.
range = 44.0
radius = 3.8
damage = 15.0
edge_share = 0.4
shadow_speed = 6.2
fuse_seconds = 1.35
# Seconds it hovers low after a dive (in reach: hit it there to knock it down).
hover_seconds = 0.75
";

/// Ticks the knocked-down Phantom lies dazed on the ground (the opening).
const DOWN_TICKS: i32 = 44;

const OPEN: Score = &[
    hit(0, "entity.phantom.swoop", 0.55, 4.5),
    hit(0, "entity.phantom.ambient", 0.6, 3.0),
    roll(6, "entity.phantom.flap", 0.65, 2.5, 3, 6, 0.06),
];
const IMPACT: Score = &[
    hit(0, "entity.phantom.swoop", 0.5, 5.0),
    hit(0, "entity.phantom.bite", 0.6, 4.0),
    hit(1, "entity.phantom.hurt", 0.75, 3.0),
];
const KNOCK: Score = &[
    hit(0, "entity.phantom.hurt", 0.5, 4.5),
    hit(0, "item.mace.smash_ground", 0.6, 3.5),
    hit(2, "entity.phantom.death", 0.9, 2.5),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    radius: f64,
    damage: f32,
    edge: f32,
    speed: f64,
    fuse: i32,
    hover: i32,
    dives: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let seconds = |key: &str, default: f64| -> i32 {
            (v.ranged(key, default, 0.1, 20.0) * 20.0).round() as i32
        };
        let fuse = seconds("shadow_dive.fuse_seconds", 1.35);
        Self {
            range: v.ranged("shadow_dive.range", 44.0, 8.0, 64.0),
            radius: v.ranged("shadow_dive.radius", 3.8, 1.0, 10.0),
            damage: v.ranged("shadow_dive.damage", 15.0, 0.0, 1000.0) as f32,
            edge: v.ranged("shadow_dive.edge_share", 0.4, 0.0, 1.0) as f32,
            speed: v.ranged("shadow_dive.shadow_speed", 6.2, 1.0, 20.0),
            fuse: if enraged { (fuse as f64 * 0.82).round() as i32 } else { fuse },
            hover: seconds("shadow_dive.hover_seconds", 0.75).max(8),
            dives: if enraged { 2 } else { 1 },
        }
    }
}

#[derive(Clone, Copy)]
enum Phase {
    /// Hidden in the sky: the shadow slides, `left` ticks to the dive.
    Sky { left: i32, total: i32, at: P, warned: bool },
    /// Down and low: `left` ticks of hover, open to a knockdown.
    Hover { left: i32, at: P, start: f32 },
    /// Knocked from the air: dazed on the ground.
    Down { left: i32 },
    Settle { left: i32 },
    Done,
}

pub struct ShadowDive {
    settings: Settings,
    focus: Option<u32>,
    boss: u32,
    k: f64,
    dives_left: i32,
    hidden: bool,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl ShadowDive {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let target = cx.aim_at(focus, settings.range * 1.5)?;
        let at = landing(cx, target);
        let total = tell::windup(rng, (settings.fuse - 8).max(LOCK + 8), 8, 0.25).max(LOCK + 6);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        // It vanishes into the dark sky.
        let from = cx.position();
        vanish(cx);
        if let Some(pos) = from {
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::LargeSmoke).spread(0.9, 0.7, 0.9).speed(0.05).count(22),
                shape::up(pos, 1.0),
                Tier::Show,
            );
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::Ash).spread(0.7, 0.5, 0.7).count(14),
                shape::up(pos, 1.2),
                Tier::Show,
            );
        }
        Some(Self {
            settings,
            focus,
            boss: cx.entity.id(),
            k,
            dives_left: settings.dives,
            hidden: true,
            phase: Phase::Sky {
                left: total,
                total,
                at,
                warned: false,
            },
            sound,
        })
    }

    fn begin_dive(&mut self, cx: &mut Ctx<'_>, total: i32, from_at: P) {
        if !self.hidden {
            vanish(cx);
            self.hidden = true;
            if let Some(pos) = cx.position() {
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::LargeSmoke).spread(0.8, 0.6, 0.8).speed(0.05).count(16),
                    shape::up(pos, 1.0),
                    Tier::Show,
                );
                }
        }
        if let Some(eyes) = cx.eyes() {
            score(&mut self.sound, eyes, OPEN);
        }
        self.phase = Phase::Sky {
            left: total,
            total,
            at: from_at,
            warned: false,
        };
    }
}

impl Attack for ShadowDive {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Sky {
                left,
                total,
                mut at,
                mut warned,
            } => {
                let radius = self.settings.radius * self.k;
                // The shadow slides toward its prey until it locks.
                if left > LOCK
                    && let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5)
                {
                    let to = landing(cx, target);
                    let d = shape::flat_distance(at, to);
                    if d > 0.01 {
                        let dir = shape::flat_dir(at, to);
                        let step = (self.settings.speed / 20.0 * self.k).min(d);
                        let moved = [at[0] + dir[0] * step, at[1], at[2] + dir[1] * step];
                        at = cx
                            .ground_below(shape::up(moved, 1.0), 2.0, 6.0)
                            .unwrap_or(moved);
                    }
                }
                // The shadow itself: a dark pool under the moon-white danger ring.
                let shade = shape::ring(shape::up(at, 0.1), radius * 0.82, 20, left as f64 * 0.03);
                look::draw(cx.host, cx.level, &Look::dust(SHADE, 2.2), &shade, Tier::Danger);
                let points = mark_points(at, radius, left, total);
                danger(cx, &points, left);
                if left % 4 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Ash).spread(radius * 0.4, 0.05, radius * 0.4).count(2),
                        shape::up(at, 0.2),
                        Tier::Ambient,
                    );
                }
                if !warned && left <= LOCK {
                    warned = true;
                    warn_sound(cx, "entity.phantom.swoop", shape::up(at, 0.8), 1.9, 1.3);
                }
                if left <= 1 {
                    // The dive: it falls onto the marked circle from the dark.
                    let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.5, 0.45);
                    let _ = hit_disc(
                        cx,
                        at,
                        radius,
                        3.4 * self.k,
                        shape::up(at, 10.0),
                        blow,
                        self.settings.edge,
                    );
                    // A vertical streak where it fell.
                    let streak = shape::line(shape::up(at, 1.0), shape::up(at, 15.0), 15);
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
                        Shockwave::new(shape::up(at, 0.08), radius + 1.8, 9, Look::dust(super::DUSK, 1.8))
                            .trail(Look::of(Pt::Ash)),
                    );
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Column::new(
                            shape::up(at, 0.05),
                            7.0 * self.k,
                            0.5 * self.k,
                            4,
                            6,
                            Look::of(Pt::Ash).spread(0.15, 0.35, 0.15),
                        ),
                    );
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::LargeSmoke).spread(radius * 0.5, 0.5, radius * 0.5).speed(0.05).count(20),
                        shape::up(at, 0.6),
                        Tier::Show,
                    );
                    score(&mut self.sound, shape::up(at, 0.8), IMPACT);
                    let health = cx.living.health(&*cx.host).unwrap_or(0.0);
                    self.dives_left -= 1;
                    Phase::Hover {
                        left: self.settings.hover,
                        at,
                        start: health,
                    }
                } else {
                    Phase::Sky {
                        left: left - 1,
                        total,
                        at,
                        warned,
                    }
                }
            }
            Phase::Hover { left, at, start } => {
                // Low and in reach: one hit knocks it out of the air.
                if struck(cx, start) {
                    let landed = knock_down(cx, rng);
                    score(&mut self.sound, shape::up(landed, 0.6), KNOCK);
                    self.dives_left = 0;
                    Phase::Down {
                        left: DOWN_TICKS,
                    }
                } else if left <= 1 {
                    if self.dives_left > 0 {
                        // A second dive: hide again and let the shadow slide anew, quicker.
                        self.begin_dive(cx, 24, at);
                        self.phase
                    } else {
                        let pos = cx.position().unwrap_or(shape::up(at, HOVER));
                        soar(cx, pos);
                        Phase::Settle { left: 6 }
                    }
                } else {
                    // A soft ring marks where it hovers, open to a hit.
                    let ring = shape::ring(shape::up(at, 0.12), 1.6 * self.k, 14, left as f64 * 0.1);
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::dust(SHADE, 1.8),
                        &ring,
                        Tier::Ambient,
                    );
                    Phase::Hover {
                        left: left - 1,
                        at,
                        start,
                    }
                }
            }
            Phase::Down { left } => {
                daze(cx, left);
                if left <= 1 {
                    // It clambers back into the air.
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
