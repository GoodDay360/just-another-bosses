//! Wail Echo — the Wailing Ghast's signature: **Grief Echo**.
//!
//! It screams and spits tears at where its prey stands; each tear is a marked circle that follows
//! while tear-blue and locks white for the last ticks. The moment a tear is loosed, a **ghost
//! mark** blooms at the spot where that prey stood one second earlier, and a beat after the tear
//! lands, the ghost echoes the grief there (dimmer blue ring with a cross inside it, then white).
//! Stand still and both find you; keep moving and both fall behind. Below half health it spits one
//! more tear and the echoes come quicker.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::Prop;
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Shockwave};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::{
    danger, echo_points, ghost_draw, hit_disc, landing, mark_points, score, tear_prop, warn_sound,
    LOCK, NAME, TEAR,
};

pub const CONFIG: &str = "\
[wail_echo]
# The signature: tears spat at the prey, and each one echoes a beat later where the prey stood
# echo_lag_seconds before the shot was loosed. Keep moving to leave both behind.
range = 44.0
shots = 3
shots_enraged = 4
# The shot's circle and soul damage, and the smaller ghost echo's.
radius = 4.0
damage = 10.5
echo_radius = 3.1
echo_damage = 8.0
# How long before a shot a ghost remembers (seconds), and how long after the shot its echo waits.
echo_lag_seconds = 1.0
echo_delay_seconds = 0.5
flight_seconds = 0.65
";

const OPEN: Score = &[
    hit(0, "entity.ghast.scream", 0.55, 4.5),
    hit(0, "entity.ghast.ambient", 0.5, 3.0),
    roll(8, "entity.ghast.ambient", 0.55, 3.0, 3, 8, 0.05),
];
const LAUNCH: Score = &[
    hit(0, "entity.ghast.shoot", 0.55, 4.0),
    hit(0, "entity.ender_eye.launch", 0.75, 2.5),
];
const BURST: Score = &[
    hit(0, "entity.generic.explode", 0.6, 3.5),
    hit(0, "entity.ghast.shoot", 0.6, 3.0),
    hit(2, "entity.ghast.ambient", 0.7, 2.5),
];
const ECHO: Score = &[
    hit(0, "entity.ghast.ambient", 0.6, 4.0),
    hit(0, "block.respawn_anchor.deplete", 0.6, 3.0),
    hit(2, "block.glass.break", 0.75, 2.2),
];

const GHOST_BLAST: Blast = Blast {
    radius: 2.4,
    centre: "minecraft:explosion",
    scatter: &[
        ("minecraft:soul", 2),
        ("minecraft:large_smoke", 2),
    ],
    sound: "minecraft:entity.ghast.ambient",
};

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    shots: i32,
    radius: f64,
    damage: f32,
    echo_radius: f64,
    echo_damage: f32,
    echo_lag: i32,
    echo_delay: i32,
    flight: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let ticks = |key: &str, default: f64| -> i32 {
            (v.ranged(key, default, 0.05, 20.0) * 20.0).round() as i32
        };
        let key = if enraged { "wail_echo.shots_enraged" } else { "wail_echo.shots" };
        Self {
            range: v.ranged("wail_echo.range", 44.0, 8.0, 64.0),
            shots: v.ranged(key, if enraged { 4.0 } else { 3.0 }, 1.0, 8.0) as i32,
            radius: v.ranged("wail_echo.radius", 4.0, 1.0, 8.0),
            damage: v.ranged("wail_echo.damage", 10.5, 0.0, 1000.0) as f32,
            echo_radius: v.ranged("wail_echo.echo_radius", 3.1, 0.8, 8.0),
            echo_damage: v.ranged("wail_echo.echo_damage", 8.0, 0.0, 1000.0) as f32,
            echo_lag: ticks("wail_echo.echo_lag_seconds", 1.0).max(2),
            echo_delay: ticks("wail_echo.echo_delay_seconds", 0.5).max(4),
            flight: ticks("wail_echo.flight_seconds", 0.65).max(LOCK + 4),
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

struct Echo {
    at: P,
    left: i32,
    total: i32,
    warned: bool,
}

pub struct WailEcho {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    remaining: i32,
    gap: i32,
    aim: Option<Aim>,
    flights: Vec<Flight>,
    echoes: Vec<Echo>,
    /// Where the prey has stood lately, newest last.
    history: Vec<P>,
    sound: Vec<(P, Playing)>,
}

impl WailEcho {
    pub fn start(
        cx: &mut Ctx<'_>,
        _rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let target = cx.aim_at(focus, settings.range * 1.5)?;
        let at = landing(cx, target);
        let mut history = vec![at; 48];
        history.truncate(48);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        Some(Self {
            remaining: settings.shots,
            settings,
            focus,
            k,
            gap: 0,
            aim: None,
            flights: Vec::new(),
            echoes: Vec::new(),
            history,
            sound,
        })
    }

    fn begin_aim(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5) else {
            return;
        };
        let at = landing(cx, target);
        let least = if self.settings.shots > 3 { 9 } else { 11 };
        let left = tell::windup(rng, least, 8, 0.25).max(6);
        let total = left + self.settings.flight;
        self.aim = Some(Aim {
            at,
            left,
            total,
            warned: false,
        });
        self.remaining -= 1;
    }

    fn launch(&mut self, cx: &mut Ctx<'_>, aim: &Aim) {
        let Some(mouth) = cx.eyes() else { return };
        let prop = tear_prop(cx, mouth, (2.1 * self.k) as f32, TEAR as i32);
        let _ = &prop;
        score(&mut self.sound, mouth, LAUNCH);
        // The ghost: where the prey stood `echo_lag` ticks before this shot was loosed.
        let len = self.history.len();
        let pick = len.saturating_sub(1).saturating_sub(self.settings.echo_lag as usize);
        let echo_at = self.history.get(pick).copied().unwrap_or(aim.at);
        let fuse = self.settings.flight + self.settings.echo_delay;
        self.echoes.push(Echo {
            at: echo_at,
            left: fuse,
            total: fuse,
            warned: false,
        });
        self.flights.push(Flight {
            prop,
            from: mouth,
            at: aim.at,
            left: self.settings.flight,
            total: self.settings.flight,
            mark_total: aim.total.max(self.settings.flight),
        });
        self.gap = 4;
    }

    fn burst(&mut self, cx: &mut Ctx<'_>, at: P, radius: f64, damage: f32, edge: f32) {
        let blow = Blow::new(damage, Kind::Soul).push(0.5, 0.4);
        let _ = hit_disc(cx, at, radius, 3.5 * self.k, blow, edge);
        impact::blast(
            cx.host,
            cx.level,
            Some(cx.entity),
            shape::up(at, 0.5),
            &Blast {
                radius: (radius * 0.8) as f32,
                ..super::TEAR_BLAST
            },
            Tier::Show,
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(shape::up(at, 0.08), radius + 1.6, 9, Look::dust(TEAR, 1.8))
                .trail(Look::of(Pt::Soul)),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(
                shape::up(at, 0.05),
                radius * 1.4,
                0.5 * self.k,
                4,
                6,
                Look::of(Pt::Soul).spread(0.15, 0.35, 0.15),
            ),
        );
        score(&mut self.sound, shape::up(at, 0.6), BURST);
    }

    fn echo_burst(&mut self, cx: &mut Ctx<'_>, at: P) {
        let radius = self.settings.echo_radius * self.k;
        let blow = Blow::new(self.settings.echo_damage, Kind::Soul).push(0.3, 0.35);
        let _ = hit_disc(cx, at, radius, 3.2 * self.k, blow, 0.6);
        look::puff(
            cx.host,
            cx.level,
            &Look::dust(TEAR, 1.6).spread(radius * 0.5, 0.4, radius * 0.5).count(14),
            shape::up(at, 0.4),
            Tier::Show,
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Soul).spread(radius * 0.4, 0.4, radius * 0.4).count(12),
            shape::up(at, 0.5),
            Tier::Show,
        );
        impact::blast(
            cx.host,
            cx.level,
            Some(cx.entity),
            shape::up(at, 0.4),
            &GHOST_BLAST,
            Tier::Show,
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(shape::up(at, 0.08), radius + 1.2, 8, Look::dust(super::GHOST, 1.5)),
        );
        score(&mut self.sound, shape::up(at, 0.5), ECHO);
    }
}

