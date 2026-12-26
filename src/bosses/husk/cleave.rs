//! Dry Cleave: the Dune Husk's blade.
//!
//! A wide, heavy sweep that carries the Drought with it: everyone it cuts loses moisture (see
//! `thirst`). The first sweep tracks the target until it locks; the second is sometimes quick
//! and sometimes held, and a long pair may close on a short overhead lane cut. All physical and
//! blockable. Trading blows with him dries you out; that is the point.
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

use super::hit::{self, SAND};
use super::thirst;
use super::REACH;

pub const CONFIG: &str = "\
[dry_cleave]
# Dry Cleave: wide sweeps (and an optional overhead lane), each draining moisture on a hit.
damage = 13.0
overhead_damage = 16.0
drain = 26.0
overhead_drain = 20.0
";

struct Settings {
    damage: f32,
    overhead: f32,
    drain: f32,
    overhead_drain: f32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(super::NAME);
        Self {
            damage: v.ranged("dry_cleave.damage", 13.0, 0.0, 1000.0) as f32,
            overhead: v.ranged("dry_cleave.overhead_damage", 16.0, 0.0, 1000.0) as f32,
            drain: v.ranged("dry_cleave.drain", 26.0, 0.0, 200.0) as f32,
            overhead_drain: v.ranged("dry_cleave.overhead_drain", 20.0, 0.0, 200.0) as f32,
        }
    }
}

const CUE: Score = &[
    hit(0, "entity.husk.ambient", 0.5, 3.5),
    hit(0, "block.sand.break", 0.6, 2.5),
    roll(4, "entity.husk.step", 0.6, 2.0, 2, 5, 0.05),
];
const CUT: Score = &[
    hit(0, "entity.husk.attack", 0.55, 2.5),
    hit(0, "entity.player.attack.sweep", 0.65, 2.5),
];
const OVERHEAD: Score = &[
    hit(0, "entity.husk.attack", 0.5, 3.0),
    hit(1, "block.sand.break", 0.6, 2.0),
    hit(2, "item.trident.hit_ground", 0.55, 2.0),
];

/// The blade's trail: sand torn off the ground along the arc.
const SLASH: Look = Look::block("minecraft:sand").spread(0.2, 0.2, 0.2).count(1);

#[derive(Clone, Copy, PartialEq, Eq)]
enum CutKind {
    Arc,
    Overhead,
}

enum Step {
    Wind {
        left: i32,
        kind: CutKind,
        dir: [f64; 2],
    },
    Leave {
        left: i32,
    },
}

pub struct DryCleave {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    beat: u8,
    sweep: f64,
    enraged: bool,
    step: Step,
    sound: Vec<(P, Playing)>,
}

