//! Golden Rush: the Gilded Warden lowers his shoulder and tears down a marked lane at his
//! target, gold light trailing behind him.
//!
//! The lane and the crash ring at its end are drawn while he winds up (bronze-gold tracking,
//! pale gold-white locked). He breaks breakable blocks in his way (`break_path`), cuts everyone
//! on the lane once (physical, blockable), and crashes in a disc that hurts most at its centre.
//! Then he needs a moment to steady himself: the opening.
use mod_api::ServerHost;

use crate::common::boss::{
    Attack, Ctx, Progress, blocked_by_unbreakable, break_path, distance, lift,
};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Debris, Shockwave};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::hit::{self, LOCK};
use super::{NAME, REACH};

pub const CONFIG: &str = "\
[golden_rush]
# Golden Rush: a lane charge that breaks blocks and crashes at the far end. Physical, blockable.
damage = 12.0
crash_damage = 12.0
crash_edge_share = 0.5
wind_up_ticks = 20
wind_up_jitter = 6
lunge_speed = 1.4
path_half_width = 1.0
crash_radius = 1.5
overshoot = 1.2
";

struct Settings {
    damage: f32,
    crash: f32,
    crash_edge: f32,
    wind: i32,
    jitter: i32,
    speed: f64,
    half: f64,
    crash_radius: f64,
    overshoot: f64,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            damage: v.ranged("golden_rush.damage", 12.0, 0.0, 1000.0) as f32,
            crash: v.ranged("golden_rush.crash_damage", 12.0, 0.0, 1000.0) as f32,
            crash_edge: v.ranged("golden_rush.crash_edge_share", 0.5, 0.0, 1.0) as f32,
            wind: v.ranged("golden_rush.wind_up_ticks", 20.0, 4.0, 200.0) as i32,
            jitter: v.ranged("golden_rush.wind_up_jitter", 6.0, 0.0, 100.0) as i32,
            speed: v.ranged("golden_rush.lunge_speed", 1.4, 0.2, 8.0),
            half: v.ranged("golden_rush.path_half_width", 1.0, 0.2, 8.0),
            crash_radius: v.ranged("golden_rush.crash_radius", 1.5, 0.3, 10.0),
            overshoot: v.ranged("golden_rush.overshoot", 1.2, 0.0, 10.0),
        }
    }
}

const SETTLE: i32 = 14;

const CUE: Score = &[
    hit(0, "entity.piglin_brute.angry", 0.55, 3.5),
    hit(0, "entity.hoglin.angry", 0.6, 3.0),
    roll(3, "block.stone.break", 0.65, 2.0, 2, 5, 0.05),
    hit(12, "item.goat_horn.sound.1", 0.6, 3.5),
];
const LAUNCH: Score = &[
    hit(0, "entity.piglin_brute.angry", 0.65, 3.5),
    hit(0, "item.trident.riptide_3", 0.65, 3.0),
];
const CRASH: Score = &[
    hit(0, "entity.generic.explode", 0.55, 4.0),
    hit(0, "item.mace.smash_ground_heavy", 0.55, 3.5),
    roll(2, "block.stone_bricks.break", 0.6, 2.5, 2, 3, -0.05),
];

const RUSH_BLAST: Blast = Blast {
    radius: 3.0,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:enchanted_hit", 3), ("minecraft:poof", 2), ("minecraft:large_smoke", 1)],
    sound: "minecraft:entity.generic.explode",
};

enum Step {
    Wind {
        left: i32,
        aim: P,
    },
    Lunge {
        t: i32,
        from: P,
        to: P,
    },
    Settle {
        left: i32,
    },
}

pub struct GoldenRush {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    enraged: bool,
    hit_ids: Vec<u32>,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl GoldenRush {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
    ) -> Option<Self> {
        let me = cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let wind = tell::windup(rng, settings.wind, settings.jitter, 0.2).max(LOCK + 2);
        let mut rush = Self {
            settings,
            k,
            focus,
            enraged,
            hit_ids: Vec::new(),
            step: Step::Wind { left: wind, aim },
            sound: Vec::new(),
            tick: 0,
        };
        rush.sound
            .push((shape::up(me, 1.4 * k), Playing::new(CUE)));
        Some(rush)
    }

    fn lunge_end(&self, cx: &Ctx<'_>, from: P) -> P {
        let aim = match self.step {
            Step::Wind { aim, .. } => aim,
            _ => return from,
        };
        let (dx, dz) = (aim[0] - from[0], aim[2] - from[2]);
        let len = (dx * dx + dz * dz).sqrt().max(0.01);
        let reach = (len + self.settings.overshoot * self.k).min(14.0 * self.k);
        let dir = [dx / len, dz / len];
        let [width, height] = cx.entity.dimensions(&*cx.host).unwrap_or([2.0, 4.0]);
        let half = width / 2.0;
        let mut end = from;
        let mut s = 0.5;
        while s <= reach {
            let y = from[1] + (aim[1] - from[1]) * (s / len).min(1.0);
            let at = [from[0] + dir[0] * s, y, from[2] + dir[1] * s];
            let body = [
                at[0] - half,
                at[1] + 0.05,
                at[2] - half,
                at[0] + half,
                at[1] + height,
                at[2] + half,
            ];
            if blocked_by_unbreakable(cx, body) {
                break;
            }
            end = at;
            s += 0.5;
        }
        end
    }

