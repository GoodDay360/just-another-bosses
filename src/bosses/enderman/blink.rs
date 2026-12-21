//! Blink Strike: the Seer blinks to a marked spot just beyond its prey and slashes a cross of two
//! broad cuts through it. The spot trails the prey while violet (behind them, relative to the
//! Seer), then locks pale for the last ticks; the crossing strips and the landing circle are the
//! exact hitbox. Physical: a shield facing the landing spot blocks it. Below half health it blinks
//! and cuts twice, a short beat apart.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::{danger, landing, mark_points, score, warn_sound, FLARE, LOCK, NAME, VIOLET};

pub const CONFIG: &str = "\
[blink_strike]
# The Seer blinks to a circle just beyond its prey and slashes an X through it: the circle and
# both strips are the hitbox. Physical (a shield facing the landing circle blocks it). Below half
# health it strikes twice.
range = 40.0
radius = 2.2
arm = 4.6
half_width = 0.9
damage = 11.0
edge_share = 0.6
windup_seconds = 1.1
";

/// How far beyond the prey the Seer lands.
const BEHIND: f64 = 2.2;

const OPEN: Score = &[
    hit(0, "entity.enderman.teleport", 0.75, 3.5),
    hit(0, "entity.enderman.scream", 0.65, 3.0),
    hit(2, "entity.player.attack.sweep", 1.3, 2.0),
];
const STRIKE: Score = &[
    hit(0, "entity.enderman.teleport", 0.55, 4.0),
    hit(0, "entity.player.attack.sweep", 0.85, 3.5),
    hit(1, "entity.enderman.scream", 1.15, 2.5),
];

const SLASH_BLAST: Blast = Blast {
    radius: 2.2,
    centre: "minecraft:sweep_attack",
    scatter: &[("minecraft:crit", 3), ("minecraft:enchanted_hit", 2)],
    sound: "minecraft:entity.player.attack.sweep",
};

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    radius: f64,
    arm: f64,
    half: f64,
    damage: f32,
    edge: f32,
    windup: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let windup = (v.ranged("blink_strike.windup_seconds", 1.1, 0.2, 5.0) * 20.0).round() as i32;
        Self {
            range: v.ranged("blink_strike.range", 40.0, 8.0, 64.0),
            radius: v.ranged("blink_strike.radius", 2.2, 0.8, 8.0),
            arm: v.ranged("blink_strike.arm", 4.6, 1.5, 12.0),
            half: v.ranged("blink_strike.half_width", 0.9, 0.3, 4.0),
            damage: v.ranged("blink_strike.damage", 11.0, 0.0, 1000.0) as f32,
            edge: v.ranged("blink_strike.edge_share", 0.6, 0.0, 1.0) as f32,
            windup: if enraged {
                (windup as f64 * 0.82).round() as i32
            } else {
                windup
            },
        }
    }
}

#[derive(Clone, Copy)]
enum Phase {
    Aim { left: i32, total: i32, at: P, dir: [f64; 2], warned: bool },
    Beat { left: i32 },
    Settle { left: i32 },
    Done,
}

pub struct BlinkStrike {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    strikes_left: i32,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl BlinkStrike {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        cx.aim_at(focus, settings.range * 1.5)?;
        let mut me = Self {
            settings,
            focus,
            k,
            strikes_left: if enraged { 2 } else { 1 },
            phase: Phase::Done,
            sound: Vec::new(),
        };
        let first = tell::windup(rng, (settings.windup - 6).max(LOCK + 4), 8, 0.3);
        me.begin(cx, first, true);
        Some(me)
    }

