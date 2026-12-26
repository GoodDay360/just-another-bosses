//! Orbit Spin: the Endermite picks its prey, marks a dim track in a ring around them (4.2 blocks)
//! and a burst circle at one point on it, then blinks onto the ring and spins around them like a
//! saw blade. The circle it carries (2.3 blocks, drawn mint-white around it) is the hitbox:
//! physical damage, a raised shield facing the Endermite blocks it; each target can be hit once
//! per spin. Step out of its ring — or step through the track where it has already passed; the
//! centre and the ground outside the ring are safe once the blade has moved on.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::{danger, landing, mark_points, score, warn_sound, DEEP, LOCK, NAME};

pub const CONFIG: &str = "\
[orbit_spin]
# It orbits its prey at orbit_radius as a spinning blade, its body circle (hit_radius) the hitbox,
# for spin_ticks ticks; each target is struck at most once. Physical (a raised shield facing the
# Endermite blocks it).
range = 40.0
orbit_radius = 4.2
hit_radius = 2.3
damage = 11.0
edge_share = 0.7
windup_seconds = 0.65
spin_ticks = 24
# Radians the blade moves around the ring each tick.
turn_per_tick = 0.42
";

const OPEN: Score = &[
    hit(0, "entity.endermite.ambient", 0.6, 4.0),
    hit(0, "block.chorus_flower.grow", 0.55, 2.5),
    hit(4, "entity.enderman.teleport", 0.8, 2.5),
];
const SPIN: Score = &[
    hit(0, "entity.endermite.hurt", 0.5, 4.5),
    hit(0, "entity.player.attack.sweep", 0.9, 3.5),
    roll(4, "entity.endermite.ambient", 1.2, 3.0, 4, 5, 0.05),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    orbit: f64,
    hit: f64,
    damage: f32,
    edge: f32,
    windup: i32,
    spin: i32,
    turn: f64,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let windup = (v.ranged("orbit_spin.windup_seconds", 0.65, 0.2, 5.0) * 20.0).round() as i32;
        Self {
            range: v.ranged("orbit_spin.range", 40.0, 8.0, 64.0),
            orbit: v.ranged("orbit_spin.orbit_radius", 4.2, 1.5, 10.0),
            hit: v.ranged("orbit_spin.hit_radius", 2.3, 0.8, 6.0),
            damage: v.ranged("orbit_spin.damage", 11.0, 0.0, 1000.0) as f32,
            edge: v.ranged("orbit_spin.edge_share", 0.7, 0.0, 1.0) as f32,
            windup: if enraged {
                (windup as f64 * 0.82).round() as i32
            } else {
                windup
            },
            spin: v.ranged("orbit_spin.spin_ticks", 24.0, 6.0, 120.0) as i32,
            turn: v.ranged("orbit_spin.turn_per_tick", 0.42, 0.05, 1.2),
        }
    }
}

enum Phase {
    Wind { left: i32, total: i32, center: P, angle: f64, warned: bool },
    Spin { left: i32, center: P, angle: f64, hit: Vec<u32> },
    Settle { left: i32 },
    Done,
}

pub struct OrbitSpin {
    settings: Settings,
    k: f64,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl OrbitSpin {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let target = landing(cx, cx.aim_at(focus, settings.range * 1.5)?);
        let from = cx.position()?;
        let fwd = shape::flat_dir(target, from);
        let angle = fwd[1].atan2(fwd[0]);
        let total = tell::windup(rng, (settings.windup - 4).max(LOCK + 4), 6, 0.25).max(LOCK + 4);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        Some(Self {
            settings,
            k,
            phase: Phase::Wind {
                left: total,
                total,
                center: target,
                angle,
                warned: false,
            },
            sound,
        })
    }

    fn point(&self, center: P, angle: f64, radius: f64) -> P {
        [
            center[0] + radius * angle.cos(),
            center[1],
            center[2] + radius * angle.sin(),
        ]
    }
}

impl Attack for OrbitSpin {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Wind {
                left,
                total,
                center,
                angle,
                mut warned,
            } => {
                let orbit = self.settings.orbit * self.k;
                // The track it will turn on (dim) and where the blade starts (danger).
                let track = shape::ring(shape::up(center, 0.1), orbit, 30, 0.0);
                look::draw(cx.host, cx.level, &Look::dust(DEEP, 1.3), &track, Tier::Show);
                let start = self.point(center, angle, orbit);
                let points = mark_points(start, self.settings.hit * self.k, left, total);
                danger(cx, &points, left);
                if !warned && left <= LOCK {
                    warned = true;
                    warn_sound(cx, "entity.enderman.teleport", shape::up(start, 0.5), 1.7, 1.5);
                }
                if left <= 1 {
                    let pos = self.point(center, angle, orbit);
                    cx.entity.teleport_to(cx.host, shape::up(pos, 0.08), Some([shape::yaw_of([-angle.sin(), angle.cos()]), 0.0]));
                    score(&mut self.sound, shape::up(center, 0.5), SPIN);
                    Phase::Spin {
                        left: self.settings.spin,
                        center,
                        angle,
                        hit: Vec::new(),
                    }
                } else {
                    Phase::Wind {
                        left: left - 1,
                        total,
                        center,
                        angle,
                        warned,
                    }
                }
            }
            Phase::Spin {
                left,
                center,
                mut angle,
                mut hit,
            } => {
                let orbit = self.settings.orbit * self.k;
                let radius = self.settings.hit * self.k;
                let pos = self.point(center, angle, orbit);
                cx.entity.teleport_to(
                    cx.host,
                    shape::up(pos, 0.08),
                    Some([shape::yaw_of([-angle.sin(), angle.cos()]), 0.0]),
                );
                // The track, and the locked circle the blade carries.
                let track = shape::ring(shape::up(center, 0.1), orbit, 30, 0.0);
                look::draw(cx.host, cx.level, &Look::dust(DEEP, 1.3), &track, Tier::Show);
                let ring = mark_points(pos, radius, 1, 1);
                danger(cx, &ring, 1);
                if left % 2 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::ReversePortal).spread(0.25, 0.2, 0.25).count(2),
                        shape::up(pos, 0.4),
                        Tier::Ambient,
                    );
                }
                // The blade strikes each target once per spin.
                let candidates = strike::within(cx, pos, radius, 2.6 * self.k);
                for (entity, at) in candidates {
                    if hit.contains(&entity.id()) {
                        continue;
                    }
                    let d = shape::flat_distance(at, pos);
                    let fall = 1.0 - (1.0 - self.settings.edge) * (d / radius.max(0.01)) as f32;
                    let blow = Blow::new(self.settings.damage * fall, Kind::Physical).push(0.5, 0.4);
                    if strike::land(cx, entity, pos, blow, None) {
                        hit.push(entity.id());
                    }
                }
                angle += self.settings.turn;
                if left <= 1 {
                    Phase::Settle { left: 10 }
                } else {
                    Phase::Spin {
                        left: left - 1,
                        center,
                        angle,
                        hit,
                    }
                }
            }
            Phase::Settle { left } => {
                if left % 3 == 0 {
                    let feet = cx.position().unwrap_or([0.0; 3]);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::ReversePortal).spread(0.3, 0.2, 0.3).count(2),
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
