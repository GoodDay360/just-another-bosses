//! Tide Push: the Ancient Guardian swells and an 11-block circle around it fills with charging
//! water (a ring boundary and a growing inner ring, sea-blue, locking curse-violet). When it
//! closes the tide bursts outward: everyone inside the circle is struck for physical damage (50%
//! at the rim; a raised shield facing the Elder blocks it) and flung strongly away from it. Only
//! the ground beyond the circle is safe — there is no safe centre. Below half health it swells
//! faster.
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

use super::{danger, ground_at, hit_disc, mark_points, score, warn_sound, GLINT, LOCK, NAME};

pub const CONFIG: &str = "\
[tide_push]
# A circle (radius) charges around the Elder, then bursts outward: physical damage (falloff to
# edge_share) and a strong shove away from it (a raised shield facing the Elder blocks it). Only
# the ground beyond the circle is safe.
range = 40.0
radius = 11.0
damage = 11.0
edge_share = 0.5
windup_seconds = 1.0
push = 1.5
lift = 0.45
";

const OPEN: Score = &[
    hit(0, "entity.guardian.ambient", 0.6, 4.5),
    hit(0, "block.bubble_column.upwards_inside", 0.8, 3.0),
    roll(4, "entity.elder_guardian.ambient", 0.6, 3.0, 2, 6, 0.06),
];
const PUSH: Score = &[
    hit(0, "entity.generic.splash", 0.6, 5.0),
    hit(0, "entity.guardian.attack", 0.8, 4.0),
    hit(1, "block.conduit.attack.target", 0.8, 3.5),
];

#[derive(Clone, Copy)]
struct Settings {
    radius: f64,
    damage: f32,
    edge: f32,
    windup: i32,
    push: f64,
    lift: f64,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let windup = (v.ranged("tide_push.windup_seconds", 1.0, 0.2, 10.0) * 20.0).round() as i32;
        Self {
            radius: v.ranged("tide_push.radius", 11.0, 2.0, 20.0),
            damage: v.ranged("tide_push.damage", 11.0, 0.0, 1000.0) as f32,
            edge: v.ranged("tide_push.edge_share", 0.5, 0.0, 1.0) as f32,
            windup: if enraged {
                (windup as f64 * 0.84).round() as i32
            } else {
                windup
            },
            push: v.ranged("tide_push.push", 1.5, 0.0, 5.0),
            lift: v.ranged("tide_push.lift", 0.45, 0.0, 3.0),
        }
    }
}

enum Phase {
    Charge { left: i32, total: i32, warned: bool },
    Settle { left: i32 },
    Done,
}

pub struct TidePush {
    settings: Settings,
    k: f64,
    center: P,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl TidePush {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        _focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        cx.position()?;
        let center = ground_at(cx, cx.position()?);
        let total = tell::windup(rng, (settings.windup - 6).max(LOCK + 4), 8, 0.25).max(LOCK + 4);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        Some(Self {
            settings,
            k,
            center,
            phase: Phase::Charge {
                left: total,
                total,
                warned: false,
            },
            sound,
        })
    }
}

impl Attack for TidePush {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Charge {
                left,
                total,
                mut warned,
            } => {
                let radius = self.settings.radius * self.k;
                let points = mark_points(self.center, radius, left, total);
                danger(cx, &points, left);
                if left % 3 == 0 {
                    let swirl = shape::ring(
                        shape::up(self.center, 0.14),
                        radius * 0.7,
                        18,
                        left as f64 * 0.1,
                    );
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Bubble).spread(0.2, 0.15, 0.2).count(1),
                        &swirl,
                        Tier::Ambient,
                    );
                }
                if !warned && left <= LOCK {
                    warned = true;
                    warn_sound(cx, "entity.elder_guardian.ambient", shape::up(self.center, 1.2), 1.9, 1.3);
                }
                if left <= 1 {
                    let blow = Blow::new(self.settings.damage, Kind::Physical)
                        .push(self.settings.push, self.settings.lift);
                    let _ = hit_disc(cx, self.center, radius, 4.0 * self.k, self.center, blow, self.settings.edge);
                    impact::flash(cx.host, cx.level, shape::up(self.center, 1.2), GLINT, Tier::Show);
                    impact::blast(
                        cx.host,
                        cx.level,
                        Some(cx.entity),
                        shape::up(self.center, 0.6),
                        &super::DEEP_BLAST,
                        Tier::Show,
                    );
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Shockwave::new(shape::up(self.center, 0.08), radius + 1.6, 14, Look::dust(super::ABYSS, 1.8))
                            .trail(Look::of(Pt::Splash)),
                    );
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Column::new(
                            shape::up(self.center, 0.05),
                            6.0 * self.k,
                            0.9 * self.k,
                            5,
                            8,
                            Look::of(Pt::Bubble).spread(0.25, 0.4, 0.25),
                        ),
                    );
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Splash).spread(0.3, 0.3, 0.3).count(2),
                        &shape::ring(shape::up(self.center, 0.4), radius * 0.85, 22, 0.0),
                        Tier::Show,
                    );
                    score(&mut self.sound, shape::up(self.center, 1.0), PUSH);
                    Phase::Settle { left: 10 }
                } else {
                    Phase::Charge {
                        left: left - 1,
                        total,
                        warned,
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