    fn begin(&mut self, cx: &mut Ctx<'_>, total: i32, announce: bool) {
        let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5) else {
            self.phase = Phase::Done;
            return;
        };
        let ground = landing(cx, target);
        let Some(me) = cx.position() else {
            self.phase = Phase::Done;
            return;
        };
        let toward = shape::flat_dir(me, ground);
        let behind = shape::ahead(ground, toward, BEHIND * self.k);
        let at = cx
            .ground_below(shape::up(behind, 1.5), 2.5, 7.0)
            .unwrap_or(behind);
        let dir = shape::flat_dir(at, ground);
        if announce && let Some(eyes) = cx.eyes() {
            score(&mut self.sound, eyes, OPEN);
        }
        self.phase = Phase::Aim {
            left: total,
            total,
            at,
            dir,
            warned: false,
        };
    }

    /// The two diagonal strips of the cross, and the circle: the exact hitbox drawn on the floor.
    fn telegraph(&self, at: P, dir: [f64; 2], left: i32, total: i32) -> Vec<P> {
        let arm = self.settings.arm * self.k;
        let half = self.settings.half * self.k;
        let circle = mark_points(at, self.settings.radius * self.k, left, total);
        let mut points = circle;
        for sign in [1.0, -1.0] {
            let d = shape::turn(dir, sign * std::f64::consts::FRAC_PI_4);
            let from = shape::up(shape::ahead(at, d, -arm), 0.12);
            points.extend(shape::strip(from, d, arm * 2.0, half, 8, 3));
        }
        points
    }

    fn cut(&mut self, cx: &mut Ctx<'_>, at: P, dir: [f64; 2]) {
        let radius = self.settings.radius * self.k;
        let arm = self.settings.arm * self.k;
        let half = self.settings.half * self.k;
        let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.6, 0.45);
        let mut struck = Vec::new();
        for (entity, pos) in strike::within(cx, at, arm + half, 3.2 * self.k) {
            let in_circle = shape::flat_distance(pos, at) <= radius;
            let mut in_cross = false;
            for sign in [1.0, -1.0] {
                let d = shape::turn(dir, sign * std::f64::consts::FRAC_PI_4);
                let from = shape::ahead(at, d, -arm);
                if strike::on_lane(from, d, arm * 2.0, half, pos) {
                    in_cross = true;
                    break;
                }
            }
            if !(in_circle || in_cross) {
                continue;
            }
            let fall = if in_circle {
                let d = shape::flat_distance(pos, at);
                1.0 - (1.0 - self.settings.edge) * (d / radius.max(0.01)) as f32
            } else {
                self.settings.edge
            };
            let b = Blow {
                damage: blow.damage * fall,
                ..blow
            };
            if strike::land(cx, entity, at, b, None) {
                struck.push(entity);
            }
        }
        let _ = struck;
        // Two quick flashes along the cross.
        for sign in [1.0, -1.0] {
            let d = shape::turn(dir, sign * std::f64::consts::FRAC_PI_4);
            let from = shape::ahead(at, d, -arm);
            let line = shape::line(from, shape::ahead(at, d, arm), 7);
            look::draw(
                cx.host,
                cx.level,
                &Look::dust(FLARE, 1.8),
                &line,
                Tier::Show,
            );
            let sparks: Vec<P> = line.iter().map(|p| shape::up(*p, 0.6)).collect();
            look::draw(
                cx.host,
                cx.level,
                &Look::of(Pt::Crit).spread(0.15, 0.2, 0.15).count(2),
                &sparks,
                Tier::Show,
            );
        }
        impact::flash(cx.host, cx.level, shape::up(at, 0.9), FLARE, Tier::Show);
        impact::blast(
            cx.host,
            cx.level,
            Some(cx.entity),
            shape::up(at, 0.5),
            &SLASH_BLAST,
            Tier::Show,
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::dust(VIOLET, 1.6).spread(radius * 0.5, 0.4, radius * 0.5).count(14),
            shape::up(at, 0.4),
            Tier::Show,
        );
        score(&mut self.sound, shape::up(at, 0.8), STRIKE);
    }
}

impl Attack for BlinkStrike {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Aim {
                left,
                total,
                mut at,
                mut dir,
                mut warned,
            } => {
                // The circle sits beyond the prey, following them until it locks.
                if left > LOCK
                    && let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5)
                {
                    let ground = landing(cx, target);
                    if let Some(me) = cx.position() {
                        let toward = shape::flat_dir(me, ground);
                        let behind = shape::ahead(ground, toward, BEHIND * self.k);
                        at = cx
                            .ground_below(shape::up(behind, 1.5), 2.5, 7.0)
                            .unwrap_or(behind);
                        dir = shape::flat_dir(at, ground);
                    }
                }
                let points = self.telegraph(at, dir, left, total);
                danger(cx, &points, left);
                if !warned && left <= LOCK {
                    warned = true;
                    warn_sound(cx, "entity.enderman.stare", shape::up(at, 0.8), 1.6, 1.5);
                }
                if left <= 1 {
                    // It blinks in and cuts.
                    cx.entity.teleport_to(cx.host, shape::up(at, 0.05), None);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::ReversePortal).spread(0.5, 0.6, 0.5).count(14),
                        shape::up(at, 1.0),
                        Tier::Show,
                    );
                    self.cut(cx, at, dir);
                    self.strikes_left -= 1;
                    if self.strikes_left > 0 {
                        Phase::Beat { left: 10 }
                    } else {
                        Phase::Settle { left: 16 }
                    }
                } else {
                    Phase::Aim {
                        left: left - 1,
                        total,
                        at,
                        dir,
                        warned,
                    }
                }
            }
            Phase::Beat { left } => {
                if left % 3 == 0
                    && let Some(eyes) = cx.eyes()
                {
                    let ring = shape::ring(shape::up(eyes, 0.25 * self.k), 0.6 * self.k, 8, left as f64 * 0.3);
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::dust(VIOLET, 1.4),
                        &ring,
                        Tier::Ambient,
                    );
                }
                if left <= 1 {
                    let second = tell::windup(rng, 13, 8, 0.25);
                    self.begin(cx, second, false);
                    self.phase
                } else {
                    Phase::Beat { left: left - 1 }
                }
            }
            Phase::Settle { left } => {
                if left == 16
                    && let Some(eyes) = cx.eyes()
                {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::ReversePortal).spread(0.4, 0.6, 0.4).count(10),
                        eyes,
                        Tier::Show,
                    );
                }
                if left % 4 == 0 {
                    let feet = cx.position().unwrap_or([0.0; 3]);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::dust(VIOLET, 1.2).spread(0.4, 0.3, 0.4).count(1),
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

