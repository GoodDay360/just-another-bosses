//! Bottle Toss: the Matriarch lobs a string of flasks in high arcs at the ground her prey stands
//! on. Each mark tracks while it is violet and turns acid green just before the flask comes down;
//! where it lands, the brew pools and keeps burning (slowing) anyone inside for a few seconds.
//!
//! **The arena matters:** the flask is a physical thing on a parabola. A roof, ceiling or overhang
//! in its way catches it — it shatters up there and the mark below is never struck. Fighting her
//! under cover turns this move harmless.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::Prop;
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::{danger, flask_prop, hex, landing, mark_points, LOCK, NAME, VIOLET};

pub const CONFIG: &str = "\
[bottle_toss]
# Flasks lobbed in arcs onto marked rings (below half health she throws one more).
flasks = 3
flasks_enraged = 4
range = 28.0
# The flask's ring radius and the soul damage at impact.
radius = 2.8
damage = 8.0
# The pool left where it lands: seconds it lingers, its radius, its pulse cadence and damage.
pool_seconds = 2.4
pool_radius = 2.8
pulse_seconds = 0.6
pool_damage = 3.0
# Seconds the flask is in the air.
flight_seconds = 0.7
";

const OPEN: Score = &[
    hit(0, "entity.witch.throw", 0.65, 3.5),
    hit(0, "entity.witch.ambient", 0.8, 2.5),
    roll(4, "item.bottle.fill", 0.7, 2.0, 2, 4, 0.15),
];
const THROW: Score = &[
    hit(0, "entity.splash_potion.throw", 0.7, 3.0),
    hit(0, "entity.witch.ambient", 1.1, 2.0),
];
const BREAK: Score = &[
    hit(0, "entity.splash_potion.break", 0.55, 3.5),
    hit(0, "block.glass.break", 0.85, 2.5),
    hit(2, "entity.witch.ambient", 1.15, 2.0),
];
const PULSE: Score = &[
    hit(0, "block.brewing_stand.brew", 1.35, 2.2),
    hit(1, "entity.witch.ambient", 1.5, 1.4),
];

const SPLASH: Blast = Blast {
    radius: 2.2,
    centre: "minecraft:splash",
    scatter: &[
        ("minecraft:splash", 3),
        ("minecraft:witch", 2),
        ("minecraft:large_smoke", 1),
    ],
    sound: "minecraft:entity.splash_potion.break",
};

#[derive(Clone, Copy)]
struct Settings {
    flasks: i32,
    range: f64,
    radius: f64,
    damage: f32,
    pool_ticks: i32,
    pool_radius: f64,
    pulse_every: i32,
    pool_damage: f32,
    flight: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let seconds = |key: &str, default: f64| -> i32 {
            (v.ranged(key, default, 0.1, 30.0) * 20.0).round() as i32
        };
        let key = if enraged { "bottle_toss.flasks_enraged" } else { "bottle_toss.flasks" };
        Self {
            flasks: v.ranged(key, if enraged { 4.0 } else { 3.0 }, 1.0, 8.0) as i32,
            range: v.ranged("bottle_toss.range", 28.0, 6.0, 64.0),
            radius: v.ranged("bottle_toss.radius", 2.8, 0.8, 8.0),
            damage: v.ranged("bottle_toss.damage", 8.0, 0.0, 1000.0) as f32,
            pool_ticks: seconds("bottle_toss.pool_seconds", 2.4),
            pool_radius: v.ranged("bottle_toss.pool_radius", 2.8, 0.8, 8.0),
            pulse_every: seconds("bottle_toss.pulse_seconds", 0.6).max(4),
            pool_damage: v.ranged("bottle_toss.pool_damage", 3.0, 0.0, 1000.0) as f32,
            flight: seconds("bottle_toss.flight_seconds", 0.7).max(LOCK + 4),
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
    prev: P,
    to: P,
    left: i32,
    total: i32,
    mark_total: i32,
    age: i32,
}

struct Pool {
    at: P,
    left: i32,
    pulse_in: i32,
    radius: f64,
}

pub struct BottleToss {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    remaining: i32,
    gap: i32,
    aim: Option<Aim>,
    flights: Vec<Flight>,
    pools: Vec<Pool>,
    sound: Vec<(P, Playing)>,
    opened: bool,
}

impl BottleToss {
    pub fn start(cx: &mut Ctx<'_>, _rng: &mut Rng, focus: u32, enraged: bool, k: f64) -> Option<Self> {
        let settings = Settings::load(enraged);
        cx.aim_at(Some(focus), settings.range * 1.5)?;
        Some(Self {
            remaining: settings.flasks,
            settings,
            focus: Some(focus),
            k,
            gap: 0,
            aim: None,
            flights: Vec::new(),
            pools: Vec::new(),
            sound: Vec::new(),
            opened: false,
        })
    }

