//! Gate Slam: the Cinder Knight lifts its blade and drives it into the ground at its feet.
//!
//! A marked disc around it (blight green tracking nothing — it cannot miss its own feet — and
//! pale blight-white locked) warns of the slam. When the blade lands, all within the disc take
//! physical damage (full at the centre, `edge_share` of it at the rim) and are thrown back hard
//! — across a blight line if one is planted behind you. Physical: armor and armor toughness
//! help and a raised shield holds it. Then the Knight leans on its planted blade for a moment:
//! the opening.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Debris, Shockwave};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::hit::{self, GLOW, LOCK};
use super::{NAME, REACH};

pub const CONFIG: &str = "\
[gate_slam]
# Gate Slam: a slam on the disc around him; physical, hardest at the centre, throws you back.
damage = 16.0
edge_share = 0.5
radius = 3.1
wind_up_ticks = 20
wind_up_jitter = 6
";

struct Settings {
    damage: f32,
    edge: f32,
    radius: f64,
    wind: i32,
    jitter: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            damage: v.ranged("gate_slam.damage", 16.0, 0.0, 1000.0) as f32,
            edge: v.ranged("gate_slam.edge_share", 0.5, 0.0, 1.0) as f32,
            radius: v.ranged("gate_slam.radius", 3.1, 0.5, 10.0),
            wind: v.ranged("gate_slam.wind_up_ticks", 20.0, 4.0, 200.0) as i32,
            jitter: v.ranged("gate_slam.wind_up_jitter", 6.0, 0.0, 100.0) as i32,
        }
    }
}

const SETTLE: i32 = 16;

const CUE: Score = &[
    hit(0, "entity.wither_skeleton.ambient", 0.55, 3.5),
    hit(0, "item.goat_horn.sound.1", 0.6, 3.5),
    roll(4, "block.stone.hit", 0.6, 2.5, 3, 4, 0.05),
];
const SLAM: Score = &[
    hit(0, "item.mace.smash_ground_heavy", 0.55, 4.0),
    hit(0, "block.stone.break", 0.6, 2.5),
    roll(2, "block.stone_bricks.break", 0.55, 2.5, 3, 3, -0.05),
];

enum Step {
    Wind {
        left: i32,
    },
    Settle {
        left: i32,
    },
}

pub struct GateSlam {
    settings: Settings,
    k: f64,
    me: P,
    prop: Option<Prop>,
    planted: bool,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl GateSlam {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng) -> Option<Self> {
        let me = cx.position()?;
        cx.aim_at(None, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let wind = tell::windup(rng, settings.wind, settings.jitter, 0.2).max(LOCK + 2);
        let pose = Pose::sized(1.15 * k as f32).turned(shape::quat([0.0, 0.0, 1.0], -0.35));
        let prop = Prop::spawn(
            cx.host,
            cx.dimension,
            Body::Item("minecraft:stone_sword"),
            shape::up(me, 2.4 * k),
            [0.0, 0.0],
            pose,
            Style::glowing(GLOW).glide(3),
        );
        let mut slam = Self {
            settings,
            k,
            me,
            prop,
            planted: false,
            step: Step::Wind { left: wind },
            sound: Vec::new(),
            tick: 0,
        };
        slam.sound
            .push((shape::up(me, 1.8 * k), Playing::new(CUE)));
        Some(slam)
    }

    fn land(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let k = self.k;
        let radius = self.settings.radius * k;
        let me = self.me;
        let height = 2.6 * k;
        for (entity, at) in hit::around(cx, me, radius, height) {
            let d = shape::flat_distance(at, me);
            if d > radius {
                continue;
            }
            let share = 1.0 - (1.0 - self.settings.edge) * (d / radius) as f32;
            let blow = Blow {
                damage: self.settings.damage * share,
                push: 1.2,
                lift: 0.5,
                kind: Kind::Physical,
            };
            if strike::land(cx, entity, me, blow, None)
                && let Some(p) = entity.position(&*cx.host)
            {
                hit::hit_sparks(cx, p);
            }
        }
        impact::flash(cx.host, cx.level, shape::up(me, 0.5), 0xF4FFD9, Tier::Show);
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(me, radius + 2.0, 12, hit::AIM),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(me, radius + 3.5, 18, hit::BLIGHT),
        );
        Debris::burst(
            cx.host,
            cx.dimension,
            "minecraft:stone_bricks",
            me,
            5,
            0.5,
            0.28,
            rng,
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::SoulFlame).spread(radius * 0.45, 0.5, radius * 0.45).speed(0.06).count(16),
            shape::up(me, 0.5),
            Tier::Show,
        );
        self.sound.push((shape::up(me, 0.6), Playing::new(SLAM)));
        self.planted = true;
        if let Some(prop) = &mut self.prop {
            let at = shape::ahead(me, [0.0, 1.0], 0.9 * k);
            prop.glide(cx.host, shape::up(at, 0.6 * k), Some([90.0, 25.0]));
            let pose = Pose::sized(1.4 * k as f32).turned(shape::quat([0.0, 0.0, 1.0], 0.5));
            prop.pose(cx.host, pose, 6, Tier::Show);
        }
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for GateSlam {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        let k = self.k;
        let radius = self.settings.radius * k;
        let step = std::mem::replace(&mut self.step, Step::Settle { left: 0 });
        match step {
            Step::Wind { left } => {
                let locked = left <= LOCK;
                let pts = hit::disc_points(self.me, radius);
                hit::danger(cx, &pts, locked);
                if let Some(prop) = &mut self.prop {
                    prop.glide(
                        cx.host,
                        shape::up(self.me, 2.4 * k + (left as f64 * 0.03).sin() * 0.06),
                        None,
                    );
                    if locked && left == LOCK {
                        prop.pose(
                            cx.host,
                            Pose::sized(1.45 * k as f32)
                                .turned(shape::quat([0.0, 0.0, 1.0], -0.5)),
                            6,
                            Tier::Show,
                        );
                    }
                }
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.anvil.place",
                        shape::up(self.me, 1.2 * k),
                        2.0,
                        0.5,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    self.land(cx, rng);
                    self.step = Step::Settle { left: SETTLE };
                } else {
                    self.step = Step::Wind { left: left - 1 };
                }
            }
            Step::Settle { left } => {
                if left % 5 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Smoke).spread(0.6, 0.25, 0.6).speed(0.02).count(3),
                        shape::up(self.me, 0.4),
                        Tier::Ambient,
                    );
                }
                if left <= 1 {
                    if let Some(prop) = self.prop.take() {
                        prop.remove(cx.host);
                    }
                    self.tick_sounds(cx);
                    return Progress::Done;
                }
                self.step = Step::Settle { left: left - 1 };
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
