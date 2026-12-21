//! Wing Gale: the Phantom drops to a low hover and beats its wings, drawing the air in (a dark
//! violet ring marks the outer edge of the gust and a second ring marks the safe centre). When
//! the gather ends it blasts a broad ring around itself: everyone in the band between the two
//! rings is struck (physical: a raised shield facing the Phantom blocks it) and flung outward;
//! the centre under it and the ground outside the outer ring are safe.
//!
//! **Knock it from the air:** it is low for the whole gather — any damage while it gathers knocks
//! it out of the air and cancels the gust.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::{
    danger, daze, descend, knock_down, landing, mark_points, score, soar, struck, warn_sound,
    DUSK, HOVER, LOCK, MOON, NAME,
};

pub const CONFIG: &str = "\
[wing_gale]
# A low gather, then a gust in the band between inner_radius (safe centre) and outer_radius:
# physical damage, flung outward (a raised shield facing the Phantom blocks it). Hitting the
# Phantom while it gathers knocks it down and cancels the gust.
range = 44.0
inner_radius = 2.2
outer_radius = 6.0
damage = 9.0
windup_seconds = 1.5
";

const DOWN_TICKS: i32 = 44;

const OPEN: Score = &[
    hit(0, "entity.phantom.flap", 0.45, 5.0),
    roll(5, "entity.phantom.flap", 0.55, 3.5, 4, 5, 0.06),
    hit(6, "entity.phantom.ambient", 0.6, 3.0),
];
const GUST: Score = &[
    hit(0, "entity.phantom.flap", 0.5, 5.0),
    hit(0, "item.goat_horn.sound.3", 0.6, 3.0),
    hit(1, "entity.generic.explode", 0.8, 3.0),
    hit(3, "entity.phantom.swoop", 0.6, 4.0),
];
const KNOCK: Score = &[
    hit(0, "entity.phantom.hurt", 0.5, 4.5),
    hit(0, "item.mace.smash_ground", 0.6, 3.5),
    hit(2, "entity.phantom.death", 0.9, 2.5),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    inner: f64,
    outer: f64,
    damage: f32,
    windup: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let windup = (v.ranged("wing_gale.windup_seconds", 1.5, 0.2, 5.0) * 20.0).round() as i32;
        Self {
            range: v.ranged("wing_gale.range", 44.0, 8.0, 64.0),
            inner: v.ranged("wing_gale.inner_radius", 2.2, 0.5, 12.0),
            outer: v.ranged("wing_gale.outer_radius", 6.0, 2.0, 16.0),
            damage: v.ranged("wing_gale.damage", 9.0, 0.0, 1000.0) as f32,
            windup: if enraged {
                (windup as f64 * 0.82).round() as i32
            } else {
                windup
            },
        }
    }
}

enum Phase {
    Gather { left: i32, total: i32, center: P, start: f32, warned: bool },
    Down { left: i32 },
    Settle { left: i32 },
    Done,
}

pub struct WingGale {
    settings: Settings,
    k: f64,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl WingGale {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let target = landing(cx, cx.aim_at(focus, settings.range * 1.5)?);
        let total = tell::windup(rng, (settings.windup - 8).max(LOCK + 6), 8, 0.25).max(LOCK + 5);
        descend(cx, shape::up(target, HOVER));
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        stage::play(
            cx.host,
            cx.dimension,
            Vortex {
                center: shape::up(target, 0.4),
                radius: settings.outer * k,
                height: 3.5 * k,
                ticks: total,
                arms: 7,
                inward: true,
                look: Look::dust(DUSK, 1.4),
                t: 0,
            },
        );
        Some(Self {
            settings,
            k,
            phase: Phase::Gather {
                left: total,
                total,
                center: target,
                start: cx.living.health(&*cx.host).unwrap_or(0.0),
                warned: false,
            },
            sound,
        })
    }
}

impl Attack for WingGale {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Gather {
                left,
                total,
                center,
                start,
                mut warned,
            } => {
                if struck(cx, start) {
                    let landed = knock_down(cx, rng);
                    score(&mut self.sound, shape::up(landed, 0.6), KNOCK);
                    Phase::Down {
                        left: DOWN_TICKS,
                    }
                } else {
                    let inner = self.settings.inner * self.k;
                    let outer = self.settings.outer * self.k;
                    // Outer ring: the gust's edge. Inner ring: the safe centre.
                    let outer_pts = mark_points(center, outer, left, total);
                    danger(cx, &outer_pts, left);
                    let inner_pts = shape::ring(shape::up(center, 0.12), inner, 26, 0.0);
                    danger(cx, &inner_pts, left);
                    if left % 3 == 0 {
                        // Wind drawn in along the band.
                        let band = shape::ring(
                            shape::up(center, 0.15),
                            inner + (outer - inner) * 0.5,
                            16,
                            left as f64 * 0.12,
                        );
                        look::draw(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::Ash).spread(0.2, 0.1, 0.2).count(1),
                            &band,
                            Tier::Ambient,
                        );
                    }
                    if !warned && left <= LOCK {
                        warned = true;
                        warn_sound(cx, "entity.phantom.swoop", shape::up(center, 0.8), 1.8, 1.35);
                    }
                    if left <= 1 {
                        let blow = Blow::new(self.settings.damage, Kind::Physical).push(1.0, 0.4);
                        let _ = strike::band(cx, center, inner, outer, 4.0 * self.k, blow, None);
                        impact::flash(cx.host, cx.level, shape::up(center, 1.0), MOON, Tier::Show);
                        stage::play(
                            cx.host,
                            cx.dimension,
                            Shockwave::new(shape::up(center, 0.08), outer + 1.6, 10, Look::dust(DUSK, 1.8))
                                .trail(Look::of(Pt::Ash)),
                        );
                        let gust = shape::ring(shape::up(center, 0.5), outer, 26, 0.0);
                        look::draw(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::LargeSmoke).spread(0.25, 0.3, 0.25).count(2),
                            &gust,
                            Tier::Show,
                        );
                        let puff = shape::ring(shape::up(center, 0.4), inner, 16, 0.0);
                        look::draw(
                            cx.host,
                            cx.level,
                            &Look::dust(MOON, 1.6),
                            &puff,
                            Tier::Show,
                        );
                        score(&mut self.sound, shape::up(center, 0.8), GUST);
                        Phase::Settle { left: 14 }
                    } else {
                        Phase::Gather {
                            left: left - 1,
                            total,
                            center,
                            start,
                            warned,
                        }
                    }
                }
            }
            Phase::Down { left } => {
                daze(cx, left);
                if left <= 1 {
                    if let Some(feet) = cx.position() {
                        soar(cx, feet);
                    }
                    Phase::Done
                } else {
                    Phase::Down { left: left - 1 }
                }
            }
            Phase::Settle { left } => {
                if left <= 1 {
                    if let Some(feet) = cx.position() {
                        soar(cx, feet);
                    }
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
