//! Verdict Cleave: the Last Vindicator's blade work.
//!
//! Two arcs cut the air in front of him, each aimed until it locks (pale gold in the last
//! ticks) and each timed on its own: the second is sometimes quick and sometimes held to catch
//! an early dodge, and a long combo may finish on an overhead lane cut.
//!
//! On the named player it becomes the **execution**: two arcs that close on the named body, then
//! the held **Verdict** — a long lane cleave wound up for over a second (sometimes held longer),
//! the phantom axe raised overhead to show it. If the Verdict misses, or a raised shield turns
//! it, the axe bites the ground and he stays bent over it: the opening. The name is crossed off.
//! Physical throughout: armor helps, a shield facing the lane holds.
use std::sync::{Arc, Mutex};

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

use super::brain::List;
use super::shared::{self, GLOW, LOCK};
use super::REACH;

pub const CONFIG: &str = "\
[cleave]
# Verdict Cleave: the combo arcs, the overhead lane cut, and the execution's held Verdict cut.
damage = 14.0
overhead_damage = 15.0
verdict_damage = 17.0
";

struct Settings {
    damage: f32,
    overhead: f32,
    verdict: f32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(super::NAME);
        Self {
            damage: v.ranged("cleave.damage", 14.0, 0.0, 1000.0) as f32,
            overhead: v.ranged("cleave.overhead_damage", 15.0, 0.0, 1000.0) as f32,
            verdict: v.ranged("cleave.verdict_damage", 17.0, 0.0, 1000.0) as f32,
        }
    }
}

/// Opening after a missed or blocked Verdict; a shield adds a longer beat.
const STAGGER_MISS: i32 = 52;
const STAGGER_BLOCKED: i32 = 70;

