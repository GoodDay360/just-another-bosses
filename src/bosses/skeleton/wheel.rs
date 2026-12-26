//! Wheel: the Bonewright plants its feet and turns a wheel of arrow lanes around itself.
//!
//! Spokes of danger radiate from it at even angles, turning slowly while the wheel is still
//! being drawn (steel-grey) and stopping for the last ticks (moonlit white). Solid cover cuts a
//! spoke short where it meets it. When the wheel locks, every spoke looses at once: those in
//! the arrows' paths are cut, those in the gaps are safe. In its second wind it turns again —
//! a second, shorter beat rotated half a gap — so the gap you stood in is no longer a gap.
//! Physical, blockable.
use mod_api::ServerHost;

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
use super::{NAME, REACH};

pub const CONFIG: &str = "\
[wheel]
# Wheel: a spinning wheel of arrow lanes around the archer; stand in the gaps. Second wind turns
# it a second time, rotated half a gap. Radius and width in vanilla-humanoid units (x bulk).
damage = 13.0
second_damage = 11.0
spokes = 8
spokes_enraged = 10
radius = 4.25
half_width = 0.43
wind_up_ticks = 22
wind_up_jitter = 6
spin_degrees_per_tick = 2.0
second_beat_ticks = 12
";

struct Settings {
    damage: f32,
    second_damage: f32,
    spokes: usize,
    spokes_enraged: usize,
    radius: f64,
    half: f64,
    wind: i32,
    jitter: i32,
    spin: f64,
    second_beat: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            damage: v.ranged("wheel.damage", 13.0, 0.0, 500.0) as f32,
            second_damage: v.ranged("wheel.second_damage", 11.0, 0.0, 500.0) as f32,
            spokes: v.ranged("wheel.spokes", 8.0, 4.0, 16.0) as usize,
            spokes_enraged: v.ranged("wheel.spokes_enraged", 10.0, 4.0, 18.0) as usize,
            radius: v.ranged("wheel.radius", 4.25, 1.0, 8.0),
            half: v.ranged("wheel.half_width", 0.43, 0.1, 3.0),
            wind: v.ranged("wheel.wind_up_ticks", 22.0, 6.0, 200.0) as i32,
            jitter: v.ranged("wheel.wind_up_jitter", 6.0, 0.0, 100.0) as i32,
            spin: v.ranged("wheel.spin_degrees_per_tick", 2.0, 0.0, 30.0),
            second_beat: v.ranged("wheel.second_beat_ticks", 12.0, 2.0, 60.0) as i32,
        }
    }
}

const CUE: Score = &[
    hit(0, "entity.skeleton.ambient", 0.55, 3.5),
    roll(0, "item.crossbow.loading_start", 0.6, 2.5, 3, 5, 0.04),
    hit(14, "item.goat_horn.sound.6", 0.6, 3.5),
];
const FIRE: Score = &[
    hit(0, "entity.arrow.shoot", 0.8, 3.5),
    hit(0, "entity.skeleton.shoot", 0.75, 3.0),
    roll(1, "entity.arrow.shoot", 0.95, 2.5, 3, 1, 0.03),
];
const TURN_AGAIN: Score = &[
    hit(0, "entity.skeleton.hurt", 0.65, 3.5),
    hit(0, "block.bell.resonate", 0.6, 3.0),
];

fn spoke_dir(angle: f64, i: usize, n: usize) -> [f64; 2] {
    let a = angle + i as f64 / n.max(1) as f64 * std::f64::consts::TAU;
    [a.cos(), a.sin()]
}

enum Step {
    Wind {
        left: i32,
        angle: f64,
        lens: Option<Vec<f64>>,
    },
    SecondWind {
        left: i32,
        angle: f64,
        lens: Vec<f64>,
    },
    Leave {
        left: i32,
    },
}

