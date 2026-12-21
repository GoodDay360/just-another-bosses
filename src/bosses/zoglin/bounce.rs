//! Wall Bounce: the Fearless Zoglin charges a wall on purpose and caroms off it.
//!
//! The path it will run is traced before it moves: a first leg from it toward its target that
//! **ends at the first solid wall**, then a reflected second leg from that wall. The whole bent
//! path is drawn (burnt orange tracking, pale ember locked) — both legs, and the carom ring at
//! the bounce. It then runs both legs, run-downs everyone on either leg once (physical,
//! blockable) and comes out of the turn stumbling for `stumble_ticks`: the opening. Step off
//! the whole path, not just the first line.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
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
[wall_bounce]
# Wall Bounce: a charge that caroms off the first wall it meets and runs the reflected leg.
# The whole bent path is drawn before it moves. Physical, blockable.
damage = 12.0
push = 1.0
lift = 0.35
wind_up_ticks = 22
wind_up_jitter = 6
speed = 1.4
length = 6.0
half_width = 1.0
stumble_ticks = 26
";

struct Settings {
    damage: f32,
    push: f64,
    lift: f64,
    wind: i32,
    jitter: i32,
    speed: f64,
    length: f64,
    half: f64,
    stumble: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            damage: v.ranged("wall_bounce.damage", 12.0, 0.0, 1000.0) as f32,
            push: v.ranged("wall_bounce.push", 1.0, 0.0, 10.0),
            lift: v.ranged("wall_bounce.lift", 0.35, 0.0, 4.0),
            wind: v.ranged("wall_bounce.wind_up_ticks", 22.0, 4.0, 200.0) as i32,
            jitter: v.ranged("wall_bounce.wind_up_jitter", 6.0, 0.0, 100.0) as i32,
            speed: v.ranged("wall_bounce.speed", 1.4, 0.2, 8.0),
            length: v.ranged("wall_bounce.length", 6.0, 1.0, 20.0),
            half: v.ranged("wall_bounce.half_width", 1.0, 0.2, 6.0),
            stumble: v.ranged("wall_bounce.stumble_ticks", 26.0, 5.0, 200.0) as i32,
        }
    }
}

const CUE: Score = &[
    hit(0, "entity.zoglin.angry", 0.55, 4.0),
    hit(0, "block.bell.resonate", 0.6, 3.5),
    roll(3, "entity.zoglin.step", 0.55, 3.0, 3, 4, 0.05),
];
const LAUNCH: Score = &[
    hit(0, "entity.zoglin.attack", 0.6, 4.0),
    hit(0, "item.trident.riptide_3", 0.65, 3.0),
];
const CAROM: Score = &[
    hit(0, "item.mace.smash_ground", 0.55, 4.0),
    hit(0, "block.stone.break", 0.6, 3.0),
    hit(2, "entity.zoglin.angry", 0.6, 3.0),
];

#[derive(Clone, Copy)]
struct Seg {
    from: P,
    dir: [f64; 2],
    len: f64,
}

fn plan(cx: &Ctx<'_>, me: P, aim: P, settings: &Settings, k: f64) -> Vec<Seg> {
    let half = settings.half * k;
    let height = hit::body_height(cx);
    let max_leg = settings.length * k;
    let dir0 = shape::flat_dir(me, aim);
    let len1 = hit::trace_len(cx, me, dir0, max_leg, half, height);
    let mut segs = vec![Seg {
        from: me,
        dir: dir0,
        len: len1.max(0.4),
    }];
    let hit_wall = len1 < max_leg - 0.15;
    if hit_wall && len1 > 0.6 {
        let wall_pt = shape::ahead(me, dir0, len1);
        let solid = |x: f64, z: f64| -> bool {
            cx.level.has_collisions(
                &*cx.host,
                [
                    x - half,
                    me[1] + 0.15,
                    z - half,
                    x + half,
                    me[1] + height,
                    z + half,
                ],
            ) != Some(false)
        };
        let bx = solid(wall_pt[0] + dir0[0] * 0.45, me[2]);
        let bz = solid(me[0], wall_pt[2] + dir0[1] * 0.45);
        let dir2 = match (bx, bz) {
            (true, false) => [-dir0[0], dir0[1]],
            (false, true) => [dir0[0], -dir0[1]],
            _ => [-dir0[0], -dir0[1]],
        };
        let start = shape::ahead(wall_pt, dir2, 0.25);
        let len2 = hit::trace_len(cx, start, dir2, max_leg, half, height);
        segs.push(Seg {
            from: start,
            dir: dir2,
            len: len2.max(0.4),
        });
    }
    segs
}

fn seg_point(seg: &Seg, d: f64) -> P {
    shape::ahead(seg.from, seg.dir, d)
}

enum Step {
    Wind {
        left: i32,
        segs: Vec<Seg>,
    },
    Run {
        seg: usize,
        along: f64,
        pos: P,
    },
    Stumble {
        left: i32,
    },
    Leave {
        left: i32,
    },
}

pub struct WallBounce {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    hit_ids: Vec<u32>,
    /// The path being wound up or run (kept for the Run step).
    segs: Vec<Seg>,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl WallBounce {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>) -> Option<Self> {
        let me = cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let wind = tell::windup(rng, settings.wind, settings.jitter, 0.2).max(LOCK + 2);
        let segs = plan(cx, me, aim, &settings, k);
        let mut bounce = Self {
            settings,
            k,
            focus,
            hit_ids: Vec::new(),
            segs: segs.clone(),
            step: Step::Wind { left: wind, segs },
            sound: Vec::new(),
            tick: 0,
        };
        bounce
            .sound
            .push((shape::up(me, 1.6 * k), Playing::new(CUE)));
        Some(bounce)
    }

