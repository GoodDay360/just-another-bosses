//! Withering Volley: the Parched looses arrows in a quick string, each arcing onto a marked
//! circle that tracks its prey until it locks crimson. Where one lands it bursts for physical
//! damage (50% at the rim; a raised shield facing the Parched blocks it) and leaves a **withering**
//! blight: Wither for 3 s (milk lifts it). 3 arrows above half health, 4 below.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::Prop;
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::{apply_effect, arrow, danger, hit_disc, landing, mark_points, score, warn_sound, CRIMSON, LOCK, NAME};

pub const CONFIG: &str = "\
[withering_volley]
# Arrows arcing onto tracked marks one after another: physical damage (a raised shield facing the
# Parched blocks it) and Wither for wither_seconds (milk lifts it). One more arrow below half.
range = 44.0
radius = 2.8
damage = 10.0
edge_share = 0.5
wither_seconds = 3.5
arrows = 3
arrows_enraged = 4
flight_ticks = 11
interval_ticks = 3
";

const OPEN: Score = &[
    hit(0, "entity.skeleton.shoot", 0.55, 4.5),
    hit(0, "entity.parched.ambient", 0.65, 3.0),
    roll(4, "entity.arrow.shoot", 0.6, 2.5, 2, 4, 0.08),
];
const THROW: Score = &[
    hit(0, "entity.skeleton.shoot", 0.5, 4.5),
    hit(0, "entity.arrow.shoot", 0.55, 3.5),
];
const HIT: Score = &[
    hit(0, "entity.arrow.hit_player", 0.65, 4.0),
    hit(0, "entity.parched.hurt", 0.8, 3.0),
    hit(1, "block.sand.break", 0.8, 2.5),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    radius: f64,
    damage: f32,
    edge: f32,
    wither: i32,
    arrows: i32,
    flight: i32,
    interval: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let ticks = |key: &str, default: f64| -> i32 {
            (v.ranged(key, default, 0.05, 20.0) * 20.0).round() as i32
        };
        let key = if enraged { "withering_volley.arrows_enraged" } else { "withering_volley.arrows" };
        Self {
            range: v.ranged("withering_volley.range", 44.0, 8.0, 64.0),
            radius: v.ranged("withering_volley.radius", 2.8, 0.8, 8.0),
            damage: v.ranged("withering_volley.damage", 10.0, 0.0, 1000.0) as f32,
            edge: v.ranged("withering_volley.edge_share", 0.5, 0.0, 1.0) as f32,
            wither: ticks("withering_volley.wither_seconds", 3.5),
            arrows: v.ranged(key, if enraged { 4.0 } else { 3.0 }, 1.0, 8.0) as i32,
            flight: v.ranged("withering_volley.flight_ticks", 11.0, LOCK as f64 + 2.0, 40.0) as i32,
            interval: v.ranged("withering_volley.interval_ticks", 3.0, 1.0, 20.0) as i32,
        }
    }
}

struct Aim {
    at: P,
    left: i32,
    total: i32,
    warned: bool,
}

struct Flight {
    prop: Option<Prop>,
    from: P,
    at: P,
    left: i32,
    total: i32,
    mark_total: i32,
}

pub struct WitheringVolley {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    remaining: i32,
    gap: i32,
    aim: Option<Aim>,
    flights: Vec<Flight>,
    sound: Vec<(P, Playing)>,
}

