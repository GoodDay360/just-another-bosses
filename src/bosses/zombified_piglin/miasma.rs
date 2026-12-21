//! Grave Miasma: the Wrathful Dead exhales the rot of the place it died onto a marked circle.
//!
//! The circle tracks the target until it locks (wrath red, then pale locked), then lingers as a
//! cloud of grave miasma for `cloud_seconds`: every `pulse_ticks` it deals **soul** damage
//! (armor and shields don't help) and withers those standing in it. The cloud is drawn the
//! whole time — leave it.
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
use super::{NAME, REACH};

pub const CONFIG: &str = "\
[grave_miasma]
# Grave Miasma: a lingering soul cloud on a marked circle; pulses damage and Wither while inside.
damage = 3.0
radius = 2.2
cloud_seconds = 2.4
pulse_ticks = 12
wither_ticks = 40
wind_up_ticks = 22
wind_up_jitter = 6
";

struct Settings {
    damage: f32,
    radius: f64,
    cloud: i32,
    pulse: i32,
    wither: i32,
    wind: i32,
    jitter: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            damage: v.ranged("grave_miasma.damage", 3.0, 0.0, 500.0) as f32,
            radius: v.ranged("grave_miasma.radius", 2.2, 0.5, 8.0),
            cloud: (v.ranged("grave_miasma.cloud_seconds", 2.4, 0.5, 20.0) * 20.0) as i32,
            pulse: v.ranged("grave_miasma.pulse_ticks", 12.0, 4.0, 80.0) as i32,
            wither: v.ranged("grave_miasma.wither_ticks", 40.0, 0.0, 400.0) as i32,
            wind: v.ranged("grave_miasma.wind_up_ticks", 22.0, 4.0, 200.0) as i32,
            jitter: v.ranged("grave_miasma.wind_up_jitter", 6.0, 0.0, 100.0) as i32,
        }
    }
}

const MIASMA: Look = Look::dust(0x6E3A2A, 1.4);
const MIASMA_SOUL: Look = Look::of(Pt::Soul).spread(0.2, 0.3, 0.2).count(1);

const CUE: Score = &[
    hit(0, "entity.zombified_piglin.ambient", 0.55, 3.5),
    hit(0, "entity.warden.heartbeat", 0.6, 3.5),
    roll(4, "block.soul_sand.break", 0.6, 2.5, 3, 4, 0.05),
];
const BLOOM: Score = &[
    hit(0, "block.soul_sand.place", 0.55, 3.0),
    hit(0, "entity.zombified_piglin.ambient", 0.6, 3.0),
    roll(2, "particle.soul_escape", 0.6, 2.5, 3, 4, 0.05),
];

enum Step {
    Wind {
        left: i32,
        spot: P,
    },
    Cloud {
        left: i32,
        spot: P,
    },
}

pub struct GraveMiasma {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl GraveMiasma {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>) -> Option<Self> {
        cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let spot = cx.ground_below(shape::up(aim, 0.6), 2.0, 8.0).unwrap_or(aim);
        let wind = tell::windup(rng, settings.wind, settings.jitter, 0.2).max(LOCK + 2);
        let me = cx.position().unwrap_or(aim);
        let mut miasma = Self {
            settings,
            k,
            focus,
            step: Step::Wind { left: wind, spot },
            sound: Vec::new(),
            tick: 0,
        };
        miasma
            .sound
            .push((shape::up(me, 1.2 * k), Playing::new(CUE)));
        Some(miasma)
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for GraveMiasma {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let k = self.k;
        let radius = self.settings.radius * k;
        let step = std::mem::replace(&mut self.step, Step::Cloud { left: 1, spot: [0.0; 3] });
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
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.soul_sand.place",
                        shape::up(spot, 0.5),
                        1.8,
                        0.6,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    self.sound
                        .push((shape::up(spot, 0.6), Playing::new(BLOOM)));
                    self.step = Step::Cloud {
                        left: self.settings.cloud.max(4),
                        spot,
                    };
                } else {
                    self.step = Step::Wind { left: left - 1, spot };
                }
            }
            Step::Cloud { left, spot } => {
                let total = self.settings.cloud.max(4);
                let ground = shape::up(spot, 0.14);
                let mut pts = shape::ring(ground, radius, 28, self.tick as f64 * 0.08);
                pts.extend(shape::ring(ground, radius * 0.6, 18, -self.tick as f64 * 0.12));
                look::draw(cx.host, cx.level, &MIASMA, &pts, Tier::Danger);
                if self.tick % 2 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &MIASMA_SOUL.spread(radius * 0.5, 0.3, radius * 0.5).speed(0.03).count(4),
                        shape::up(spot, 0.4),
                        Tier::Ambient,
                    );
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Witch).spread(radius * 0.45, 0.3, radius * 0.45).count(3),
                        shape::up(spot, 0.5),
                        Tier::Ambient,
                    );
                }
                let pulse = self.settings.pulse.max(4);
                if (total - left) % pulse == 0 {
                    let blow = Blow::new(self.settings.damage, Kind::Soul);
                    let outcome = hit::disc_hit(cx, spot, radius, 2.4 * k, blow);
                    let wither_key = cx.host.effect_key("minecraft:wither");
                    for victim in &outcome.struck {
                        if self.settings.wither > 0
                            && let (Some(key), Some(living)) = (wither_key, cx.host.living(*victim))
                        {
                            living.add_effect(
                                cx.host,
                                &ActiveEffect::new(key, self.settings.wither, 0, false, true, true),
                            );
                        }
                    }
                }
                if left <= 1 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Poof).spread(radius * 0.5, 0.4, radius * 0.5).count(10),
                        shape::up(spot, 0.4),
                        Tier::Show,
                    );
                    self.tick_sounds(cx);
                    return Progress::Done;
                }
                self.step = Step::Cloud { left: left - 1, spot };
            }
        }
        self.tick_sounds(cx);
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
