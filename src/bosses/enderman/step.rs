//! Rift Step: the Seer marks a rift on the ground where its prey stands (violet, locking pale
//! for the last ticks). Halfway through the fuse it steps through the rift and appears on the
//! marked spot; when the fuse ends the rift bursts (soul damage in the circle, shared out from
//! the centre). It is a delayed blink onto your old position: move off the mark. Below half
//! health it opens a second rift at where its prey stands then, a beat later.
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

use super::{danger, hit_disc, landing, mark_points, score, warn_sound, FLARE, LOCK, NAME, RIFT_BLAST, VIOLET};

pub const CONFIG: &str = "\
[rift_step]
# A rift opens where the prey stands; the Seer steps through it mid-fuse, and it bursts in soul
# damage at the end (falloff from the centre to edge_share at the rim). Below half health it
# opens a second rift afterwards.
range = 40.0
radius = 3.0
damage = 11.0
edge_share = 0.5
fuse_seconds = 1.1
";

const OPEN: Score = &[
    hit(0, "block.portal.trigger", 0.7, 3.0),
    hit(0, "entity.enderman.teleport", 0.8, 3.0),
    roll(4, "block.portal.ambient", 0.6, 2.0, 3, 6, 0.05),
];
const STEP: Score = &[
    hit(0, "entity.enderman.teleport", 0.6, 4.0),
    hit(0, "block.portal.travel", 0.65, 3.5),
    hit(2, "entity.enderman.ambient", 1.1, 2.5),
];
const BURST: Score = &[
    hit(0, "block.portal.travel", 0.65, 4.0),
    hit(0, "entity.enderman.scream", 0.7, 3.0),
    hit(1, "entity.generic.explode", 0.85, 2.5),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    radius: f64,
    damage: f32,
    edge: f32,
    fuse: i32,
    exits: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let fuse = (v.ranged("rift_step.fuse_seconds", 1.1, 0.4, 5.0) * 20.0).round() as i32;
        Self {
            range: v.ranged("rift_step.range", 40.0, 8.0, 64.0),
            radius: v.ranged("rift_step.radius", 3.0, 0.8, 8.0),
            damage: v.ranged("rift_step.damage", 11.0, 0.0, 1000.0) as f32,
            edge: v.ranged("rift_step.edge_share", 0.5, 0.0, 1.0) as f32,
            fuse: fuse.max(LOCK + 6),
            exits: if enraged { 2 } else { 1 },
        }
    }
}

#[derive(Clone, Copy)]
enum Phase {
    Exit {
        at: P,
        left: i32,
        total: i32,
        teleport_at: i32,
        teleported: bool,
        warned: bool,
    },
    Between { left: i32 },
    Settle { left: i32 },
    Done,
}

pub struct RiftStep {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    exits_done: i32,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl RiftStep {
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
        let total = tell::windup(rng, (settings.fuse - 6).max(LOCK + 4), 6, 0.3).max(LOCK + 4);
        let mut me = Self {
            settings,
            focus,
            k,
            exits_done: 0,
            phase: Phase::Done,
            sound: Vec::new(),
        };
        me.open_exit(cx, at, total, true);
        Some(me)
    }

    fn open_exit(&mut self, cx: &mut Ctx<'_>, at: P, total: i32, announce: bool) {
        if announce && let Some(eyes) = cx.eyes() {
            score(&mut self.sound, eyes, OPEN);
        }
        self.phase = Phase::Exit {
            at,
            left: total,
            total,
            teleport_at: (total / 2).max(LOCK + 1),
            teleported: false,
            warned: false,
        };
    }
}

impl Attack for RiftStep {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Exit {
                at,
                left,
                total,
                teleport_at,
                teleported,
                warned,
            } => {
                let radius = self.settings.radius * self.k;
                // The rift ring is drawn the whole fuse; a second, brighter ring marks the blink.
                let points = mark_points(at, radius, left, total);
                danger(cx, &points, left);
                let mut teleported = teleported;
                if !teleported && left <= teleport_at {
                    teleported = true;
                    if let Some(from) = cx.position() {
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::LargeSmoke).spread(0.6 * self.k, 0.8 * self.k, 0.6 * self.k).speed(0.05).count(18),
                            shape::up(from, 1.2 * self.k),
                            Tier::Show,
                        );
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::ReversePortal).spread(0.5, 0.7, 0.5).count(16),
                            shape::up(from, 1.0 * self.k),
                            Tier::Show,
                        );
                    }
                    cx.entity.teleport_to(cx.host, shape::up(at, 0.05), None);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::ReversePortal).spread(0.5, 0.7, 0.5).count(16),
                        shape::up(at, 1.0 * self.k),
                        Tier::Show,
                    );
                    score(&mut self.sound, shape::up(at, 1.0), STEP);
                }
                let mut warned = warned;
                if !warned && left <= LOCK {
                    warned = true;
                    warn_sound(cx, "entity.enderman.stare", shape::up(at, 0.8), 1.6, 1.5);
                }
                if left > 1 {
                    Phase::Exit {
                        at,
                        left: left - 1,
                        total,
                        teleport_at,
                        teleported,
                        warned,
                    }
                } else {
                    let blow = Blow::new(self.settings.damage, Kind::Soul).push(0.5, 0.4);
                    let _ = hit_disc(cx, at, radius, 3.2 * self.k, at, blow, self.settings.edge);
                    impact::flash(cx.host, cx.level, shape::up(at, 1.0), FLARE, Tier::Show);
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
                        Shockwave::new(shape::up(at, 0.08), radius + 1.6, 8, Look::dust(VIOLET, 1.8))
                            .trail(Look::of(Pt::Portal)),
                    );
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Column::new(
                            shape::up(at, 0.05),
                            4.0 * self.k,
                            0.45 * self.k,
                            4,
                            6,
                            Look::of(Pt::ReversePortal).spread(0.15, 0.35, 0.15),
                        ),
                    );
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::dust(VIOLET, 1.6).spread(radius * 0.5, 0.35, radius * 0.5).count(12),
                        shape::up(at, 0.4),
                        Tier::Show,
                    );
                    score(&mut self.sound, shape::up(at, 0.8), BURST);
                    self.exits_done += 1;
                    if self.exits_done < self.settings.exits {
                        Phase::Between { left: 8 }
                    } else {
                        Phase::Settle { left: 9 }
                    }
                }
            }
            Phase::Between { left } => {
                if left <= 1 {
                    if let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5) {
                        let at = landing(cx, target);
                        self.open_exit(cx, at, 16, false);
                        self.phase
                    } else {
                        Phase::Done
                    }
                } else {
                    Phase::Between { left: left - 1 }
                }
            }
            Phase::Settle { left } => {
                if left % 3 == 0 {
                    let feet = cx.position().unwrap_or([0.0; 3]);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::ReversePortal).spread(0.4, 0.3, 0.4).count(2),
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
