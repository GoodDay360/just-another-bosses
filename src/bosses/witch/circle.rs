//! Coven Circle: three spectral brewing stands rise on the ground in a triangle drawn around her
//! prey, and the ground inside that triangle is hexed. The edges are drawn violet while the stands
//! charge and turn acid green just before the first pulse; the three stands then answer one after
//! another (one pulse per stand, the first on the beat the charge ends), each pulse scouring
//! everyone still inside the triangle with soul damage, slowness and poison. Run out of the
//! triangle (the edge is the exact boundary); the stands sink after the last pulse.
//!
//! The triangle is anchored to the arena's floor (each stand snaps to the ground under its corner),
//! so on uneven ground the drawn edges are the zone, not a flat circle.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Shockwave};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::{danger, hex, landing, LOCK, NAME, VIOLET};

pub const CONFIG: &str = "\
[coven_circle]
# Three stands rise in a triangle of this circumradius around the marked spot (snapped to the
# ground). Everything inside the triangle is hit by each pulse.
range = 28.0
radius = 5.6
# Seconds the triangle is drawn before the first pulse. Below half health she charges faster
# and the stands answer one more time.
charge_seconds = 1.4
pulses = 3
pulse_seconds = 0.6
damage = 6.0
";

const OPEN: Score = &[
    hit(0, "entity.witch.ambient", 0.55, 4.0),
    hit(0, "block.respawn_anchor.charge", 0.5, 3.0),
    roll(4, "block.brewing_stand.brew", 0.5, 2.8, 5, 5, 0.06),
];
const PULSE: Score = &[
    hit(0, "block.brewing_stand.brew", 0.5, 4.0),
    hit(0, "entity.witch.ambient", 0.7, 3.0),
    hit(3, "entity.generic.extinguish_fire", 0.6, 2.5),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    radius: f64,
    charge: i32,
    pulses: i32,
    pulse_every: i32,
    damage: f32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let seconds = |key: &str, default: f64| -> i32 {
            (v.ranged(key, default, 0.1, 30.0) * 20.0).round() as i32
        };
        let charge = seconds("coven_circle.charge_seconds", 1.4).max(LOCK + 2);
        let pulses = v.ranged("coven_circle.pulses", 3.0, 1.0, 8.0) as i32;
        Self {
            range: v.ranged("coven_circle.range", 28.0, 6.0, 64.0),
            radius: v.ranged("coven_circle.radius", 5.6, 2.0, 12.0),
            charge: if enraged { (charge as f64 * 0.78).round() as i32 } else { charge },
            pulses: if enraged { pulses + 1 } else { pulses },
            pulse_every: seconds("coven_circle.pulse_seconds", 0.6).max(6),
            damage: v.ranged("coven_circle.damage", 6.0, 0.0, 1000.0) as f32,
        }
    }
}

enum Phase {
    /// The stands rise and the triangle is drawn: `left` ticks to the first pulse.
    Charge { left: i32, total: i32, warned: bool },
    /// The pulses answer: `left_pulses` remain, `pulse_in` ticks to the next (0 right now).
    Pulses { left_pulses: i32, pulse_in: i32, next_stand: usize },
    /// The stands sink.
    Sink { left: i32 },
    Done,
}

pub struct CovenCircle {
    settings: Settings,
    k: f64,
    corners: [P; 3],
    centroid: P,
    /// Lowest and highest corner (for the height band of the zone).
    low: f64,
    high: f64,
    stands: Vec<Prop>,
    raised: bool,
    phase: Phase,
    tick: i32,
    sound: Vec<(P, Playing)>,
}

fn inside_triangle(p: P, a: P, b: P, c: P) -> bool {
    let cross = |u: (f64, f64), v: (f64, f64), w: (f64, f64)| {
        (v.0 - u.0) * (w.1 - u.1) - (v.1 - u.1) * (w.0 - u.0)
    };
    let pt = (p[0], p[2]);
    let (a2, b2, c2) = ((a[0], a[2]), (b[0], b[2]), (c[0], c[2]));
    let d1 = cross(a2, b2, pt);
    let d2 = cross(b2, c2, pt);
    let d3 = cross(c2, a2, pt);
    let neg = d1 < -1e-6 || d2 < -1e-6 || d3 < -1e-6;
    let pos = d1 > 1e-6 || d2 > 1e-6 || d3 > 1e-6;
    !(neg && pos)
}

