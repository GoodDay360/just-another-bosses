//! Staring Tether — the Rift Seer's signature: **The Gaze**.
//!
//! The Seer's eyes lock onto its prey and a tether of rift light links its eyes to them. While the
//! line holds, a circle under the prey's feet tracks them (violet, then pale flare-pink for the
//! last ticks); when the stare ends the circle bursts for soul damage and blindness (milk lifts
//! it). The tether is a line of sight, not a mark to outrun: **break it** and it snaps harmlessly
//! — step behind a wall, behind a standing Pillar Take pillar, or into water. When the stare
//! breaks the Seer reels, dazed, for the opening.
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
    apply_effect, danger, gaze_clear, hit_disc, in_water, landing, mark_points, score, warn_sound,
    FLARE, LOCK, NAME, RIFT_BLAST, VIOLET,
};

pub const CONFIG: &str = "\
[staring_tether]
# The Gaze: a tether locks onto the prey and holds while the Seer can see them. A wall, a standing
# pillar or stepping into water breaks it — the Seer reels harmlessly. If it holds to the end,
# the circle under the prey (radius, soul damage, share kept at the rim) bursts and blinds.
range = 44.0
radius = 3.0
damage = 10.0
edge_share = 0.4
channel_seconds = 2.4
blind_seconds = 5.0
";

const OPEN: Score = &[
    hit(0, "entity.enderman.stare", 0.7, 4.5),
    hit(0, "entity.enderman.ambient", 0.8, 3.0),
    roll(8, "block.respawn_anchor.charge", 0.6, 2.5, 3, 8, 0.08),
];
const SNAP: Score = &[
    hit(0, "entity.enderman.scream", 0.6, 4.5),
    hit(0, "block.respawn_anchor.deplete", 0.6, 3.5),
    hit(2, "entity.enderman.death", 0.85, 2.5),
];
const BROKEN: Score = &[
    hit(0, "entity.enderman.scream", 0.9, 3.5),
    hit(0, "block.beacon.deactivate", 0.7, 3.0),
    hit(4, "entity.enderman.ambient", 0.6, 2.5),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    radius: f64,
    damage: f32,
    edge: f32,
    channel: i32,
    blind: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let ticks = |key: &str, default: f64| -> i32 {
            (v.ranged(key, default, 0.1, 30.0) * 20.0).round() as i32
        };
        let channel = ticks("staring_tether.channel_seconds", 2.4);
        Self {
            range: v.ranged("staring_tether.range", 44.0, 8.0, 64.0),
            radius: v.ranged("staring_tether.radius", 3.0, 1.0, 10.0),
            damage: v.ranged("staring_tether.damage", 10.0, 0.0, 1000.0) as f32,
            edge: v.ranged("staring_tether.edge_share", 0.4, 0.0, 1.0) as f32,
            channel: if enraged {
                (channel as f64 * 0.8).round() as i32
            } else {
                channel
            },
            blind: ticks("staring_tether.blind_seconds", 5.0),
        }
    }
}

enum Phase {
    Gaze { left: i32, total: i32, warned: bool },
    /// The tether was broken: the Seer reels.
    Broken { left: i32 },
    /// After the snap: a breath before the next move.
    Settle { left: i32 },
    Done,
}

pub struct StaringTether {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl StaringTether {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        cx.aim_at(focus, settings.range * 1.5)?;
        let total = tell::windup(rng, (settings.channel - 8).max(LOCK + 8), 10, 0.25).max(LOCK + 6);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        Some(Self {
            settings,
            focus,
            k,
            phase: Phase::Gaze {
                left: total,
                total,
                warned: false,
            },
            sound,
        })
    }
}

