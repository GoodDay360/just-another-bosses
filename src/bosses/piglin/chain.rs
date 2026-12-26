//! Debt Chain (below half health in the Gilded Sovereign phase): the Hoardkeeper hurls a chain
//! of gold along a marked lane.
//!
//! The lane is drawn from him to his target (gold, then pale gold-white locked). On the hit the
//! chain hooks whoever stands on it: physical damage, Slowness for `slowness_seconds`, and a
//! strong pull toward him (`pull`, along the lane) — debtors are brought to the till. Physical
//! and blockable. A miss just rattles the chain on the floor.
use mod_api::{ActiveEffect, ServerHost};

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::hit::{self, GLOW, LOCK};
use super::{NAME, REACH};

pub const CONFIG: &str = "\
[debt_chain]
# Debt Chain (below half health): a chain down a lane; physical damage, Slowness, and a pull to him.
damage = 13.0
pull = 2.4
lift = 0.3
slowness_seconds = 4.0
wind_up_ticks = 16
wind_up_jitter = 5
length = 6.0
half_width = 0.85
";

struct Settings {
    damage: f32,
    pull: f64,
    lift: f64,
    slowness: i32,
    wind: i32,
    jitter: i32,
    length: f64,
    half: f64,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            damage: v.ranged("debt_chain.damage", 13.0, 0.0, 500.0) as f32,
            pull: v.ranged("debt_chain.pull", 2.4, 0.0, 10.0),
            lift: v.ranged("debt_chain.lift", 0.3, 0.0, 4.0),
            slowness: (v.ranged("debt_chain.slowness_seconds", 4.0, 0.0, 30.0) * 20.0).round() as i32,
            wind: v.ranged("debt_chain.wind_up_ticks", 16.0, 4.0, 200.0) as i32,
            jitter: v.ranged("debt_chain.wind_up_jitter", 5.0, 0.0, 100.0) as i32,
            length: v.ranged("debt_chain.length", 6.0, 1.0, 12.0),
            half: v.ranged("debt_chain.half_width", 0.85, 0.15, 4.0),
        }
    }
}

const CUE: Score = &[
    hit(0, "entity.piglin.angry", 0.55, 3.5),
    hit(0, "block.chain.place", 0.65, 3.0),
    roll(4, "block.chain.break", 0.7, 2.5, 2, 5, 0.06),
];
const HOOK: Score = &[
    hit(0, "block.chain.break", 0.6, 3.0),
    hit(0, "entity.piglin.celebrate", 0.65, 3.0),
    hit(2, "entity.player.attack.knockback", 0.7, 2.5),
];

enum Step {
    Wind {
        left: i32,
        dir: [f64; 2],
    },
    Fly {
        t: i32,
        dir: [f64; 2],
    },
    Leave {
        left: i32,
    },
}

pub struct DebtChain {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    prop: Option<Prop>,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl DebtChain {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>) -> Option<Self> {
        let me = cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let wind = tell::windup(rng, settings.wind, settings.jitter, 0.2).max(LOCK + 2);
        let dir = shape::flat_dir(me, aim);
        let mut chain = Self {
            settings,
            k,
            focus,
            prop: None,
            step: Step::Wind { left: wind, dir },
            sound: Vec::new(),
            tick: 0,
        };
        chain
            .sound
            .push((shape::up(me, 1.4 * k), Playing::new(CUE)));
        Some(chain)
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for DebtChain {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let Some(me) = cx.position() else {
            return Progress::Done;
        };
        let k = self.k;
        let half = self.settings.half * k;
        let len = self.settings.length * k;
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
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.chain.place",
                        shape::up(me, 1.2 * k),
                        1.8,
                        0.6,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    let pose = Pose::sized(0.7 * k as f32);
                    self.prop = Prop::spawn(
                        cx.host,
                        cx.dimension,
                        Body::Item("minecraft:chain"),
                        shape::up(me, 1.4 * k),
                        [0.0, 0.0],
                        pose,
                        Style::glowing(GLOW).glide(2),
                    );
                    self.step = Step::Fly { t: 0, dir };
                } else {
                    self.step = Step::Wind { left: left - 1, dir };
                }
            }
            Step::Fly { t, dir } => {
                let ticks = 4;
                let p = ((t + 1) as f64 / ticks as f64).min(1.0);
                let from = shape::up(me, 1.4 * k);
                let to = shape::up(shape::ahead(me, dir, len), 1.0);
                let at = shape::lerp(from, to, p);
                if let Some(prop) = &self.prop {
                    prop.glide(cx.host, at, Some([shape::yaw_of(dir), 0.0]));
                }
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Glow).spread(0.1, 0.1, 0.1).count(2),
                    at,
                    Tier::Show,
                );
                if p >= 1.0 {
                    let blow = Blow::new(self.settings.damage, Kind::Physical);
                    let outcome = hit::lane_hit(cx, me, dir, len, half, 2.6 * k, blow);
                    let slow_key = cx.host.effect_key("minecraft:slowness");
                    for victim in &outcome.struck {
                        if let Some(pos) = victim.position(&*cx.host) {
                            let to_me = shape::flat_dir(pos, me);
                            victim.push(
                                cx.host,
                                [to_me[0] * self.settings.pull, self.settings.lift, to_me[1] * self.settings.pull],
                            );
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
                    let trail = shape::line(shape::up(me, 1.2 * k), to, 10);
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::EnchantedHit).spread(0.12, 0.12, 0.12).count(2),
                        &trail,
                        Tier::Show,
                    );
                    self.sound.push((shape::up(me, 1.2 * k), Playing::new(HOOK)));
                    if let Some(prop) = self.prop.take() {
                        prop.remove(cx.host);
                    }
                    self.step = Step::Leave { left: 10 };
                } else {
                    self.step = Step::Fly { t: t + 1, dir };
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

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(prop) = self.prop.take() {
            prop.remove(host);
        }
    }
}
