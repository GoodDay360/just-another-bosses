//! Whirlpool: the Ancient Guardian marks a 4.5-block circle where its prey stands (it follows
//! them while sea-blue, then locks curse-violet) and tears open a whirlpool there for a few
//! seconds: a swirling vortex drags anyone inside it toward its centre every tick (walk or sprint
//! out against the pull) and it pulses soul damage from the centre outward every 0.8 s. The ring
//! is the exact boundary: step out of it and you are safe.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit};
use crate::common::cine::stage::{self, Vortex};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::{danger, hit_disc, landing, mark_points, score, warn_sound, ABYSS, CURSE, LOCK, NAME};

pub const CONFIG: &str = "\
[whirlpool]
# A placed whirlpool: it pulls players inside toward its centre and pulses soul damage every
# pulse_seconds for duration_seconds. Step out of the ring.
range = 40.0
radius = 4.5
fuse_seconds = 1.0
duration_seconds = 3.2
pulse_seconds = 0.8
pulse_damage = 2.5
pull = 0.16
";

const OPEN: Score = &[
    hit(0, "block.bubble_column.whirlpool_inside", 0.6, 4.5),
    hit(0, "entity.elder_guardian.ambient", 0.7, 3.5),
    hit(4, "block.conduit.ambient", 0.75, 3.0),
];
const PULSE: Score = &[
    hit(0, "entity.guardian.ambient", 0.9, 3.5),
    hit(0, "block.bubble_column.upwards_inside", 0.9, 3.0),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    radius: f64,
    fuse: i32,
    duration: i32,
    pulse_every: i32,
    pulse_damage: f32,
    pull: f64,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let ticks = |key: &str, default: f64| -> i32 {
            (v.ranged(key, default, 0.1, 30.0) * 20.0).round() as i32
        };
        let fuse = ticks("whirlpool.fuse_seconds", 1.0);
        Self {
            range: v.ranged("whirlpool.range", 40.0, 8.0, 64.0),
            radius: v.ranged("whirlpool.radius", 4.5, 1.5, 12.0),
            fuse: if enraged {
                (fuse as f64 * 0.84).round() as i32
            } else {
                fuse
            },
            duration: ticks("whirlpool.duration_seconds", 3.2),
            pulse_every: ticks("whirlpool.pulse_seconds", 0.8).max(6),
            pulse_damage: v.ranged("whirlpool.pulse_damage", 2.5, 0.0, 1000.0) as f32,
            pull: v.ranged("whirlpool.pull", 0.16, 0.0, 1.0),
        }
    }
}

enum Phase {
    Mark { left: i32, total: i32, center: P, warned: bool },
    Whirl { left: i32, pulse_in: i32, center: P },
    Settle { left: i32 },
    Done,
}

pub struct Whirlpool {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    tick: i32,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl Whirlpool {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let center = landing(cx, cx.aim_at(focus, settings.range * 1.5)?);
        let total = tell::windup(rng, (settings.fuse - 4).max(LOCK + 4), 6, 0.25).max(LOCK + 4);
        Some(Self {
            settings,
            focus,
            k,
            tick: 0,
            phase: Phase::Mark {
                left: total,
                total,
                center,
                warned: false,
            },
            sound: Vec::new(),
        })
    }
}

impl Attack for Whirlpool {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Mark {
                left,
                total,
                mut center,
                mut warned,
            } => {
                let radius = self.settings.radius * self.k;
                if left > LOCK
                    && let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5)
                {
                    center = landing(cx, target);
                }
                let points = mark_points(center, radius, left, total);
                danger(cx, &points, left);
                if !warned && left <= LOCK {
                    warned = true;
                    warn_sound(cx, "block.bubble_column.whirlpool_inside", shape::up(center, 0.6), 1.8, 1.3);
                }
                if left <= 1 {
                    if let Some(eyes) = cx.eyes() {
                        score(&mut self.sound, eyes, OPEN);
                    }
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Vortex {
                            center: shape::up(center, 0.3),
                            radius,
                            height: 4.0 * self.k,
                            ticks: self.settings.duration,
                            arms: 7,
                            inward: true,
                            look: Look::dust(ABYSS, 1.5),
                            t: 0,
                        },
                    );
                    Phase::Whirl {
                        left: self.settings.duration,
                        pulse_in: 4,
                        center,
                    }
                } else {
                    Phase::Mark {
                        left: left - 1,
                        total,
                        center,
                        warned,
                    }
                }
            }
            Phase::Whirl {
                left,
                mut pulse_in,
                center,
            } => {
                let radius = self.settings.radius * self.k;
                // Active ring boundary (locked look) and the swirl.
                let ground = shape::up(center, 0.12);
                look::draw(
                    cx.host,
                    cx.level,
                    &Look::dust(CURSE, 1.8),
                    &shape::ring(ground, radius, 26, 0.0),
                    Tier::Danger,
                );
                if left % 2 == 0 {
                    let swirl = shape::ring(ground, radius * 0.55, 14, left as f64 * 0.28);
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::dust(ABYSS, 1.4),
                        &swirl,
                        Tier::Ambient,
                    );
                }
                // The pull: everyone inside is dragged toward the centre.
                if self.settings.pull > 0.0 {
                    for entity in cx.fighter_entities(64.0) {
                        let Some(at) = entity.position(&*cx.host) else { continue };
                        let d = shape::flat_distance(at, center);
                        if d > radius || d < 0.4 {
                            continue;
                        }
                        if at[1] < center[1] - 1.5 || at[1] > center[1] + 4.5 * self.k {
                            continue;
                        }
                        let dir = shape::flat_dir(at, center);
                        let strength = self.settings.pull * self.k;
                        entity.push(cx.host, [dir[0] * strength, 0.0, dir[1] * strength]);
                    }
                }
                pulse_in -= 1;
                if pulse_in <= 0 {
                    pulse_in = self.settings.pulse_every;
                    let blow = Blow::new(self.settings.pulse_damage, Kind::Soul).push(0.0, 0.15);
                    let _ = hit_disc(cx, center, radius, 3.0 * self.k, center, blow, 0.8);
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Bubble).spread(0.25, 0.25, 0.25).count(2),
                        &shape::ring(shape::up(center, 0.4), radius * 0.6, 14, 0.0),
                        Tier::Show,
                    );
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::dust(CURSE, 1.6).spread(radius * 0.4, 0.3, radius * 0.4).count(10),
                        shape::up(center, 0.6),
                        Tier::Show,
                    );
                    score(&mut self.sound, shape::up(center, 0.7), PULSE);
                }
                if left <= 1 {
                    Phase::Settle { left: 8 }
                } else {
                    Phase::Whirl {
                        left: left - 1,
                        pulse_in,
                        center,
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
