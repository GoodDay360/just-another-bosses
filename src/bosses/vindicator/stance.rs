//! Executioner's Stance: the Vindicator's second-wind guard (below half health).
//!
//! He plants his feet and holds the phantom axe across his body (the crimson ring at his feet
//! says the stance is live) and waits. It is a read: **strike him while he holds it** and he
//! answers at once with a full turn of the blade around himself — a fast disc that rings out of
//! his reach; **hold your blow** and the stance runs out into a held lane cut toward his target
//! and a long stumble after it. Either way, the stance is the boss punishing haste and
//! rewarding patience: bait the cut, then punish the recovery. Physical: a facing shield holds.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Slash};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::shared::{self, GLOW, LOCK};
use super::{AXE, NAME, REACH};

pub const CONFIG: &str = "\
[stance]
# Executioner's Stance (second wind): held `guard_ticks` ticks. A hit during it answers with the
# full-turn counter; an untouched stance ends in a held lane cut and a long stumble.
guard_ticks = 44
counter_damage = 15.0
rebuke_damage = 13.0
";

/// How long the stumble after the rebuke leaves him open.
const STUMBLE: i32 = 38;

const CUE: Score = &[
    hit(0, "entity.vindicator.ambient", 0.55, 3.5),
    hit(0, "block.bell.resonate", 0.6, 3.5),
    roll(4, "item.armor.equip_iron", 0.65, 1.8, 3, 5, 0.05),
    roll(8, "block.anvil.place", 0.7, 1.2, 2, 6, 0.08),
];
const COUNTER_SNAP: Score = &[
    hit(0, "item.shield.block", 1.1, 3.0),
    hit(0, "entity.vindicator.celebrate", 0.7, 3.0),
];
const COUNTER_CUT: Score = &[
    hit(0, "entity.player.attack.sweep", 0.55, 3.5),
    hit(0, "entity.vindicator.attack", 0.55, 3.5),
    hit(1, "item.mace.smash_ground", 0.6, 2.5),
];
const REBUKE_RAISE: Score = &[
    hit(0, "item.goat_horn.sound.1", 0.55, 4.0),
    roll(2, "entity.vindicator.attack", 0.7, 2.5, 3, 4, 0.06),
];
const REBUKE_CUT: Score = &[
    hit(0, "item.mace.smash_ground_heavy", 0.6, 3.5),
    hit(0, "entity.vindicator.attack", 0.6, 3.0),
];
const STUCK: Score = &[
    hit(0, "block.anvil.land", 0.5, 2.5),
    hit(0, "item.trident.hit_ground", 0.5, 2.0),
];

struct Settings {
    guard: i32,
    counter: f32,
    rebuke: f32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            guard: v.ranged("stance.guard_ticks", 44.0, 10.0, 200.0) as i32,
            counter: v.ranged("stance.counter_damage", 15.0, 0.0, 1000.0) as f32,
            rebuke: v.ranged("stance.rebuke_damage", 13.0, 0.0, 1000.0) as f32,
        }
    }
}

enum Step {
    Guard { left: i32 },
    CounterWind { left: i32 },
    RebukeWind { left: i32, dir: [f64; 2] },
    Stagger { left: i32 },
    Recover { left: i32 },
}

pub struct Executioner {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    taken_hit: Arc<AtomicBool>,
    prop: Option<Prop>,
    step: Step,
    tick: i32,
    sound: Vec<(P, Playing)>,
}

