//! Bone Shards: the Parched draws and looses a fan of three bone-tipped arrows at once — three
//! narrow lanes fanned 17° apart from its position toward its prey (the bearing follows them until
//! it locks crimson). Each strip (17 blocks, 0.95 blocks each side) is the exact hitbox: physical
//! damage to anyone on a lane (a raised shield facing the Parched blocks it), once per target.
//! Below half health it charges faster.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::{danger, ground_at, landing, score, warn_sound, CRIMSON, LOCK, NAME};

pub const CONFIG: &str = "\
[bone_shards]
# Three fan-shaped lanes from the Parched toward its prey, loosed at once: physical damage on the
# strips (a raised shield facing the Parched blocks it), each target hit once.
range = 44.0
length = 17.0
half_width = 0.95
spread_degrees = 17.0
damage = 12.0
windup_seconds = 0.95
";

const OPEN: Score = &[
    hit(0, "entity.skeleton.shoot", 0.6, 4.0),
    hit(0, "entity.parched.ambient", 0.7, 3.0),
    roll(4, "entity.arrow.shoot", 0.6, 2.5, 2, 4, 0.08),
];
const FIRE: Score = &[
    hit(0, "entity.skeleton.shoot", 0.5, 4.5),
    hit(0, "entity.arrow.shoot", 0.5, 4.0),
    hit(0, "entity.parched.hurt", 0.8, 3.0),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    length: f64,
    half: f64,
    spread: f64,
    damage: f32,
    windup: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let windup = (v.ranged("bone_shards.windup_seconds", 0.95, 0.2, 10.0) * 20.0).round() as i32;
        Self {
            range: v.ranged("bone_shards.range", 44.0, 8.0, 64.0),
            length: v.ranged("bone_shards.length", 17.0, 4.0, 32.0),
            half: v.ranged("bone_shards.half_width", 0.95, 0.2, 3.0),
            spread: v.ranged("bone_shards.spread_degrees", 17.0, 2.0, 45.0).to_radians(),
            damage: v.ranged("bone_shards.damage", 12.0, 0.0, 1000.0) as f32,
            windup: if enraged {
                (windup as f64 * 0.84).round() as i32
            } else {
                windup
            },
        }
    }
}

enum Phase {
    Aim { left: i32, total: i32, base: [f64; 2], warned: bool },
    Settle { left: i32 },
    Done,
}

pub struct BoneShards {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    start: P,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl BoneShards {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let target = landing(cx, cx.aim_at(focus, settings.range * 1.5)?);
        let start = ground_at(cx, cx.position()?);
        let base = shape::flat_dir(start, target);
        let total = tell::windup(rng, (settings.windup - 6).max(LOCK + 4), 8, 0.25).max(LOCK + 4);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        Some(Self {
            settings,
            focus,
            k,
            start,
            phase: Phase::Aim {
                left: total,
                total,
                base,
                warned: false,
            },
            sound,
        })
    }

    fn lanes(&self, base: [f64; 2]) -> [[f64; 2]; 3] {
        [
            shape::turn(base, -self.settings.spread),
            base,
            shape::turn(base, self.settings.spread),
        ]
    }

    fn strips(&self, base: [f64; 2], left: i32, total: i32) -> Vec<P> {
        let len = self.settings.length * self.k;
        let half = self.settings.half * self.k;
        let ground = shape::up(self.start, 0.12);
        let mut points = Vec::new();
        for dir in self.lanes(base) {
            points.extend(shape::strip(ground, dir, len, half, 13, 3));
        }
        let grow = (1.0 - (left - 1).max(0) as f64 / total.max(1) as f64).clamp(0.05, 1.0);
        points.extend(shape::line(ground, shape::up(shape::ahead(self.start, base, len * grow), 0.12), 9));
        points
    }
}

impl Attack for BoneShards {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Aim {
                left,
                total,
                mut base,
                mut warned,
            } => {
                if left > LOCK
                    && let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5)
                {
                    base = shape::flat_dir(self.start, landing(cx, target));
                }
                let points = self.strips(base, left, total);
                danger(cx, &points, left);
                if !warned && left <= LOCK {
                    warned = true;
                    warn_sound(cx, "entity.skeleton.shoot", shape::up(self.start, 1.2), 1.9, 1.3);
                }
                if left <= 1 {
                    let len = self.settings.length * self.k;
                    let half = self.settings.half * self.k;
                    let lanes = self.lanes(base);
                    for entity in cx.fighter_entities(64.0) {
                        let Some(at) = entity.position(&*cx.host) else { continue };
                        let d = shape::flat_distance(at, self.start);
                        if d > len || at[1] < self.start[1] - 2.0 || at[1] > self.start[1] + 3.5 * self.k {
                            continue;
                        }
                        if lanes.iter().any(|dir| strike::on_lane(self.start, *dir, len, half, at)) {
                            let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.5, 0.4);
                            let _ = strike::land(cx, entity, self.start, blow, None);
                        }
                    }
                    let origin = shape::up(self.start, 1.1 * self.k);
                    for dir in lanes {
                        let ray = shape::line(origin, shape::up(shape::ahead(self.start, dir, len), 0.6), 9);
                        look::draw(cx.host, cx.level, &Look::dust(CRIMSON, 1.8), &ray, Tier::Show);
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::Crit).spread(0.15, 0.15, 0.15).count(2),
                            origin,
                            Tier::Show,
                        );
                    }
                    impact::flash(cx.host, cx.level, origin, CRIMSON, Tier::Show);
                    score(&mut self.sound, origin, FIRE);
                    Phase::Settle { left: 7 }
                } else {
                    Phase::Aim {
                        left: left - 1,
                        total,
                        base,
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
