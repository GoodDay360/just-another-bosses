//! Phase Slash: the Vex phases in beside its prey — a ghost ring marks where it will appear, then
//! the Vex blinks there and turns **solid** (a golden ring glints at its feet: the swing window,
//! the only time it can be hurt). A 2.3-block circle under it shrinks and locks amber; when it
//! closes the Vex cuts: physical damage (a raised shield facing the Vex blocks it). Below half
//! health it makes a third cut, each from a new side.
use mod_api::ServerHost;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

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

use super::{danger, hit_disc, landing, mark_points, score, set_solid, solid, warn_sound, GHOST, LOCK, NAME, SOLID};

pub const CONFIG: &str = "\
[phase_slash]
# It phases in beside the prey (a ghost ring marks the spot) and turns SOLID for the swing window:
# only then can it be hurt. The circle under it locks amber and cuts for physical damage (a
# raised shield facing the Vex blocks it). Below half health it cuts one more time.
range = 32.0
radius = 2.9
damage = 12.0
edge_share = 0.7
cuts = 2
cuts_enraged = 3
# Ticks it hangs before phasing in, and how long the solid swing window lasts before the cut.
prep_ticks = 6
window_ticks = 14
# How far beside the prey it appears (must be inside the cut circle).
offset = 1.5
";

const IN: Score = &[
    hit(0, "entity.vex.ambient", 1.25, 3.0),
    hit(0, "entity.enderman.teleport", 0.85, 2.5),
];
const CUT: Score = &[
    hit(0, "entity.vex.attack", 0.65, 4.0),
    hit(0, "entity.player.attack.sweep", 1.1, 3.5),
    hit(1, "entity.vex.charge", 0.9, 2.5),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    radius: f64,
    damage: f32,
    edge: f32,
    cuts: i32,
    prep: i32,
    window: i32,
    offset: f64,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let key = if enraged { "phase_slash.cuts_enraged" } else { "phase_slash.cuts" };
        Self {
            range: v.ranged("phase_slash.range", 32.0, 6.0, 48.0),
            radius: v.ranged("phase_slash.radius", 2.9, 1.0, 8.0),
            damage: v.ranged("phase_slash.damage", 12.0, 0.0, 1000.0) as f32,
            edge: v.ranged("phase_slash.edge_share", 0.7, 0.0, 1.0) as f32,
            cuts: v.ranged(key, if enraged { 3.0 } else { 2.0 }, 1.0, 6.0) as i32,
            prep: v.ranged("phase_slash.prep_ticks", 6.0, 2.0, 40.0) as i32,
            window: v.ranged("phase_slash.window_ticks", 14.0, LOCK as f64 + 2.0, 60.0) as i32,
            offset: v.ranged("phase_slash.offset", 1.5, 0.5, 5.0),
        }
    }
}

enum Phase {
    /// Hanging where it is; the ghost ring shows the spot beside the prey it will phase to.
    Prep { left: i32, angle: f64 },
    /// Solid at `spot`: the swing window, and the cut circle counting down.
    Window { left: i32, total: i32, spot: P, warned: bool },
    Settle { left: i32 },
    Done,
}

pub struct PhaseSlash {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    tangible: Arc<AtomicBool>,
    cuts_left: i32,
    tick: i32,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl PhaseSlash {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: u32,
        enraged: bool,
        k: f64,
        tangible: &Arc<AtomicBool>,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        cx.aim_at(Some(focus), settings.range * 1.5)?;
        let prep = tell::windup(rng, settings.prep, 4, 0.25).max(2);
        Some(Self {
            settings,
            focus: Some(focus),
            k,
            tangible: tangible.clone(),
            cuts_left: settings.cuts,
            tick: 0,
            phase: Phase::Prep {
                left: prep,
                angle: rng.range(0.0, std::f64::consts::TAU),
            },
            sound: Vec::new(),
        })
    }

