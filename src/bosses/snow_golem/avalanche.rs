//! Avalanche: the Ever-Winter Warden plants itself and calls the packed snow up in a wide ring
//! around its body.
//!
//! A wide ring band (between `inner` and `radius` from the Warden) is drawn on the ground — pale
//! snow while it gathers, glacier blue once locked for the last ticks — while snow heaves up
//! inside it. When it bursts, everyone standing in the band takes heavy physical damage and a
//! strong shove outward (a raised shield facing the Warden blocks it). **Hug the Warden** (inside
//! `inner`) or **leave the ring** altogether; the heavy wind-up is its tell.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Debris, Shockwave, Spikes};
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};

pub const CONFIG: &str = "\
[avalanche]
# A wide ring of packed snow bursts outward from the Warden; the band between inner and radius is
# the danger (Physical, a shield facing the Warden blocks it; stay within inner or beyond radius).
radius = 7.8
inner = 2.8
damage = 13.0
push = 1.6
lift = 0.45
wind_up_ticks = 30
wind_up_jitter = 8
weight = 1.0
";

const CALL: Score = &[
    hit(0, "block.snow.break", 0.6, 4.5),
    hit(0, "block.powder_snow.place", 0.6, 3.5),
    roll(3, "block.snow.step", 0.65, 3.0, 4, 4, 0.06),
    hit(12, "item.goat_horn.sound.6", 0.55, 4.0),
];
const BURST: Score = &[
    hit(0, "item.mace.smash_ground", 0.55, 4.5),
    hit(0, "block.snow.break", 0.6, 4.5),
    hit(1, "entity.generic.explode", 0.65, 3.5),
    roll(3, "block.powder_snow.break", 0.6, 3.0, 4, 3, -0.05),
];

const BURST_BLAST: Blast = Blast {
    radius: 4.0,
    centre: "minecraft:explosion_emitter",
    scatter: &[("minecraft:snowflake", 5), ("minecraft:poof", 3)],
    sound: "minecraft:item.mace.smash_ground",
};

#[derive(Clone, Copy)]
struct Settings {
    radius: f64,
    inner: f64,
    damage: f32,
    push: f64,
    lift: f64,
    wind: i32,
    jitter: i32,
}

impl Settings {
    fn load() -> Self {
        let radius = aim::value("avalanche.radius", 7.8, 3.0, 14.0);
        Self {
            radius,
            inner: aim::value("avalanche.inner", 2.8, 0.8, 6.0).min(radius - 1.0),
            damage: aim::value("avalanche.damage", 13.0, 0.0, 1000.0) as f32,
            push: aim::value("avalanche.push", 1.6, 0.0, 10.0),
            lift: aim::value("avalanche.lift", 0.45, 0.0, 4.0),
            wind: aim::value("avalanche.wind_up_ticks", 30.0, 4.0, 200.0) as i32,
            jitter: aim::value("avalanche.wind_up_jitter", 8.0, 0.0, 100.0) as i32,
        }
    }
}

/// The danger band: its outer edge, its inner edge, the middle and radial ticks across it.
fn band_points(center: P, inner: f64, outer: f64) -> Vec<P> {
    let ground = shape::up(center, 0.12);
    let mid = (inner + outer) * 0.5;
    let mut pts = shape::ring(ground, outer, 40, 0.0);
    pts.extend(shape::ring(ground, inner, 22, 0.0));
    pts.extend(shape::ring(ground, mid, 30, 0.0));
    for i in 0..12 {
        let a = i as f64 / 12.0 * std::f64::consts::TAU;
        let dir = [a.cos(), a.sin()];
        pts.push(shape::up(shape::ahead(center, dir, inner), 0.12));
        pts.push(shape::up(shape::ahead(center, dir, mid), 0.12));
        pts.push(shape::up(shape::ahead(center, dir, outer), 0.12));
    }
    pts
}

enum Phase {
    Wind {
        left: i32,
        total: i32,
        warned: bool,
    },
    Settle {
        left: i32,
    },
    Done,
}

