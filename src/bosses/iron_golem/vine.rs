//! Vine Grasp (below half health): the overgrowth of the dead village answers the Iron Warden.
//!
//! Vines shoot out from the Warden's feet along a marked lane toward its target (cold iron
//! grey, pale steel locked). Whoever stands in the lane is caught (physical, blockable), pulled
//! toward the Warden with Slowness for a few seconds — and then his fists are waiting. Step off
//! the lane or block it.
use mod_api::{ActiveEffect, ServerHost};

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::hit::{self, LOCK};
use super::REACH;

pub const CONFIG: &str = "\
[vine_grasp]
# Vine Grasp: a vine lane that catches (physical, blockable), pulls the caught toward him and
# slows them with Slowness.
damage = 13.0
pull = 1.2
slowness_seconds = 3.0
length = 5.6
half_width = 0.75
wind_up_ticks = 15
wind_up_jitter = 4
";

struct Settings {
    damage: f32,
    pull: f64,
    slowness: i32,
    length: f64,
    half: f64,
    wind: i32,
    jitter: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(super::NAME);
        Self {
            damage: v.ranged("vine_grasp.damage", 13.0, 0.0, 1000.0) as f32,
            pull: v.ranged("vine_grasp.pull", 1.2, 0.0, 10.0),
            slowness: (v.ranged("vine_grasp.slowness_seconds", 3.0, 0.0, 30.0) * 20.0).round() as i32,
            length: v.ranged("vine_grasp.length", 5.6, 1.0, 12.0),
            half: v.ranged("vine_grasp.half_width", 0.75, 0.15, 4.0),
            wind: v.ranged("vine_grasp.wind_up_ticks", 15.0, 4.0, 200.0) as i32,
            jitter: v.ranged("vine_grasp.wind_up_jitter", 4.0, 0.0, 100.0) as i32,
        }
    }
}

const VINES: Look = Look::of(Pt::Spore).spread(0.15, 0.2, 0.15).count(1);

const CUE: Score = &[
    hit(0, "entity.iron_golem.attack", 0.55, 3.5),
    hit(0, "block.roots.place", 0.6, 3.0),
    roll(3, "block.moss.place", 0.65, 2.5, 3, 4, 0.05),
];
const SNAP: Score = &[
    hit(0, "block.roots.break", 0.6, 3.5),
    hit(0, "block.wood.break", 0.6, 3.0),
    hit(1, "entity.player.attack.knockback", 0.7, 2.5),
];

enum Step {
    Wind {
        left: i32,
        dir: [f64; 2],
    },
    Leave {
        left: i32,
    },
}

pub struct VineGrasp {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl VineGrasp {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>) -> Option<Self> {
        let me = cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let wind = tell::windup(rng, settings.wind, settings.jitter, 0.2).max(LOCK + 2);
        let dir = shape::flat_dir(me, aim);
        let mut vine = Self {
            settings,
            k,
            focus,
            step: Step::Wind { left: wind, dir },
            sound: Vec::new(),
            tick: 0,
        };
        vine.sound
            .push((shape::up(me, 1.2 * k), Playing::new(CUE)));
        Some(vine)
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for VineGrasp {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let Some(me) = cx.position() else {
            return Progress::Done;
        };
        let k = self.k;
        let len = self.settings.length * k;
        let half = self.settings.half * k;
        let step = std::mem::replace(&mut self.step, Step::Leave { left: 1 });
        match step {
            Step::Wind { left, mut dir } => {
                let locked = left <= LOCK;
                if !locked
                    && let Some(aim) = cx.aim_at(self.focus, REACH * 1.5)
                {
                    dir = shape::flat_dir(me, aim);
                }
                let pts = hit::lane_points(me, dir, len, half);
                hit::danger(cx, &pts, locked);
                if self.tick % 3 == 0 {
                    let n = ((len / 0.8) as usize).max(4);
                    for i in 0..n {
                        let f = (i as f64 + 0.5) / n as f64;
                        let at = shape::up(shape::ahead(me, dir, len * f), 0.2);
                        let sway = (self.tick as f64 * 0.3 + i as f64).sin() * half * 0.25;
                        let side = [-dir[1] * sway, 0.0, dir[0] * sway];
                        look::puff(
                            cx.host,
                            cx.level,
                            &VINES,
                            [at[0] + side[0], at[1], at[2] + side[2]],
                            Tier::Ambient,
                        );
                    }
                }
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.roots.place",
                        shape::up(me, 1.0 * k),
                        1.8,
                        0.6,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    let blow = Blow::new(self.settings.damage, Kind::Physical);
                    let outcome = hit::lane_hit(cx, me, dir, len, half, 2.6 * k, blow);
                    let slow_key = cx.host.effect_key("minecraft:slowness");
                    for victim in &outcome.struck {
                        if let Some(pos) = victim.position(&*cx.host) {
                            let to = shape::flat_dir(pos, me);
                            victim.push(cx.host, [to[0] * self.settings.pull, 0.12, to[1] * self.settings.pull]);
                        }
                        if self.settings.slowness > 0
                            && let (Some(key), Some(living)) = (slow_key, cx.host.living(*victim))
                        {
                            living.add_effect(
                                cx.host,
                                &ActiveEffect::new(key, self.settings.slowness, 0, false, true, true),
                            );
                        }
                    }
                    let n = ((len / 0.6) as usize).max(5);
                    let pts: Vec<P> = (0..n)
                        .map(|i| shape::up(shape::ahead(me, dir, len * i as f64 / (n - 1) as f64), 0.4))
                        .collect();
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::SporeAir).spread(0.2, 0.2, 0.2).count(2),
                        &pts,
                        Tier::Show,
                    );
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::block("minecraft:moss_block").spread(half, 0.2, half).speed(0.08).count(12),
                        shape::up(shape::ahead(me, dir, len * 0.8), 0.3),
                        Tier::Show,
                    );
                    self.sound.push((shape::up(me, 1.2 * k), Playing::new(SNAP)));
                    self.step = Step::Leave { left: 8 };
                } else {
                    self.step = Step::Wind { left: left - 1, dir };
                }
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
