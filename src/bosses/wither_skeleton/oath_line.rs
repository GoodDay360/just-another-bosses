//! Oath Line: the Cinder Knight drives its blade into the ground and plants the blighted line
//! of its oath across the arena in front of it.
//!
//! While it winds up, the line it is about to plant is drawn (blight green, then pale blight-
//! white locked for the last ticks), sliding with the target until it locks. When the blade
//! lands the line is handed to the brain (`oath`): it stands for its full time, burning players
//! who stand on it and **burning the Knight himself if he crosses it**. No direct damage of its
//! own.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::tell;
use crate::common::rng::Rng;

use super::hit::{self, GLOW, LOCK, SOUL_FLAME};
use super::oath::{self, Oath, PendingOath, Settings};
use super::REACH;

const CUE: Score = &[
    hit(0, "entity.wither_skeleton.ambient", 0.55, 3.5),
    hit(0, "block.soul_sand.break", 0.6, 2.5),
    roll(3, "entity.wither_skeleton.step", 0.6, 2.5, 3, 4, 0.04),
    hit(14, "block.bell.resonate", 0.55, 3.5),
];
const PLANT: Score = &[
    hit(0, "item.mace.smash_ground", 0.55, 3.5),
    hit(0, "block.soul_sand.place", 0.6, 3.0),
    roll(2, "entity.wither_skeleton.ambient", 0.5, 3.0, 3, 5, -0.04),
];

fn line_from(me: P, aim: P, settings: &Settings, k: f64) -> Oath {
    let to = shape::flat_dir(me, aim);
    let perp = [-to[1], to[0]];
    let center = shape::ahead(me, to, settings.distance * k);
    let len = settings.length * k;
    let from = shape::ahead(center, perp, -len / 2.0);
    let total = (settings.seconds * 20.0).round().max(20.0) as i32;
    Oath {
        from,
        dir: perp,
        len,
        half: settings.half * k,
        left: total,
        total,
    }
}

enum Step {
    Wind { left: i32, line: Oath },
    Leave { left: i32 },
}

pub struct OathLine {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    board: PendingOath,
    prop: Option<Prop>,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl OathLine {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        board: PendingOath,
    ) -> Option<Self> {
        let me = cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let wind = tell::windup(rng, 18, 6, 0.2).max(LOCK + 2);
        let line = line_from(me, aim, &settings, k);
        let pose = Pose::sized(1.15 * k as f32).turned(shape::quat([0.0, 0.0, 1.0], -0.3));
        let prop = Prop::spawn(
            cx.host,
            cx.dimension,
            Body::Item("minecraft:stone_sword"),
            shape::up(me, 2.4 * k),
            [0.0, 0.0],
            pose,
            Style::glowing(GLOW).glide(3),
        );
        let mut oath = Self {
            settings,
            k,
            focus,
            board,
            prop,
            step: Step::Wind { left: wind, line },
            sound: Vec::new(),
            tick: 0,
        };
        oath.sound
            .push((shape::up(me, 1.8 * k), Playing::new(CUE)));
        Some(oath)
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for OathLine {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let Some(me) = cx.position() else {
            return Progress::Done;
        };
        let k = self.k;
        let step = std::mem::replace(&mut self.step, Step::Leave { left: 1 });
        match step {
            Step::Wind { left, mut line } => {
                let locked = left <= LOCK;
                if !locked
                    && let Some(aim) = cx.aim_at(self.focus, REACH * 1.5)
                {
                    line = line_from(me, aim, &self.settings, k);
                }
                let pts = hit::lane_points(line.from, line.dir, line.len, line.half);
                hit::danger(cx, &pts, locked);
                // The blade hangs overhead and grows as the line locks.
                if let Some(prop) = &mut self.prop {
                    prop.glide(
                        cx.host,
                        shape::up(me, 2.4 * k + (left as f64 * 0.03).sin() * 0.06),
                        None,
                    );
                    if locked && left == LOCK {
                        prop.pose(
                            cx.host,
                            Pose::sized(1.4 * k as f32)
                                .turned(shape::quat([0.0, 0.0, 1.0], -0.45)),
                            6,
                            Tier::Show,
                        );
                    }
                }
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.amethyst_block.chime",
                        shape::up(me, 1.2 * k),
                        1.6,
                        0.55,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    // Plant it.
                    *oath::lock(&self.board) = Some(line);
                    self.sound.push((me, Playing::new(PLANT)));
                    let mid = shape::ahead(line.from, line.dir, line.len * 0.5);
                    if let Some(prop) = &mut self.prop {
                        prop.glide(
                            cx.host,
                            shape::up(mid, 0.5 * k),
                            Some([90.0, 25.0]),
                        );
                        let pose = Pose::sized(1.3 * k as f32)
                            .turned(shape::quat([0.0, 0.0, 1.0], 0.45));
                        prop.pose(cx.host, pose, 6, Tier::Show);
                    }
                    let n = ((line.len / 0.9) as usize).max(4);
                    for i in 0..n {
                        let t = i as f64 / (n - 1) as f64;
                        let at = shape::ahead(line.from, line.dir, line.len * t);
                        look::puff(
                            cx.host,
                            cx.level,
                            &SOUL_FLAME.spread(0.3, 0.5, 0.3).count(3),
                            shape::up(at, 0.5),
                            Tier::Show,
                        );
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::LargeSmoke).spread(0.3, 0.3, 0.3).count(3),
                            shape::up(at, 0.3),
                            Tier::Show,
                        );
                    }
                    self.step = Step::Leave { left: 12 };
                } else {
                    self.step = Step::Wind {
                        left: left - 1,
                        line,
                    };
                }
            }
            Step::Leave { left } => {
                if left <= 1 {
                    if let Some(prop) = self.prop.take() {
                        prop.remove(cx.host);
                    }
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
        if let Some(prop) = self.prop.take() {
            prop.remove(host);
        }
    }
}
