//! Burrow Bite: the Endermite dives into the floor (a puff of dust and portal light) and travels
//! under it toward its prey — a trail of kicked-up dust shows it coming while a circle under the
//! prey follows them and turns mint-white for the last ticks. At the lock it bursts straight up
//! through the marked circle: 13 physical (50% at the rim) and a launch, then it sits in the
//! open for a breath (the opening). Below half health the fuse is shorter.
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
    danger, ground_at, hide, hit_disc, landing, mark_points, score, show, warn_sound, LOCK, MINT,
    NAME, PEARL,
};

pub const CONFIG: &str = "\
[burrow_bite]
# It burrows under the ground toward its prey; a circle follows them until it locks, then it
# bursts up through it: physical damage (falloff to edge_share), launch.
range = 40.0
radius = 3.0
damage = 13.0
edge_share = 0.5
fuse_seconds = 1.05
";

const OPEN: Score = &[
    hit(0, "entity.endermite.ambient", 0.45, 4.5),
    hit(0, "block.stone.break", 0.6, 3.5),
    roll(4, "block.portal.ambient", 0.7, 2.5, 3, 5, 0.05),
];
const EMERGE: Score = &[
    hit(0, "entity.endermite.hurt", 0.5, 4.5),
    hit(0, "item.mace.smash_ground", 0.6, 3.5),
    hit(0, "entity.endermite.ambient", 1.1, 3.0),
    hit(2, "block.stone.break", 0.7, 3.0),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    radius: f64,
    damage: f32,
    edge: f32,
    fuse: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let fuse = (v.ranged("burrow_bite.fuse_seconds", 1.05, 0.3, 5.0) * 20.0).round() as i32;
        Self {
            range: v.ranged("burrow_bite.range", 40.0, 8.0, 64.0),
            radius: v.ranged("burrow_bite.radius", 3.0, 1.0, 8.0),
            damage: v.ranged("burrow_bite.damage", 13.0, 0.0, 1000.0) as f32,
            edge: v.ranged("burrow_bite.edge_share", 0.5, 0.0, 1.0) as f32,
            fuse: if enraged {
                (fuse as f64 * 0.84).round() as i32
            } else {
                fuse
            },
        }
    }
}

enum Phase {
    Burrow { left: i32, total: i32, at: P, start: P, warned: bool },
    Settle { left: i32 },
    Done,
}

pub struct BurrowBite {
    settings: Settings,
    focus: Option<u32>,
    boss: u32,
    k: f64,
    hidden: bool,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl BurrowBite {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let at = landing(cx, cx.aim_at(focus, settings.range * 1.5)?);
        let start = cx.position().map(|p| ground_at(cx, p))?;
        let total = tell::windup(rng, (settings.fuse - 6).max(LOCK + 4), 8, 0.25).max(LOCK + 4);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        hide(cx);
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::LargeSmoke).spread(0.4, 0.2, 0.4).speed(0.05).count(16),
            shape::up(start, 0.3),
            Tier::Show,
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::block("minecraft:stone").spread(0.35, 0.15, 0.35).speed(0.12).count(12),
            shape::up(start, 0.2),
            Tier::Show,
        );
        Some(Self {
            settings,
            focus,
            boss: cx.entity.id(),
            k,
            hidden: true,
            phase: Phase::Burrow {
                left: total,
                total,
                at,
                start,
                warned: false,
            },
            sound,
        })
    }
}

impl Attack for BurrowBite {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Burrow {
                left,
                total,
                mut at,
                start,
                mut warned,
            } => {
                let radius = self.settings.radius * self.k;
                // The mark follows its prey until the lock.
                if left > LOCK
                    && let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5)
                {
                    at = landing(cx, target);
                }
                let points = mark_points(at, radius, left, total);
                danger(cx, &points, left);
                // A trail of kicked-up dust runs from where it burrowed toward the mark.
                if left % 2 == 0 && left > 1 {
                    let progress = 1.0 - left as f64 / total.max(1) as f64;
                    let trail = [
                        start[0] + (at[0] - start[0]) * progress,
                        at[1],
                        start[2] + (at[2] - start[2]) * progress,
                    ];
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::block("minecraft:stone").spread(0.25, 0.1, 0.25).speed(0.06).count(2),
                        shape::up(trail, 0.15),
                        Tier::Ambient,
                    );
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::ReversePortal).spread(0.2, 0.15, 0.2).count(1),
                        shape::up(trail, 0.3),
                        Tier::Ambient,
                    );
                }
                if !warned && left <= LOCK {
                    warned = true;
                    warn_sound(cx, "entity.endermite.ambient", shape::up(at, 0.6), 1.8, 1.3);
                }
                if left <= 1 {
                    show(cx);
                    self.hidden = false;
                    cx.entity.teleport_to(cx.host, shape::up(at, 0.06), None);
                    let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.5, 0.55);
                    let _ = hit_disc(cx, at, radius, 3.0 * self.k, at, blow, self.settings.edge);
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
                        Shockwave::new(shape::up(at, 0.08), radius + 1.6, 8, Look::dust(PEARL, 1.7))
                            .trail(Look::of(Pt::LargeSmoke)),
                    );
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Column::new(
                            shape::up(at, 0.05),
                            radius * 2.0,
                            0.45 * self.k,
                            3,
                            6,
                            Look::block("minecraft:stone").spread(0.15, 0.3, 0.15),
                        ),
                    );
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::LargeSmoke).spread(radius * 0.45, 0.3, radius * 0.45).speed(0.06).count(16),
                        shape::up(at, 0.4),
                        Tier::Show,
                    );
                    score(&mut self.sound, shape::up(at, 0.5), EMERGE);
                    Phase::Settle { left: 12 }
                } else {
                    Phase::Burrow {
                        left: left - 1,
                        total,
                        at,
                        start,
                        warned,
                    }
                }
            }
            Phase::Settle { left } => {
                if left % 3 == 0 {
                    let feet = cx.position().unwrap_or([0.0; 3]);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::LargeSmoke).spread(0.25, 0.15, 0.25).count(1),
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

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if self.hidden {
            if let Some(entity) = host.entity(self.boss) {
                entity.set_invisible(host, false);
            }
        }
        self.hidden = false;
    }
}
