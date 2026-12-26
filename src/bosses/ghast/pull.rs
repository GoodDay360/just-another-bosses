//! Mourning Pull: the Ghast wails and draws the air in. For about a second and a half everyone in
//! reach with a clear line to it is dragged toward its body and lifted a little off the ground;
//! the circle under it is marked (tear-blue, locking white for the last ticks) and when the
//! inhale ends that circle bursts in a pillar of grief (soul damage, full at the centre).
//!
//! Counters: **sprint out of the marked circle** — the pull is a steady drift you can outrun —
//! or break line of sight: **cover stops the pull** entirely, so anyone behind a wall is neither
//! dragged nor caught.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Shockwave, Vortex};
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::{clear_line, danger, hit_disc, mark_points, score, warn_sound, GHOST, LOCK, NAME, TEAR};

pub const CONFIG: &str = "\
[mourning_pull]
# The inhale drags everyone in pull_radius with a clear line to the Ghast toward it, then bursts
# in burst_radius under it. Cover stops the pull; sprinting out of the marked circle escapes it.
range = 44.0
pull_radius = 15.0
burst_radius = 6.8
damage = 12.0
edge_share = 0.4
pull_seconds = 1.25
# The drift toward the Ghast each pulse (applied every other tick), and the lift.
pull_strength = 0.14
pull_lift = 0.06
";

const OPEN: Score = &[
    hit(0, "entity.ghast.scream", 0.45, 5.0),
    roll(0, "entity.ghast.ambient", 0.5, 3.5, 4, 8, 0.07),
    roll(16, "block.respawn_anchor.charge", 0.55, 2.5, 3, 6, 0.08),
];
const RELEASE: Score = &[
    hit(0, "entity.ghast.shoot", 0.45, 5.0),
    hit(0, "entity.generic.explode", 0.55, 4.0),
    hit(2, "entity.ghast.ambient", 0.6, 3.5),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    pull_radius: f64,
    burst_radius: f64,
    damage: f32,
    edge: f32,
    pull: i32,
    strength: f64,
    lift: f64,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            range: v.ranged("mourning_pull.range", 44.0, 8.0, 64.0),
            pull_radius: v.ranged("mourning_pull.pull_radius", 15.0, 4.0, 32.0),
            burst_radius: v.ranged("mourning_pull.burst_radius", 6.8, 1.5, 16.0),
            damage: v.ranged("mourning_pull.damage", 12.0, 0.0, 1000.0) as f32,
            edge: v.ranged("mourning_pull.edge_share", 0.4, 0.0, 1.0) as f32,
            pull: (v.ranged("mourning_pull.pull_seconds", 1.25, 0.4, 8.0) * 20.0).round() as i32,
            strength: v.ranged("mourning_pull.pull_strength", 0.14, 0.0, 1.0),
            lift: v.ranged("mourning_pull.pull_lift", 0.06, 0.0, 1.0),
        }
    }
}

enum Phase {
    Pull { left: i32, total: i32, warned: bool },
    Settle { left: i32 },
    Done,
}

pub struct MourningPull {
    settings: Settings,
    k: f64,
    /// The ground point under the Ghast (the burst's centre).
    center: P,
    phase: Phase,
    tick: i32,
    sound: Vec<(P, Playing)>,
}