    fn begin_aim(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let Some(aim) = cx.aim_at(self.focus, self.settings.range * 1.5) else {
            return;
        };
        let at = landing(cx, aim);
        let least = if self.settings.flasks > 3 { 7 } else { 9 };
        let left = tell::windup(rng, least, 5, 0.25).max(6);
        let total = left + self.settings.flight;
        self.aim = Some(Aim {
            at,
            left,
            total,
            warned: false,
        });
        self.remaining -= 1;
        if !self.opened {
            self.opened = true;
            if let Some(eyes) = cx.eyes() {
                self.sound.push((eyes, Playing::new(OPEN)));
            }
        }
    }

    fn launch(&mut self, cx: &mut Ctx<'_>, aim: &Aim) {
        let Some(eyes) = cx.eyes() else {
            return;
        };
        let dir = shape::flat_dir(eyes, aim.at);
        let hand = shape::ahead(shape::up(eyes, -0.2 * self.k), dir, 0.6 * self.k);
        let scale = (1.05 * self.k) as f32;
        let prop = flask_prop(cx, hand, scale);
        self.sound.push((hand, Playing::new(THROW)));
        self.flights.push(Flight {
            prop,
            from: hand,
            prev: hand,
            to: aim.at,
            left: self.settings.flight,
            total: self.settings.flight,
            mark_total: aim.total.max(self.settings.flight),
            age: 0,
        });
        // The next flask is drawn after a short beat (a faster string when enraged).
        self.gap = if self.settings.flasks > 3 { 3 } else { 5 };
    }

    /// Whether the point is inside a solid block (an AABB test, loose enough for a small flask).
    fn blocked(cx: &Ctx<'_>, at: P) -> bool {
        let h = 0.14;
        cx.level
            .has_collisions(
                cx.host,
                [
                    at[0] - h,
                    at[1] - h,
                    at[2] - h,
                    at[0] + h,
                    at[1] + h,
                    at[2] + h,
                ],
            )
            .unwrap_or(false)
    }

    /// A flask comes down (or breaks on cover): the ground hit and the pool it leaves.
    fn shatter(&mut self, cx: &mut Ctx<'_>, flight: &mut Flight) {
        if let Some(prop) = flight.prop.take() {
            prop.remove(cx.host);
        }
        let at = flight.to;
        let radius = self.settings.radius * self.k;
        let blow = Blow::new(self.settings.damage, Kind::Soul).push(0.4, 0.3);
        let struck = strike::disc(cx, at, radius, 3.0 * self.k, blow, 0.5, None);
        hex(cx, &struck, &[("minecraft:slowness", 40, 0)]);
        impact::blast(
            cx.host,
            cx.level,
            Some(cx.entity),
            shape::up(at, 0.4),
            &SPLASH,
            Tier::Show,
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Witch).spread(radius * 0.5, 0.35, radius * 0.5).speed(0.06).count(24),
            shape::up(at, 0.5),
            Tier::Show,
        );
        self.sound.push((shape::up(at, 0.6), Playing::new(BREAK)));
        self.pools.push(Pool {
            at,
            left: self.settings.pool_ticks,
            pulse_in: self.settings.pulse_every,
            radius: self.settings.pool_radius * self.k,
        });
    }

