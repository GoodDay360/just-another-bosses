//! Blink Bite: the Endermite picks the nearest standing pearl to its prey and marks a short, wide
//! bite lane from that pearl through its prey (the strip and the 2.6-block bite circle at its end
//! are the exact hitbox; physical — a raised shield facing the pearl blocks it). At the lock it
//! blinks to the pearl and snaps down the lane: 12 physical on the lane, 14 in the bite circle.
//!
//! It needs a pearl to blink from: if the pearl it chose is smashed during the wind-up it picks
//! another; if none are left, the blink fails — it twitches in place, dazed for the opening.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::stage;
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::{
    danger, ground_at, landing, mark_points, pearls, score, warn_sound, LOCK, MINT, NAME,
    PEARL,
};

pub const CONFIG: &str = "\
[blink_bite]
# A bite lane from the pearl nearest the prey through them, then the Endermite blinks to that
# pearl and snaps the lane (lane damage, bite circle damage; physical, a shield facing the pearl
# blocks it). No standing pearl: the blink fails and the Endermite is dazed.
range = 40.0
lane_half_width = 1.05
lane_extra = 2.0
bite_radius = 2.6
damage = 12.0
bite_damage = 14.0
fuse_seconds = 0.85
";

const FIZZLE_TICKS: i32 = 34;

const OPEN: Score = &[
    hit(0, "entity.endermite.ambient", 0.55, 4.0),
    hit(0, "entity.enderman.teleport", 0.6, 3.5),
    roll(4, "block.portal.ambient", 0.65, 2.5, 2, 5, 0.05),
];
const BITE: Score = &[
    hit(0, "entity.endermite.hurt", 0.5, 4.5),
    hit(0, "entity.enderman.teleport", 0.55, 4.0),
    hit(0, "entity.player.attack.sweep", 1.2, 3.5),
    hit(2, "entity.endermite.death", 0.85, 2.5),
];
const FIZZLE: Score = &[
    hit(0, "block.beacon.deactivate", 0.7, 3.0),
    hit(0, "entity.endermite.hurt", 0.65, 3.5),
    hit(3, "entity.endermite.ambient", 0.7, 3.0),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    half: f64,
    extra: f64,
    radius: f64,
    damage: f32,
    bite_damage: f32,
    fuse: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let fuse = (v.ranged("blink_bite.fuse_seconds", 0.85, 0.2, 5.0) * 20.0).round() as i32;
        Self {
            range: v.ranged("blink_bite.range", 40.0, 8.0, 64.0),
            half: v.ranged("blink_bite.lane_half_width", 1.05, 0.3, 3.0),
            extra: v.ranged("blink_bite.lane_extra", 2.0, 0.5, 5.0),
            radius: v.ranged("blink_bite.bite_radius", 2.6, 0.8, 6.0),
            damage: v.ranged("blink_bite.damage", 12.0, 0.0, 1000.0) as f32,
            bite_damage: v.ranged("blink_bite.bite_damage", 14.0, 0.0, 1000.0) as f32,
            fuse: if enraged {
                (fuse as f64 * 0.84).round() as i32
            } else {
                fuse
            },
        }
    }
}

enum Phase {
    Aim {
        left: i32,
        total: i32,
        from: P,
        bite: P,
        warned: bool,
    },
    Fizzle { left: i32 },
    Settle { left: i32 },
    Done,
}

pub struct BlinkBite {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl BlinkBite {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let target = landing(cx, cx.aim_at(focus, settings.range * 1.5)?);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        let Some(from) = pearls::nearest(target) else {
            // No anchor stands: the blink fails and it is left twitching.
            let at = cx.position().map(|p| ground_at(cx, p)).unwrap_or(target);
            score(&mut sound, shape::up(at, 0.4), FIZZLE);
            return Some(Self {
                settings,
                focus,
                k,
                phase: Phase::Fizzle {
                    left: FIZZLE_TICKS,
                },
                sound,
            });
        };
        let total = tell::windup(rng, (settings.fuse - 6).max(LOCK + 4), 8, 0.25).max(LOCK + 4);
        Some(Self {
            settings,
            focus,
            k,
            phase: Phase::Aim {
                left: total,
                total,
                from,
                bite: target,
                warned: false,
            },
            sound,
        })
    }

    fn fizzle(&mut self, cx: &mut Ctx<'_>) {
        let at = cx.position().map(|p| ground_at(cx, p)).unwrap_or([0.0; 3]);
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::LargeSmoke).spread(0.35, 0.35, 0.35).speed(0.04).count(12),
            shape::up(at, 0.4),
            Tier::Show,
        );
        score(&mut self.sound, shape::up(at, 0.4), FIZZLE);
    }

    fn step_sound(&mut self, cx: &mut Ctx<'_>) -> Progress {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
        if matches!(self.phase, Phase::Done) {
            Progress::Done
        } else {
            Progress::Running
        }
    }
}

