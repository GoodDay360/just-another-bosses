//! Sand Tomb (second wind only): the Dune Husk clenches his fist and the ground under his
//! target opens into three pits of sand.
//!
//! The pits are marked, tracked until they lock (ochre to bleached), and erupt one after the
//! other in quick succession: a burst of sand and sandstone, physical damage and a hard drain.
//! What is left is **quicksand** for a couple of seconds — standing in a pit does not hurt, but
//! it slows you and wicks moisture out of you by the second. Step out of the marked ground.
//! Physical on the eruption; the quicksand only slows and drains.
use mod_api::{ActiveEffect, ServerHost};

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Spikes};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::hit::{self, LOCK, SAND};
use super::thirst;
use super::{NAME, REACH};

pub const CONFIG: &str = "\
[sand_tomb]
# Sand Tomb (second wind): three marked pits that erupt in turn, then a short quicksand well.
damage = 12.0
erupt_drain = 18.0
# Moisture taken per second while standing in a pit's quicksand.
drain_per_second = 12.0
pits = 3
radius = 1.75
quicksand_ticks = 44
";

struct Settings {
    damage: f32,
    erupt_drain: f32,
    drain_per_second: f32,
    pits: usize,
    radius: f64,
    quicksand: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            damage: v.ranged("sand_tomb.damage", 12.0, 0.0, 1000.0) as f32,
            erupt_drain: v.ranged("sand_tomb.erupt_drain", 18.0, 0.0, 200.0) as f32,
            drain_per_second: v.ranged("sand_tomb.drain_per_second", 12.0, 0.0, 200.0) as f32,
            pits: v.ranged("sand_tomb.pits", 3.0, 1.0, 5.0) as usize,
            radius: v.ranged("sand_tomb.radius", 1.75, 0.5, 5.0),
            quicksand: v.ranged("sand_tomb.quicksand_ticks", 44.0, 10.0, 200.0) as i32,
        }
    }
}

const CUE: Score = &[
    hit(0, "entity.husk.ambient", 0.45, 4.0),
    hit(0, "block.sand.break", 0.5, 3.0),
    roll(4, "block.soul_sand.break", 0.5, 2.0, 3, 6, 0.06),
    hit(12, "item.goat_horn.sound.6", 0.55, 3.5),
];
const ERUPT: Score = &[
    hit(0, "block.sand.break", 0.45, 3.5),
    hit(0, "item.mace.smash_ground", 0.6, 3.0),
    hit(1, "block.suspicious_sand.break", 0.5, 2.0),
];
const ERUPT_ONE: &[crate::common::cine::sound::Note] = &[
    hit(0, "block.sand.break", 0.5, 3.0),
    hit(0, "entity.husk.step", 0.5, 2.5),
];

/// Ticks between one pit's eruption and the next.
const STAGGER: i32 = 3;
/// Slowness amplifier in quicksand (1 = Slowness II).
const MUD_SLOW: i32 = 1;

enum Step {
    Wind {
        left: i32,
        locked: bool,
        aim: P,
        dir: [f64; 2],
    },
    Erupt {
        t: i32,
    },
    Well {
        left: i32,
    },
}

pub struct SandTomb {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    pits: Vec<P>,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl SandTomb {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>) -> Option<Self> {
        let me = cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let k = hit::bulk(cx);
        let dir = shape::flat_dir(me, aim);
        let wind = tell::windup(rng, 17, 5, 0.25).max(LOCK + 2);
        let mut tomb = Self {
            settings: Settings::load(),
            k,
            focus,
            pits: Vec::new(),
            step: Step::Wind {
                left: wind,
                locked: false,
                aim,
                dir,
            },
            sound: Vec::new(),
            tick: 0,
        };
        tomb.sound.push((shape::up(me, 1.3 * k), Playing::new(CUE)));
        tomb.layout(cx, aim, dir);
        Some(tomb)
    }

    /// Places the pits around the aimed spot: one under the target and the rest fanned to its
    /// sides, each on its own ground height.
    fn layout(&mut self, cx: &Ctx<'_>, aim: P, dir: [f64; 2]) {
        let n = self.settings.pits.max(1);
        let k = self.k;
        let side = [-dir[1], dir[0]];
        let offset = 2.4 * k;
        let ground_at = |x: f64, z: f64, y: f64| -> P {
            cx.ground_below([x, y + 1.5, z], 3.0, 6.0)
                .unwrap_or([x, y, z])
        };
        let mut pits = Vec::with_capacity(n);
        let center = ground_at(aim[0], aim[2], aim[1]);
        if n == 1 {
            pits.push(center);
        } else {
            for i in 0..n {
                // Spread around the aim: the middle pit on the target, the others fanned out.
                let step = (i as f64 - (n as f64 - 1.0) / 2.0).round() as i64;
                let step = step.clamp(-2, 2) as f64;
                let x = center[0] + side[0] * offset * step;
                let z = center[2] + side[1] * offset * step;
                pits.push(ground_at(x, z, center[1]));
            }
        }
        self.pits = pits;
    }