pub struct Avalanche {
    settings: Settings,
    center: P,
    phase: Phase,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl Avalanche {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, _enraged: bool) -> Option<Self> {
        let center = aim::ground(cx, cx.position()?);
        let settings = Settings::load();
        let total = aim::windup(rng, settings.wind, settings.jitter, 0.2) + PALETTE.lock;
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            sound.push((eyes, Playing::new(CALL)));
        }
        Some(Self {
            settings,
            center,
            phase: Phase::Wind {
                left: total,
                total,
                warned: false,
            },
            sound,
            tick: 0,
        })
    }

    fn burst(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let center = self.center;
        let radius = self.settings.radius;
        let inner = self.settings.inner;
        let blow = Blow::new(self.settings.damage, Kind::Physical)
            .push(self.settings.push, self.settings.lift);
        for (entity, at) in aim::near(cx, center, radius) {
            if shape::flat_distance(at, center) < inner {
                continue;
            }
            strike::land(cx, entity, center, blow, None);
        }
        let burst_at = shape::up(center, 0.7);
        impact::flash(cx.host, cx.level, burst_at, aim::LOCKED, Tier::Show);
        impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(center, 0.5), &BURST_BLAST, Tier::Show);
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(shape::up(center, 0.08), radius + 2.0, 10, Look::of(Pt::Snowflake).count(2))
                .trail(Look::of(Pt::Poof)),
        );
        for k in 0..12 {
            let a = k as f64 / 12.0 * std::f64::consts::TAU;
            let at = shape::ahead(center, [a.cos(), a.sin()], radius * 0.82);
            look::puff(
                cx.host,
                cx.level,
                &Look::block("minecraft:snow_block").spread(0.6, 0.3, 0.6).speed(0.15).count(8),
                shape::up(at, 0.5),
                Tier::Show,
            );
        }
        let ring: Vec<P> = (0..10)
            .map(|k| {
                let a = k as f64 / 10.0 * std::f64::consts::TAU;
                shape::ahead(center, [a.cos(), a.sin()], radius * 0.62)
            })
            .collect();
        Spikes::erupt(cx.host, cx.dimension, "minecraft:snow_block", &ring, 1.8, 0.65, 2, 14, 9, rng);
        Debris::burst(cx.host, cx.dimension, "minecraft:snow_block", shape::up(center, 0.4), 8, 0.6, 0.3, rng);
        sound::play(cx.host, cx.level, "item.mace.smash_ground", burst_at, 3.4, 0.6, Tier::Danger);
        sound::play(cx.host, cx.level, "block.snow.break", burst_at, 3.2, 0.65, Tier::Danger);
        self.sound.push((burst_at, Playing::new(BURST)));
    }
}

impl Attack for Avalanche {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Wind {
                left,
                total,
                mut warned,
            } => {
                if let Some(me) = cx.position() {
                    self.center = aim::ground(cx, me);
                }
                let center = self.center;
                let inner = self.settings.inner;
                let outer = self.settings.radius;
                let pts = band_points(center, inner, outer);
                PALETTE.draw(cx, &pts, left);
                if left % 3 == 0 {
                    let ring = shape::ring(shape::up(center, 0.15), inner, 18, left as f64 * 0.1);
                    look::draw(cx.host, cx.level, &Look::of(Pt::Snowflake).count(1), &ring, Tier::Ambient);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::block("minecraft:snow_block").spread(outer * 0.6, 0.15, outer * 0.6).speed(0.06).count(4),
                        shape::up(center, 0.3),
                        Tier::Ambient,
                    );
                }
                if !warned && left <= PALETTE.lock {
                    warned = true;
                    sound::play(
                        cx.host,
                        cx.level,
                        "entity.snow_golem.ambient",
                        shape::up(center, 1.0),
                        3.0,
                        0.55,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    self.burst(cx, rng);
                    Phase::Settle { left: 10 }
                } else {
                    Phase::Wind {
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