impl MourningPull {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        _enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load();
        cx.aim_at(focus, settings.range * 1.5)?;
        let feet = cx.position()?;
        let center = cx.ground_below(feet, 0.5, 30.0).unwrap_or(feet);
        let total = (settings.pull + (rng.unit() * 10.0) as i32).max(LOCK + 6);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        // The air streams inward for the whole inhale.
        stage::play(
            cx.host,
            cx.dimension,
            Vortex {
                center: feet,
                radius: settings.pull_radius * k * 0.7,
                height: 5.0 * k,
                ticks: total,
                arms: 6,
                inward: true,
                look: Look::dust(GHOST, 1.5),
                t: 0,
            },
        );
        Some(Self {
            settings,
            k,
            center,
            phase: Phase::Pull {
                left: total,
                total,
                warned: false,
            },
            tick: 0,
            sound,
        })
    }

    fn inhale(&mut self, cx: &mut Ctx<'_>) {
        let Some(from) = cx.position() else { return };
        let mouth = cx.eyes().unwrap_or([from[0], from[1] + 1.5 * self.k, from[2]]);
        let reach = self.settings.pull_radius * self.k;
        let players = cx.fighter_entities(64.0);
        for entity in players {
            let Some(at) = entity.position(&*cx.host) else { continue };
            let d = shape::flat_distance(at, [from[0], at[1], from[2]]);
            if d > reach || d < 1.6 {
                continue;
            }
            if (at[1] - from[1]).abs() > 14.0 {
                continue;
            }
            let torso = [at[0], at[1] + 1.0, at[2]];
            if !clear_line(cx, mouth, torso) {
                continue;
            }
            if self.tick % 2 == 0 {
                let dir = shape::flat_dir(at, [from[0], at[1], from[2]]);
                entity.push(
                    cx.host,
                    [
                        dir[0] * self.settings.strength,
                        self.settings.lift,
                        dir[1] * self.settings.strength,
                    ],
                );
            }
            if self.tick % 3 == 0 {
                let mid = shape::lerp(at, mouth, 0.45);
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Soul).spread(0.25, 0.25, 0.25).count(1),
                    mid,
                    Tier::Ambient,
                );
            }
        }
    }

    fn burst(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let center = self.center;
        let radius = self.settings.burst_radius * self.k;
        let blow = Blow::new(self.settings.damage, Kind::Soul).push(0.8, 0.6);
        let _ = hit_disc(
            cx,
            center,
            radius,
            9.0 * self.k,
            blow,
            self.settings.edge,
        );
        let top = cx.position().unwrap_or(center);
        impact::flash(cx.host, cx.level, shape::up(center, 1.2), 0xFFFFFF, Tier::Show);
        impact::blast(
            cx.host,
            cx.level,
            Some(cx.entity),
            shape::up(center, 0.5),
            &impact::Blast {
                radius: (radius * 0.9) as f32,
                ..super::TEAR_BLAST
            },
            Tier::Show,
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(shape::up(center, 0.08), radius + 2.5, 12, Look::dust(TEAR, 1.8))
                .trail(Look::of(Pt::SoulFlame)),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(
                shape::up(center, 0.05),
                8.0 * self.k,
                0.9 * self.k,
                5,
                8,
                Look::of(Pt::Soul).spread(0.2, 0.4, 0.2),
            ),
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Cloud).spread(radius * 0.5, 0.4, radius * 0.5).count(16),
            shape::up(center, 0.6),
            Tier::Show,
        );
        score(&mut self.sound, shape::up(top, 1.0), RELEASE);
        let _ = rng;
    }
}

impl Attack for MourningPull {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Pull {
                left,
                total,
                mut warned,
            } => {
                self.inhale(cx);
                let radius = self.settings.burst_radius * self.k;
                let points = mark_points(self.center, radius, left, total);
                danger(cx, &points, left);
                // The pull's reach, drawn softly so the zone is readable without claiming a hit.
                if self.tick % 2 == 0 {
                    let reach = shape::ring(
                        shape::up(self.center, 0.1),
                        self.settings.pull_radius * self.k,
                        30,
                        self.tick as f64 * 0.05,
                    );
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::dust(GHOST, 1.1),
                        &reach,
                        Tier::Show,
                    );
                }
                if !warned && left <= LOCK {
                    warned = true;
                    warn_sound(cx, "entity.ghast.warn", shape::up(self.center, 0.8), 1.7, 1.3);
                }
                if left <= 1 {
                    self.burst(cx, rng);
                    Phase::Settle { left: 6 }
                } else {
                    Phase::Pull {
                        left: left - 1,
                        total,
                        warned,
                    }
                }
            }
            Phase::Settle { left } => {
                if left % 2 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Soul).spread(0.5, 0.3, 0.5).count(3),
                        shape::up(self.center, 0.6),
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
