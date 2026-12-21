//! Withering Grip: the Dune Husk reaches out with a hand of dry air along a marked lane.
//!
//! The lane is the hand's reach (drawn until it locks, bleached once locked). Whoever it catches
//! loses moisture and is **dragged in toward him** — and if the grip lands, he follows at once
//! with a quick cleave on the grabbed victim. Miss the grip and the attack simply ends: the
//! branch is the read. Physical, blockable.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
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

use super::hit::{self, GLOW, SAND};
use super::thirst;
use super::REACH;

pub const CONFIG: &str = "\
[withering_grip]
# Withering Grip: a lane hand that drains moisture and drags whoever it catches into a quick
# cleave. Miss the grip and there is no follow-up.
damage = 8.0
drain = 30.0
follow_damage = 11.0
follow_drain = 22.0
# Push toward the Husk applied to a grabbed victim.
drag = 1.2
";

struct Settings {
    damage: f32,
    drain: f32,
    follow: f32,
    follow_drain: f32,
    drag: f64,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(super::NAME);
        Self {
            damage: v.ranged("withering_grip.damage", 8.0, 0.0, 1000.0) as f32,
            drain: v.ranged("withering_grip.drain", 30.0, 0.0, 200.0) as f32,
            follow: v.ranged("withering_grip.follow_damage", 11.0, 0.0, 1000.0) as f32,
            follow_drain: v.ranged("withering_grip.follow_drain", 22.0, 0.0, 200.0) as f32,
            drag: v.ranged("withering_grip.drag", 1.2, 0.0, 5.0),
        }
    }
}

const CUE: Score = &[
    hit(0, "entity.husk.ambient", 0.5, 3.5),
    hit(0, "entity.breeze.inhale", 0.55, 3.0),
    roll(4, "block.sand.break", 0.6, 2.0, 3, 5, 0.08),
];
const GRAB: Score = &[
    hit(0, "block.sand.break", 0.5, 3.0),
    hit(0, "entity.breeze.shoot", 0.6, 2.5),
    hit(2, "entity.husk.attack", 0.6, 2.5),
];
const FOLLOW: Score = &[
    hit(0, "entity.husk.attack", 0.55, 3.0),
    hit(0, "entity.player.attack.sweep", 0.6, 2.5),
];
const SLASH: Look = Look::block("minecraft:sand").spread(0.2, 0.2, 0.2).count(1);

enum Step {
    Wind {
        left: i32,
        dir: [f64; 2],
    },
    FollowWind {
        left: i32,
        dir: [f64; 2],
    },
    Leave {
        left: i32,
    },
}

pub struct WitheringGrip {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    step: Step,
    props: Vec<Prop>,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl WitheringGrip {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>) -> Option<Self> {
        let me = cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let k = hit::bulk(cx);
        let dir = shape::flat_dir(me, aim);
        let wind = tell::windup(rng, 14, 6, 0.2).max(2);
        let mut grip = Self {
            settings: Settings::load(),
            k,
            focus,
            step: Step::Wind { left: wind, dir },
            props: Vec::new(),
            sound: Vec::new(),
            tick: 0,
        };
        grip.sound.push((shape::up(me, 1.3 * k), Playing::new(CUE)));
        // Three pieces of sand: the fingertips of the reaching hand.
        for i in 0..3 {
            let pose = Pose::block_centred([0.32 * k as f32, 0.32 * k as f32, 0.32 * k as f32])
                .turned(shape::quat([0.3, 1.0, 0.2], i as f32 * 0.9));
            if let Some(prop) = Prop::spawn(
                cx.host,
                cx.dimension,
                Body::Block("minecraft:sand"),
                shape::up(me, 1.0 * k),
                [0.0, 0.0],
                pose,
                Style::glowing(GLOW).glide(2),
            ) {
                grip.props.push(prop);
            }
        }
        Some(grip)
    }

    fn remove_props(&mut self, host: &mut dyn ServerHost) {
        for prop in self.props.drain(..) {
            prop.remove(host);
        }
    }

    fn place_hand(&self, cx: &mut Ctx<'_>, me: P, dir: [f64; 2], reach: f64) {
        let k = self.k;
        let n = self.props.len().max(1) as f64;
        for (i, prop) in self.props.iter().enumerate() {
            let along = reach * (0.35 + 0.3 * i as f64 / n * 1.15).min(1.0);
            let wiggle = ((self.tick as f64 * 0.35) + i as f64 * 1.7).sin() * 0.12 * k;
            let side = [-dir[1], dir[0]];
            let at = [
                me[0] + dir[0] * along + side[0] * wiggle,
                me[1] + (0.9 + 0.12 * i as f64) * k,
                me[2] + dir[1] * along + side[1] * wiggle,
            ];
            prop.glide(cx.host, at, None);
        }
    }