impl Attack for StaringTether {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Gaze {
                left,
                total,
                mut warned,
            } => {
                let Some(eyes) = cx.eyes() else {
                    return Progress::Done;
                };
                let target = cx.aim_at(self.focus, self.settings.range * 1.5);
                let at = target.map(|t| landing(cx, t));
                let hold = at.is_some_and(|at| {
                    let torso = shape::up(at, 1.6);
                    gaze_clear(cx, eyes, torso) && !in_water(cx, at)
                });
                match (hold, at) {
                    (true, Some(at)) => {
                        let torso = shape::up(at, 1.6);
                        // The tether itself.
                        let line = shape::line(eyes, torso, 12);
                        look::draw(
                            cx.host,
                            cx.level,
                            &Look::fade(VIOLET, 0xD9A6FF, 1.25),
                            &line,
                            Tier::Danger,
                        );
                        // A mote of the Seer's eye riding the tether's middle.
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::dust(FLARE, 1.5).spread(0.1, 0.1, 0.1).count(2),
                            shape::lerp(eyes, torso, 0.5),
                            Tier::Danger,
                        );
                        let radius = self.settings.radius * self.k;
                        let points = mark_points(at, radius, left, total);
                        danger(cx, &points, left);
                        if !warned && left <= LOCK {
                            warned = true;
                            warn_sound(cx, "entity.enderman.stare", torso, 1.8, 1.3);
                        }
                        if left <= 1 {
                            let blow = Blow::new(self.settings.damage, Kind::Soul).push(0.5, 0.4);
                            let struck = hit_disc(
                                cx,
                                at,
                                radius,
                                4.0 * self.k,
                                at,
                                blow,
                                self.settings.edge,
                            );
                            apply_effect(cx, &struck, "minecraft:blindness", self.settings.blind, 0);
                            impact::flash(cx.host, cx.level, torso, FLARE, Tier::Show);
                            impact::blast(
                                cx.host,
                                cx.level,
                                Some(cx.entity),
                                shape::up(at, 0.5),
                                &RIFT_BLAST,
                                Tier::Show,
                            );
                            stage::play(
                                cx.host,
                                cx.dimension,
                                Shockwave::new(
                                    shape::up(at, 0.08),
                                    radius + 1.8,
                                    9,
                                    Look::dust(VIOLET, 1.8),
                                )
                                .trail(Look::of(Pt::ReversePortal)),
                            );
                            stage::play(
                                cx.host,
                                cx.dimension,
                                Column::new(
                                    shape::up(at, 0.05),
                                    4.5 * self.k,
                                    0.5 * self.k,
                                    4,
                                    6,
                                    Look::of(Pt::ReversePortal).spread(0.15, 0.35, 0.15),
                                ),
                            );
                            score(&mut self.sound, torso, SNAP);
                            Phase::Settle { left: 14 }
                        } else {
                            Phase::Gaze {
                                left: left - 1,
                                total,
                                warned,
                            }
                        }
                    }
                    _ => {
                        // Broken: cover or water cut the stare. The Seer reels, harmless.
                        let at = at.unwrap_or(eyes);
                        let torso = shape::up(at, 1.6);
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::LargeSmoke).spread(0.4, 0.5, 0.4).speed(0.04).count(14),
                            torso,
                            Tier::Show,
                        );
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::Soul).spread(0.3, 0.4, 0.3).count(8),
                            shape::lerp(eyes, torso, 0.5),
                            Tier::Show,
                        );
                        score(&mut self.sound, torso, BROKEN);
                        Phase::Broken { left: 18 }
                    }
                }
            }
            Phase::Broken { left } => {
                if left % 3 == 0
                    && let Some(eyes) = cx.eyes()
                {
                    let ring = shape::ring(shape::up(eyes, 0.25 * self.k), 0.55 * self.k, 6, left as f64 * 0.35);
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::tinted(Pt::Effect, VIOLET).sized(1.4),
                        &ring,
                        Tier::Show,
                    );
                }
                if left <= 1 {
                    Phase::Done
                } else {
                    Phase::Broken { left: left - 1 }
                }
            }
            Phase::Settle { left } => {
                if left % 3 == 0 {
                    let feet = cx.position().unwrap_or([0.0; 3]);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::ReversePortal).spread(0.4, 0.2, 0.4).count(2),
                        feet,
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

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