    fn telegraph(&self, cx: &mut Ctx<'_>, from: P, locked: bool) {
        let to = self.lunge_end(cx, from);
        let ground = |p: P| [p[0], p[1], p[2]];
        let dir = shape::flat_dir(from, to);
        let len = shape::flat_distance(from, to);
        let mut pts = hit::lane_points(ground(from), dir, len, self.settings.half * self.k);
        let crash = shape::ring(
            shape::up(to, 0.12),
            self.settings.crash_radius * self.k,
            18,
            self.tick as f64 * 0.15,
        );
        pts.extend(crash);
        hit::danger(cx, &pts, locked);
    }

    fn sweep(&mut self, cx: &mut Ctx<'_>, at: P, from: P, height: f64) {
        let half = self.settings.half * self.k;
        let blow = Blow::new(self.settings.damage, Kind::Physical).push(1.0, 0.3);
        for (entity, _) in hit::around(cx, at, half, height) {
            if self.hit_ids.contains(&entity.id()) {
                continue;
            }
            self.hit_ids.push(entity.id());
            if strike::land(cx, entity, from, blow, None)
                && let Some(p) = entity.position(&*cx.host)
            {
                hit::hit_sparks(cx, p);
            }
        }
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for GoldenRush {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        let Some(me) = cx.position() else {
            return Progress::Done;
        };
        let k = self.k;
        let step = std::mem::replace(&mut self.step, Step::Settle { left: 0 });
        match step {
            Step::Wind { left, mut aim } => {
                let locked = left <= LOCK;
                if !locked
                    && let Some(next) = cx.aim_at(self.focus, REACH * 1.5)
                {
                    aim = next;
                }
                self.step = Step::Wind { left, aim };
                let from = me;
                self.telegraph(cx, from, locked);
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.anvil.place",
                        shape::up(me, 1.2 * k),
                        1.8,
                        0.55,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    let to = self.lunge_end(cx, from);
                    self.sound
                        .push((shape::up(me, 1.4 * k), Playing::new(LAUNCH)));
                    self.hit_ids.clear();
                    self.step = Step::Lunge { t: 0, from, to };
                } else {
                    self.step = Step::Wind { left: left - 1, aim };
                }
            }
            Step::Lunge { t, from, to } => {
                let dist = distance(from, to);
                let boost = if self.enraged { 1.12 } else { 1.0 };
                let speed = (self.settings.speed * k * boost).max(0.5);
                let ticks = ((dist / speed).ceil() as i32).clamp(3, 24);
                let p = ((t + 1) as f64 / ticks as f64).min(1.0);
                let at = [
                    from[0] + (to[0] - from[0]) * p,
                    from[1] + (to[1] - from[1]) * p,
                    from[2] + (to[2] - from[2]) * p,
                ];
                cx.entity
                    .teleport_to(cx.host, at, Some([shape::yaw_of(shape::flat_dir(from, to)), 0.0]));
                break_path(cx, at);
                let height = cx.entity.dimensions(&*cx.host).map_or(4.0, |d| d[1]);
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Glow).spread(0.5, 0.3, 0.5).speed(0.04).count(6),
                    lift(at, 0.6),
                    Tier::Show,
                );
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::EnchantedHit).spread(0.5, 0.2, 0.5).count(4),
                    lift(at, 0.9),
                    Tier::Show,
                );
                self.sweep(cx, at, from, height);
                if t + 1 < ticks {
                    self.step = Step::Lunge { t: t + 1, from, to };
                } else {
                    let radius = self.settings.crash_radius * k;
                    let blow = Blow::new(self.settings.crash, Kind::Physical).push(1.1, 0.45);
                    strike::disc(cx, at, radius, height, blow, self.settings.crash_edge, None);
                    impact::blast(cx.host, cx.level, Some(cx.entity), lift(at, 0.4), &RUSH_BLAST, Tier::Show);
                    stage::play(cx.host, cx.dimension, Shockwave::new(at, radius + 2.5, 12, hit::AIM));
                    Debris::burst(cx.host, cx.dimension, "minecraft:gold_block", at, 4, 0.45, 0.25, rng);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::EnchantedHit).spread(radius * 0.5, 0.4, radius * 0.5).speed(0.08).count(14),
                        lift(at, 0.5),
                        Tier::Show,
                    );
                    self.sound.push((lift(at, 0.5), Playing::new(CRASH)));
                    self.step = Step::Settle { left: SETTLE };
                }
            }
            Step::Settle { left } => {
                if left % 4 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Smoke).spread(0.5, 0.25, 0.5).speed(0.02).count(3),
                        shape::up(me, 0.4),
                        Tier::Ambient,
                    );
                }
                if left <= 1 {
                    self.tick_sounds(cx);
                    return Progress::Done;
                }
                self.step = Step::Settle { left: left - 1 };
            }
        }
        self.tick_sounds(cx);
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
