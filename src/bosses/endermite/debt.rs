//! Debt Mark: the Endermite marks the ground under its prey with a debt circle (3.5 blocks) that
//! follows them while teal and locks mint-white for the last ticks, then snaps. If the prey (or a
//! standing pearl) is inside at the snap, the debt is collected: 10 soul and slowness for a few
//! seconds — unless a pearl stands inside the circle, in which case the debt discharges into the
//! pearl: it shatters and no one is hurt. Soul damage (armour does not help); milk lifts the
//! slowness.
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
    apply_effect, danger, hit_disc, landing, mark_points, pearls, score, warn_sound, LOCK, MINT,
    NAME, PEARL,
};

pub const CONFIG: &str = "\
[debt_mark]
# A debt circle that tracks the prey then locks; at the snap it deals soul damage (falloff to
# edge_share) and slowness, unless a standing pearl is inside it — then the pearl shatters and
# pays the debt instead.
range = 40.0
radius = 3.5
damage = 10.0
edge_share = 0.4
fuse_seconds = 1.15
slow_seconds = 3.5
";

const OPEN: Score = &[
    hit(0, "entity.endermite.ambient", 0.7, 4.0),
    hit(0, "block.chorus_flower.grow", 0.55, 2.5),
    roll(4, "entity.endermite.ambient", 1.1, 2.5, 3, 5, 0.05),
];
const COLLECT: Score = &[
    hit(0, "entity.endermite.hurt", 0.6, 4.0),
    hit(0, "entity.enderman.teleport", 0.7, 3.5),
    hit(2, "block.beacon.deactivate", 0.75, 2.5),
];
const DISCHARGE: Score = &[
    hit(0, "block.glass.break", 0.8, 3.5),
    hit(0, "entity.endermite.ambient", 0.8, 3.0),
    hit(2, "entity.enderman.teleport", 0.85, 2.5),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    radius: f64,
    damage: f32,
    edge: f32,
    fuse: i32,
    slow: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let ticks = |key: &str, default: f64| -> i32 {
            (v.ranged(key, default, 0.1, 20.0) * 20.0).round() as i32
        };
        let fuse = ticks("debt_mark.fuse_seconds", 1.15);
        Self {
            range: v.ranged("debt_mark.range", 40.0, 8.0, 64.0),
            radius: v.ranged("debt_mark.radius", 3.5, 1.0, 10.0),
            damage: v.ranged("debt_mark.damage", 10.0, 0.0, 1000.0) as f32,
            edge: v.ranged("debt_mark.edge_share", 0.4, 0.0, 1.0) as f32,
            fuse: if enraged {
                (fuse as f64 * 0.84).round() as i32
            } else {
                fuse
            },
            slow: ticks("debt_mark.slow_seconds", 3.5),
        }
    }
}

enum Phase {
    Mark { left: i32, total: i32, at: P, warned: bool },
    Settle { left: i32 },
    Done,
}

pub struct DebtMark {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl DebtMark {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let target = landing(cx, cx.aim_at(focus, settings.range * 1.5)?);
        let total = tell::windup(rng, (settings.fuse - 6).max(LOCK + 4), 8, 0.25).max(LOCK + 4);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        Some(Self {
            settings,
            focus,
            k,
            phase: Phase::Mark {
                left: total,
                total,
                at: target,
                warned: false,
            },
            sound,
        })
    }
}

impl Attack for DebtMark {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Mark {
                left,
                total,
                mut at,
                mut warned,
            } => {
                let radius = self.settings.radius * self.k;
                // It follows the prey until the lock.
                if left > LOCK
                    && let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5)
                {
                    at = landing(cx, target);
                }
                let points = mark_points(at, radius, left, total);
                danger(cx, &points, left);
                // A pearl inside the circle is marked as the debtor.
                if left % 3 == 0 {
                    for p in pearls::positions() {
                        if shape::flat_distance(p, at) <= radius {
                            let ring = shape::ring(shape::up(p, 0.14), 0.7, 10, left as f64 * 0.1);
                            look::draw(
                                cx.host,
                                cx.level,
                                &Look::dust(PEARL, 1.5),
                                &ring,
                                Tier::Danger,
                            );
                        }
                    }
                }
                if !warned && left <= LOCK {
                    warned = true;
                    warn_sound(cx, "entity.endermite.ambient", shape::up(at, 0.6), 1.8, 1.3);
                }
                if left <= 1 {
                    // A pearl inside the circle pays the debt instead.
                    if let Some(spot) = pearls::shatter_near(cx, at, radius) {
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::ReversePortal).spread(radius * 0.35, 0.4, radius * 0.35).count(16),
                            shape::up(spot, 0.6),
                            Tier::Show,
                        );
                        stage::play(
                            cx.host,
                            cx.dimension,
                            Shockwave::new(shape::up(at, 0.08), radius + 1.2, 9, Look::dust(PEARL, 1.7)),
                        );
                        score(&mut self.sound, shape::up(spot, 0.5), DISCHARGE);
                    } else {
                        let blow = Blow::new(self.settings.damage, Kind::Soul).push(0.3, 0.3);
                        let struck = hit_disc(cx, at, radius, 3.2 * self.k, at, blow, self.settings.edge);
                        apply_effect(cx, &struck, "minecraft:slowness", self.settings.slow, 0);
                        impact::flash(cx.host, cx.level, shape::up(at, 0.6), MINT, Tier::Show);
                        impact::blast(
                            cx.host,
                            cx.level,
                            Some(cx.entity),
                            shape::up(at, 0.4),
                            &super::PEARL_BLAST,
                            Tier::Show,
                        );
                        stage::play(
                            cx.host,
                            cx.dimension,
                            Shockwave::new(shape::up(at, 0.08), radius + 1.6, 9, Look::dust(PEARL, 1.7))
                                .trail(Look::of(Pt::Portal)),
                        );
                        stage::play(
                            cx.host,
                            cx.dimension,
                            Column::new(
                                shape::up(at, 0.05),
                                radius * 1.8,
                                0.4 * self.k,
                                3,
                                5,
                                Look::of(Pt::ReversePortal).spread(0.12, 0.3, 0.12),
                            ),
                        );
                        score(&mut self.sound, shape::up(at, 0.5), COLLECT);
                    }
                    Phase::Settle { left: 10 }
                } else {
                    Phase::Mark {
                        left: left - 1,
                        total,
                        at,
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