    fn tick_pools(&mut self, cx: &mut Ctx<'_>) {
        let mut i = 0;
        while i < self.pools.len() {
            let (at, radius, pulse) = {
                let pool = &mut self.pools[i];
                // The pool's outline is its exact hitbox; the brew swirls inside.
                let ground = shape::up(pool.at, 0.12);
                let ring = shape::ring(ground, pool.radius, 26, 0.0);
                look::draw(cx.host, cx.level, &Look::dust(VIOLET, 1.6), &ring, Tier::Danger);
                if pool.left % 4 == 0 {
                    let inner = shape::ring(ground, pool.radius * 0.55, 8, pool.left as f64 * 0.2);
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Witch).spread(0.15, 0.1, 0.15).count(1),
                        &inner,
                        Tier::Ambient,
                    );
                }
                pool.left -= 1;
                pool.pulse_in -= 1;
                let pulse = if pool.pulse_in <= 0 {
                    pool.pulse_in = self.settings.pulse_every;
                    true
                } else {
                    false
                };
                (pool.at, pool.radius, pulse)
            };
            if pulse {
                let blow = Blow::new(self.settings.pool_damage, Kind::Soul).push(0.0, 0.15);
                let struck = strike::disc(cx, at, radius, 2.6 * self.k, blow, 0.8, None);
                hex(cx, &struck, &[("minecraft:slowness", 40, 0)]);
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::tinted(Pt::Effect, VIOLET)
                        .spread(radius * 0.45, 0.25, radius * 0.45)
                        .count(10),
                    shape::up(at, 0.5),
                    Tier::Show,
                );
                self.sound.push((shape::up(at, 0.5), Playing::new(PULSE)));
            }
            if self.pools[i].left <= 0 {
                self.pools.remove(i);
            } else {
                i += 1;
            }
        }
    }
}

impl Attack for BottleToss {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        // Start the next flask once the last one is in the air.
        if self.aim.is_none() && self.remaining > 0 {
            if self.gap > 0 {
                self.gap -= 1;
            } else {
                self.begin_aim(cx, rng);
            }
        }
        // Aiming: the mark tracks, then locks, then the flask is released.
        let mut fire: Option<Aim> = None;
        if let Some(aim) = &mut self.aim {
            let to_impact = aim.left + self.settings.flight;
            if to_impact > LOCK
                && let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5)
            {
                aim.at = landing(cx, target);
            }
            let points = mark_points(aim.at, self.settings.radius * self.k, to_impact, aim.total);
            danger(cx, &points, to_impact);
            if !aim.warned && to_impact <= LOCK {
                aim.warned = true;
                sound::play(
                    cx.host,
                    cx.level,
                    "item.bottle.fill",
                    shape::up(aim.at, 0.8),
                    1.2,
                    1.8,
                    Tier::Danger,
                );
            }
            if aim.left <= 1 {
                fire = Some(self.aim.take().unwrap_or_else(|| unreachable!()));
            } else {
                aim.left -= 1;
            }
        }
        if let Some(aim) = fire {
            self.launch(cx, &aim);
        }
        // Flasks in the air.
        let mut i = 0;
        while i < self.flights.len() {
            let mut flight = self.flights.remove(i);
            flight.age += 1;
            // Until the last `LOCK` ticks it homes on the marked spot; then it is fixed.
            if flight.left > LOCK
                && let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5)
            {
                flight.to = landing(cx, target);
            }
            let progress = 1.0 - (flight.left - 1).max(0) as f64 / flight.total.max(1) as f64;
            let mut at = shape::lerp(flight.from, shape::up(flight.to, 0.25), progress);
            at[1] += (progress * std::f64::consts::PI).sin() * 3.0 * self.k;
            let mut hit_cover = None;
            if flight.age > 2 && flight.left > 0 {
                // The arc is a solid path: a roof on the way breaks the flask there.
                let mid = shape::lerp(flight.prev, at, 0.5);
                if Self::blocked(cx, at) {
                    hit_cover = Some(at);
                } else if Self::blocked(cx, mid) {
                    hit_cover = Some(mid);
                }
            }
            if let Some(cover) = hit_cover {
                // It splashes on whatever it struck; the pool sits on that surface, not below.
                let surface = cx
                    .ground_below(shape::up(cover, 0.4), 1.5, 2.0)
                    .unwrap_or([cover[0], cover[1] - 0.2, cover[2]]);
                flight.to = surface;
                self.shatter(cx, &mut flight);
                // The flask is gone; keep nothing.
            } else {
                if let Some(prop) = &flight.prop {
                    prop.glide(cx.host, at, None);
                }
                flight.prev = at;
                if flight.left % 2 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Witch).spread(0.1, 0.1, 0.1).count(1),
                        at,
                        Tier::Ambient,
                    );
                }
                let points = mark_points(
                    flight.to,
                    self.settings.radius * self.k,
                    flight.left,
                    flight.mark_total,
                );
                danger(cx, &points, flight.left);
                if flight.left <= 1 {
                    self.shatter(cx, &mut flight);
                } else {
                    flight.left -= 1;
                    self.flights.insert(i, flight);
                    i += 1;
                }
            }
        }
        self.tick_pools(cx);
        self.sound.retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
        let waiting = self.remaining > 0 || self.aim.is_some() || !self.flights.is_empty();
        if !waiting && self.pools.is_empty() {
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