    fn draw_pit(&self, cx: &mut Ctx<'_>, i: usize, left: i32, total: i32) {
        let k = self.k;
        let radius = self.settings.radius * k;
        let ground = shape::up(self.pits[i], 0.12);
        let frac = 1.0 - left as f64 / total.max(1) as f64;
        let mut pts = shape::ring(ground, radius, 22, 0.0);
        pts.extend(shape::ring(
            ground,
            (radius * frac.max(0.0)).max(0.25),
            ((18.0 * frac) as usize + 4).min(18),
            self.tick as f64 * 0.12 + i as f64,
        ));
        hit::danger(cx, &pts, left <= LOCK);
    }

    fn erupt(&self, cx: &mut Ctx<'_>, rng: &mut Rng, i: usize) {
        let k = self.k;
        let at = self.pits[i];
        let radius = self.settings.radius * k;
        let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.55, 0.35);
        let outcome = hit::disc_hit(cx, at, radius, 2.6 * k, blow);
        for victim in &outcome.struck {
            thirst::drain(cx, *victim, self.settings.erupt_drain);
        }
        Spikes::erupt(
            cx.host,
            cx.dimension,
            "minecraft:sand",
            &[shape::up(at, 0.05)],
            (1.1 * k) as f32,
            (0.8 * k) as f32,
            5,
            8,
            7,
            rng,
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(at, 3.6 * k, 0.55 * k, 4, 6, SAND),
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Poof).spread(radius * 0.6, 0.3, radius * 0.6).speed(0.08).count(10),
            shape::up(at, 0.4),
            Tier::Show,
        );
    }

    fn quicksand(&self, cx: &mut Ctx<'_>) {
        let k = self.k;
        let radius = self.settings.radius * k;
        for (i, pit) in self.pits.iter().enumerate() {
            // Swirling sand rings: the pit is still open.
            let ground = shape::up(*pit, 0.1);
            let ring = shape::ring(ground, radius * 0.75, 14, self.tick as f64 * 0.18 + i as f64);
            look::draw(cx.host, cx.level, &SAND, &ring, Tier::Danger);
            // Slow and drain whoever is standing in it.
            let victims: Vec<mod_api::EntityRef> = strike::within(cx, *pit, radius, 2.6 * k)
                .into_iter()
                .map(|(entity, _)| entity)
                .collect();
            if victims.is_empty() {
                continue;
            }
            let amount = self.settings.drain_per_second * 0.5;
            let slow_key = cx.host.effect_key("minecraft:slowness");
            for entity in victims {
                thirst::drain(cx, entity, amount);
                if let (Some(key), Some(living)) = (slow_key, cx.host.living(entity)) {
                    let effect = ActiveEffect::new(key, 25, MUD_SLOW, false, true, true);
                    living.add_effect(cx.host, &effect);
                }
            }
        }
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for SandTomb {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        let Some(me) = cx.position() else {
            return Progress::Done;
        };
        let step = std::mem::replace(&mut self.step, Step::Well { left: 0 });
        match step {
            Step::Wind {
                left,
                mut locked,
                mut aim,
                mut dir,
            } => {
                if !locked {
                    if left > LOCK {
                        if let Some(target) = cx.aim_at(self.focus, REACH * 1.5) {
                            dir = shape::flat_dir(me, target);
                            aim = target;
                            self.layout(cx, aim, dir);
                        }
                    } else {
                        locked = true;
                    }
                }
                let total = STAGGER * self.settings.pits.saturating_sub(1) as i32 + LOCK + 2;
                let n = self.pits.len();
                for i in 0..n {
                    let own_left = left + i as i32 * STAGGER;
                    self.draw_pit(cx, i, own_left.max(1), total.max(own_left).max(1));
                }
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.sand.break",
                        shape::up(aim, 0.5),
                        2.0,
                        0.5,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    self.sound.push((shape::up(aim, 0.5), Playing::new(ERUPT)));
                    self.step = Step::Erupt { t: 0 };
                } else {
                    self.step = Step::Wind {
                        left: left - 1,
                        locked,
                        aim,
                        dir,
                    };
                }
            }
            Step::Erupt { t } => {
                let n = self.pits.len();
                let spread = STAGGER.max(1);
                for i in 0..n {
                    let when = i as i32 * spread;
                    if t == when {
                        self.erupt(cx, rng, i);
                        if let Some(pit) = self.pits.get(i) {
                            self.sound.push((shape::up(*pit, 0.3), Playing::new(ERUPT_ONE)));
                        }
                    } else if when > t {
                        let own_left = when - t;
                        self.draw_pit(cx, i, own_left, spread * n as i32);
                    }
                }
                let last = (n.saturating_sub(1) as i32) * spread;
                if t >= last {
                    self.step = Step::Well {
                        left: self.settings.quicksand,
                    };
                } else {
                    self.step = Step::Erupt { t: t + 1 };
                }
            }
            Step::Well { left } => {
                if left <= 1 {
                    self.tick_sounds(cx);
                    return Progress::Done;
                }
                if left % 10 == 0 {
                    self.quicksand(cx);
                }
                self.step = Step::Well { left: left - 1 };
            }
        }
        self.tick_sounds(cx);
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
