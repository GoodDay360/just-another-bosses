//! Lurch: the Rotting Villager staggers, hunches, and throws itself at its target in a short,
//! jerky dash.
//!
//! A narrow lane and a small crash ring are drawn from where it stands toward the target
//! (rot green while it still follows, pale white-green once locked). It tears along the lane,
//! cutting once, and crashes at the end. Physical: a facing shield holds, armor helps. After the
//! crash it sways in place for a moment — the opening.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress, distance};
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
[lurch]
# Lurch: a short stagger-dash down a marked lane with a crash ring at the end. Physical.
damage = 10.0
crash_damage = 9.0
crash_edge_share = 0.5
wind_up_ticks = 14
wind_up_jitter = 8
lunge_speed = 1.6
path_half_width = 0.6
crash_radius = 1.3
overshoot = 1.0
";

#[derive(Clone)]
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
            damage: v.ranged("lurch.damage", 10.0, 0.0, 1000.0) as f32,
            crash: v.ranged("lurch.crash_damage", 9.0, 0.0, 1000.0) as f32,
            crash_edge: v.ranged("lurch.crash_edge_share", 0.5, 0.0, 1.0) as f32,
            wind: v.ranged("lurch.wind_up_ticks", 14.0, 4.0, 200.0) as i32,
            jitter: v.ranged("lurch.wind_up_jitter", 8.0, 0.0, 100.0) as i32,
            speed: v.ranged("lurch.lunge_speed", 1.6, 0.2, 8.0),
            half: v.ranged("lurch.path_half_width", 0.6, 0.1, 6.0),
            crash_radius: v.ranged("lurch.crash_radius", 1.3, 0.2, 8.0),
            overshoot: v.ranged("lurch.overshoot", 1.0, 0.0, 8.0),
        }
    }
}

const SETTLE: i32 = 10;

const CUE: Score = &[
    hit(0, "entity.zombie_villager.ambient", 0.65, 3.5),
    roll(2, "entity.zombie.step", 0.7, 2.5, 3, 4, 0.05),
    hit(8, "entity.zombie_villager.hurt", 0.6, 3.0),
];
const LAUNCH: Score = &[
    hit(0, "entity.zombie_villager.hurt", 0.7, 3.5),
    hit(0, "entity.player.attack.sweep", 0.7, 2.5),
];
const CRASH: Score = &[
    hit(0, "block.gravel.break", 0.6, 3.0),
    hit(0, "entity.zombie.attack_wooden_door", 0.6, 3.0),
    roll(2, "block.dirt.break", 0.6, 2.0, 2, 3, -0.05),
];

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

pub struct Lurch {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    hit_ids: Vec<u32>,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl Lurch {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>) -> Option<Self> {
        cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let wind = tell::windup(rng, settings.wind, settings.jitter, 0.25).max(LOCK + 2);
        let mut lurch = Self {
            settings,
            k,
            focus,
            hit_ids: Vec::new(),
            step: Step::Wind { left: wind, aim },
            sound: Vec::new(),
            tick: 0,
        };
        let at = cx.position().unwrap_or(aim);
        lurch
            .sound
            .push((shape::up(at, 1.0 * k), Playing::new(CUE)));
        Some(lurch)
    }

    fn draw(&self, cx: &mut Ctx<'_>, me: P, aim: P, locked: bool) {
        let k = self.k;
        let (dx, dz) = (aim[0] - me[0], aim[2] - me[2]);
        let len = (dx * dx + dz * dz).sqrt().max(0.01);
        let dir = [dx / len, dz / len];
        let reach = (len + self.settings.overshoot * k).min(6.5 * k);
        let half = self.settings.half * k;
        let mut pts = hit::lane_points(me, dir, reach, half);
        let end = shape::ahead(me, dir, reach);
        pts.extend(shape::ring(
            shape::up(end, 0.12),
            self.settings.crash_radius * k,
            18,
            self.tick as f64 * 0.15,
        ));
        hit::danger(cx, &pts, locked);
    }