impl Attack for WailEcho {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        // Record where the prey stands (the ghost reads back through this).
        if let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5) {
            let at = landing(cx, target);
            self.history.push(at);
            if self.history.len() > 64 {
                self.history.remove(0);
            }
        }
        // The next tear.
        if self.aim.is_none() && self.remaining > 0 {
            if self.gap > 0 {
                self.gap -= 1;
            } else {
                self.begin_aim(cx, rng);
            }
        }
        let radius = self.settings.radius * self.k;
        let mut fire: Option<Aim> = None;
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
                warn_sound(cx, "entity.ghast.warn", shape::up(aim.at, 0.8), 1.5, 1.4);
            }
            if aim.left <= 1 {
                fire = self.aim.take();
            } else {
                aim.left -= 1;
            }
        }
        if let Some(aim) = fire {
            self.launch(cx, &aim);
        }
        // Tears in the air.
        let mut i = 0;
        while i < self.flights.len() {
            let mut flight = self.flights.remove(i);
            if flight.left > LOCK
                && let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5)
            {
                flight.at = landing(cx, target);
            }
            let progress = 1.0 - (flight.left - 1).max(0) as f64 / flight.total.max(1) as f64;
            let mut at = shape::lerp(flight.from, shape::up(flight.at, 0.4), progress);
            at[1] += (progress * std::f64::consts::PI).sin() * 2.0 * self.k;
            if let Some(prop) = &flight.prop {
                prop.glide(cx.host, at, None);
            }
            if flight.left % 2 == 0 {
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Soul).spread(0.15, 0.15, 0.15).count(1),
                    at,
                    Tier::Ambient,
                );
            }
            let points = mark_points(flight.at, radius, flight.left, flight.mark_total);
            danger(cx, &points, flight.left);
            if flight.left <= 1 {
                if let Some(prop) = flight.prop.take() {
                    prop.remove(cx.host);
                }
                self.burst(cx, flight.at, radius, self.settings.damage, 0.5);
            } else {
                flight.left -= 1;
                self.flights.insert(i, flight);
                i += 1;
            }
        }
        // Ghost echoes: where the prey stood a second before each shot.
        let echo_radius = self.settings.echo_radius * self.k;
        let mut j = 0;
        while j < self.echoes.len() {
            let at = self.echoes[j].at;
            let left = self.echoes[j].left;
            let total = self.echoes[j].total;
            let points = echo_points(at, echo_radius, left, total);
            ghost_draw(cx, &points, left);
            if !self.echoes[j].warned && left <= LOCK {
                self.echoes[j].warned = true;
                warn_sound(cx, "entity.ghast.ambient", shape::up(at, 0.8), 1.4, 0.85);
            }
            if left <= 1 {
                self.echoes.remove(j);
                self.echo_burst(cx, at);
            } else {
                self.echoes[j].left = left - 1;
                j += 1;
            }
        }
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
        let waiting = self.remaining > 0 || self.aim.is_some() || self.gap > 0;
        if !waiting && self.flights.is_empty() && self.echoes.is_empty() {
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
