//! Beam Cross: the Ancient Guardian's eye swells and a **plus-shaped pair of beams** charges
//! outward from it — one arm along the bearing to its prey (which follows them until it locks
//! curse-violet), the other straight across it. The two crossing strips are the exact hitbox. When
//! they lock, both beams fire at once: soul damage on either strip (full at the crossing, 60% at
//! the arm ends; armour does not help, a shield does not stop light). Stand in a corner between
//! the four arms to be safe.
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
use crate::common::strike::{self, Blow};

use super::{danger, ground_at, landing, score, warn_sound, GLINT, LOCK, NAME};

pub const CONFIG: &str = "\
[beam_cross]
# Two perpendicular beams crossing at the Elder (length each side, half-width): the strips are
# the exact hitbox. Soul damage, full at the crossing to edge_share at the arm ends.
range = 40.0
length = 17.0
half_width = 1.4
damage = 12.0
edge_share = 0.6
charge_seconds = 1.1
";

const OPEN: Score = &[
    hit(0, "entity.elder_guardian.ambient", 0.7, 4.5),
    hit(0, "block.conduit.activate", 0.9, 3.0),
    roll(6, "entity.guardian.ambient", 0.8, 3.0, 2, 6, 0.06),
];
const FIRE: Score = &[
    hit(0, "entity.elder_guardian.ambient_land", 0.6, 5.0),
    hit(0, "block.conduit.attack.target", 0.8, 4.0),
    hit(1, "entity.generic.explode", 0.85, 3.0),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    length: f64,
    half: f64,
    damage: f32,
    edge: f32,
    charge: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let charge = (v.ranged("beam_cross.charge_seconds", 1.1, 0.2, 10.0) * 20.0).round() as i32;
        Self {
            range: v.ranged("beam_cross.range", 40.0, 8.0, 64.0),
            length: v.ranged("beam_cross.length", 17.0, 4.0, 32.0),
            half: v.ranged("beam_cross.half_width", 1.4, 0.3, 5.0),
            damage: v.ranged("beam_cross.damage", 12.0, 0.0, 1000.0) as f32,
            edge: v.ranged("beam_cross.edge_share", 0.6, 0.0, 1.0) as f32,
            charge: if enraged {
                (charge as f64 * 0.84).round() as i32
            } else {
                charge
            },
        }
    }
}

enum Phase {
    Charge { left: i32, total: i32, dir: [f64; 2], warned: bool },
    Settle { left: i32 },
    Done,
}

pub struct BeamCross {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    center: P,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl BeamCross {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let target = landing(cx, cx.aim_at(focus, settings.range * 1.5)?);
        let from = cx.position()?;
        let center = ground_at(cx, from);
        let dir = shape::flat_dir(center, target);
        let total = tell::windup(rng, (settings.charge - 6).max(LOCK + 4), 8, 0.25).max(LOCK + 4);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        Some(Self {
            settings,
            focus,
            k,
            center,
            phase: Phase::Charge {
                left: total,
                total,
                dir,
                warned: false,
            },
            sound,
        })
    }

    fn perp(&self, dir: [f64; 2]) -> [f64; 2] {
        shape::turn(dir, std::f64::consts::FRAC_PI_2)
    }

    fn strips(&self, dir: [f64; 2], left: i32, total: i32) -> Vec<P> {
        let len = self.settings.length * self.k;
        let half = self.settings.half * self.k;
        let ground = shape::up(self.center, 0.12);
        let mut points = Vec::new();
        for d in [dir, self.perp(dir)] {
            let from = shape::up(shape::ahead(self.center, d, -len), 0.12);
            let _ = ground;
            points.extend(shape::strip(from, d, len * 2.0, half, 14, 3));
        }
        // A filling ring at the crossing.
        let grow = (1.0 - (left - 1).max(0) as f64 / total.max(1) as f64).clamp(0.05, 1.0);
        points.extend(shape::ring(shape::up(self.center, 0.12), 2.4 * self.k * grow, 12, left as f64 * 0.1));
        points
    }

    fn fire(&mut self, cx: &mut Ctx<'_>, dir: [f64; 2]) {
        let len = self.settings.length * self.k;
        let half = self.settings.half * self.k;
        let perp = self.perp(dir);
        let line_a = shape::ahead(self.center, dir, -len);
        let line_b = shape::ahead(self.center, perp, -len);
        for (entity, at) in strike::within(cx, self.center, len + half, 4.0 * self.k) {
            let on_a = strike::on_lane(line_a, dir, len * 2.5, half, at);
            let on_b = strike::on_lane(line_b, perp, len * 2.5, half, at);
            if !(on_a || on_b) {
                continue;
            }
            let d = shape::flat_distance(at, self.center);
            let fall = 1.0 - (1.0 - self.settings.edge) * (d / len).min(1.0) as f32;
            let blow = Blow::new(self.settings.damage * fall, Kind::Soul).push(0.5, 0.4);
            let _ = strike::land(cx, entity, self.center, blow, None);
        }
        // The four bright arms of the cross.
        let mut beams = Vec::new();
        for d in [dir, shape::turn(dir, std::f64::consts::PI), perp, shape::turn(perp, std::f64::consts::PI)] {
            beams.extend(shape::line(
                shape::up(self.center, 0.9 * self.k),
                shape::up(shape::ahead(self.center, d, len), 0.9 * self.k),
                11,
            ));
        }
        look::draw(cx.host, cx.level, &Look::dust(GLINT, 1.8), &beams, Tier::Show);
        impact::flash(cx.host, cx.level, shape::up(self.center, 0.9), GLINT, Tier::Show);
        impact::blast(
            cx.host,
            cx.level,
            Some(cx.entity),
            shape::up(self.center, 0.6),
            &super::DEEP_BLAST,
            Tier::Show,
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(shape::up(self.center, 0.08), 6.0 * self.k, 10, Look::dust(super::CURSE, 1.7))
                .trail(Look::of(Pt::Bubble)),
        );
        score(&mut self.sound, shape::up(self.center, 1.0), FIRE);
    }
}

impl Attack for BeamCross {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Charge {
                left,
                total,
                mut dir,
                mut warned,
            } => {
                if left > LOCK
                    && let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5)
                {
                    dir = shape::flat_dir(self.center, landing(cx, target));
                }
                let points = self.strips(dir, left, total);
                danger(cx, &points, left);
                if !warned && left <= LOCK {
                    warned = true;
                    warn_sound(cx, "entity.elder_guardian.curse", shape::up(self.center, 1.2), 1.9, 1.3);
                }
                if left <= 1 {
                    self.fire(cx, dir);
                    Phase::Settle { left: 10 }
                } else {
                    Phase::Charge {
                        left: left - 1,
                        total,
                        dir,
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
