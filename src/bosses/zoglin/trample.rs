//! Trample: the Fearless Zoglin rears and comes down, then strides forward and comes down
//! again — a short string of ground slams that walks toward its target.
//!
//! Each slam is its own telegraphed disc around it (burnt orange, pale ember locked for the last
//! ticks). A disc hit is physical (blockable), full at the centre and `edge_share` of it at the
//! rim, with a shove. Between slams it takes a step toward its target, so backing away in a
//! straight line is not enough — circle. After the last slam it needs a breath: the opening.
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
[trample]
# Trample: a forward-walking string of ground slams, each stepping toward the target. Physical.
damage = 13.0
edge_share = 0.5
push = 0.8
lift = 0.3
radius = 2.1
pulses = 3
wind_up_ticks = 12
gap_ticks = 8
step = 1.2
";

struct Settings {
    damage: f32,
    edge: f32,
    push: f64,
    lift: f64,
    radius: f64,
    pulses: usize,
    wind: i32,
    gap: i32,
    step: f64,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            damage: v.ranged("trample.damage", 13.0, 0.0, 500.0) as f32,
            edge: v.ranged("trample.edge_share", 0.5, 0.0, 1.0) as f32,
            push: v.ranged("trample.push", 0.8, 0.0, 10.0),
            lift: v.ranged("trample.lift", 0.3, 0.0, 4.0),
            radius: v.ranged("trample.radius", 2.1, 0.4, 8.0),
            pulses: v.ranged("trample.pulses", 3.0, 1.0, 6.0) as usize,
            wind: v.ranged("trample.wind_up_ticks", 12.0, 4.0, 100.0) as i32,
            gap: v.ranged("trample.gap_ticks", 8.0, 3.0, 60.0) as i32,
            step: v.ranged("trample.step", 1.2, 0.2, 4.0),
        }
    }
}

const SETTLE: i32 = 12;

const CUE: Score = &[
    hit(0, "entity.zoglin.angry", 0.55, 3.5),
    roll(2, "entity.zoglin.step", 0.55, 3.0, 3, 3, 0.05),
    hit(8, "entity.zoglin.attack", 0.6, 3.0),
];
const SLAM: Score = &[
    hit(0, "item.mace.smash_ground", 0.55, 3.5),
    hit(0, "block.netherrack.break", 0.6, 2.5),
    roll(1, "entity.zoglin.step", 0.5, 3.0, 2, 2, -0.03),
];

enum Step {
    Wind {
        left: i32,
        pulse: usize,
    },
    Settle {
        left: i32,
    },
}

pub struct Trample {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    enraged: bool,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl Trample {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
    ) -> Option<Self> {
        cx.position()?;
        cx.aim_at(focus, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let wind = tell::windup(rng, settings.wind, 4, 0.2).max(LOCK + 2);
        let me = cx.position().unwrap_or([0.0; 3]);
        let mut trample = Self {
            settings,
            k,
            focus,
            enraged,
            step: Step::Wind { left: wind, pulse: 0 },
            sound: Vec::new(),
            tick: 0,
        };
        trample
            .sound
            .push((shape::up(me, 1.4 * k), Playing::new(CUE)));
        Some(trample)
    }

    fn slam(&self, cx: &mut Ctx<'_>, me: P, rng: &mut Rng) {
        let k = self.k;
        let radius = self.settings.radius * k;
        let blow = Blow::new(self.settings.damage, Kind::Physical)
            .push(self.settings.push, self.settings.lift);
        strike::disc(cx, me, radius, 2.6 * k, blow, self.settings.edge, None);
        impact::flash(cx.host, cx.level, shape::up(me, 0.5), 0xFFE2C4, Tier::Show);
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(me, radius + 2.0, 10, hit::AIM),
        );
        Debris::burst(cx.host, cx.dimension, "minecraft:netherrack", me, 3, 0.4, 0.25, rng);
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::LargeSmoke).spread(radius * 0.45, 0.3, radius * 0.45).speed(0.05).count(10),
            shape::up(me, 0.35),
            Tier::Show,
        );
    }

    fn step_toward(&mut self, cx: &mut Ctx<'_>, me: P) {
        let Some(aim) = cx.aim_at(self.focus, REACH * 1.5) else {
            return;
        };
        let dir = shape::flat_dir(me, aim);
        let at = shape::ahead(me, dir, self.settings.step * self.k);
        let ground = cx
            .ground_below([at[0], me[1] + 1.5, at[2]], 3.0, 6.0)
            .unwrap_or([at[0], me[1], at[2]]);
        cx.entity
            .teleport_to(cx.host, ground, Some([shape::yaw_of(dir), 0.0]));
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Poof).spread(0.4, 0.2, 0.4).speed(0.03).count(4),
            shape::up(ground, 0.3),
            Tier::Show,
        );
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for Trample {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        let Some(me) = cx.position() else {
            return Progress::Done;
        };
        let k = self.k;
        let radius = self.settings.radius * k;
        let total = self.settings.pulses.max(1) + usize::from(self.enraged);
        let step = std::mem::replace(&mut self.step, Step::Settle { left: 0 });
        match step {
            Step::Wind { left, pulse } => {
                let locked = left <= LOCK;
                let pts = hit::disc_points(me, radius);
                hit::danger(cx, &pts, locked);
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "entity.zoglin.hurt",
                        shape::up(me, 1.2 * k),
                        1.8,
                        0.7,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    self.slam(cx, me, rng);
                    self.sound.push((shape::up(me, 0.6), Playing::new(SLAM)));
                    let next = pulse + 1;
                    if next < total {
                        self.step_toward(cx, me);
                        let gap = self.settings.gap + (self.tick % 3);
                        self.step = Step::Wind { left: gap.max(3), pulse: next };
                    } else {
                        self.step = Step::Settle { left: SETTLE };
                    }
                } else {
                    self.step = Step::Wind { left: left - 1, pulse };
                }
            }
            Step::Settle { left } => {
                if left % 4 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Smoke).spread(0.5, 0.25, 0.5).speed(0.02).count(3),
                        shape::up(me, 0.35),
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