impl DryCleave {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
    ) -> Option<Self> {
        let me = cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let k = hit::bulk(cx);
        let dir = shape::flat_dir(me, aim);
        let wind = tell::windup(rng, 10, 5, 0.25);
        let sweep = if rng.unit() < 0.5 { 1.0 } else { -1.0 };
        let mut move_ = Self {
            settings: Settings::load(),
            k,
            focus,
            beat: 0,
            sweep,
            enraged,
            step: Step::Wind {
                left: wind.max(2),
                kind: CutKind::Arc,
                dir,
            },
            sound: Vec::new(),
        };
        move_.sound.push((shape::up(me, 1.4 * k), Playing::new(CUE)));
        Some(move_)
    }

    fn wind(&mut self, cx: &mut Ctx<'_>, mut wind: i32, kind: CutKind) {
        wind = wind.max(2);
        let me = cx.position().unwrap_or([0.0; 3]);
        let dir = cx
            .aim_at(self.focus, REACH * 1.5)
            .map(|aim| shape::flat_dir(me, aim))
            .unwrap_or([0.0, 1.0]);
        self.step = Step::Wind { left: wind, kind, dir };
    }

    fn after_arc(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        self.beat += 1;
        self.sweep = -self.sweep;
        match self.beat {
            1 => {
                let wind = if rng.unit() < 0.3 {
                    tell::windup(rng, 14, 5, 0.0)
                } else {
                    tell::windup(rng, 8, 4, 0.0)
                };
                self.wind(cx, wind, CutKind::Arc);
            }
            2 => {
                let extra = if self.enraged { 0.4 } else { 0.28 };
                if rng.unit() < extra {
                    let wind = tell::windup(rng, 12, 5, 0.3);
                    self.wind(cx, wind, CutKind::Overhead);
                } else {
                    self.step = Step::Leave { left: 4 };
                }
            }
            _ => self.step = Step::Leave { left: 4 },
        }
    }

    fn cut(&mut self, cx: &mut Ctx<'_>, me: P, kind: CutKind, dir: [f64; 2]) {
        let k = self.k;
        let height = 3.2 * k;
        match kind {
            CutKind::Arc => {
                let radius = 2.8 * k;
                let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.5, 0.2);
                let outcome = hit::arc_hit(cx, me, dir, radius, 1.4, height, blow);
                for victim in &outcome.struck {
                    thirst::drain(cx, *victim, self.settings.drain);
                }
                stage::play(
                    cx.host,
                    cx.dimension,
                    Slash {
                        center: shape::up(me, 0.9 * k),
                        radius: radius * 0.92,
                        from: dir,
                        sweep: self.sweep * 2.3,
                        ticks: 6,
                        look: SLASH,
                        depth: 2,
                        t: 0,
                    },
                );
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Poof).spread(radius * 0.5, 0.2, radius * 0.5).speed(0.04).count(6),
                    shape::up(me, 0.4),
                    Tier::Show,
                );
                self.sound.push((shape::up(me, 1.3 * k), Playing::new(CUT)));
            }
            CutKind::Overhead => {
                let len = 3.5 * k;
                let half = 0.75 * k;
                let blow = Blow::new(self.settings.overhead, Kind::Physical).push(0.7, 0.3);
                let outcome = hit::lane_hit(cx, me, dir, len, half, height, blow);
                for victim in &outcome.struck {
                    thirst::drain(cx, *victim, self.settings.overhead_drain);
                }
                let start = shape::ahead(me, dir, 0.5 * k);
                let end = shape::ahead(me, dir, len);
                let pts = shape::line(shape::up(start, 0.15), shape::up(end, 0.15), 12);
                look::draw(cx.host, cx.level, &SAND, &pts, Tier::Show);
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::LargeSmoke).spread(half, 0.15, half).speed(0.05).count(6),
                    shape::up(end, 0.3),
                    Tier::Show,
                );
                self.sound.push((shape::up(me, 1.3 * k), Playing::new(OVERHEAD)));
            }
        }
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for DryCleave {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        let Some(me) = cx.position() else {
            return Progress::Done;
        };
        let k = self.k;
        let step = std::mem::replace(&mut self.step, Step::Leave { left: 0 });
        match step {
            Step::Wind { left, kind, mut dir } => {
                let locked = left <= hit::LOCK;
                if !locked
                    && let Some(aim) = cx.aim_at(self.focus, REACH * 1.5)
                {
                    dir = shape::flat_dir(me, aim);
                }
                let pts = match kind {
                    CutKind::Arc => hit::arc_points(me, dir, 2.8 * k, 1.4),
                    CutKind::Overhead => hit::lane_points(me, dir, 3.5 * k, 0.75 * k),
                };
                hit::danger(cx, &pts, locked);
                if left == hit::LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.sand.break",
                        shape::up(me, 1.0 * k),
                        1.5,
                        0.7,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    match kind {
                        CutKind::Arc => {
                            self.cut(cx, me, kind, dir);
                            self.after_arc(cx, rng);
                        }
                        CutKind::Overhead => {
                            self.cut(cx, me, kind, dir);
                            self.beat += 1;
                            self.step = Step::Leave { left: 4 };
                        }
                    }
                } else {
                    self.step = Step::Wind { left: left - 1, kind, dir };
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
