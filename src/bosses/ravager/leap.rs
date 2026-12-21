//! Leap: the Unyoked Ravager crouches over a marked circle at its target, springs across the
//! arena and slams down inside it.
//!
//! The landing circle tracks the target until it locks. The fall is physical (blockable) and
//! drives the landing **floor tile** to shatter into a hazard pit (`Shatterfloor`, brain).
//! After landing it shakes the dust off for a moment — the opening.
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
use crate::common::strike::Blow;

use super::brain::{self, Pending, PitRequest};
use super::hit::{self, LOCK};
use super::REACH;

pub const CONFIG: &str = "\
[leap]
# Leap: springs onto a marked circle at the target; the landing hit is physical and shatters
# the floor tile it lands on into a hazard pit.
damage = 14.0
push = 0.8
lift = 0.3
radius = 1.6
tile_half = 1.2
wind_up_ticks = 16
wind_up_jitter = 6
jump_ticks = 10
height = 3.5
";

struct Settings {
    damage: f32,
    push: f64,
    lift: f64,
    radius: f64,
    tile_half: f64,
    wind: i32,
    jitter: i32,
    jump: i32,
    height: f64,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(super::NAME);
        Self {
            damage: v.ranged("leap.damage", 14.0, 0.0, 1000.0) as f32,
            push: v.ranged("leap.push", 0.8, 0.0, 10.0),
            lift: v.ranged("leap.lift", 0.3, 0.0, 4.0),
            radius: v.ranged("leap.radius", 1.6, 0.4, 8.0),
            tile_half: v.ranged("leap.tile_half", 1.2, 0.3, 5.0),
            wind: v.ranged("leap.wind_up_ticks", 16.0, 4.0, 200.0) as i32,
            jitter: v.ranged("leap.wind_up_jitter", 6.0, 0.0, 100.0) as i32,
            jump: v.ranged("leap.jump_ticks", 10.0, 4.0, 60.0) as i32,
            height: v.ranged("leap.height", 3.5, 0.5, 12.0),
        }
    }
}

const SETTLE: i32 = 12;

const CUE: Score = &[
    hit(0, "entity.ravager.roar", 0.55, 3.5),
    hit(0, "entity.ravager.angry", 0.6, 3.0),
    roll(3, "entity.ravager.step", 0.55, 3.0, 2, 4, 0.05),
];
const SPRING: Score = &[
    hit(0, "entity.ravager.attack", 0.6, 3.5),
    hit(0, "item.trident.riptide_2", 0.7, 3.0),
];
const LAND: Score = &[
    hit(0, "entity.generic.explode", 0.55, 4.0),
    hit(0, "item.mace.smash_ground_heavy", 0.55, 3.5),
    roll(2, "block.stone.break", 0.6, 3.0, 3, 3, -0.05),
];

enum Step {
    Wind {
        left: i32,
        spot: P,
    },
    Jump {
        t: i32,
        from: P,
        to: P,
    },
    Settle {
        left: i32,
    },
}

pub struct RavagerLeap {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    enraged: bool,
    pending: Pending,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl RavagerLeap {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        pending: Pending,
        enraged: bool,
    ) -> Option<Self> {
        cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let spot = cx.ground_below(shape::up(aim, 0.6), 2.0, 8.0).unwrap_or(aim);
        let wind = tell::windup(rng, settings.wind, settings.jitter, 0.25).max(LOCK + 2);
        let me = cx.position().unwrap_or(aim);
        let mut leap = Self {
            settings,
            k,
            focus,
            enraged,
            pending,
            step: Step::Wind { left: wind, spot },
            sound: Vec::new(),
            tick: 0,
        };
        leap.sound
            .push((shape::up(me, 1.4 * k), Playing::new(CUE)));
        Some(leap)
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for RavagerLeap {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        let me = cx.position().unwrap_or([0.0; 3]);
        let k = self.k;
        let radius = self.settings.radius * k;
        let step = std::mem::replace(&mut self.step, Step::Settle { left: 0 });
        match step {
            Step::Wind { left, mut spot } => {
                let locked = left <= LOCK;
                if !locked
                    && let Some(aim) = cx.aim_at(self.focus, REACH * 1.5)
                {
                    spot = cx.ground_below(shape::up(aim, 0.6), 2.0, 8.0).unwrap_or(aim);
                }
                let pts = hit::disc_points(spot, radius);
                hit::danger(cx, &pts, locked);
                if self.tick % 4 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::LargeSmoke).spread(0.5 * k, 0.2, 0.5 * k).speed(0.03).count(3),
                        shape::up(me, 0.3),
                        Tier::Ambient,
                    );
                }
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "entity.ravager.hurt",
                        shape::up(spot, 0.6),
                        1.8,
                        0.75,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    self.sound
                        .push((shape::up(me, 1.2 * k), Playing::new(SPRING)));
                    self.step = Step::Jump {
                        t: 0,
                        from: me,
                        to: spot,
                    };
                } else {
                    self.step = Step::Wind { left: left - 1, spot };
                }
            }
            Step::Jump { t, from, to } => {
                let ticks = if self.enraged {
                    (self.settings.jump * 4 / 5).max(4)
                } else {
                    self.settings.jump.max(4)
                };
                let p = ((t + 1) as f64 / ticks as f64).min(1.0);
                let mut at = shape::lerp(from, to, p);
                at[1] += (p * std::f64::consts::PI).sin() * self.settings.height * k;
                cx.entity.teleport_to(
                    cx.host,
                    at,
                    Some([shape::yaw_of(shape::flat_dir(from, to)), 0.0]),
                );
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Crit).spread(0.4, 0.4, 0.4).speed(0.04).count(6),
                    at,
                    Tier::Show,
                );
                if p >= 1.0 {
                    cx.entity.teleport_to(cx.host, to, None);
                    let blow = Blow::new(self.settings.damage, Kind::Physical)
                        .push(self.settings.push, self.settings.lift);
                    hit::disc_hit(cx, to, radius, 2.6 * k, blow);
                    let half = self.settings.tile_half * k;
                    brain::lock(&self.pending).push(PitRequest { at: to, half });
                    impact::flash(cx.host, cx.level, shape::up(to, 0.6), 0xF2E3C8, Tier::Show);
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Shockwave::new(to, radius + 2.5, 12, hit::AIM),
                    );
                    Debris::burst(cx.host, cx.dimension, "minecraft:stone", to, 5, 0.5, 0.28, rng);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::LargeSmoke).spread(radius * 0.5, 0.4, radius * 0.5).speed(0.05).count(12),
                        shape::up(to, 0.4),
                        Tier::Show,
                    );
                    self.sound.push((to, Playing::new(LAND)));
                    self.step = Step::Settle { left: SETTLE };
                } else {
                    self.step = Step::Jump { t: t + 1, from, to };
                }
            }
            Step::Settle { left } => {
                if left % 4 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Smoke).spread(0.5, 0.25, 0.5).speed(0.02).count(3),
                        shape::up(me, 0.3),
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
