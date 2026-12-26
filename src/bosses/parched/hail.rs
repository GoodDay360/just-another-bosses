//! Arrow Hail: the Parched looses a flight of arrows straight up and they come down together —
//! six (eight below half health) small 2.15-block circles open around its prey (one under the
//! prey, the rest scattered in a close cluster around them), all locking crimson at once. Every
//! circle bursts in the same breath, arrows falling from the sky into each: physical damage (a
//! raised shield held up — blocking — turns a falling arrow; the marks are exact). Step out of
//! the cluster.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::{danger, hit_disc, landing, mark_points, score, warn_sound, CRIMSON, DUE, LOCK, NAME};

pub const CONFIG: &str = "\
[arrow_hail]
# A cluster of falling-arrow marks around the prey, all bursting together: physical damage
# (falloff to edge_share; a blocking shield turns a falling arrow). Below half health more arrows.
range = 44.0
arrows = 6
arrows_enraged = 8
scatter = 6.5
min_spacing = 1.7
radius = 2.15
damage = 10.0
edge_share = 0.6
windup_seconds = 1.15
";

const OPEN: Score = &[
    hit(0, "entity.skeleton.shoot", 0.5, 4.5),
    hit(0, "entity.parched.ambient", 0.6, 3.0),
    roll(4, "entity.arrow.shoot", 0.6, 2.5, 3, 4, 0.07),
];
const HAIL: Score = &[
    hit(0, "entity.arrow.shoot", 0.5, 5.0),
    hit(0, "entity.skeleton.shoot", 0.8, 3.5),
    roll(2, "entity.arrow.hit_player", 0.7, 3.5, 3, 3, 0.08),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    arrows: usize,
    scatter: f64,
    spacing: f64,
    radius: f64,
    damage: f32,
    edge: f32,
    windup: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let key = if enraged { "arrow_hail.arrows_enraged" } else { "arrow_hail.arrows" };
        let windup = (v.ranged("arrow_hail.windup_seconds", 1.15, 0.2, 10.0) * 20.0).round() as i32;
        Self {
            range: v.ranged("arrow_hail.range", 44.0, 8.0, 64.0),
            arrows: v.ranged(key, if enraged { 8.0 } else { 6.0 }, 1.0, 16.0) as usize,
            scatter: v.ranged("arrow_hail.scatter", 6.5, 1.0, 12.0),
            spacing: v.ranged("arrow_hail.min_spacing", 1.7, 0.5, 6.0),
            radius: v.ranged("arrow_hail.radius", 2.15, 0.6, 6.0),
            damage: v.ranged("arrow_hail.damage", 10.0, 0.0, 1000.0) as f32,
            edge: v.ranged("arrow_hail.edge_share", 0.6, 0.0, 1.0) as f32,
            windup: if enraged {
                (windup as f64 * 0.85).round() as i32
            } else {
                windup
            },
        }
    }
}

enum Phase {
    Aim { left: i32, total: i32, spots: Vec<P>, warned: bool },
    Settle { left: i32 },
    Done,
}

pub struct ArrowHail {
    settings: Settings,
    k: f64,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl ArrowHail {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let target = landing(cx, cx.aim_at(focus, settings.range * 1.5)?);
        let mut spots = vec![target];
        let scatter = settings.scatter * k;
        let spacing = settings.spacing * k;
        for _ in 1..settings.arrows.max(1) {
            let mut picked = target;
            for _ in 0..8 {
                let r = rng.range(0.0, scatter);
                let a = rng.range(0.0, std::f64::consts::TAU);
                let raw = [target[0] + r * a.cos(), target[1], target[2] + r * a.sin()];
                let spot = cx.ground_below(shape::up(raw, 1.5), 2.5, 6.0).unwrap_or(raw);
                if spots.iter().all(|s| shape::flat_distance(*s, spot) >= spacing) {
                    picked = spot;
                    break;
                }
            }
            spots.push(picked);
        }
        let total = tell::windup(rng, (settings.windup - 6).max(LOCK + 4), 8, 0.25).max(LOCK + 4);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        Some(Self {
            settings,
            k,
            phase: Phase::Aim {
                left: total,
                total,
                spots,
                warned: false,
            },
            sound,
        })
    }
}

impl Attack for ArrowHail {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Aim {
                left,
                total,
                spots,
                mut warned,
            } => {
                let radius = self.settings.radius * self.k;
                for spot in &spots {
                    let points = mark_points(*spot, radius, left, total);
                    danger(cx, &points, left);
                }
                if !warned && left <= LOCK {
                    warned = true;
                    if let Some(first) = spots.first() {
                        warn_sound(cx, "entity.skeleton.shoot", shape::up(*first, 0.8), 1.8, 1.4);
                    }
                }
                if left <= 1 {
                    let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.3, 0.4);
                    for spot in &spots {
                        let _ = hit_disc(
                            cx,
                            *spot,
                            radius,
                            3.4 * self.k,
                            shape::up(*spot, 10.0),
                            blow,
                            self.settings.edge,
                        );
                        let streak = shape::line(shape::up(*spot, 1.0), shape::up(*spot, 9.0), 9);
                        look::draw(cx.host, cx.level, &Look::dust(CRIMSON, 1.6), &streak, Tier::Show);
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::Crit).spread(radius * 0.45, 0.3, radius * 0.45).count(6),
                            shape::up(*spot, 0.4),
                            Tier::Show,
                        );
                    }
                    if let Some(first) = spots.first() {
                        impact::flash(cx.host, cx.level, shape::up(*first, 0.8), DUE, Tier::Show);
                        impact::blast(
                            cx.host,
                            cx.level,
                            Some(cx.entity),
                            shape::up(*first, 0.4),
                            &super::SUN_BLAST,
                            Tier::Show,
                        );
                        stage::play(
                            cx.host,
                            cx.dimension,
                            Shockwave::new(shape::up(*first, 0.08), radius * 2.4, 9, Look::dust(super::GOLD, 1.6)),
                        );
                        score(&mut self.sound, shape::up(*first, 0.8), HAIL);
                    }
                    Phase::Settle { left: 7 }
                } else {
                    Phase::Aim {
                        left: left - 1,
                        total,
                        spots,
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
