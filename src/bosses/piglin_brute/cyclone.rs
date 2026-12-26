//! Axe Cyclone: the Gilded Warden plants his feet and whirls his axe around him in a storm of
//! golden arcs.
//!
//! Each turn is its own full circle around him, marked by a disc (bronze-gold, then pale
//! gold-white locked). The first comes after a short wind-up; the next turns follow quickly,
//! and the last is sometimes held to catch an early dodge. Physical, blockable. In the second
//! wind he spins one turn more. After the last turn he steadies himself: the opening.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Slash};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::hit::{self, LOCK};
use super::{NAME, REACH};

pub const CONFIG: &str = "\
[axe_cyclone]
# Axe Cyclone: one full-circle turn per spin, each marked by its own disc. Physical, blockable.
damage = 12.0
turns = 3
radius = 2.8
first_windup_ticks = 10
first_jitter = 3
gap_ticks = 8
settle_ticks = 11
";

struct Settings {
    damage: f32,
    turns: usize,
    radius: f64,
    first_wind: i32,
    first_jitter: i32,
    gap: i32,
    settle: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            damage: v.ranged("axe_cyclone.damage", 12.0, 0.0, 500.0) as f32,
            turns: v.ranged("axe_cyclone.turns", 3.0, 1.0, 6.0) as usize,
            radius: v.ranged("axe_cyclone.radius", 2.8, 0.5, 8.0),
            first_wind: v.ranged("axe_cyclone.first_windup_ticks", 10.0, 4.0, 100.0) as i32,
            first_jitter: v.ranged("axe_cyclone.first_jitter", 3.0, 0.0, 50.0) as i32,
            gap: v.ranged("axe_cyclone.gap_ticks", 8.0, 3.0, 40.0) as i32,
            settle: v.ranged("axe_cyclone.settle_ticks", 11.0, 2.0, 60.0) as i32,
        }
    }
}

const CUE: Score = &[
    hit(0, "entity.piglin_brute.angry", 0.55, 3.5),
    hit(0, "entity.player.attack.sweep", 0.6, 3.0),
    roll(3, "entity.piglin.angry", 0.6, 2.5, 2, 5, 0.05),
];
const TURN: Score = &[
    hit(0, "entity.player.attack.sweep", 0.55, 3.5),
    hit(0, "entity.piglin_brute.attack", 0.65, 3.0),
    hit(1, "item.trident.riptide_1", 0.7, 2.5),
];

enum Step {
    Wind {
        left: i32,
        turn: usize,
        sweep: f64,
    },
    Settle {
        left: i32,
    },
}

pub struct AxeCyclone {
    settings: Settings,
    k: f64,
    enraged: bool,
    done_turns: usize,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl AxeCyclone {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
    ) -> Option<Self> {
        cx.position()?;
        cx.aim_at(focus, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let wind = tell::windup(rng, settings.first_wind, settings.first_jitter, 0.2)
            .max(LOCK + 2);
        let me = cx.position().unwrap_or([0.0; 3]);
        let mut spin = Self {
            settings,
            k,
            enraged,
            done_turns: 0,
            step: Step::Wind {
                left: wind,
                turn: 0,
                sweep: if rng.unit() < 0.5 { 1.0 } else { -1.0 },
            },
            sound: Vec::new(),
            tick: 0,
        };
        spin.sound
            .push((shape::up(me, 1.6 * k), Playing::new(CUE)));
        Some(spin)
    }

    fn cut(&mut self, cx: &mut Ctx<'_>, me: P, sweep: f64) {
        let k = self.k;
        let radius = self.settings.radius * k;
        let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.9, 0.3);
        hit::disc_hit(cx, me, radius, 2.6 * k, blow);
        stage::play(
            cx.host,
            cx.dimension,
            Slash {
                center: shape::up(me, 1.0 * k),
                radius: radius * 0.94,
                from: [1.0, 0.0],
                sweep: sweep * std::f64::consts::TAU * 0.97,
                ticks: 6,
                look: hit::AIM,
                depth: 2,
                t: 0,
            },
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::EnchantedHit).spread(radius * 0.55, 0.3, radius * 0.55).speed(0.08).count(10),
            shape::up(me, 0.6),
            Tier::Show,
        );
        self.sound.push((shape::up(me, 1.4 * k), Playing::new(TURN)));
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for AxeCyclone {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        let Some(me) = cx.position() else {
            return Progress::Done;
        };
        let k = self.k;
        let radius = self.settings.radius * k;
        let total_turns = self.settings.turns.max(1) + usize::from(self.enraged);
        let step = std::mem::replace(&mut self.step, Step::Settle { left: 0 });
        match step {
            Step::Wind { left, turn, sweep } => {
                let locked = left <= LOCK;
                let pts = hit::disc_points(me, radius);
                hit::danger(cx, &pts, locked);
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "entity.player.attack.sweep",
                        shape::up(me, 1.2 * k),
                        1.8,
                        0.6,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    self.cut(cx, me, sweep);
                    self.done_turns += 1;
                    if self.done_turns < total_turns {
                        let held = rng.unit() < 0.3;
                        let gap = if held {
                            self.settings.gap + 8 + (rng.unit() * 6.0) as i32
                        } else {
                            self.settings.gap + (rng.unit() * 3.0) as i32
                        };
                        self.step = Step::Wind {
                            left: gap.max(LOCK + 1),
                            turn: self.done_turns,
                            sweep: -sweep,
                        };
                    } else {
                        self.step = Step::Settle {
                            left: self.settings.settle.max(2),
                        };
                    }
                } else {
                    self.step = Step::Wind {
                        left: left - 1,
                        turn,
                        sweep,
                    };
                }
            }
            Step::Settle { left } => {
                if left % 4 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Smoke).spread(0.6, 0.3, 0.6).speed(0.02).count(3),
                        shape::up(me, 0.4),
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
