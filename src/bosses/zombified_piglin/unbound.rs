//! Wrath Unbound: the Wrathful Dead's meter overflowing.
//!
//! When the Wrath Meter fills, his next move is this: he swells with fire for a moment (a wide
//! red disc drawn around him, locking white-pale for the last ticks), then **erupts**: everyone
//! inside takes heavy **soul** damage and is thrown back (armor and shields do not help), and
//! for `fervor_seconds` he carries Speed and Strength. The meter resets to zero. Stepping out
//! of the disc is the whole dodge; after the eruption he stands spent for a beat.
use mod_api::{ActiveEffect, ServerHost};

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Shockwave};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::hit::{self, LOCK};
use super::{NAME, REACH};

pub const CONFIG: &str = "\
[wrath_unbound]
# Wrath Unbound: the meter's eruption. A wide soul blast around him, then Speed and Strength.
damage = 14.5
push = 2.0
lift = 0.6
radius = 3.0
wind_up_ticks = 16
fervor_seconds = 7.0
";

struct Settings {
    damage: f32,
    push: f64,
    lift: f64,
    radius: f64,
    wind: i32,
    fervor: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            damage: v.ranged("wrath_unbound.damage", 14.5, 0.0, 1000.0) as f32,
            push: v.ranged("wrath_unbound.push", 2.0, 0.0, 10.0),
            lift: v.ranged("wrath_unbound.lift", 0.6, 0.0, 4.0),
            radius: v.ranged("wrath_unbound.radius", 3.0, 0.5, 10.0),
            wind: v.ranged("wrath_unbound.wind_up_ticks", 16.0, 4.0, 200.0) as i32,
            fervor: (v.ranged("wrath_unbound.fervor_seconds", 7.0, 0.0, 30.0) * 20.0).round() as i32,
        }
    }
}

const CUE: Score = &[
    hit(0, "entity.zombified_piglin.angry", 0.45, 4.5),
    roll(0, "entity.warden.heartbeat", 0.5, 3.5, 4, 4, 0.06),
    hit(6, "item.goat_horn.sound.0", 0.5, 4.0),
];
const ERUPT: Score = &[
    hit(0, "entity.generic.explode", 0.45, 5.0),
    hit(0, "item.mace.smash_ground_heavy", 0.5, 4.0),
    hit(1, "entity.warden.roar", 0.5, 4.0),
    roll(4, "block.fire.extinguish", 0.6, 2.5, 3, 3, -0.04),
];

const WRATH_BLAST: Blast = Blast {
    radius: 5.0,
    centre: "minecraft:explosion_emitter",
    scatter: &[("minecraft:soul", 4), ("minecraft:large_smoke", 3), ("minecraft:small_flame", 3)],
    sound: "minecraft:entity.generic.explode",
};

enum Step {
    Wind {
        left: i32,
    },
    Leave {
        left: i32,
    },
}

pub struct WrathUnbound {
    settings: Settings,
    k: f64,
    me: P,
    enraged: bool,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl WrathUnbound {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, enraged: bool) -> Option<Self> {
        let me = cx.position()?;
        cx.aim_at(None, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let wind = tell::windup(rng, settings.wind, 4, 0.15).max(LOCK + 2);
        let mut unbound = Self {
            settings,
            k,
            me,
            enraged,
            step: Step::Wind { left: wind },
            sound: Vec::new(),
            tick: 0,
        };
        unbound
            .sound
            .push((shape::up(me, 1.6 * k), Playing::new(CUE)));
        Some(unbound)
    }

    fn erupt(&mut self, cx: &mut Ctx<'_>) {
        let k = self.k;
        let radius = self.settings.radius * k;
        let blow = Blow::new(self.settings.damage, Kind::Soul).push(self.settings.push, self.settings.lift);
        hit::disc_hit(cx, self.me, radius, 2.8 * k, blow);
        let center = shape::up(self.me, 1.2 * k);
        impact::flash(cx.host, cx.level, center, 0xFFD6C9, Tier::Show);
        impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(self.me, 0.6), &WRATH_BLAST, Tier::Show);
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(self.me, radius + 3.0, 14, hit::AIM),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(
                self.me,
                5.0 * k,
                0.9 * k,
                6,
                12,
                Look::of(Pt::SmallFlame).spread(0.3, 0.5, 0.3),
            ),
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Soul).spread(radius * 0.5, 0.8, radius * 0.5).speed(0.1).count(24),
            center,
            Tier::Show,
        );
        self.sound.push((center, Playing::new(ERUPT)));
        // Fervor: he burns hotter for a while.
        let ticks = if self.enraged {
            self.settings.fervor + 40
        } else {
            self.settings.fervor
        };
        if ticks > 0 {
            if let Some(key) = cx.host.effect_key("minecraft:speed") {
                cx.living.add_effect(cx.host, &ActiveEffect::new(key, ticks, 0, true, false, true));
            }
            if let Some(key) = cx.host.effect_key("minecraft:strength") {
                let amp = if self.enraged { 1 } else { 0 };
                cx.living.add_effect(cx.host, &ActiveEffect::new(key, ticks, amp, true, false, true));
            }
        }
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for WrathUnbound {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let k = self.k;
        let radius = self.settings.radius * k;
        let step = std::mem::replace(&mut self.step, Step::Leave { left: 1 });
        match step {
            Step::Wind { left } => {
                let locked = left <= LOCK;
                let pts = hit::disc_points(self.me, radius);
                hit::danger(cx, &pts, locked);
                // He swells with embers as the wrath gathers.
                if self.tick % 2 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::SmallFlame).spread(0.8 * k, 0.8 * k, 0.8 * k).speed(0.05).count(4),
                        shape::up(self.me, 1.2 * k),
                        Tier::Show,
                    );
                }
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.bell.resonate",
                        shape::up(self.me, 1.4 * k),
                        2.0,
                        0.55,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    self.erupt(cx);
                    self.step = Step::Leave { left: 12 };
                } else {
                    self.step = Step::Wind { left: left - 1 };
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