impl Executioner {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        taken_hit: Arc<AtomicBool>,
    ) -> Option<Self> {
        let me = cx.position()?;
        let k = shared::bulk(cx);
        let settings = Settings::load();
        taken_hit.store(false, Ordering::Relaxed);
        let pose = Pose::sized(1.15 * k as f32).turned(shape::quat([0.0, 0.0, 1.0], 0.95));
        let prop = Prop::spawn(
            cx.host,
            cx.dimension,
            Body::Item(AXE),
            shape::up(me, 1.85 * k),
            [0.0, 0.0],
            pose,
            Style::glowing(GLOW).glide(3),
        );
        let guard = settings.guard + (rng.unit() * 8.0) as i32;
        let mut stance = Self {
            settings,
            k,
            focus,
            taken_hit,
            prop,
            step: Step::Guard { left: guard },
            tick: 0,
            sound: Vec::new(),
        };
        stance.sound.push((shape::up(me, 1.8 * k), Playing::new(CUE)));
        Some(stance)
    }

    fn counter_cut(&mut self, cx: &mut Ctx<'_>, me: P) {
        let k = self.k;
        let radius = 2.5 * k;
        let blow = Blow::new(self.settings.counter, Kind::Physical).push(1.2, 0.45);
        shared::disc_hit(cx, me, radius, 3.2 * k, blow);
        stage::play(
            cx.host,
            cx.dimension,
            Slash {
                center: shape::up(me, 0.9 * k),
                radius: radius * 0.95,
                from: [1.0, 0.0],
                sweep: std::f64::consts::TAU * 0.97,
                ticks: 7,
                look: shared::LOCKED,
                depth: 2,
                t: 0,
            },
        );
        impact::flash(cx.host, cx.level, shape::up(me, 1.2 * k), 0xFFE7C2, Tier::Show);
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::SweepAttack).spread(radius * 0.6, 0.3, radius * 0.6).speed(0.1).count(16),
            shape::up(me, 1.0),
            Tier::Show,
        );
        self.sound.push((shape::up(me, 1.2 * k), Playing::new(COUNTER_CUT)));
    }

    fn rebuke_cut(&mut self, cx: &mut Ctx<'_>, me: P, dir: [f64; 2]) {
        let k = self.k;
        let len = 3.2 * k;
        let half = 0.65 * k;
        let blow = Blow::new(self.settings.rebuke, Kind::Physical).push(1.1, 0.4);
        shared::lane_hit(cx, me, dir, len, half, 3.2 * k, blow);
        stage::play(
            cx.host,
            cx.dimension,
            Slash {
                center: shape::up(me, 0.9 * k),
                radius: len * 0.95,
                from: dir,
                sweep: 0.8,
                ticks: 6,
                look: shared::LOCKED,
                depth: 3,
                t: 0,
            },
        );
        let end = shape::ahead(me, dir, len);
        look::puff(
            cx.host,
            cx.level,
            &Look::block("minecraft:stone").spread(half, 0.15, half).speed(0.08).count(10),
            shape::up(end, 0.3),
            Tier::Show,
        );
        self.sound.push((shape::up(me, 1.2 * k), Playing::new(REBUKE_CUT)));
        // The axe ends up planted in the ground ahead: the stumble.
        if let Some(prop) = &mut self.prop {
            prop.glide(cx.host, shape::up(shape::ahead(me, dir, 1.3 * k), 0.5 * k), Some([90.0, 30.0]));
            let pose = Pose::sized(1.5 * k as f32).turned(shape::quat([0.0, 0.0, 1.0], 0.5));
            prop.pose(cx.host, pose, 6, Tier::Show);
        }
    }

    fn remove_prop(&mut self, host: &mut dyn ServerHost) {
        if let Some(prop) = self.prop.take() {
            prop.remove(host);
        }
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for Executioner {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let Some(me) = cx.position() else {
            return Progress::Done;
        };
        let k = self.k;
        let step = std::mem::replace(&mut self.step, Step::Recover { left: 0 });
        match step {
            Step::Guard { left } => {
                // The stance ring: crimson, turning at his feet.
                let ring = shape::ring(shape::up(me, 0.15), 1.5 * k, 22, self.tick as f64 * 0.1);
                look::draw(cx.host, cx.level, &shared::AIM, &ring, Tier::Danger);
                if let Some(prop) = &self.prop {
                    let bob = (self.tick as f64 * 0.2).sin() * 0.06;
                    let yaw = shape::yaw_of(shape::flat_dir(me, self.aim_pos(cx, me)));
                    prop.glide(cx.host, shape::up(me, 1.85 * k + bob), Some([yaw, 0.0]));
                }
                if self.taken_hit.swap(false, Ordering::Relaxed) {
                    // Struck mid-stance: the full turn answers at once.
                    self.sound.push((shape::up(me, 1.5 * k), Playing::new(COUNTER_SNAP)));
                    self.step = Step::CounterWind { left: LOCK + 2 };
                } else if left <= 1 {
                    // Untouched: the stance runs out into a held cut.
                    let aim = self.aim_pos(cx, me);
                    let dir = shape::flat_dir(me, aim);
                    self.sound.push((shape::up(me, 1.5 * k), Playing::new(REBUKE_RAISE)));
                    let wind = tell::windup(_rng, 11, 4, 0.2);
                    self.step = Step::RebukeWind {
                        left: wind,
                        dir,
                    };
                } else {
                    if left % 12 == 0 {
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::Crit).spread(0.4, 0.3, 0.4).count(2),
                            shape::up(me, 1.9 * k),
                            Tier::Ambient,
                        );
                        sound::play(
                            cx.host,
                            cx.level,
                            "block.bell.resonate",
                            shape::up(me, 1.9 * k),
                            0.9,
                            1.4,
                            Tier::Ambient,
                        );
                    }
                    self.step = Step::Guard { left: left - 1 };
                }
            }
            Step::CounterWind { left } => {
                let radius = 2.5 * k;
                let pts = shared::disc_points(me, radius);
                shared::danger(cx, &pts, left <= LOCK);
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.anvil.place",
                        shape::up(me, 1.0 * k),
                        2.0,
                        0.5,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    self.counter_cut(cx, me);
                    self.step = Step::Recover { left: 14 };
                } else {
                    self.step = Step::CounterWind { left: left - 1 };
                }
            }
            Step::RebukeWind { left, mut dir } => {
                if left > LOCK
                    && let Some(aim) = cx.aim_at(self.focus, REACH * 1.5)
                {
                    dir = shape::flat_dir(me, aim);
                }
                let pts = shared::lane_points(me, dir, 3.2 * k, 0.65 * k);
                shared::danger(cx, &pts, left <= LOCK);
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.bell.use",
                        shape::up(me, 1.2 * k),
                        1.5,
                        0.6,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    self.rebuke_cut(cx, me, dir);
                    self.sound.push((shape::up(me, 1.2 * k), Playing::new(STUCK)));
                    self.step = Step::Stagger { left: STUMBLE };
                } else {
                    self.step = Step::RebukeWind { left: left - 1, dir };
                }
            }
            Step::Stagger { left } => {
                if left % 8 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Smoke).spread(0.6, 0.25, 0.6).speed(0.02).count(3),
                        shape::up(me, 0.4 * k),
                        Tier::Ambient,
                    );
                }
                if left <= 1 {
                    self.remove_prop(cx.host);
                    self.tick_sounds(cx);
                    return Progress::Done;
                }
                self.step = Step::Stagger { left: left - 1 };
            }
            Step::Recover { left } => {
                if left <= 1 {
                    self.remove_prop(cx.host);
                    self.tick_sounds(cx);
                    return Progress::Done;
                }
                self.step = Step::Recover { left: left - 1 };
            }
        }
        self.tick_sounds(cx);
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        self.remove_prop(host);
    }
}

impl Executioner {
    fn aim_pos(&self, cx: &Ctx<'_>, me: P) -> P {
        cx.aim_at(self.focus, REACH * 1.5).unwrap_or([me[0], me[1], me[2] + 1.0])
    }
}