    fn draw_path(&self, cx: &mut Ctx<'_>, segs: &[Seg], locked: bool, skip: Option<usize>) {
        let half = self.settings.half * self.k;
        let mut pts: Vec<P> = Vec::new();
        for (i, seg) in segs.iter().enumerate() {
            if skip.is_some_and(|s| i < s) {
                continue;
            }
            pts.extend(hit::lane_points(seg.from, seg.dir, seg.len, half));
            if i > 0 {
                let ring = shape::ring(shape::up(seg.from, 0.12), 0.8 * self.k, 12, 0.0);
                pts.extend(ring);
            }
        }
        hit::danger(cx, &pts, locked);
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for WallBounce {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let Some(me) = cx.position() else {
            return Progress::Done;
        };
        let k = self.k;
        let half = self.settings.half * k;
        let height = hit::body_height(cx);
        let step = std::mem::replace(&mut self.step, Step::Leave { left: 1 });
        match step {
            Step::Wind { left, mut segs } => {
                let locked = left <= LOCK;
                if !locked
                    && let Some(aim) = cx.aim_at(self.focus, REACH * 1.5)
                {
                    segs = plan(cx, me, aim, &self.settings, k);
                }
                self.segs = segs.clone();
                self.draw_path(cx, &segs, locked, None);
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "entity.zoglin.hurt",
                        shape::up(me, 1.4 * k),
                        2.0,
                        0.6,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    let start = segs.first().map(|s| s.from).unwrap_or(me);
                    self.sound
                        .push((shape::up(me, 1.4 * k), Playing::new(LAUNCH)));
                    self.hit_ids.clear();
                    self.step = Step::Run {
                        seg: 0,
                        along: 0.0,
                        pos: start,
                    };
                } else {
                    self.step = Step::Wind { left: left - 1, segs };
                }
            }
            Step::Run {
                mut seg,
                mut along,
                mut pos,
            } => {
                let path = self.segs.clone();
                let mut remaining = (self.settings.speed * k).max(0.4);
                let blow = Blow::new(self.settings.damage, Kind::Physical)
                    .push(self.settings.push, self.settings.lift);
                let mut finished = path.is_empty();
                while remaining > 0.0 && seg < path.len() {
                    let s = path[seg];
                    let room = (s.len - along).max(0.0);
                    let take = remaining.min(room);
                    let next = seg_point(&s, (along + take).min(s.len));
                    self.sweep(cx, &s, next, half, height, blow);
                    along += take;
                    remaining -= take;
                    pos = next;
                    if along >= s.len - 1e-6 {
                        seg += 1;
                        along = 0.0;
                        if seg < path.len() {
                            // Carom off the wall.
                            impact::flash(cx.host, cx.level, shape::up(pos, 1.2), 0xFFE2C4, Tier::Show);
                            stage::play(
                                cx.host,
                                cx.dimension,
                                Shockwave::new(pos, half + 2.5, 10, hit::AIM),
                            );
                            Debris::burst(cx.host, cx.dimension, "minecraft:netherrack", shape::up(pos, 0.5), 3, 0.4, 0.25, _rng);
                            look::puff(
                                cx.host,
                                cx.level,
                                &Look::of(Pt::LargeSmoke).spread(half * 0.7, 0.5, half * 0.7).speed(0.06).count(10),
                                shape::up(pos, 1.0),
                                Tier::Show,
                            );
                            self.sound.push((shape::up(pos, 0.8), Playing::new(CAROM)));
                        } else {
                            finished = true;
                        }
                    }
                }
                let yaw = path
                    .get(seg.min(path.len().saturating_sub(1)))
                    .map(|s| shape::yaw_of(s.dir))
                    .unwrap_or(0.0);
                cx.entity.teleport_to(cx.host, pos, Some([yaw, 0.0]));
                if self.tick % 2 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::LargeSmoke).spread(half * 0.5, 0.3, half * 0.5).speed(0.04).count(4),
                        shape::up(pos, 0.35),
                        Tier::Show,
                    );
                    sound::play(
                        cx.host,
                        cx.level,
                        "entity.zoglin.step",
                        pos,
                        2.2,
                        0.75,
                        Tier::Ambient,
                    );
                }
                if finished {
                    self.step = Step::Stumble {
                        left: self.settings.stumble.max(5),
                    };
                } else {
                    self.step = Step::Run { seg, along, pos };
                }
            }
            Step::Stumble { left } => {
                if left % 4 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Smoke).spread(0.6, 0.3, 0.6).speed(0.02).count(3),
                        shape::up(me, 0.4),
                        Tier::Ambient,
                    );
                    let ring = shape::ring(shape::up(me, 1.6 * k), 0.8 * k, 8, left as f64 * 0.4);
                    look::draw(cx.host, cx.level, &Look::of(Pt::Crit), &ring, Tier::Ambient);
                }
                if left <= 1 {
                    self.tick_sounds(cx);
                    return Progress::Done;
                }
                self.step = Step::Stumble { left: left - 1 };
            }
            Step::Leave { left } => {
                if left <= 1 {
                    self.tick_sounds(cx);
                    return Progress::Done;
                }
                self.step = Step::Leave { left: left - 1 };
            }
        }
        self.tick_sounds(cx);
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}

impl WallBounce {
    fn sweep(&mut self, cx: &mut Ctx<'_>, seg: &Seg, next: P, half: f64, height: f64, blow: Blow) {
        for (entity, at) in hit::around(cx, next, half, height) {
            if self.hit_ids.contains(&entity.id()) {
                continue;
            }
            if !strike::on_lane(seg.from, seg.dir, seg.len, half, at) {
                continue;
            }
            self.hit_ids.push(entity.id());
            if strike::land(cx, entity, seg.from, blow, None) {
                hit::hit_sparks(cx, at);
            }
        }
    }
}
