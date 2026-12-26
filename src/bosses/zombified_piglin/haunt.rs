//! Butcher's Haunt: the Wrathful Dead's spectral golden swords circle it, then dive one after
//! another onto the ground under its prey.
//!
//! When it starts, `count` spectral blades (4 below half health) rise and orbit the Wrathful
//! Dead. Each blade in turn hovers over a marked circle under the prey (wrath red while it
//! still tracks, pale locked for the last ticks), then plunges onto it: physical damage
//! (blockable) and a shove. Step off the mark before the blade lands; after the last one it
//! settles for a moment — the opening.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::Debris;
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::hit::{self, GLOW, LOCK};
use super::{NAME, REACH};

pub const CONFIG: &str = "\
[butchers_haunt]
# Spectral golden swords circle him, then dive one by one at marked ground under the prey.
damage = 10.5
push = 0.7
lift = 0.3
radius = 1.5
count = 3
count_low = 4
aim_ticks = 13
aim_jitter = 5
fall_ticks = 7
spacing_ticks = 7
settle_ticks = 10
";

struct Settings {
    damage: f32,
    push: f64,
    lift: f64,
    radius: f64,
    count: usize,
    aim: i32,
    jitter: i32,
    fall: i32,
    spacing: i32,
    settle: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        Self {
            damage: v.ranged("butchers_haunt.damage", 10.5, 0.0, 1000.0) as f32,
            push: v.ranged("butchers_haunt.push", 0.7, 0.0, 10.0),
            lift: v.ranged("butchers_haunt.lift", 0.3, 0.0, 4.0),
            radius: v.ranged("butchers_haunt.radius", 1.5, 0.4, 8.0),
            count: if enraged {
                v.ranged("butchers_haunt.count_low", 4.0, 1.0, 6.0) as usize
            } else {
                v.ranged("butchers_haunt.count", 3.0, 1.0, 6.0) as usize
            },
            aim: v.ranged("butchers_haunt.aim_ticks", 13.0, 4.0, 200.0) as i32,
            jitter: v.ranged("butchers_haunt.aim_jitter", 5.0, 0.0, 100.0) as i32,
            fall: v.ranged("butchers_haunt.fall_ticks", 7.0, 2.0, 60.0) as i32,
            spacing: v.ranged("butchers_haunt.spacing_ticks", 7.0, 0.0, 60.0) as i32,
            settle: v.ranged("butchers_haunt.settle_ticks", 10.0, 2.0, 60.0) as i32,
        }
    }
}

const CUE: Score = &[
    hit(0, "entity.zombified_piglin.ambient", 0.6, 4.0),
    hit(0, "block.soul_sand.place", 0.65, 3.5),
    roll(3, "block.soul_sand.step", 0.7, 2.5, 3, 4, 0.06),
    hit(12, "entity.player.attack.sweep", 0.65, 2.2),
];
const LAND: Score = &[
    hit(0, "entity.player.attack.sweep", 0.6, 4.5),
    hit(0, "entity.zombie.attack_iron_door", 0.6, 3.0),
    roll(2, "block.soul_sand.break", 0.6, 2.5, 2, 3, -0.05),
];

enum Step {
    Aim {
        index: usize,
        left: i32,
        total: i32,
        spot: P,
        warned: bool,
    },
    Fall {
        index: usize,
        t: i32,
        total: i32,
        spot: P,
    },
    Gap {
        next: usize,
        left: i32,
    },
    Settle {
        left: i32,
    },
}

