//! Grudge Blades: the Vex raises its sword and hurls spectral copies of it — iron-sword displays
//! that arc onto marked circles around its prey, one after another. Each throw has its own
//! wind-up during which the Vex is **solid** (golden glint: the swing window); the mark follows
//! the prey while blue and locks amber just before the blade lands for physical damage (falloff
//! from the centre; a raised shield facing the Vex blocks it). Below half health it throws one
//! more blade.
use mod_api::ServerHost;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit};
use crate::common::cine::stage::{self, Shockwave};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::{danger, hit_disc, landing, mark_points, score, set_solid, solid, warn_sound, BLUE, LOCK, NAME, SOLID};

pub const CONFIG: &str = "\
[grudge_blades]
# Spectral copies of its sword are thrown one after another onto marked circles: physical damage
# on landing (falloff to edge_share; a raised shield facing the Vex blocks it). Each throw's
# wind-up is a solid swing window. Below half health one more blade.
range = 32.0
blades = 3
blades_enraged = 4
radius = 2.5
damage = 10.0
edge_share = 0.6
cast_ticks = 10
gap_ticks = 3
flight_ticks = 12
";

const CAST: Score = &[
    hit(0, "entity.vex.charge", 0.7, 3.5),
    hit(0, "entity.vex.ambient", 0.9, 2.5),
];
const THROW: Score = &[
    hit(0, "item.trident.throw", 0.8, 3.0),
    hit(0, "entity.vex.attack", 0.85, 3.0),
];
const HIT: Score = &[
    hit(0, "entity.vex.attack", 0.7, 3.5),
    hit(0, "item.trident.hit_ground", 0.8, 2.5),
    hit(1, "entity.player.attack.sweep", 0.95, 2.5),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    blades: i32,
    radius: f64,
    damage: f32,
    edge: f32,
    cast: i32,
    gap: i32,
    flight: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let key = if enraged { "grudge_blades.blades_enraged" } else { "grudge_blades.blades" };
        Self {
            range: v.ranged("grudge_blades.range", 32.0, 6.0, 48.0),
            blades: v.ranged(key, if enraged { 4.0 } else { 3.0 }, 1.0, 8.0) as i32,
            radius: v.ranged("grudge_blades.radius", 2.5, 0.8, 6.0),
            damage: v.ranged("grudge_blades.damage", 10.0, 0.0, 1000.0) as f32,
            edge: v.ranged("grudge_blades.edge_share", 0.6, 0.0, 1.0) as f32,
            cast: v.ranged("grudge_blades.cast_ticks", 10.0, LOCK as f64 + 2.0, 60.0) as i32,
            gap: v.ranged("grudge_blades.gap_ticks", 3.0, 1.0, 20.0) as i32,
            flight: v.ranged("grudge_blades.flight_ticks", 12.0, LOCK as f64 + 2.0, 60.0) as i32,
        }
    }
}

struct Flight {
    prop: Option<Prop>,
    from: P,
    at: P,
    left: i32,
    total: i32,
    mark_total: i32,
}

enum Phase {
    /// Winding up a throw: solid, mark following the prey.
    Cast { left: i32, at: P, mark_total: i32, warned: bool },
    /// Between throws: a ghost again.
    Gap { left: i32 },
    Settle { left: i32 },
    Done,
}

pub struct GrudgeBlades {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    tangible: Arc<AtomicBool>,
    remaining: i32,
    flights: Vec<Flight>,
    tick: i32,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl GrudgeBlades {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: u32,
        enraged: bool,
        k: f64,
        tangible: &Arc<AtomicBool>,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let at = landing(cx, cx.aim_at(Some(focus), settings.range * 1.5)?);
        let cast = tell::windup(rng, settings.cast - 2, 4, 0.25).max(LOCK + 3);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, CAST);
        }
        set_solid(tangible, true);
        Some(Self {
            settings,
            focus: Some(focus),
            k,
            tangible: tangible.clone(),
            remaining: settings.blades,
            flights: Vec::new(),
            tick: 0,
            phase: Phase::Cast {
                left: cast,
                at,
                mark_total: cast + settings.flight,
                warned: false,
            },
            sound,
        })
    }

    fn launch(&mut self, cx: &mut Ctx<'_>, at: P, mark_total: i32) {
        let Some(eyes) = cx.eyes() else { return };
        let dir = shape::flat_dir(eyes, at);
        let hand = shape::ahead(shape::up(eyes, -0.1 * self.k), dir, 0.5 * self.k);
        let prop = Prop::spawn(
            cx.host,
            cx.dimension,
            Body::Item("minecraft:iron_sword"),
            hand,
            [0.0, 0.0],
            Pose::sized((1.1 * self.k) as f32).turned(shape::quat([0.0, 0.0, 1.0], -std::f32::consts::FRAC_PI_4)),
            Style::glowing(BLUE as i32).glide(2),
        );
        score(&mut self.sound, hand, THROW);
        self.flights.push(Flight {
            prop,
            from: hand,
            at,
            left: self.settings.flight,
            total: self.settings.flight,
            mark_total,
        });
        set_solid(&self.tangible, false);
        self.remaining -= 1;
    }

    fn next_cast(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Phase {
        let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5) else {
            return Phase::Done;
        };
        let at = landing(cx, target);
        let cast = tell::windup(rng, 5, 4, 0.25).max(LOCK + 3);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, CAST);
        }
        self.sound.extend(sound);
        set_solid(&self.tangible, true);
        Phase::Cast {
            left: cast,
            at,
            mark_total: cast + self.settings.flight,
            warned: false,
        }
    }
}