const CUE: Score = &[
    hit(0, "entity.vindicator.ambient", 0.6, 3.5),
    hit(0, "block.anvil.place", 0.6, 2.5),
    roll(4, "item.armor.equip_iron", 0.7, 1.5, 2, 6, 0.06),
];
const CUT: Score = &[
    hit(0, "entity.vindicator.attack", 0.6, 2.5),
    hit(0, "entity.player.attack.sweep", 0.65, 2.5),
];
const VERDICT_RAISE: Score = &[
    hit(0, "block.bell.resonate", 0.5, 4.0),
    roll(2, "item.trident.riptide_1", 0.6, 2.0, 4, 6, 0.1),
    hit(10, "item.goat_horn.sound.0", 0.5, 4.0),
];
const VERDICT_DROP: Score = &[
    hit(0, "item.mace.smash_ground_heavy", 0.5, 4.0),
    hit(0, "entity.vindicator.celebrate", 0.5, 3.5),
    roll(2, "block.stone.break", 0.6, 2.0, 3, 3, -0.05),
];
const STUCK: Score = &[
    hit(0, "block.anvil.land", 0.5, 2.5),
    hit(1, "item.trident.hit_ground", 0.5, 2.0),
];
const REBOUND: Score = &[
    hit(0, "item.shield.block", 1.0, 2.5),
    hit(0, "block.anvil.use", 0.6, 2.0),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum CutKind {
    Arc,
    Overhead,
    Verdict,
}

enum Step {
    Wind {
        left: i32,
        total: i32,
        kind: CutKind,
        dir: [f64; 2],
    },
    Stagger {
        left: i32,
        total: i32,
    },
    Leave {
        left: i32,
    },
}

pub struct VerdictCleave {
    settings: Settings,
    k: f64,
    execution: bool,
    list: Arc<Mutex<List>>,
    focus: Option<u32>,
    beat: u8,
    sweep: f64,
    prop: Option<Prop>,
    prop_grown: bool,
    step: Step,
    sound: Vec<(P, Playing)>,
}

impl VerdictCleave {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        execution: bool,
        list: Arc<Mutex<List>>,
    ) -> Option<Self> {
        let me = cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let k = shared::bulk(cx);
        let settings = Settings::load();
        let dir = shape::flat_dir(me, aim);
        let first = tell::windup(rng, 10, 5, 0.25);
        let sweep = if rng.unit() < 0.5 { 1.0 } else { -1.0 };
        let mut move_ = Self {
            settings,
            k,
            execution,
            list,
            focus,
            beat: 0,
            sweep,
            prop: None,
            prop_grown: false,
            step: Step::Wind {
                left: first,
                total: first,
                kind: CutKind::Arc,
                dir,
            },
            sound: Vec::new(),
        };
        move_.sound.push((shape::up(me, 1.4 * k), Playing::new(CUE)));
        Some(move_)
    }

    /// Starts a wind-up of `wind` ticks aimed at the focus.
    fn wind(&mut self, cx: &mut Ctx<'_>, mut wind: i32, kind: CutKind) {
        wind = wind.max(2);
        let dir = cx.position().unwrap_or([0.0; 3]);
        let dir = cx
            .aim_at(self.focus, REACH * 1.5)
            .map(|aim| shape::flat_dir(dir, aim))
            .unwrap_or([0.0, 1.0]);
        self.step = Step::Wind {
            left: wind,
            total: wind,
            kind,
            dir,
        };
    }

    fn after_regular(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        match self.beat {
            1 => {
                // Quick or held: the timing changes between combos, so one dodge rhythm
                // never fits twice.
                let wind = if rng.unit() < 0.3 {
                    tell::windup(rng, 14, 5, 0.0)
                } else {
                    tell::windup(rng, 7, 4, 0.0)
                };
                self.wind(cx, wind, CutKind::Arc);
            }
            2 => {
                if rng.unit() < 0.3 {
                    let wind = tell::windup(rng, 13, 5, 0.3);
                    self.wind(cx, wind, CutKind::Overhead);
                } else {
                    self.step = Step::Leave { left: 6 };
                }
            }
            _ => self.step = Step::Leave { left: 6 },
        }
    }

    fn spawn_axe(&mut self, cx: &mut Ctx<'_>, me: P) {
        let k = self.k;
        let at = shape::up(me, 2.3 * k);
        let pose = Pose::sized(1.0 * k as f32).turned(shape::quat([0.0, 1.0, 0.0], 0.6));
        self.prop = Prop::spawn(
            cx.host,
            cx.dimension,
            Body::Item("minecraft:iron_axe"),
            at,
            [0.0, 0.0],
            pose,
            Style::glowing(GLOW).glide(3),
        );
        self.prop_grown = false;
    }

    /// One cut landing: its real hit, its trail, its sound.
    fn cut(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, me: P, kind: CutKind, dir: [f64; 2]) {
        let k = self.k;
        let height = 3.2 * k;
        match kind {
            CutKind::Arc => {
                let radius = 2.9 * k;
                let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.8, 0.3);
                shared::arc_hit(cx, me, dir, radius, 1.15, height, blow);
                stage::play(
                    cx.host,
                    cx.dimension,
                    Slash {
                        center: shape::up(me, 0.9 * k),
                        radius: radius * 0.92,
                        from: dir,
                        sweep: self.sweep * 2.1,
                        ticks: 6,
                        look: shared::AIM,
                        depth: 2,
                        t: 0,
                    },
                );
                self.sound.push((shape::up(me, 1.3 * k), Playing::new(CUT)));
            }
            CutKind::Overhead => {
                let len = 3.0 * k;
                let half = 0.6 * k;
                let blow = Blow::new(self.settings.overhead, Kind::Physical).push(0.95, 0.35);
                shared::lane_hit(cx, me, dir, len, half, height, blow);
                let start = shape::ahead(me, dir, 0.5 * k);
                let end = shape::ahead(me, dir, len);
                let pts = shape::line(shape::up(start, 0.15), shape::up(end, 0.15), 12);
                look::draw(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::SweepAttack).spread(0.35, 0.1, 0.35).count(2),
                    &pts,
                    Tier::Show,
                );
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Smoke).spread(half, 0.15, half).speed(0.06).count(8),
                    shape::up(end, 0.3),
                    Tier::Show,
                );
                self.sound.push((shape::up(me, 1.3 * k), Playing::new(CUT)));
            }
            CutKind::Verdict => {
                let len = 5.0 * k;
                let half = 0.75 * k;
                let blow = Blow::new(self.settings.verdict, Kind::Physical).push(1.3, 0.5);
                let (landed, blocked) =
                    shared::lane_hit(cx, me, dir, len, half, height, blow);
                let start = shape::ahead(me, dir, 0.5 * k);
                let end = shape::ahead(me, dir, len);
                let crack = shape::crack(
                    shape::up(start, 0.12),
                    shape::up(end, 0.12),
                    18,
                    0.5,
                    rng,
                );
                look::draw(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Crit).spread(0.35, 0.1, 0.35).count(2),
                    &crack,
                    Tier::Show,
                );
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::LargeSmoke).spread(half + 0.4, 0.3, half + 0.4).speed(0.08).count(14),
                    shape::up(end, 0.4),
                    Tier::Show,
                );
                impact::flash(cx.host, cx.level, shape::up(end, 0.3), 0xFFE7C2, Tier::Show);
                self.sound.push((me, Playing::new(VERDICT_DROP)));
                // The axe drops to where the cut struck.
                if let Some(prop) = &mut self.prop {
                    prop.glide(
                        cx.host,
                        shape::up(shape::ahead(me, dir, 1.4 * k), 0.5 * k),
                        Some([90.0, 30.0]),
                    );
                }
                cross_off(&self.list);
                if landed {
                    self.step = Step::Leave { left: 10 };
                } else {
                    let total = if blocked { STAGGER_BLOCKED } else { STAGGER_MISS };
                    if blocked {
                        self.sound.push((shape::up(me, 1.3 * k), Playing::new(REBOUND)));
                    } else {
                        self.sound.push((shape::up(me, 1.3 * k), Playing::new(STUCK)));
                    }
                    if let Some(prop) = &mut self.prop {
                        // Planted in the ground, leaning out of the cut.
                        let pose = Pose::sized(1.5 * k as f32)
                            .turned(shape::quat([0.0, 0.0, 1.0], 0.55));
                        prop.pose(cx.host, pose, 6, Tier::Show);
                    }
                    self.step = Step::Stagger { left: total, total };
                }
                return;
            }
        }
        // An arc landed: flip the sweep and decide what follows.
        self.beat += 1;
        self.sweep = -self.sweep;
        if self.execution {
            match self.beat {
                1 => {
                    let wind = tell::windup(rng, 8, 3, 0.3);
                    self.wind(cx, wind, CutKind::Arc);
                }
                2 => {
                    self.sound
                        .push((shape::up(me, 1.5 * k), Playing::new(VERDICT_RAISE)));
                    self.spawn_axe(cx, me);
                    let wind = tell::windup(rng, 19, 6, 0.35);
                    self.wind(cx, wind, CutKind::Verdict);
                }
                _ => self.step = Step::Leave { left: 8 },
            }
        } else {
            self.after_regular(cx, rng);
        }
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }

    fn remove_prop(&mut self, host: &mut dyn ServerHost) {
        if let Some(prop) = self.prop.take() {
            prop.remove(host);
        }
    }
}

