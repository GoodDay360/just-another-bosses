//! Rot Bargain: the Rotting Villager holds out a blackened emerald and offers its target a
//! bargain.
//!
//! A sickly-green disc is drawn at the target's feet (tracking until it locks, pale white-green
//! for the last ticks) with the rotten emerald hovering over it. When it closes, everyone inside
//! takes **soul** damage — armor and shields don't help a hex — and is left with Poison and
//! Slowness for a few seconds. Step out of the marked disc.
use mod_api::{ActiveEffect, ServerHost};

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::hit::{self, BAD, LOCK};
use super::{NAME, REACH};

pub const CONFIG: &str = "\
[rot_bargain]
# Rot Bargain: a marked disc at the target; soul damage and a hex (Poison + Slowness) inside it.
damage = 9.0
radius = 2.6
hex_seconds = 4.0
";

struct Settings {
    damage: f32,
    radius: f64,
    hex_seconds: f64,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            damage: v.ranged("rot_bargain.damage", 9.0, 0.0, 1000.0) as f32,
            radius: v.ranged("rot_bargain.radius", 2.6, 0.5, 10.0),
            hex_seconds: v.ranged("rot_bargain.hex_seconds", 4.0, 0.5, 30.0),
        }
    }
}

const CUE: Score = &[
    hit(0, "entity.zombie_villager.ambient", 0.55, 3.5),
    hit(0, "block.brewing_stand.brew", 0.6, 3.0),
    roll(4, "block.soul_sand.break", 0.65, 2.0, 3, 3, 0.05),
];
const CLOSE: Score = &[
    hit(0, "entity.witch.throw", 0.6, 3.5),
    hit(0, "entity.zombie_villager.hurt", 0.7, 3.0),
    roll(2, "particle.soul_escape", 0.6, 2.5, 3, 2, 0.1),
];

enum Step {
    Wind {
        left: i32,
        spot: P,
    },
    Leave {
        left: i32,
    },
}

pub struct RotBargain {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    prop: Option<Prop>,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl RotBargain {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>) -> Option<Self> {
        let me = cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let k = hit::bulk(cx);
        let spot = cx.ground_below(shape::up(aim, 0.6), 2.0, 8.0).unwrap_or(aim);
        let wind = tell::windup(rng, 20, 6, 0.25).max(LOCK + 2);
        let pose = Pose::sized(0.9 * k as f32).turned(shape::quat([0.0, 1.0, 0.0], 0.4));
        let prop = Prop::spawn(
            cx.host,
            cx.dimension,
            Body::Item("minecraft:emerald"),
            shape::up(spot, 1.4),
            [0.0, 0.0],
            pose,
            Style::glowing(BAD as i32).glide(3),
        );
        let mut bargain = Self {
            settings: Settings::load(),
            k,
            focus,
            prop,
            step: Step::Wind { left: wind, spot },
            sound: Vec::new(),
            tick: 0,
        };
        bargain.sound.push((shape::up(me, 1.4 * k), Playing::new(CUE)));
        Some(bargain)
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for RotBargain {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let k = self.k;
        let radius = self.settings.radius * k;
        let step = std::mem::replace(&mut self.step, Step::Leave { left: 1 });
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
                // The rotten emerald hovers over the mark, turning and growing as it locks.
                if let Some(prop) = &mut self.prop {
                    let bob = (self.tick as f64 * 0.2).sin() * 0.08;
                    prop.glide(cx.host, shape::up(spot, 1.4 + bob), Some([self.tick as f32 * 4.0, 0.0]));
                    if locked && left == LOCK {
                        prop.pose(
                            cx.host,
                            Pose::sized(1.15 * k as f32)
                                .turned(shape::quat([0.3, 1.0, 0.2], 0.7)),
                            6,
                            Tier::Show,
                        );
                    }
                }
                if left == LOCK {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::dust(0xE6FFD0, 1.4).spread(0.4, 0.6, 0.4).count(4),
                        shape::up(spot, 1.2),
                        Tier::Danger,
                    );
                    crate::common::cine::sound::play(
                        cx.host,
                        cx.level,
                        "block.respawn_anchor.charge",
                        shape::up(spot, 0.6),
                        1.6,
                        0.6,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    let blow = Blow::new(self.settings.damage, Kind::Soul);
                    let outcome = hit::disc_hit(cx, spot, radius, 2.6 * k, blow);
                    let hex_ticks = (self.settings.hex_seconds * 20.0).round() as i32;
                    let poison_key = cx.host.effect_key("minecraft:poison");
                    let slow_key = cx.host.effect_key("minecraft:slowness");
                    for victim in &outcome.struck {
                        if let Some(living) = cx.host.living(*victim) {
                            if let Some(poison) = poison_key {
                                living.add_effect(
                                    cx.host,
                                    &ActiveEffect::new(poison, hex_ticks, 0, false, true, true),
                                );
                            }
                            if let Some(slowness) = slow_key {
                                living.add_effect(
                                    cx.host,
                                    &ActiveEffect::new(slowness, hex_ticks, 0, false, true, true),
                                );
                            }
                        }
                    }
                    let center = shape::up(spot, 1.0);
                    impact::flash(cx.host, cx.level, center, 0xB6E89A, Tier::Show);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Witch).spread(radius * 0.5, 0.7, radius * 0.5).speed(0.08).count(22),
                        center,
                        Tier::Show,
                    );
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Soul).spread(radius * 0.4, 0.5, radius * 0.4).speed(0.05).count(12),
                        center,
                        Tier::Show,
                    );
                    self.sound.push((center, Playing::new(CLOSE)));
                    if let Some(prop) = self.prop.take() {
                        prop.remove(cx.host);
                    }
                    self.step = Step::Leave { left: 10 };
                } else {
                    self.step = Step::Wind {
                        left: left - 1,
                        spot,
                    };
                }
            }
            Step::Leave { left } => {
                if left <= 1 {
                    if let Some(prop) = self.prop.take() {
                        prop.remove(cx.host);
                    }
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
