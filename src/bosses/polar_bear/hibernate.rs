//! Hibernate: the Glacier Bear curls up and sleeps to heal — `heal_per_second` of its health
//! every second for about 4.5 s, its breathing slow and snowy. **Interrupt it:** any damage wakes
//! it at once — the healing stops and it lurches awake dazed for 1.5 s (the opening). Left to
//! sleep its fill, it wakes on its own (a short settle, no daze).
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::config;
use crate::common::rng::Rng;

use super::{cold, score, FROST, NAME};

pub const CONFIG: &str = "\
[hibernate]
# The bear sleeps to heal (heal_per_second of its health). Any damage wakes it at once: healing
# stops and it wakes dazed for wake_seconds (the opening).
hibernate_seconds = 4.5
wake_seconds = 1.5
heal_per_second = 1.5
heal_every_ticks = 10
";

const OPEN: Score = &[
    hit(0, "entity.polar_bear.ambient", 0.45, 4.5),
    hit(0, "entity.polar_bear.growl", 0.8, 3.5),
    roll(4, "block.snow.break", 0.8, 2.5, 2, 5, 0.05),
];
const WAKE: Score = &[
    hit(0, "entity.polar_bear.warning", 0.55, 4.5),
    hit(0, "entity.polar_bear.hurt", 0.8, 3.5),
    hit(2, "block.powder_snow.break", 0.7, 3.0),
];

#[derive(Clone, Copy)]
struct Settings {
    hibernate: i32,
    wake: i32,
    heal_per_sec: f32,
    heal_every: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let ticks = |key: &str, default: f64| -> i32 {
            (v.ranged(key, default, 0.1, 30.0) * 20.0).round() as i32
        };
        let hibernate = ticks("hibernate.hibernate_seconds", 4.5);
        Self {
            hibernate: if enraged { (hibernate as f64 * 0.9).round() as i32 } else { hibernate },
            wake: ticks("hibernate.wake_seconds", 1.5),
            heal_per_sec: v.ranged("hibernate.heal_per_second", 1.5, 0.0, 100.0) as f32,
            heal_every: v.ranged("hibernate.heal_every_ticks", 10.0, 2.0, 40.0) as i32,
        }
    }
}

enum Phase {
    Sleep { left: i32, heal_in: i32, last_health: f32 },
    Wake { left: i32 },
    Settle { left: i32 },
    Done,
}

pub struct Hibernate {
    settings: Settings,
    k: f64,
    tick: i32,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl Hibernate {
    pub fn start(
        cx: &mut Ctx<'_>,
        _rng: &mut Rng,
        _focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        cx.position()?;
        let health = cx.living.health(&*cx.host).unwrap_or(0.0);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        Some(Self {
            settings,
            k,
            tick: 0,
            phase: Phase::Sleep {
                left: settings.hibernate.max(10),
                heal_in: settings.heal_every,
                last_health: health,
            },
            sound,
        })
    }
}

impl Attack for Hibernate {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Sleep {
                left,
                mut heal_in,
                last_health,
            } => {
                let health = cx.living.health(&*cx.host).unwrap_or(last_health);
                if health < last_health - 0.001 {
                    // Interrupted: the sleep breaks and it lurches up dazed.
                    cold::set_ice_armor(false);
                    if let Some(feet) = cx.position() {
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::LargeSmoke).spread(0.9, 0.6, 0.9).speed(0.05).count(16),
                            shape::up(feet, 1.2 * self.k),
                            Tier::Show,
                        );
                    }
                    if let Some(eyes) = cx.eyes() {
                        self.sound.push((eyes, Playing::new(WAKE)));
                    }
                    Phase::Wake {
                        left: self.settings.wake.max(4),
                    }
                } else {
                    let mut now = health;
                    heal_in -= 1;
                    if heal_in <= 0 {
                        heal_in = self.settings.heal_every.max(1);
                        let amount = self.settings.heal_per_sec * heal_in as f32 / 20.0;
                        let _ = cx.living.heal(cx.host, amount);
                        now = cx.living.health(&*cx.host).unwrap_or(health);
                    }
                    if let Some(feet) = cx.position() {
                        if self.tick % 4 == 0 {
                            look::puff(
                                cx.host,
                                cx.level,
                                &Look::of(Pt::Cloud).spread(0.6 * self.k, 0.4, 0.6 * self.k).speed(0.03).count(2),
                                shape::up(feet, 1.0 * self.k),
                                Tier::Ambient,
                            );
                            look::puff(
                                cx.host,
                                cx.level,
                                &Look::dust(FROST, 1.2).spread(0.7 * self.k, 0.4, 0.7 * self.k).count(2),
                                shape::up(feet, 0.6 * self.k),
                                Tier::Ambient,
                            );
                        }
                        if self.tick % 20 == 0 {
                            sound::play(
                                cx.host,
                                cx.level,
                                "entity.polar_bear.ambient",
                                shape::up(feet, 1.2 * self.k),
                                2.0,
                                0.6,
                                Tier::Show,
                            );
                        }
                    }
                    if left <= 1 {
                        return finish(&mut self.phase, &mut self.sound, cx, Phase::Settle { left: 8 });
                    }
                    Phase::Sleep {
                        left: left - 1,
                        heal_in,
                        last_health: now,
                    }
                }
            }
            Phase::Wake { left } => {
                // Dazed: circling snow motes mark the opening.
                if left % 3 == 0
                    && let Some(feet) = cx.position()
                {
                    let ring = shape::ring(shape::up(feet, 2.0 * self.k), 0.9 * self.k, 8, left as f64 * 0.3);
                    look::draw(cx.host, cx.level, &Look::dust(FROST, 1.5), &ring, Tier::Show);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Snowflake).spread(0.6 * self.k, 0.2, 0.6 * self.k).count(2),
                        shape::up(feet, 1.4 * self.k),
                        Tier::Ambient,
                    );
                }
                if left <= 1 {
                    Phase::Done
                } else {
                    Phase::Wake { left: left - 1 }
                }
            }
            Phase::Settle { left } => {
                if left <= 1 {
                    Phase::Done
                } else {
                    Phase::Settle { left: left - 1 }
                }
            }
            Phase::Done => Phase::Done,
        };
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
        if matches!(self.phase, Phase::Done) {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}

fn finish(phase: &mut Phase, sound: &mut Vec<(P, Playing)>, cx: &mut Ctx<'_>, next: Phase) -> Progress {
    *phase = next;
    sound.retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    if matches!(phase, Phase::Done) {
        Progress::Done
    } else {
        Progress::Running
    }
}