fn triangle_outline(a: P, b: P, c: P, centroid: P, zoom: f64) -> Vec<P> {
    let s = |p: P| shape::lerp(centroid, p, zoom);
    let (a, b, c) = (s(a), s(b), s(c));
    let mut points = Vec::new();
    for (from, to) in [(a, b), (b, c), (c, a)] {
        let n = ((shape::flat_distance(from, to) * 2.2) as usize).clamp(4, 20);
        let mut seg = shape::line(shape::up(from, 0.12), shape::up(to, 0.12), n);
        if !points.is_empty() {
            seg.remove(0);
        }
        points.extend(seg);
    }
    points
}

impl CovenCircle {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: u32, enraged: bool, k: f64) -> Option<Self> {
        let settings = Settings::load(enraged);
        let aim = cx.aim_at(Some(focus), settings.range * 1.5)?;
        let center = landing(cx, aim);
        let radius = settings.radius * k;
        let turn = rng.range(0.0, std::f64::consts::TAU);
        let mut corners = [[0.0; 3]; 3];
        for (i, corner) in corners.iter_mut().enumerate() {
            let a = turn + i as f64 / 3.0 * std::f64::consts::TAU;
            let spot = [
                center[0] + radius * a.cos(),
                center[1],
                center[2] + radius * a.sin(),
            ];
            *corner = cx.ground_below(shape::up(spot, 1.5), 3.0, 8.0).unwrap_or(spot);
        }
        let centroid = [
            (corners[0][0] + corners[1][0] + corners[2][0]) / 3.0,
            (corners[0][1] + corners[1][1] + corners[2][1]) / 3.0,
            (corners[0][2] + corners[1][2] + corners[2][2]) / 3.0,
        ];
        let low = corners.iter().map(|c| c[1]).fold(f64::INFINITY, f64::min) - 0.5;
        let high = corners.iter().map(|c| c[1]).fold(f64::NEG_INFINITY, f64::max) + 3.5 * k;
        let tiny = Pose::block([0.05, 0.05, 0.05]);
        let mut stands = Vec::new();
        for corner in corners {
            if let Some(prop) = Prop::spawn(
                cx.host,
                cx.dimension,
                Body::Block("minecraft:brewing_stand"),
                corner,
                [0.0, 0.0],
                tiny,
                Style::glowing(VIOLET as i32).glide(2),
            ) {
                stands.push(prop);
            }
        }
        // The circle is announced at the centroid.
        let total = tell::windup(rng, (settings.charge - 6).max(LOCK + 2), 6, 0.3);
        Some(Self {
            settings,
            k,
            corners,
            centroid,
            low,
            high,
            stands,
            raised: false,
            phase: Phase::Charge {
                left: total,
                total,
                warned: false,
            },
            tick: 0,
            sound: vec![(
                shape::up(centroid, 1.0 * k),
                Playing::new(OPEN),
            )],
        })
    }

    /// Hits everyone inside the triangle for the current pulse.
    fn pulse(&mut self, cx: &mut Ctx<'_>, stand: usize) {
        let [a, b, c] = self.corners;
        let center = [self.centroid[0], self.low, self.centroid[2]];
        let radius = shape::flat_distance(a, b).max(shape::flat_distance(b, c)).max(shape::flat_distance(c, a)) + 0.5;
        let height = (self.high - self.low).max(1.0);
        let blow = Blow::new(self.settings.damage, Kind::Soul).push(0.35, 0.35);
        let candidates = strike::within(cx, center, radius, height);
        let mut struck = Vec::new();
        for (entity, at) in candidates {
            if inside_triangle(at, a, b, c) {
                if strike::land(cx, entity, self.centroid, blow, None) {
                    struck.push(entity);
                }
            }
        }
        hex(
            cx,
            &struck,
            &[("minecraft:slowness", 50, 0), ("minecraft:poison", 36, 0)],
        );
        let corner = self.corners[stand % 3];
        let ground = shape::up(corner, 0.1);
        impact::flash(cx.host, cx.level, shape::up(corner, 1.2), 0xE6FF8A, Tier::Show);
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(
                ground,
                4.0 * self.k,
                0.6 * self.k,
                3,
                6,
                Look::of(Pt::Witch).spread(0.15, 0.35, 0.15),
            ),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(ground, 2.4 * self.k, 9, Look::dust(VIOLET, 1.6)),
        );
        // A bright sweep around the triangle's edge on every pulse.
        let edge = triangle_outline(a, b, c, self.centroid, 1.0);
        look::draw(
            cx.host,
            cx.level,
            &Look::dust(0xE6FF8A, 1.8),
            &edge,
            Tier::Danger,
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Witch).spread(0.5, 0.2, 0.5).count(16),
            shape::up(corner, 1.0),
            Tier::Show,
        );
        self.sound.push((shape::up(corner, 1.1), Playing::new(PULSE)));
    }
}

