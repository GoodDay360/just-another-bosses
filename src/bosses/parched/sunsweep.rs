//! Sun Sweep: the Parched looses a scorching arc of solar fire — a curved row of marks laid on an
//! arc in front of it (five marks, 2.8 blocks each, on a 125° arc 10 blocks out toward its prey).
//! The marks light one after another, each a beat behind the last (gold, locking crimson), and
//! each bursts for soul damage as the sweep passes it. Read the arc and step behind it or out of
//! its reach.
use mod_api::ServerHost;

use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave};
use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::{danger, ground_at, hit_disc, landing, mark_points, score, warn_sound, CRIMSON, LOCK, NAME};

pub const CONFIG: &str = "\
[sun_sweep]
# A curved row of bursts laid on an arc in front of the Parched, lighting one after another:
# soul damage in each circle (falloff to edge_share). Below half health one more mark, quicker.
range = 44.0
arc_radius = 10.0
arc_degrees = 125.0
marks = 5
marks_enraged = 6
radius = 2.8
damage = 9.0
edge_share = 0.7
windup_seconds = 0.7
stagger_ticks = 5
";

const OPEN: Score = &[
    hit(0, "entity.parched.ambient", 0.55, 4.5),
    hit(0, "entity.blaze.shoot", 0.7, 3.0),
    roll(4, "block.fire.ambient", 0.7, 2.8, 3, 5, 0.06),
];
const BURST: Score = &[
    hit(0, "entity.blaze.shoot", 0.5, 4.0),
    hit(0, "block.fire.ambient", 0.8, 3.0),
    hit(1, "entity.generic.explode", 0.85, 2.5),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    arc_radius: f64,
    arc: f64,
    marks: usize,
    radius: f64,
    damage: f32,
    edge: f32,
    windup: i32,
    stagger: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let key = if enraged { "sun_sweep.marks_enraged" } else { "sun_sweep.marks" };
        Self {
            range: v.ranged("sun_sweep.range", 44.0, 8.0, 64.0),
            arc_radius: v.ranged("sun_sweep.arc_radius", 10.0, 3.0, 20.0),
            arc: v.ranged("sun_sweep.arc_degrees", 125.0, 20.0, 300.0).to_radians(),
            marks: v.ranged(key, if enraged { 6.0 } else { 5.0 }, 1.0, 12.0) as usize,
            radius: v.ranged("sun_sweep.radius", 2.8, 0.8, 8.0),
            damage: v.ranged("sun_sweep.damage", 9.0, 0.0, 1000.0) as f32,
            edge: v.ranged("sun_sweep.edge_share", 0.7, 0.0, 1.0) as f32,
            windup: ((v.ranged("sun_sweep.windup_seconds", 0.7, 0.1, 10.0) * 20.0).round() as i32),
            stagger: v.ranged("sun_sweep.stagger_ticks", 5.0, 1.0, 30.0) as i32,
        }
    }
}

struct SunMark {
    at: P,
    left: i32,
    total: i32,
    warned: bool,
}

enum Phase {
    Sweep { marks: Vec<SunMark> },
    Settle { left: i32 },
    Done,
}

pub struct SunSweep {
    settings: Settings,
    k: f64,
    center: P,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl SunSweep {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let target = landing(cx, cx.aim_at(focus, settings.range * 1.5)?);
        let center = ground_at(cx, cx.position()?);
        let base = shape::flat_dir(center, target);
        let half = settings.arc * 0.5;
        let n = settings.marks.max(1);
        let r = settings.arc_radius * k;
        let lead = (settings.windup - 4).max(LOCK + 4);
        let mut marks = Vec::with_capacity(n);
        for i in 0..n {
            let a = if n == 1 { 0.0 } else { -half + settings.arc * i as f64 / (n - 1) as f64 };
            let d = shape::turn(base, a);
            let raw = shape::ahead(center, d, r);
            let at = cx.ground_below(shape::up(raw, 1.5), 2.5, 7.0).unwrap_or(raw);
            let total = lead + i as i32 * settings.stagger;
            marks.push(SunMark {
                at,
                left: total,
                total,
                warned: false,
            });
        }
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        let _ = rng;
        Some(Self {
            settings,
            k,
            center,
            phase: Phase::Sweep { marks },
            sound,
        })
    }
}

impl Attack for SunSweep {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Sweep { mut marks } => {
                let radius = self.settings.radius * self.k;
                let _ = self.center;
                let mut i = 0;
                while i < marks.len() {
                    let left = marks[i].left;
                    let at = marks[i].at;
                    let total = marks[i].total;
                    if left > 0 {
                        let points = mark_points(at, radius, left, total);
                        danger(cx, &points, left);
                        if !marks[i].warned && left <= LOCK {
                            marks[i].warned = true;
                            warn_sound(cx, "entity.blaze.shoot", shape::up(at, 0.7), 1.6, 1.4);
                        }
                        if left <= 1 {
                            let blow = Blow::new(self.settings.damage, Kind::Soul).push(0.3, 0.35);
                            let _ = hit_disc(cx, at, radius, 3.2 * self.k, at, blow, self.settings.edge);
                            impact::flash(cx.host, cx.level, shape::up(at, 0.7), CRIMSON, Tier::Show);
                            impact::blast(
                                cx.host,
                                cx.level,
                                Some(cx.entity),
                                shape::up(at, 0.4),
                                &super::SUN_BLAST,
                                Tier::Show,
                            );
                            stage::play(
                                cx.host,
                                cx.dimension,
                                Shockwave::new(shape::up(at, 0.08), radius + 1.4, 8, Look::dust(super::GOLD, 1.7))
                                    .trail(Look::of(Pt::Smoke)),
                            );
                            look::puff(
                                cx.host,
                                cx.level,
                                &Look::of(Pt::Flame).spread(radius * 0.45, 0.3, radius * 0.45).count(12),
                                shape::up(at, 0.4),
                                Tier::Show,
                            );
                            score(&mut self.sound, shape::up(at, 0.6), BURST);
                            marks.remove(i);
                            continue;
                        }
                        marks[i].left = left - 1;
                    }
                    i += 1;
                }
                if marks.is_empty() {
                    Phase::Settle { left: 6 }
                } else {
                    Phase::Sweep { marks }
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
