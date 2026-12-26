//! Vanish: the Matriarch dissolves in brew-smoke and steps out beside her prey, and the spot where
//! her prey stood when she vanished is already marked — a flask arcs in from her new hand and
//! lands there a beat later. A delayed return shot, no damage on the vanish itself; it resets the
//! range and the rhythm.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{Look, Pt};
use crate::common::cine::prop::Prop;
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::{danger, flask_prop, hex, landing, look_puff, mark_points, LOCK, NAME};

pub const CONFIG: &str = "\
[vanish]
# She vanishes and steps out this far from her prey, off to one side (snapped to the ground).
range = 30.0
distance = 8.0
# Seconds the smoke is still before she steps out.
seconds = 0.45
# The flask she leaves at the spot her prey stood on: ring radius, soul damage, seconds to impact.
flask_radius = 3.0
flask_damage = 8.0
delay_seconds = 1.0
";

const VANISH: Score = &[
    hit(0, "entity.witch.ambient", 0.75, 3.5),
    hit(0, "entity.enderman.teleport", 0.8, 2.0),
    roll(4, "entity.witch.ambient", 0.9, 2.0, 2, 3, 0.2),
];
const APPEAR: Score = &[
    hit(0, "entity.enderman.teleport", 0.6, 3.5),
    hit(0, "entity.witch.ambient", 1.1, 3.0),
    hit(6, "entity.splash_potion.throw", 0.65, 3.0),
];
const IMPACT: Score = &[
    hit(0, "entity.splash_potion.break", 0.6, 3.5),
    hit(1, "entity.witch.ambient", 1.2, 2.5),
];

const SPLASH: Blast = Blast {
    radius: 2.4,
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
    range: f64,
    distance: f64,
    poof: i32,
    radius: f64,
    damage: f32,
    delay: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        let seconds = |key: &str, default: f64| -> i32 {
            (v.ranged(key, default, 0.1, 10.0) * 20.0).round() as i32
        };
        Self {
            range: v.ranged("vanish.range", 30.0, 6.0, 64.0),
            distance: v.ranged("vanish.distance", 8.0, 2.0, 30.0),
            poof: seconds("vanish.seconds", 0.45).max(2),
            radius: v.ranged("vanish.flask_radius", 3.0, 1.0, 8.0),
            damage: v.ranged("vanish.flask_damage", 8.0, 0.0, 1000.0) as f32,
            delay: seconds("vanish.delay_seconds", 1.0).max(LOCK + 4),
        }
    }
}

#[derive(Clone, Copy)]
enum Phase {
    /// Gone in smoke; `left` ticks until she steps out.
    Poof { left: i32 },
    /// The flask is in the air from her new hand to the marked spot.
    Flight { left: i32, from: P },
    Done,
}

pub struct Vanish {
    settings: Settings,
    k: f64,
    mark: P,
    dest: P,
    marker: P,
    mark_left: i32,
    mark_total: i32,
    warned: bool,
    phase: Phase,
    flask: Option<Prop>,
    sound: Vec<(P, Playing)>,
}