pub struct ButchersHaunt {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    blades: Vec<Option<Prop>>,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl ButchersHaunt {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
    ) -> Option<Self> {
        let me = cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load(enraged);
        let spot = cx
            .ground_below(shape::up(aim, 0.6), 2.0, 8.0)
            .unwrap_or(aim);
        let total = tell::windup(rng, settings.aim, settings.jitter, 0.2).max(LOCK + 2);
        // The spectral blades rise around him.
        let n = settings.count.max(1);
        let mut blades = Vec::with_capacity(n);
        for i in 0..n {
            let a = i as f64 / n as f64 * std::f64::consts::TAU;
            let at = [
                me[0] + a.cos() * 2.0 * k,
                me[1] + 2.6 * k,
                me[2] + a.sin() * 2.0 * k,
            ];
            blades.push(Prop::spawn(
                cx.host,
                cx.dimension,
                Body::Item("minecraft:golden_sword"),
                at,
                [0.0, 0.0],
                Pose::sized(1.35),
                Style::glowing(GLOW).glide(2),
            ));
        }
        let mut haunt = Self {
            settings,
            k,
            focus,
            blades,
            step: Step::Aim {
                index: 0,
                left: total,
                total,
                spot,
                warned: false,
            },
            sound: Vec::new(),
            tick: 0,
        };
        haunt
            .sound
            .push((shape::up(me, 1.6 * k), Playing::new(CUE)));
        Some(haunt)
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }

    /// Places the blade that is currently aiming or diving.
    fn place_blade(&self, cx: &mut Ctx<'_>, index: usize, at: P, yaw: f32) {
        if let Some(Some(prop)) = self.blades.get(index) {
            prop.glide(cx.host, at, Some([yaw, 0.0]));
        }
    }

    fn orbit(&mut self, cx: &mut Ctx<'_>, active: Option<usize>) {
        let Some(me) = cx.position() else { return };
        let n = self.blades.len().max(1);
        let k = self.k;
        for i in 0..self.blades.len() {
            if Some(i) == active {
                continue;
            }
            let a = self.tick as f64 * 0.13 + i as f64 / n as f64 * std::f64::consts::TAU;
            let bob = ((self.tick as f64 * 0.2) + i as f64).sin() * 0.14;
            let at = [
                me[0] + a.cos() * 2.0 * k,
                me[1] + (2.6 + bob) * k,
                me[2] + a.sin() * 2.0 * k,
            ];
            let yaw = a.to_degrees() as f32 + 90.0;
            if let Some(Some(prop)) = self.blades.get(i) {
                prop.glide(cx.host, at, Some([yaw, 0.0]));
            }
        }
    }