    fn sweep(&mut self, cx: &mut Ctx<'_>, at: P, from: P) {
        let half = self.settings.half * self.k;
        let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.5, 0.2);
        for (entity, _) in hit::around(cx, at, half, 2.4 * self.k) {
            if self.hit_ids.contains(&entity.id()) {
                continue;
            }
            self.hit_ids.push(entity.id());
            let took = strike::land(cx, entity, from, blow, None);
            if took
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

impl Attack for Lurch {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let Some(me) = cx.position() else {
            return Progress::Done;
        };
        let k = self.k;
        let step = std::mem::replace(&mut self.step, Step::Settle { left: 1 });
        match step {
            Step::Wind { left, mut aim } => {
                let locked = left <= LOCK;
                if !locked
                    && let Some(next) = cx.aim_at(self.focus, REACH * 1.5)
                {
                    aim = next;
                }
                self.draw(cx, me, aim, locked);
                // It hunches and sways as it winds up.
                if let Some(particles) = crate::common::fx::particles() {
                    crate::common::fx::burst(
                        cx.host,
                        cx.level,
                        particles.smoke,
                        shape::up(me, 0.3),
                        [0.4; 3],
                        0.02,
                        2,
                    );
                }
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.gravel.break",
                        shape::up(me, 0.5),
                        1.6,
                        0.8,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    let (dx, dz) = (aim[0] - me[0], aim[2] - me[2]);
                    let len = (dx * dx + dz * dz).sqrt().max(0.01);
                    let dir = [dx / len, dz / len];
                    let reach = (len + self.settings.overshoot * k).min(6.5 * k);
                    let to = shape::ahead(me, dir, reach);
                    self.sound
                        .push((shape::up(me, 1.0 * k), Playing::new(LAUNCH)));
                    self.hit_ids.clear();
                    self.step = Step::Lunge { t: 0, from: me, to };
                } else {
                    self.step = Step::Wind { left: left - 1, aim };
                }
            }
            Step::Lunge { t, from, to } => {
                let dist = distance(from, to);
                let speed = (self.settings.speed * k).max(0.4);
                let ticks = ((dist / speed).ceil() as i32).clamp(2, 12);
                let p = ((t + 1) as f64 / ticks as f64).min(1.0);
                let at = [
                    from[0] + (to[0] - from[0]) * p,
                    from[1],
                    from[2] + (to[2] - from[2]) * p,
                ];
                let yaw = shape::yaw_of(shape::flat_dir(from, to));
                cx.entity.teleport_to(cx.host, at, Some([yaw, 0.0]));
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Witch).spread(0.3, 0.3, 0.3).speed(0.03).count(4),
                    shape::up(at, 0.5 * k),
                    Tier::Show,
                );
                self.sweep(cx, at, from);
                if t + 1 < ticks {
                    self.step = Step::Lunge { t: t + 1, from, to };
                } else {
                    let radius = self.settings.crash_radius * k;
                    let blow = Blow::new(self.settings.crash, Kind::Physical).push(0.7, 0.3);
                    strike::disc(cx, at, radius, 2.4 * k, blow, self.settings.crash_edge, None);
                    impact::flash(cx.host, cx.level, shape::up(at, 0.4), 0xE6FFD0, Tier::Show);
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Shockwave::new(at, radius + 2.0, 10, hit::AIM),
                    );
                    Debris::burst(cx.host, cx.dimension, "minecraft:dirt", at, 4, 0.4, 0.25, _rng);
                    self.sound.push((shape::up(at, 0.5), Playing::new(CRASH)));
                    self.step = Step::Settle { left: SETTLE };
                }
            }
            Step::Settle { left } => {
                if left % 4 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Witch).spread(0.3, 0.2, 0.3).speed(0.02).count(2),
                        shape::up(me, 0.8 * k),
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
