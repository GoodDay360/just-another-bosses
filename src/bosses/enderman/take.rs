//! Pillar Take: the Seer tears obsidian pillars out of the arena floor. It marks three footprints
//! (four below half health): one under its prey, which follows them while violet, and the others
//! flanking (and, below half, behind) them. Each footprint locks pale for the last ticks, then the
//! pillars erupt together: physical damage in the footprint, a launch upward, and a tall obsidian
//! column left standing for a few seconds.
//!
//! The pillars are terrain: they are real cover for The Gaze (ducking behind one breaks Staring
//! Tether), and the Seer's own pillars can be turned against it. They sink and crumble on their
//! own; they go at once if the Seer falls or leaves.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Spikes};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::{danger, hit_disc, landing, mark_points, pillars, score, warn_sound, LOCK, NAME};

pub const CONFIG: &str = "\
[pillar_take]
# Obsidian pillars erupt from marked footprints (one follows the prey); each raises a standing
# pillar for stand_seconds that blocks The Gaze's line of sight. Physical (a shield facing a
# footprint blocks that pillar). Below half health one more pillar, quicker.
range = 40.0
pillars = 3
pillars_enraged = 4
radius = 2.4
pillar_width = 1.5
pillar_height = 4.5
damage = 13.0
fuse_seconds = 1.2
stand_seconds = 4.0
# How far the flanking footprints sit from the prey.
offset = 3.6
";

const OPEN: Score = &[
    hit(0, "entity.enderman.stare", 0.55, 4.5),
    hit(0, "block.stone.break", 0.55, 3.5),
    roll(4, "block.basalt.break", 0.6, 2.5, 3, 6, 0.05),
];
const ERUPT: Score = &[
    hit(0, "block.anvil.land", 0.55, 4.0),
    hit(0, "block.stone.break", 0.5, 4.0),
    hit(0, "item.mace.smash_ground", 0.6, 3.0),
    hit(2, "entity.enderman.scream", 0.9, 2.5),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    pillars: usize,
    radius: f64,
    width: f64,
    height: f64,
    damage: f32,
    fuse: i32,
    stand: i32,
    offset: f64,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let ticks = |key: &str, default: f64| -> i32 {
            (v.ranged(key, default, 0.2, 20.0) * 20.0).round() as i32
        };
        let key = if enraged { "pillar_take.pillars_enraged" } else { "pillar_take.pillars" };
        Self {
            range: v.ranged("pillar_take.range", 40.0, 8.0, 64.0),
            pillars: v.ranged(key, if enraged { 4.0 } else { 3.0 }, 1.0, 6.0) as usize,
            radius: v.ranged("pillar_take.radius", 2.4, 0.8, 5.0),
            width: v.ranged("pillar_take.pillar_width", 1.5, 0.6, 3.0),
            height: v.ranged("pillar_take.pillar_height", 4.5, 1.5, 8.0),
            damage: v.ranged("pillar_take.damage", 13.0, 0.0, 1000.0) as f32,
            fuse: ticks("pillar_take.fuse_seconds", 1.2).max(LOCK + 6),
            stand: ticks("pillar_take.stand_seconds", 4.0).max(24),
            offset: v.ranged("pillar_take.offset", 3.6, 1.5, 8.0),
        }
    }
}

struct Mark {
    at: P,
    /// Whether this mark follows the prey (only the one under it does).
    tracks: bool,
}

enum Phase {
    Aim { left: i32, total: i32, warned: bool },
    Settle { left: i32 },
    Done,
}

pub struct PillarTake {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    marks: Vec<Mark>,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl PillarTake {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let target = cx.aim_at(focus, settings.range * 1.5)?;
        let me = cx.position()?;
        let ground = landing(cx, target);
        let toward = shape::flat_dir(me, ground);
        let side = shape::turn(toward, std::f64::consts::FRAC_PI_2);
        let mut spots = vec![(ground, true)];
        for (i, raw) in [
            shape::ahead(ground, side, settings.offset * k),
            shape::ahead(ground, shape::turn(toward, std::f64::consts::FRAC_PI_2), -settings.offset * k),
            shape::ahead(ground, toward, settings.offset * k),
        ]
        .into_iter()
        .enumerate()
        {
            if 1 + i >= settings.pillars {
                break;
            }
            let spot = cx
                .ground_below(shape::up(raw, 1.5), 2.5, 7.0)
                .unwrap_or(raw);
            spots.push((spot, false));
        }
        let marks = spots
            .into_iter()
            .map(|(at, tracks)| Mark { at, tracks })
            .collect();
        let total = tell::windup(rng, (settings.fuse - 6).max(LOCK + 4), 6, 0.3).max(LOCK + 4);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        Some(Self {
            settings,
            focus,
            k,
            marks,
            phase: Phase::Aim {
                left: total,
                total,
                warned: false,
            },
            sound,
        })
    }

    fn erupt(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let radius = self.settings.radius * self.k;
        let width = self.settings.width * self.k;
        let height = self.settings.height * self.k;
        let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.4, 0.55);
        for mark in &self.marks {
            let at = mark.at;
            let _ = hit_disc(cx, at, radius, 3.2 * self.k, at, blow, 0.7);
            Spikes::erupt(
                cx.host,
                cx.dimension,
                pillars::BLOCK,
                &[at],
                (3.6 * self.k) as f32,
                (width * 0.85) as f32,
                3,
                10,
                10,
                rng,
            );
            pillars::raise(cx, at, width, height, self.settings.stand);
            impact::flash(cx.host, cx.level, shape::up(at, 0.6), 0xB46BFF, Tier::Show);
            stage::play(
                cx.host,
                cx.dimension,
                Shockwave::new(shape::up(at, 0.08), radius + 1.6, 8, Look::of(Pt::ReversePortal)),
            );
            super::look_puff(
                cx,
                &Look::block(pillars::BLOCK).spread(0.7, 0.3, 0.7).speed(0.15).count(14),
                shape::up(at, 0.8),
                Tier::Show,
            );
            score(&mut self.sound, shape::up(at, 0.8), ERUPT);
        }
    }
}

impl Attack for PillarTake {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Aim {
                left,
                total,
                mut warned,
            } => {
                let radius = self.settings.radius * self.k;
                // Only the footprint under the prey follows them, until it locks.
                if left > LOCK
                    && let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5)
                {
                    let ground = landing(cx, target);
                    for mark in &mut self.marks {
                        if mark.tracks {
                            mark.at = ground;
                        }
                    }
                }
                for mark in &self.marks {
                    let points = mark_points(mark.at, radius, left, total);
                    danger(cx, &points, left);
                }
                if !warned && left <= LOCK {
                    warned = true;
                    if let Some(first) = self.marks.first() {
                        warn_sound(cx, "entity.enderman.stare", shape::up(first.at, 0.8), 1.7, 1.35);
                    }
                }
                if left <= 1 {
                    self.erupt(cx, rng);
                    Phase::Settle { left: 6 }
                } else {
                    Phase::Aim {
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
