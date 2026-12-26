//! Crown Guard: the Gilded Warden raises his crown and its golden shell bursts outward around
//! him, then holds.
//!
//! The ring the shell will burst from is marked around him (bronze-gold, then pale gold-white
//! locked). When it bursts, everyone standing in the band is thrown outward (physical, blockable).
//! For `guard_ticks` after that the shell holds: **every hit on him is swallowed whole and breaks
//! no crown block** (the brain refunds the damage; a clang is all you hear). Wait the shell out
//! — when it drops he is open — and do not waste your blows on it.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::hit::{self, LOCK};
use super::{NAME, REACH};

pub const CONFIG: &str = "\
[crown_guard]
# Crown Guard: a shell bursts outward as a ring band (physical), then holds guard_ticks during
# which hits on him are soaked whole and break no crown blocks.
damage = 9.0
push = 1.8
lift = 0.3
radius = 2.3
band = 0.65
wind_up_ticks = 11
guard_ticks = 30
";

struct Settings {
    damage: f32,
    push: f64,
    lift: f64,
    radius: f64,
    band: f64,
    wind: i32,
    guard: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            damage: v.ranged("crown_guard.damage", 9.0, 0.0, 500.0) as f32,
            push: v.ranged("crown_guard.push", 1.8, 0.0, 10.0),
            lift: v.ranged("crown_guard.lift", 0.3, 0.0, 4.0),
            radius: v.ranged("crown_guard.radius", 2.3, 0.5, 8.0),
            band: v.ranged("crown_guard.band", 0.65, 0.1, 3.0),
            wind: v.ranged("crown_guard.wind_up_ticks", 11.0, 4.0, 100.0) as i32,
            guard: v.ranged("crown_guard.guard_ticks", 30.0, 10.0, 200.0) as i32,
        }
    }
}

const CUE: Score = &[
    hit(0, "entity.piglin_brute.angry", 0.55, 3.5),
    hit(0, "item.shield.block", 0.8, 2.5),
    roll(3, "item.armor.equip_gold", 0.6, 2.5, 3, 4, 0.05),
    hit(12, "block.bell.resonate", 0.6, 3.5),
];
const BURST: Score = &[
    hit(0, "item.shield.block", 1.0, 3.5),
    hit(0, "block.anvil.land", 0.6, 3.5),
    hit(1, "item.goat_horn.sound.7", 0.6, 3.5),
];
const DROP: Score = &[
    hit(0, "item.armor.equip_gold", 0.5, 3.0),
    hit(2, "block.amethyst_block.chime", 0.7, 2.5),
];

enum Step {
    Wind {
        left: i32,
    },
    Guard {
        left: i32,
    },
    Leave {
        left: i32,
    },
}

pub struct CrownGuard {
    settings: Settings,
    k: f64,
    me: P,
    enraged: bool,
    guard_active: Arc<AtomicBool>,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl CrownGuard {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        guard_active: Arc<AtomicBool>,
        enraged: bool,
    ) -> Option<Self> {
        let me = cx.position()?;
        cx.aim_at(None, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let wind = tell::windup(rng, settings.wind, 4, 0.2).max(LOCK + 2);
        guard_active.store(false, Ordering::Relaxed);
        let mut guard = Self {
            settings,
            k,
            me,
            enraged,
            guard_active,
            step: Step::Wind { left: wind },
            sound: Vec::new(),
            tick: 0,
        };
        guard
            .sound
            .push((shape::up(me, 1.4 * k), Playing::new(CUE)));
        Some(guard)
    }

    fn burst(&mut self, cx: &mut Ctx<'_>) {
        let k = self.k;
        let radius = self.settings.radius * k;
        let band = self.settings.band * k;
        let blow = Blow::new(self.settings.damage, Kind::Physical)
            .push(self.settings.push, self.settings.lift);
        for (entity, at) in hit::around(cx, self.me, radius + band, 2.8 * k) {
            let d = shape::flat_distance(at, self.me);
            if (d - radius).abs() > band {
                continue;
            }
            if strike::land(cx, entity, self.me, blow, None) {
                hit::hit_sparks(cx, at);
            }
        }
        let center = shape::up(self.me, 0.6);
        impact::flash(cx.host, cx.level, center, 0xFFF0C8, Tier::Show);
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(self.me, radius + band + 1.5, 10, hit::AIM),
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::EnchantedHit).spread(radius * 0.7, 0.4, radius * 0.7).speed(0.06).count(16),
            center,
            Tier::Show,
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Glow).spread(radius * 0.7, 0.3, radius * 0.7).count(10),
            shape::up(self.me, 0.3),
            Tier::Show,
        );
        self.sound
            .push((shape::up(self.me, 1.2 * k), Playing::new(BURST)));
        self.guard_active.store(true, Ordering::Relaxed);
        let ticks = if self.enraged {
            (self.settings.guard * 3 / 4).max(10)
        } else {
            self.settings.guard.max(10)
        };
        self.step = Step::Guard { left: ticks };
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for CrownGuard {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let k = self.k;
        let radius = self.settings.radius * k;
        let band = self.settings.band * k;
        let step = std::mem::replace(&mut self.step, Step::Leave { left: 1 });
        match step {
            Step::Wind { left } => {
                let locked = left <= LOCK;
                let pts = hit::ring_points(self.me, radius, band);
                hit::danger(cx, &pts, locked);
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.amethyst_block.chime",
                        shape::up(self.me, 1.2 * k),
                        1.8,
                        0.6,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    self.burst(cx);
                } else {
                    self.step = Step::Wind { left: left - 1 };
                }
            }
            Step::Guard { left } => {
                // The golden shell holds: a bright ring turning at the band's edge.
                let ground = shape::up(self.me, 0.16);
                let a = shape::ring(ground, radius + band, 26, self.tick as f64 * 0.12);
                let b = shape::ring(ground, radius - band, 22, -self.tick as f64 * 0.12);
                look::draw(cx.host, cx.level, &hit::LOCKED, &a, Tier::Danger);
                look::draw(cx.host, cx.level, &hit::AIM, &b, Tier::Danger);
                if self.tick % 5 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Glow).spread(radius * 0.6, 0.8 * k, radius * 0.6).speed(0.03).count(4),
                        shape::up(self.me, 1.2 * k),
                        Tier::Ambient,
                    );
                }
                if left <= 1 {
                    self.guard_active.store(false, Ordering::Relaxed);
                    self.sound
                        .push((shape::up(self.me, 1.4 * k), Playing::new(DROP)));
                    self.step = Step::Leave { left: 8 };
                } else {
                    self.step = Step::Guard { left: left - 1 };
                }
            }
            Step::Leave { left } => {
                if left <= 1 {
                    self.guard_active.store(false, Ordering::Relaxed);
                    self.tick_sounds(cx);
                    return Progress::Done;
                }
                self.step = Step::Leave { left: left - 1 };
            }
        }
        self.tick_sounds(cx);
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {
        self.guard_active.store(false, Ordering::Relaxed);
    }
}