impl Attack for BlinkBite {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Aim {
                left,
                total,
                from,
                mut bite,
                mut warned,
            } => {
                // Does the pearl it chose still stand? If it was smashed, pick another; if none
                // are left, the blink fails.
                let still = pearls::positions()
                    .iter()
                    .any(|p| shape::flat_distance(*p, from) <= 0.4);
                let from = if still {
                    from
                } else if let Some(next) = cx
                    .aim_at(self.focus, self.settings.range * 1.5)
                    .map(|t| landing(cx, t))
                    .and_then(pearls::nearest)
                {
                    next
                } else {
                    self.fizzle(cx);
                    self.phase = Phase::Fizzle {
                        left: FIZZLE_TICKS,
                    };
                    return self.step_sound(cx);
                };
                // The bite point tracks the prey until the lock.
                if left > LOCK
                    && let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5)
                {
                    bite = landing(cx, target);
                }
                let dir = shape::flat_dir(from, bite);
                let length = shape::flat_distance(from, bite) + self.settings.extra * self.k;
                let half = self.settings.half * self.k;
                // Lane outline and the bite circle.
                let mut points =
                    shape::strip(shape::up(from, 0.12), dir, length, half, 10, 3);
                points.extend(mark_points(bite, self.settings.radius * self.k, left, total));
                danger(cx, &points, left);
                // The pearl it will blink from glows brighter.
                let anchor_ring = shape::ring(shape::up(from, 0.15), 0.6, 10, left as f64 * 0.1);
                look::draw(
                    cx.host,
                    cx.level,
                    &Look::dust(PEARL, 1.5),
                    &anchor_ring,
                    Tier::Danger,
                );
                if !warned && left <= LOCK {
                    warned = true;
                    warn_sound(cx, "entity.enderman.teleport", shape::up(from, 0.6), 1.7, 1.4);
                }
                if left <= 1 {
                    // Blink to the pearl and snap down the lane.
                    cx.entity.teleport_to(cx.host, shape::up(from, 0.08), None);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::ReversePortal).spread(0.35, 0.4, 0.35).count(12),
                        shape::up(from, 0.5),
                        Tier::Show,
                    );
                    let radius = self.settings.radius * self.k;
                    let half = half;
                    let mid = shape::ahead(from, dir, length * 0.5);
                    let mut candidates = strike::within(cx, mid, length * 0.5 + half + 2.0, 3.0 * self.k);
                    let mut struck_bite = Vec::new();
                    for (entity, pos) in candidates.drain(..) {
                        let in_bite = shape::flat_distance(pos, bite) <= radius;
                        let on_lane = strike::on_lane(from, dir, length, half, pos);
                        if !(in_bite || on_lane) {
                            continue;
                        }
                        let blow = Blow::new(
                            if in_bite {
                                self.settings.bite_damage
                            } else {
                                self.settings.damage
                            },
                            Kind::Physical,
                        )
                        .push(if in_bite { 0.8 } else { 0.5 }, 0.4);
                        if strike::land(cx, entity, from, blow, None) {
                            if in_bite {
                                struck_bite.push(entity);
                            }
                        }
                    }
                    let _ = struck_bite;
                    let lane = shape::line(shape::up(from, 0.5), shape::up(bite, 0.5), 9);
                    look::draw(cx.host, cx.level, &Look::dust(MINT, 1.7), &lane, Tier::Show);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Crit).spread(0.3, 0.3, 0.3).count(6),
                        shape::up(bite, 0.6),
                        Tier::Show,
                    );
                    impact::flash(cx.host, cx.level, shape::up(bite, 0.7), MINT, Tier::Show);
                    impact::blast(
                        cx.host,
                        cx.level,
                        Some(cx.entity),
                        shape::up(bite, 0.4),
                        &impact::Blast {
                            radius: 2.4,
                            centre: "minecraft:sweep_attack",
                            scatter: &[("minecraft:crit", 3), ("minecraft:reverse_portal", 2)],
                            sound: "minecraft:entity.endermite.hurt",
                        },
                        Tier::Show,
                    );
                    stage::play(
                        cx.host,
                        cx.dimension,
                        stage::Shockwave::new(shape::up(bite, 0.08), radius + 1.4, 8, Look::dust(PEARL, 1.6))
                            .trail(Look::of(Pt::Portal)),
                    );
                    score(&mut self.sound, shape::up(from, 0.5), BITE);
                    score(&mut self.sound, shape::up(bite, 0.5), BITE);
                    Phase::Settle { left: 14 }
                } else {
                    Phase::Aim {
                        left: left - 1,
                        total,
                        from,
                        bite,
                        warned,
                    }
                }
            }
            Phase::Fizzle { left } => {
                if left % 3 == 0
                    && let Some(feet) = cx.position()
                {
                    let ring = shape::ring(shape::up(feet, 0.5), 0.45, 7, left as f64 * 0.35);
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::tinted(Pt::Effect, PEARL).sized(1.2),
                        &ring,
                        Tier::Show,
                    );
                }
                if left <= 1 {
                    Phase::Done
                } else {
                    Phase::Fizzle { left: left - 1 }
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
        self.step_sound(cx)
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