    /// Where it would phase in right now: beside the prey, inside the cut circle.
    fn spot(&self, cx: &Ctx<'_>, angle: f64) -> Option<P> {
        let target = cx.aim_at(self.focus, self.settings.range * 1.5)?;
        let center = landing(cx, target);
        let d = [angle.cos(), angle.sin()];
        let raw = shape::ahead(center, d, self.settings.offset * self.k);
        Some(
            cx.ground_below(shape::up(raw, 1.5), 2.5, 6.0)
                .unwrap_or(raw),
        )
    }
}

impl Attack for PhaseSlash {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Prep { left, angle } => {
                if let Some(spot) = self.spot(cx, angle) {
                    // The ghost ring: where it will phase in.
                    let ring = shape::ring(shape::up(spot, 0.12), 0.6 * self.k, 12, self.tick as f64 * 0.1);
                    look::draw(cx.host, cx.level, &Look::dust(GHOST, 1.4), &ring, Tier::Danger);
                }
                if left <= 1 {
                    let Some(spot) = self.spot(cx, angle) else {
                        return self.finish(cx);
                    };
                    if let Some(from) = cx.position() {
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::LargeSmoke).spread(0.4 * self.k, 0.5 * self.k, 0.4 * self.k).speed(0.05).count(12),
                            shape::up(from, 0.9 * self.k),
                            Tier::Show,
                        );
                    }
                    cx.entity.teleport_to(cx.host, shape::up(spot, 0.35 * self.k), None);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::LargeSmoke).spread(0.4 * self.k, 0.5 * self.k, 0.4 * self.k).speed(0.05).count(12),
                        shape::up(spot, 0.9 * self.k),
                        Tier::Show,
                    );
                    set_solid(&self.tangible, true);
                    if let Some(eyes) = cx.eyes() {
                        score(&mut self.sound, eyes, IN);
                    }
                    Phase::Window {
                        left: self.settings.window,
                        total: self.settings.window,
                        spot,
                        warned: false,
                    }
                } else {
                    Phase::Prep { left: left - 1, angle }
                }
            }
            Phase::Window {
                left,
                total,
                spot,
                mut warned,
            } => {
                // Solid: the swing window is open and the cut is coming.
                solid(cx, self.k, self.tick);
                let radius = self.settings.radius * self.k;
                let points = mark_points(spot, radius, left, total);
                danger(cx, &points, left);
                if !warned && left <= LOCK {
                    warned = true;
                    warn_sound(cx, "entity.vex.charge", shape::up(spot, 0.9 * self.k), 1.7, 1.5);
                }
                if left <= 1 {
                    let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.5, 0.4);
                    let _ = hit_disc(cx, spot, radius, 2.8 * self.k, spot, blow, self.settings.edge);
                    impact::flash(cx.host, cx.level, shape::up(spot, 0.9 * self.k), SOLID, Tier::Show);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::dust(SOLID, 1.7).spread(radius * 0.45, 0.4, radius * 0.45).count(14),
                        shape::up(spot, 0.5),
                        Tier::Show,
                    );
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Shockwave::new(shape::up(spot, 0.08), radius + 1.4, 8, Look::dust(super::BLUE, 1.7))
                            .trail(Look::of(Pt::LargeSmoke)),
                    );
                    score(&mut self.sound, shape::up(spot, 0.7 * self.k), CUT);
                    set_solid(&self.tangible, false);
                    self.cuts_left -= 1;
                    if self.cuts_left > 0 {
                        let prep = tell::windup(rng, 4 + self.settings.prep / 2, 4, 0.25);
                        Phase::Prep {
                            left: prep,
                            angle: rng.range(0.0, std::f64::consts::TAU),
                        }
                    } else {
                        Phase::Settle { left: 10 }
                    }
                } else {
                    Phase::Window {
                        left: left - 1,
                        total,
                        spot,
                        warned,
                    }
                }
            }
            Phase::Settle { left } => {
                if left % 3 == 0
                    && let Some(eyes) = cx.eyes()
                {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::LargeSmoke).spread(0.3 * self.k, 0.2 * self.k, 0.3 * self.k).count(1),
                        eyes,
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

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {
        set_solid(&self.tangible, false);
    }
}

impl PhaseSlash {
    fn finish(&mut self, cx: &mut Ctx<'_>) -> Progress {
        set_solid(&self.tangible, false);
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
        Progress::Done
    }
}
