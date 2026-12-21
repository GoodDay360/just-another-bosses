//! Plague Cloud: the Rotting Villager doubles over and breathes a cloud of rot onto a marked
//! disc.
//!
//! The disc is drawn at the target (tracking, then locked). When it settles it becomes a
//! lingering cloud — swirling sick-green rings and witch smoke, drawn for as long as it lasts.
//! Everyone standing inside takes **soul** damage in pulses every `pulse_ticks` ticks: armor and
//! shields don't help, stepping out of the drawn cloud does. It lingers for a couple of seconds
//! only; after that it thins and is gone.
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
[plague_cloud]
# Plague Cloud: a lingering rot cloud on a marked disc; soul damage in pulses while inside.
damage = 4.0
radius = 2.2
cloud_seconds = 2.6
pulse_ticks = 15
";

struct Settings {
    damage: f32,
    radius: f64,
    cloud: i32,
    pulse: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            damage: v.ranged("plague_cloud.damage", 4.0, 0.0, 500.0) as f32,
            radius: v.ranged("plague_cloud.radius", 2.2, 0.5, 10.0),
            cloud: (v.ranged("plague_cloud.cloud_seconds", 2.6, 0.5, 20.0) * 20.0) as i32,
            pulse: v.ranged("plague_cloud.pulse_ticks", 15.0, 4.0, 100.0) as i32,
        }
    }
}

const PUFF: Look = Look::dust(0x6E9E44, 1.3);
const CLOUD: Look = Look::dust(0x5E8C3A, 1.5);

const CUE: Score = &[
    hit(0, "entity.zombie_villager.ambient", 0.55, 3.5),
    hit(0, "block.brewing_stand.brew", 0.65, 3.0),
    roll(4, "entity.zombie_villager.hurt", 0.65, 2.5, 2, 5, -0.04),
];
const BREATH: Score = &[
    hit(0, "entity.zombie_villager.ambient", 0.5, 3.5),
    hit(0, "entity.witch.throw", 0.6, 2.5),
    roll(2, "particle.soul_escape", 0.6, 2.2, 3, 4, 0.06),
];

enum Step {
    Wind {
        left: i32,
        spot: P,
    },
    Cloud {
        left: i32,
    },
}

pub struct PlagueCloud {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    spot: P,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl PlagueCloud {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>) -> Option<Self> {
        cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let spot = cx.ground_below(shape::up(aim, 0.6), 2.0, 8.0).unwrap_or(aim);
        let wind = tell::windup(rng, 18, 6, 0.2).max(LOCK + 2);
        let mut cloud = Self {
            settings,
            k,
            focus,
            spot,
            step: Step::Wind { left: wind, spot },
            sound: Vec::new(),
            tick: 0,
        };
        let at = cx.position().unwrap_or(spot);
        cloud
            .sound
            .push((shape::up(at, 1.2 * k), Playing::new(CUE)));
        Some(cloud)
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for PlagueCloud {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let k = self.k;
        let radius = self.settings.radius * k;
        let step = std::mem::replace(&mut self.step, Step::Cloud { left: 1 });
        match step {
            Step::Wind { left, mut spot } => {
                let locked = left <= LOCK;
                if !locked
                    && let Some(aim) = cx.aim_at(self.focus, REACH * 1.5)
                {
                    spot = cx.ground_below(shape::up(aim, 0.6), 2.0, 8.0).unwrap_or(aim);
                }
                self.spot = spot;
                let pts = hit::disc_points(spot, radius);
                hit::danger(cx, &pts, locked);
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "entity.zombie_villager.hurt",
                        shape::up(spot, 0.8),
                        1.8,
                        0.7,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    // The breath hits the mark: the cloud blooms.
                    self.spot = spot;
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Witch).spread(radius * 0.5, 0.5, radius * 0.5).speed(0.05).count(18),
                        shape::up(spot, 0.6),
                        Tier::Show,
                    );
                    self.sound.push((shape::up(spot, 0.8), Playing::new(BREATH)));
                    self.step = Step::Cloud {
                        left: self.settings.cloud.max(4),
                    };
                } else {
                    self.step = Step::Wind { left: left - 1, spot };
                }
            }
            Step::Cloud { left } => {
                let spot = self.spot;
                let ground = shape::up(spot, 0.14);
                // The cloud's edge and its turning inner smoke.
                let mut pts = shape::ring(ground, radius, 30, 0.0);
                pts.extend(shape::ring(ground, radius * 0.62, 20, self.tick as f64 * 0.1));
                pts.extend(shape::ring(ground, radius * 0.28, 12, -self.tick as f64 * 0.16));
                look::draw(cx.host, cx.level, &CLOUD, &pts, Tier::Danger);
                if self.tick % 2 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Witch).spread(radius * 0.45, 0.35, radius * 0.45).speed(0.02).count(4),
                        shape::up(spot, 0.5),
                        Tier::Ambient,
                    );
                    look::puff(
                        cx.host,
                        cx.level,
                        &PUFF.spread(radius * 0.5, 0.2, radius * 0.5).count(2),
                        shape::up(spot, 0.2),
                        Tier::Ambient,
                    );
                }
                // Pulses on the first tick and then every `pulse_ticks`.
                let pulse = self.settings.pulse.max(4);
                let phase = (self.settings.cloud.max(4) - left) % pulse;
                if phase == 0 {
                    let blow = Blow::new(self.settings.damage, Kind::Soul).push(0.0, 0.0);
                    let outcome = hit::disc_hit(cx, spot, radius, 2.4 * k, blow);
                    if outcome.landed {
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::Soul).spread(radius * 0.4, 0.4, radius * 0.4).speed(0.05).count(8),
                            shape::up(spot, 0.8),
                            Tier::Show,
                        );
                    }
                }
                if left <= 1 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Poof).spread(radius * 0.5, 0.4, radius * 0.5).speed(0.04).count(10),
                        shape::up(spot, 0.5),
                        Tier::Show,
                    );
                    self.tick_sounds(cx);
                    return Progress::Done;
                }
                self.step = Step::Cloud { left: left - 1 };
            }
        }
        self.tick_sounds(cx);
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
