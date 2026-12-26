//! Retreat: the Guardian seals its shell (the eye shuts — it cannot be hurt while sealed) and
//! glides away from its prey in a swirl of water, reappearing several blocks back with a wake of
//! bubbles. A reset of the range and the rhythm; no damage. Below half health it uses this to
//! stay out of reach between its beams.
use mod_api::ServerHost;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit};
use crate::common::cine::stage::{self, Shockwave};
use crate::common::config;
use crate::common::rng::Rng;

use super::{eye_flag, landing, score, set_eye, NAME, TIDE};

pub const CONFIG: &str = "\
[retreat]
# It seals its shell (the eye shuts: it cannot be hurt) and glides this far back from its prey.
range = 40.0
distance = 8.0
seconds = 0.65
";

const OPEN: Score = &[
    hit(0, "entity.guardian.ambient", 0.75, 3.5),
    hit(0, "block.bubble_column.whirlpool_inside", 0.7, 3.0),
    hit(2, "entity.guardian.hurt", 0.8, 2.5),
];
const MOVE: Score = &[
    hit(0, "block.bubble_column.upwards_inside", 0.7, 3.5),
    hit(0, "entity.guardian.ambient", 0.6, 3.5),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    distance: f64,
    ticks: i32,
}

impl Settings {
    fn load(_enraged: bool) -> Self {
        let v = config::current(NAME);
        Self {
            range: v.ranged("retreat.range", 40.0, 8.0, 64.0),
            distance: v.ranged("retreat.distance", 8.0, 2.0, 24.0),
            ticks: ((v.ranged("retreat.seconds", 0.65, 0.1, 5.0) * 20.0).round() as i32).max(6),
        }
    }
}

enum Phase {
    Dodge { left: i32, dest: P, moved: bool },
    Done,
}

pub struct Retreat {
    settings: Settings,
    k: f64,
    eye: Arc<AtomicBool>,
    tick: i32,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl Retreat {
    pub fn start(
        cx: &mut Ctx<'_>,
        _rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let target = landing(cx, cx.aim_at(focus, settings.range * 1.5)?);
        let from = cx.position()?;
        // Straight back, away from its prey.
        let away = shape::flat_dir(target, from);
        let raw = shape::ahead(from, away, settings.distance * k);
        let dest = cx
            .ground_below(shape::up(raw, 2.0), 3.0, 10.0)
            .unwrap_or([raw[0], from[1], raw[2]]);
        let eye = eye_flag(cx);
        set_eye(&eye, false);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Bubble).spread(0.5 * k, 0.5 * k, 0.5 * k).speed(0.06).count(14),
            from,
            Tier::Show,
        );
        Some(Self {
            settings,
            k,
            eye,
            tick: 0,
            phase: Phase::Dodge {
                left: settings.ticks,
                dest,
                moved: false,
            },
            sound,
        })
    }
}

impl Attack for Retreat {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Dodge {
                left,
                dest,
                mut moved,
            } => {
                if !moved && left * 2 <= self.settings.ticks {
                    moved = true;
                    if let Some(from) = cx.position() {
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::LargeSmoke).spread(0.6 * self.k, 0.5 * self.k, 0.6 * self.k).speed(0.05).count(16),
                            shape::up(from, 0.9 * self.k),
                            Tier::Show,
                        );
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::Splash).spread(0.6 * self.k, 0.4 * self.k, 0.6 * self.k).count(14),
                            shape::up(from, 0.6 * self.k),
                            Tier::Show,
                        );
                    }
                    cx.entity.teleport_to(cx.host, shape::up(dest, 0.05), None);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Bubble).spread(0.7 * self.k, 0.6 * self.k, 0.7 * self.k).speed(0.06).count(18),
                        shape::up(dest, 0.8 * self.k),
                        Tier::Show,
                    );
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Shockwave::new(shape::up(dest, 0.08), 3.4 * self.k, 8, Look::dust(TIDE, 1.6))
                            .trail(Look::of(Pt::Bubble)),
                    );
                    score(&mut self.sound, shape::up(dest, 0.7), MOVE);
                }
                if left <= 1 {
                    Phase::Done
                } else {
                    Phase::Dodge {
                        left: left - 1,
                        dest,
                        moved,
                    }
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
        set_eye(&self.eye, false);
    }
}