impl Attack for CovenCircle {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        // The stands grow out of the ground a moment after they appear.
        if !self.raised && self.tick >= 2 && !self.stands.is_empty() {
            self.raised = true;
            let pose = Pose::block([1.0, 1.1, 1.0]);
            for prop in &mut self.stands {
                prop.pose(cx.host, pose, 12, Tier::Show);
            }
        }
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Charge {
                left,
                total,
                mut warned,
            } => {
                let zoom = 1.0 - left as f64 / total.max(1) as f64;
                let mut points = triangle_outline(self.corners[0], self.corners[1], self.corners[2], self.centroid, 1.0);
                if zoom > 0.02 {
                    points.extend(triangle_outline(
                        self.corners[0],
                        self.corners[1],
                        self.corners[2],
                        self.centroid,
                        zoom,
                    ));
                }
                danger(cx, &points, left);
                // Each stand churns while it charges.
                if left % 3 == 0 {
                    for corner in self.corners {
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::Witch).spread(0.25, 0.15, 0.25).speed(0.03).count(2),
                            shape::up(corner, 1.3 * self.k),
                            Tier::Ambient,
                        );
                    }
                }
                if !warned && left <= LOCK {
                    warned = true;
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.respawn_anchor.set_spawn",
                        shape::up(self.centroid, 0.8),
                        1.8,
                        0.9,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    Phase::Pulses {
                        left_pulses: self.settings.pulses.max(1),
                        pulse_in: 0,
                        next_stand: 0,
                    }
                } else {
                    Phase::Charge {
                        left: left - 1,
                        total,
                        warned,
                    }
                }
            }
            Phase::Pulses {
                left_pulses,
                pulse_in,
                next_stand,
            } => {
                // The zone stays drawn in its locked colour while the pulses answer.
                let edges = triangle_outline(self.corners[0], self.corners[1], self.corners[2], self.centroid, 1.0);
                look::draw(
                    cx.host,
                    cx.level,
                    &Look::dust(0xE6FF8A, 1.8),
                    &edges,
                    Tier::Danger,
                );
                if pulse_in > 0 {
                    Phase::Pulses {
                        left_pulses,
                        pulse_in: pulse_in - 1,
                        next_stand,
                    }
                } else {
                    self.pulse(cx, next_stand);
                    if left_pulses <= 1 {
                        Phase::Sink { left: 16 }
                    } else {
                        Phase::Pulses {
                            left_pulses: left_pulses - 1,
                            pulse_in: self.settings.pulse_every,
                            next_stand: next_stand + 1,
                        }
                    }
                }
            }
            Phase::Sink { left } => {
                if left == 16 {
                    let sink = Pose::block([0.02, 0.02, 0.02]);
                    for prop in &mut self.stands {
                        prop.pose(cx.host, sink, 12, Tier::Show);
                    }
                }
                if left % 3 == 0 {
                    for corner in self.corners {
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::LargeSmoke).spread(0.2, 0.2, 0.2).speed(0.02).count(2),
                            shape::up(corner, 0.5),
                            Tier::Ambient,
                        );
                    }
                }
                if left <= 1 {
                    for prop in self.stands.drain(..) {
                        prop.remove(cx.host);
                    }
                    Phase::Done
                } else {
                    Phase::Sink { left: left - 1 }
                }
            }
            Phase::Done => Phase::Done,
        };
        self.sound.retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
        if matches!(self.phase, Phase::Done) {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for prop in self.stands.drain(..) {
            prop.remove(host);
        }
    }
}