    fn next_mark(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Option<P> {
        let previous = self.focus;
        let picked = cx.pick_target(rng, REACH, previous);
        if let Some(entity) = picked {
            self.focus = Some(entity.id());
        }
        let aim = match picked.and_then(|entity| entity.position(&*cx.host)) {
            Some(at) => Some(at),
            None => cx.aim_at(self.focus, REACH),
        }?;
        Some(
            cx.ground_below(shape::up(aim, 0.6), 2.0, 8.0)
                .unwrap_or(aim),
        )
    }
}

impl Attack for ButchersHaunt {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        let k = self.k;
        let radius = self.settings.radius * k;
        let step = std::mem::replace(&mut self.step, Step::Settle { left: 1 });
        match step {
            Step::Aim {
                index,
                left,
                total,
                mut spot,
                mut warned,
            } => {
                let locked = left <= LOCK;
                if !locked
                    && let Some(aim) = cx.aim_at(self.focus, REACH * 1.5)
                {
                    spot = cx
                        .ground_below(shape::up(aim, 0.6), 2.0, 8.0)
                        .unwrap_or(aim);
                }
                let pts = hit::disc_points(spot, radius);
                hit::danger(cx, &pts, locked);
                self.orbit(cx, Some(index));
                let yaw = cx
                    .position()
                    .map(|me| shape::flat_dir(me, spot))
                    .map(shape::yaw_of)
                    .unwrap_or(0.0);
                self.place_blade(cx, index, shape::up(spot, 4.6), yaw);
                if !warned && left <= LOCK {
                    warned = true;
                    sound::play(
                        cx.host,
                        cx.level,
                        "entity.zombified_piglin.angry",
                        shape::up(spot, 0.8),
                        1.9,
                        0.85,
                        Tier::Danger,
                    );
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::SmallFlame).spread(0.5, 0.2, 0.5).count(6),
                        shape::up(spot, 0.4),
                        Tier::Show,
                    );
                }
                if left <= 1 {
                    self.step = Step::Fall {
                        index,
                        t: 0,
                        total: self.settings.fall.max(2),
                        spot,
                    };
                } else {
                    self.step = Step::Aim {
                        index,
                        left: left - 1,
                        total,
                        spot,
                        warned,
                    };
                }
            }
            Step::Fall {
                index,
                t,
                total,
                spot,
            } => {
                let pts = hit::disc_points(spot, radius);
                hit::danger(cx, &pts, true);
                let p = ((t + 1) as f64 / total.max(1) as f64).clamp(0.0, 1.0);
                let height = 4.6 * (1.0 - p) + 0.45;
                self.orbit(cx, Some(index));
                if let Some(me) = cx.position() {
                    let yaw = shape::yaw_of(shape::flat_dir(me, spot));
                    self.place_blade(cx, index, shape::up(spot, height), yaw);
                }
                if t + 1 >= total {
                    let blow = Blow::new(self.settings.damage, Kind::Physical)
                        .push(self.settings.push, self.settings.lift);
                    hit::disc_hit(cx, spot, radius, 2.6 * k, blow);
                    let center = shape::up(spot, 0.6);
                    impact::flash(cx.host, cx.level, center, 0xFFD6C9, Tier::Show);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Crit).spread(radius * 0.4, 0.4, radius * 0.4).speed(0.08).count(10),
                        center,
                        Tier::Show,
                    );
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::SmallFlame).spread(radius * 0.35, 0.3, radius * 0.35).speed(0.05).count(8),
                        center,
                        Tier::Show,
                    );
                    Debris::burst(cx.host, cx.dimension, "minecraft:soul_sand", shape::up(spot, 0.3), 4, 0.45, 0.26, rng);
                    sound::play(
                        cx.host,
                        cx.level,
                        "entity.player.attack.sweep",
                        center,
                        3.0,
                        0.65,
                        Tier::Danger,
                    );
                    self.sound.push((center, Playing::new(LAND)));
                    if let Some(Some(prop)) = self.blades.get_mut(index) {
                        prop.remove(cx.host);
                    }
                    if let Some(slot) = self.blades.get_mut(index) {
                        *slot = None;
                    }
                    let next = index + 1;
                    if next < self.blades.len() {
                        if self.settings.spacing > 0 {
                            self.step = Step::Gap {
                                next,
                                left: self.settings.spacing,
                            };
                        } else if let Some(spot) = self.next_mark(cx, rng) {
                            let total = tell::windup(rng, self.settings.aim, self.settings.jitter, 0.2).max(LOCK + 2);
                            self.step = Step::Aim {
                                index: next,
                                left: total,
                                total,
                                spot,
                                warned: false,
                            };
                        } else {
                            self.step = Step::Settle {
                                left: self.settings.settle.max(2),
                            };
                        }
                    } else {
                        self.step = Step::Settle {
                            left: self.settings.settle.max(2),
                        };
                    }
                } else {
                    self.step = Step::Fall {
                        index,
                        t: t + 1,
                        total,
                        spot,
                    };
                }
            }
            Step::Gap { next, left } => {
                self.orbit(cx, None);
                if left <= 1 {
                    if let Some(spot) = self.next_mark(cx, rng) {
                        let total = tell::windup(rng, self.settings.aim, self.settings.jitter, 0.2).max(LOCK + 2);
                        self.step = Step::Aim {
                            index: next,
                            left: total,
                            total,
                            spot,
                            warned: false,
                        };
                    } else {
                        self.step = Step::Settle {
                            left: self.settings.settle.max(2),
                        };
                    }
                } else {
                    self.step = Step::Gap {
                        next,
                        left: left - 1,
                    };
                }
            }
            Step::Settle { left } => {
                self.orbit(cx, None);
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

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for slot in &mut self.blades {
            if let Some(prop) = slot.take() {
                prop.remove(host);
            }
        }
    }
}