impl WitheringVolley {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let target = landing(cx, cx.aim_at(focus, settings.range * 1.5)?);
        let left = tell::windup(rng, 12, 5, 0.2).max(8);
        let mut me = Self {
            settings,
            focus,
            k,
            remaining: settings.arrows,
            gap: 0,
            aim: Some(Aim {
                at: target,
                left,
                total: left + settings.flight,
                warned: false,
            }),
            flights: Vec::new(),
            sound: Vec::new(),
        };
        me.remaining -= 1;
        if let Some(eyes) = cx.eyes() {
            score(&mut me.sound, eyes, OPEN);
        }
        Some(me)
    }

    fn begin_aim(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5) else {
            return;
        };
        let at = landing(cx, target);
        let left = tell::windup(rng, 9, 5, 0.25).max(6);
        self.aim = Some(Aim {
            at,
            left,
            total: left + self.settings.flight,
            warned: false,
        });
        self.remaining -= 1;
    }

    fn launch(&mut self, cx: &mut Ctx<'_>, aim: &Aim) {
        let Some(eyes) = cx.eyes() else { return };
        let prop = arrow(cx, eyes, 1.2 * self.k as f32, 0xFFDD88, 0.0);
        score(&mut self.sound, eyes, THROW);
        self.flights.push(Flight {
            prop,
            from: eyes,
            at: aim.at,
            left: self.settings.flight,
            total: self.settings.flight,
            mark_total: aim.total.max(self.settings.flight),
        });
        self.gap = self.settings.interval;
    }
}

impl Attack for WitheringVolley {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        if self.aim.is_none() && self.remaining > 0 {
            if self.gap > 0 {
                self.gap -= 1;
            } else {
                self.begin_aim(cx, rng);
            }
        }
        let radius = self.settings.radius * self.k;
        let mut fire = false;
        if let Some(aim) = &mut self.aim {
            let to_impact = aim.left + self.settings.flight;
            if to_impact > LOCK
                && let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5)
            {
                aim.at = landing(cx, target);
            }
            let points = mark_points(aim.at, radius, to_impact, aim.total);
            danger(cx, &points, to_impact);
            if !aim.warned && to_impact <= LOCK {
                aim.warned = true;
                warn_sound(cx, "entity.skeleton.shoot", shape::up(aim.at, 0.8), 1.7, 1.4);
            }
            if aim.left <= 1 {
                fire = true;
            } else {
                aim.left -= 1;
            }
        }
        if fire && let Some(aim) = self.aim.take() {
            self.launch(cx, &aim);
        }
        let mut i = 0;
        while i < self.flights.len() {
            let mut flight = self.flights.remove(i);
            if flight.left > LOCK
                && let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5)
            {
                flight.at = landing(cx, target);
            }
            let progress = 1.0 - (flight.left - 1).max(0) as f64 / flight.total.max(1) as f64;
            let mut at = shape::lerp(flight.from, shape::up(flight.at, 0.3), progress);
            at[1] += (progress * std::f64::consts::PI).sin() * 1.8 * self.k;
            if let Some(prop) = &flight.prop {
                prop.glide(cx.host, at, None);
            }
            let points = mark_points(flight.at, radius, flight.left, flight.mark_total);
            danger(cx, &points, flight.left);
            if flight.left <= 1 {
                if let Some(prop) = flight.prop.take() {
                    prop.remove(cx.host);
                }
                let from = cx.position().unwrap_or(flight.at);
                let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.4, 0.3);
                let struck = hit_disc(cx, flight.at, radius, 3.2 * self.k, from, blow, self.settings.edge);
                apply_effect(cx, &struck, "minecraft:wither", self.settings.wither, 0);
                impact::flash(cx.host, cx.level, shape::up(flight.at, 0.6), CRIMSON, Tier::Show);
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::dust(CRIMSON, 1.6).spread(radius * 0.45, 0.35, radius * 0.45).count(10),
                    shape::up(flight.at, 0.4),
                    Tier::Show,
                );
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Smoke).spread(radius * 0.45, 0.35, radius * 0.45).count(10),
                    shape::up(flight.at, 0.4),
                    Tier::Show,
                );
                score(&mut self.sound, shape::up(flight.at, 0.6), HIT);
            } else {
                flight.left -= 1;
                self.flights.insert(i, flight);
                i += 1;
            }
        }
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
        let waiting = self.remaining > 0 || self.aim.is_some() || self.gap > 0;
        if !waiting && self.flights.is_empty() {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for flight in self.flights.drain(..) {
            if let Some(prop) = flight.prop {
                prop.remove(host);
            }
        }
    }
}