/// Takes the current name off the List.
fn cross_off(list: &Arc<Mutex<List>>) {
    let mut list = list.lock().unwrap_or_else(|p| p.into_inner());
    list.target = None;
}

impl Attack for VerdictCleave {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        let me = match cx.position() {
            Some(me) => me,
            None => return Progress::Done,
        };
        let k = self.k;
        let step = std::mem::replace(&mut self.step, Step::Leave { left: 0 });
        match step {
            Step::Wind {
                left,
                total,
                kind,
                mut dir,
            } => {
                let locked = left <= LOCK;
                if !locked
                    && let Some(aim) = cx.aim_at(self.focus, REACH * 1.5)
                {
                    dir = shape::flat_dir(me, aim);
                }
                let pts = match kind {
                    CutKind::Arc => shared::arc_points(me, dir, 2.9 * k, 1.15),
                    CutKind::Overhead => shared::lane_points(me, dir, 3.0 * k, 0.6 * k),
                    CutKind::Verdict => shared::lane_points(me, dir, 5.0 * k, 0.75 * k),
                };
                shared::danger(cx, &pts, locked);
                if kind == CutKind::Verdict {
                    // The phantom axe hangs overhead, growing as the cut is held.
                    if let Some(prop) = &self.prop {
                        prop.glide(cx.host, shape::up(me, 2.3 * k), None);
                    }
                    if locked && !self.prop_grown {
                        self.prop_grown = true;
                        if let Some(prop) = &mut self.prop {
                            let pose = Pose::sized(1.45 * k as f32)
                                .turned(shape::quat([0.0, 0.0, 1.0], -0.5));
                            prop.pose(cx.host, pose, 6, Tier::Show);
                        }
                    }
                }
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.bell.use",
                        shape::up(me, 1.2 * k),
                        1.5,
                        if kind == CutKind::Verdict { 0.6 } else { 0.9 },
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    self.cut(cx, rng, me, kind, dir);
                } else {
                    self.step = Step::Wind {
                        left: left - 1,
                        total,
                        kind,
                        dir,
                    };
                }
            }
            Step::Stagger { left, total } => {
                if left == total - 1 && total == STAGGER_BLOCKED {
                    // The rebound throws dust off the planted axe.
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Crit).spread(0.5, 0.4, 0.5).speed(0.15).count(10),
                        shape::up(me, 1.0 * k),
                        Tier::Show,
                    );
                }
                if left % 7 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Smoke).spread(0.5, 0.25, 0.5).speed(0.02).count(3),
                        shape::up(me, 0.4 * k),
                        Tier::Ambient,
                    );
                }
                if left <= 1 {
                    self.remove_prop(cx.host);
                    self.step = Step::Leave { left: 6 };
                } else {
                    self.step = Step::Stagger {
                        left: left - 1,
                        total,
                    };
                }
            }
            Step::Leave { left } => {
                if left <= 1 {
                    self.remove_prop(cx.host);
                    self.tick_sounds(cx);
                    return Progress::Done;
                }
                self.step = Step::Leave { left: left - 1 };
            }
        }
        self.tick_sounds(cx);
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        self.remove_prop(host);
    }
}