pub struct Wheel {
    settings: Settings,
    k: f64,
    spokes: usize,
    me: P,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl Wheel {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, enraged: bool) -> Option<Self> {
        let me = cx.position()?;
        cx.aim_at(None, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let spokes = if enraged {
            settings.spokes_enraged
        } else {
            settings.spokes
        }
        .clamp(3, 18);
        let wind = tell::windup(rng, settings.wind, settings.jitter, 0.2).max(LOCK + 2);
        let angle = rng.unit() * std::f64::consts::TAU;
        let mut wheel = Self {
            settings,
            k,
            spokes,
            me,
            step: Step::Wind {
                left: wind,
                angle,
                lens: None,
            },
            sound: Vec::new(),
            tick: 0,
        };
        wheel
            .sound
            .push((shape::up(me, 1.6 * k), Playing::new(CUE)));
        Some(wheel)
    }

    fn lens(&self, cx: &Ctx<'_>, angle: f64) -> Vec<f64> {
        let half = self.settings.half * self.k;
        let max = self.settings.radius * self.k;
        (0..self.spokes)
            .map(|i| hit::trace_len(cx, self.me, spoke_dir(angle, i, self.spokes), max, half))
            .collect()
    }

    fn draw(&self, cx: &mut Ctx<'_>, angle: f64, lens: &[f64], locked: bool) {
        let half = self.settings.half * self.k;
        let mut pts: Vec<P> = Vec::new();
        for (i, len) in lens.iter().enumerate() {
            if *len < 0.5 {
                continue;
            }
            let dir = spoke_dir(angle, i, self.spokes);
            pts.extend(hit::lane_points(self.me, dir, *len, half));
        }
        hit::danger(cx, &pts, locked);
        // The wheel's rim, to read the gap between every pair of spokes.
        let rim = shape::ring(
            shape::up(self.me, 0.12),
            self.settings.radius * self.k * 0.98,
            28,
            angle,
        );
        hit::danger(cx, &rim, locked);
    }

    fn fire(&self, cx: &mut Ctx<'_>, angle: f64, lens: &[f64], damage: f32) {
        let k = self.k;
        let half = self.settings.half * k;
        let blow = Blow::new(damage, Kind::Physical).push(0.4, 0.2);
        for (i, len) in lens.iter().enumerate() {
            if *len < 0.5 {
                continue;
            }
            let dir = spoke_dir(angle, i, self.spokes);
            hit::lane_hit(cx, self.me, dir, *len, half, 2.6 * k, blow);
            let from = shape::up(shape::ahead(self.me, dir, 0.5), 1.2 * k);
            let to = shape::up(shape::ahead(self.me, dir, *len), 1.2 * k);
            let trail = shape::line(from, to, 10);
            look::draw(
                cx.host,
                cx.level,
                &Look::of(Pt::Crit).spread(0.12, 0.12, 0.12).count(2),
                &trail,
                Tier::Show,
            );
        }
        sound::play(
            cx.host,
            cx.level,
            "entity.arrow.shoot",
            shape::up(self.me, 1.2 * k),
            2.5,
            1.0,
            Tier::Danger,
        );
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for Wheel {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let k = self.k;
        let spin = self.settings.spin.to_radians();
        let step = std::mem::replace(&mut self.step, Step::Leave { left: 1 });
        match step {
            Step::Wind {
                left,
                mut angle,
                mut lens,
            } => {
                let locked = left <= LOCK;
                if !locked {
                    angle += spin;
                    if self.tick % 2 == 0 || lens.is_none() {
                        lens = Some(self.lens(cx, angle));
                    }
                }
                let lens_now = lens.clone().unwrap_or_else(|| self.lens(cx, angle));
                self.draw(cx, angle, &lens_now, locked);
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.bell.resonate",
                        shape::up(self.me, 1.4 * k),
                        1.6,
                        0.6,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    self.sound
                        .push((shape::up(self.me, 1.4 * k), Playing::new(FIRE)));
                    self.fire(cx, angle, &lens_now, self.settings.damage);
                    if self.settings.second_beat > 0 && cx.health_fraction() <= 0.5 {
                        self.sound
                            .push((shape::up(self.me, 1.4 * k), Playing::new(TURN_AGAIN)));
                        let next_angle = angle + std::f64::consts::PI / self.spokes as f64;
                        let next_lens = self.lens(cx, next_angle);
                        self.step = Step::SecondWind {
                            left: self.settings.second_beat.max(LOCK + 2),
                            angle: next_angle,
                            lens: next_lens,
                        };
                    } else {
                        self.step = Step::Leave { left: 12 };
                    }
                } else {
                    self.step = Step::Wind {
                        left: left - 1,
                        angle,
                        lens,
                    };
                }
            }
            Step::SecondWind { left, angle, lens } => {
                let locked = left <= LOCK;
                self.draw(cx, angle, &lens, locked);
                if left <= 1 {
                    self.sound
                        .push((shape::up(self.me, 1.4 * k), Playing::new(FIRE)));
                    self.fire(cx, angle, &lens, self.settings.second_damage);
                    self.step = Step::Leave { left: 12 };
                } else {
                    self.step = Step::SecondWind {
                        left: left - 1,
                        angle,
                        lens,
                    };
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