impl Vanish {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: u32, k: f64) -> Option<Self> {
        let settings = Settings::load();
        let from = cx.position()?;
        let target = cx.aim_at(Some(focus), settings.range * 1.5)?;
        let mark = landing(cx, target);
        // Step out to a flank: the line from her prey through her, swung to one side.
        let dir = shape::flat_dir(mark, from);
        let swing = rng.range(0.9, 1.25) * if rng.unit() < 0.5 { 1.0 } else { -1.0 };
        let side = shape::turn(dir, swing);
        let spot = shape::ahead(mark, side, settings.distance * k);
        let dest = cx.ground_below(shape::up(spot, 2.0), 3.0, 10.0).unwrap_or(spot);
        let mark_total = settings.poof + settings.delay;
        let sound = cx
            .eyes()
            .map(|eyes| vec![(eyes, Playing::new(VANISH))])
            .unwrap_or_default();
        Some(Self {
            settings,
            k,
            mark,
            dest,
            marker: mark,
            mark_left: mark_total,
            mark_total,
            warned: false,
            phase: Phase::Poof {
                left: settings.poof,
            },
            flask: None,
            sound,
        })
    }

    fn step_out(&mut self, cx: &mut Ctx<'_>) {
        let dest = self.dest;
        if let Some(eyes) = cx.eyes() {
            self.sound.push((eyes, Playing::new(APPEAR)));
        }
        cx.entity.teleport_to(cx.host, dest, None);
        // Smoke at the old spot and at the new one.
        if let Some(eyes) = cx.eyes() {
            look_puff(
                cx,
                &Look::of(Pt::LargeSmoke).spread(0.7, 0.9, 0.7).speed(0.05).count(30),
                eyes,
                Tier::Show,
            );
            look_puff(
                cx,
                &Look::of(Pt::Witch).spread(0.5, 0.6, 0.5).count(16),
                eyes,
                Tier::Show,
            );
        }
        look_puff(
            cx,
            &Look::of(Pt::LargeSmoke).spread(0.7, 0.9, 0.7).speed(0.05).count(30),
            shape::up(self.marker, 0.3),
            Tier::Show,
        );
        // Launch the flask from the new hand toward the old spot.
        if let Some(eyes) = cx.eyes() {
            let dir = shape::flat_dir(eyes, self.mark);
            let hand = shape::ahead(shape::up(eyes, -0.2 * self.k), dir, 0.6 * self.k);
            self.flask = flask_prop(cx, hand, (1.05 * self.k) as f32);
            self.phase = Phase::Flight {
                left: self.settings.delay,
                from: hand,
            };
        } else {
            self.phase = Phase::Done;
        }
    }
}

impl Attack for Vanish {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Poof { left } => {
                // The mark at the old spot is drawn from the first beat, in the danger palette.
                let points = mark_points(self.mark, self.settings.radius * self.k, self.mark_left, self.mark_total);
                danger(cx, &points, self.mark_left);
                if !self.warned && self.mark_left <= LOCK {
                    self.warned = true;
                    crate::common::cine::sound::play(
                        cx.host,
                        cx.level,
                        "item.bottle.fill",
                        shape::up(self.mark, 0.8),
                        1.2,
                        1.8,
                        Tier::Danger,
                    );
                }
                self.mark_left -= 1;
                if left <= 1 {
                    self.step_out(cx);
                    self.phase
                } else {
                    Phase::Poof { left: left - 1 }
                }
            }
            Phase::Flight { left, from } => {
                if left == LOCK && !self.warned {
                    self.warned = true;
                    crate::common::cine::sound::play(
                        cx.host,
                        cx.level,
                        "item.bottle.fill",
                        shape::up(self.mark, 0.8),
                        1.2,
                        1.8,
                        Tier::Danger,
                    );
                }
                let total = self.settings.delay.max(1);
                let progress = 1.0 - (left - 1).max(0) as f64 / total as f64;
                let mut at = shape::lerp(from, shape::up(self.mark, 0.25), progress);
                at[1] += (progress * std::f64::consts::PI).sin() * 2.4 * self.k;
                if let Some(prop) = &self.flask {
                    prop.glide(cx.host, at, None);
                }
                if left % 2 == 0 {
                    look_puff(
                        cx,
                        &Look::of(Pt::Witch).spread(0.12, 0.12, 0.12).count(1),
                        at,
                        Tier::Show,
                    );
                }
                let points = mark_points(self.mark, self.settings.radius * self.k, left, self.mark_total);
                danger(cx, &points, left);
                if left <= 1 {
                    if let Some(prop) = self.flask.take() {
                        prop.remove(cx.host);
                    }
                    let at = self.mark;
                    let radius = self.settings.radius * self.k;
                    let blow = Blow::new(self.settings.damage, Kind::Soul).push(0.4, 0.3);
                    let struck = strike::disc(cx, at, radius, 3.0 * self.k, blow, 0.4, None);
                    hex(cx, &struck, &[("minecraft:slowness", 50, 0)]);
                    impact::blast(
                        cx.host,
                        cx.level,
                        Some(cx.entity),
                        shape::up(at, 0.4),
                        &SPLASH,
                        Tier::Show,
                    );
                    look_puff(
                        cx,
                        &Look::of(Pt::Witch).spread(radius * 0.5, 0.35, radius * 0.5).speed(0.06).count(22),
                        shape::up(at, 0.5),
                        Tier::Show,
                    );
                    self.sound.push((shape::up(at, 0.6), Playing::new(IMPACT)));
                    Phase::Done
                } else {
                    Phase::Flight { left: left - 1, from }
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
        if let Some(prop) = self.flask.take() {
            prop.remove(host);
        }
    }
}