    fn grab(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, me: P, dir: [f64; 2]) {
        let k = self.k;
        let len = 3.8 * k;
        let half = 0.55 * k;
        let blow = Blow::new(self.settings.damage, Kind::Physical);
        let outcome = hit::lane_hit(cx, me, dir, len, half, 3.0 * k, blow);
        let mut caught: Option<mod_api::EntityRef> = None;
        for victim in &outcome.struck {
            thirst::drain(cx, *victim, self.settings.drain);
            if let Some(at) = victim.position(&*cx.host) {
                let pull = shape::flat_dir(at, me);
                victim.push(cx.host, [pull[0] * self.settings.drag, 0.22, pull[1] * self.settings.drag]);
                look::puff(cx.host, cx.level, &SAND, shape::up(at, 1.0), Tier::Show);
                if caught.is_none() {
                    caught = Some(*victim);
                }
            }
        }
        // The hand closes on the far end of the lane.
        let end = shape::ahead(me, dir, len);
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Poof).spread(half, 0.3 * k, half).speed(0.08).count(12),
            shape::up(end, 0.9 * k),
            Tier::Show,
        );
        look::puff(
            cx.host,
            cx.level,
            &SAND,
            shape::up(end, 0.8 * k),
            Tier::Show,
        );
        self.sound.push((end, Playing::new(GRAB)));
        self.remove_props(cx.host);
        if let Some(victim) = caught {
            let tp = victim.position(&*cx.host);
            self.focus = Some(victim.id());
            let dir = tp
                .map(|at| shape::flat_dir(me, at))
                .unwrap_or(dir);
            let wind = tell::windup(rng, 11, 4, 0.2).max(2);
            self.step = Step::FollowWind { left: wind, dir };
            self.sound.push((shape::up(me, 1.2 * k), Playing::new(FOLLOW)));
        } else {
            self.step = Step::Leave { left: 8 };
        }
    }

    fn follow_cut(&mut self, cx: &mut Ctx<'_>, me: P, dir: [f64; 2]) {
        let k = self.k;
        let radius = 2.3 * k;
        let blow = Blow::new(self.settings.follow, Kind::Physical).push(0.6, 0.25);
        let outcome = hit::arc_hit(cx, me, dir, radius, 1.1, 3.2 * k, blow);
        for victim in &outcome.struck {
            thirst::drain(cx, *victim, self.settings.follow_drain);
        }
        stage::play(
            cx.host,
            cx.dimension,
            Slash {
                center: shape::up(me, 0.9 * k),
                radius: radius * 0.92,
                from: dir,
                sweep: 2.2,
                ticks: 6,
                look: SLASH,
                depth: 2,
                t: 0,
            },
        );
        self.sound.push((shape::up(me, 1.3 * k), Playing::new(FOLLOW)));
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for WitheringGrip {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        let Some(me) = cx.position() else {
            return Progress::Done;
        };
        let k = self.k;
        let step = std::mem::replace(&mut self.step, Step::Leave { left: 0 });
        match step {
            Step::Wind { left, mut dir } => {
                let locked = left <= hit::LOCK;
                if !locked
                    && let Some(aim) = cx.aim_at(self.focus, REACH * 1.5)
                {
                    dir = shape::flat_dir(me, aim);
                }
                let len = 3.8 * k;
                let half = 0.55 * k;
                let pts = hit::lane_points(me, dir, len, half);
                hit::danger(cx, &pts, locked);
                self.place_hand(cx, me, dir, len * 0.86);
                if left == hit::LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "entity.breeze.charge",
                        shape::up(me, 1.2 * k),
                        1.6,
                        0.7,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    self.grab(cx, rng, me, dir);
                } else {
                    self.step = Step::Wind { left: left - 1, dir };
                }
            }
            Step::FollowWind { left, mut dir } => {
                let locked = left <= hit::LOCK;
                if !locked
                    && let Some(aim) = cx.aim_at(self.focus, REACH * 1.5)
                {
                    dir = shape::flat_dir(me, aim);
                }
                let pts = hit::arc_points(me, dir, 2.3 * k, 1.1);
                hit::danger(cx, &pts, locked);
                if left <= 1 {
                    self.follow_cut(cx, me, dir);
                    self.step = Step::Leave { left: 8 };
                } else {
                    self.step = Step::FollowWind { left: left - 1, dir };
                }
            }
            Step::Leave { left } => {
                if left <= 1 {
                    self.remove_props(cx.host);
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
        self.remove_props(host);
    }
}