impl Attack for GrudgeBlades {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        // Blades in the air first, so their marks are drawn under the next cast's.
        let radius = self.settings.radius * self.k;
        let mut i = 0;
        while i < self.flights.len() {
            let mut flight = self.flights.remove(i);
            if flight.left > LOCK
                && let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5)
            {
                flight.at = landing(cx, target);
            }
            let progress = 1.0 - (flight.left - 1).max(0) as f64 / flight.total.max(1) as f64;
            let mut at = shape::lerp(flight.from, shape::up(flight.at, 0.35), progress);
            at[1] += (progress * std::f64::consts::PI).sin() * 2.0 * self.k;
            if let Some(prop) = &flight.prop {
                prop.glide(cx.host, at, None);
            }
            if flight.left % 2 == 0 {
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::EnchantedHit).spread(0.1, 0.1, 0.1).count(1),
                    at,
                    Tier::Ambient,
                );
            }
            let points = mark_points(flight.at, radius, flight.left, flight.mark_total);
            danger(cx, &points, flight.left);
            if flight.left == LOCK {
                warn_sound(cx, "entity.vex.charge", shape::up(flight.at, 0.8), 1.6, 1.5);
            }
            if flight.left <= 1 {
                if let Some(prop) = flight.prop.take() {
                    prop.remove(cx.host);
                }
                let land_at = flight.at;
                let from = cx.position().unwrap_or(land_at);
                let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.4, 0.4);
                let _ = hit_disc(cx, land_at, radius, 3.0 * self.k, from, blow, self.settings.edge);
                impact::flash(cx.host, cx.level, shape::up(land_at, 0.7), SOLID, Tier::Show);
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::dust(BLUE, 1.5).spread(radius * 0.45, 0.35, radius * 0.45).count(12),
                    shape::up(land_at, 0.4),
                    Tier::Show,
                );
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Crit).spread(0.3, 0.3, 0.3).count(6),
                    shape::up(land_at, 0.6),
                    Tier::Show,
                );
                stage::play(
                    cx.host,
                    cx.dimension,
                    Shockwave::new(shape::up(land_at, 0.08), radius + 1.2, 7, Look::dust(super::BLUE, 1.6)),
                );
                score(&mut self.sound, shape::up(land_at, 0.6), HIT);
            } else {
                flight.left -= 1;
                self.flights.insert(i, flight);
                i += 1;
            }
        }
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Cast {
                left,
                mut at,
                mark_total,
                mut warned,
            } => {
                if left + self.settings.flight > LOCK
                    && let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5)
                {
                    at = landing(cx, target);
                }
                let points = mark_points(at, radius, left + self.settings.flight, mark_total);
                danger(cx, &points, left + self.settings.flight);
                solid(cx, self.k, self.tick);
                if !warned && left + self.settings.flight <= LOCK {
                    warned = true;
                    warn_sound(cx, "entity.vex.charge", shape::up(at, 0.8), 1.6, 1.5);
                }
                if left <= 1 {
                    self.launch(cx, at, mark_total);
                    if self.remaining > 0 {
                        Phase::Gap {
                            left: self.settings.gap,
                        }
                    } else {
                        Phase::Settle { left: 4 }
                    }
                } else {
                    Phase::Cast {
                        left: left - 1,
                        at,
                        mark_total,
                        warned,
                    }
                }
            }
            Phase::Gap { left } => {
                if left <= 1 {
                    if self.remaining > 0 {
                        self.next_cast(cx, rng)
                    } else {
                        Phase::Settle { left: 4 }
                    }
                } else {
                    Phase::Gap { left: left - 1 }
                }
            }
            Phase::Settle { left } => {
                if left <= 1 && self.flights.is_empty() {
                    Phase::Done
                } else {
                    Phase::Settle { left: left.max(1) }
                }
            }
            Phase::Done => Phase::Done,
        };
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
        if matches!(self.phase, Phase::Done) && self.flights.is_empty() {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        set_solid(&self.tangible, false);
        for flight in self.flights.drain(..) {
            if let Some(prop) = flight.prop {
                prop.remove(host);
            }
        }
    }
}
