//! Frost Shot: one frozen arrow loosed down a marked lane from the archer's bow.
//!
//! The lane follows the mark while it is aimed (cold blue), locks (frost-white) for the last
//! ticks, then an arrow flies it. Solid cover stops the lane short: the telegraph shows the
//! shortened lane and the hit is only that far. Below half health the archer sometimes looses a
//! second shot after the first, at wherever the mark has moved to by then.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::tell::Voices;
use crate::common::cine::stage::{self, Shockwave};
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};
use super::cold::{self, Queue};

pub const CONFIG: &str = "\
[glacial_shot]
# A frozen arrow loosed down a marked lane. Cover stops the lane short.
range = 40.0
damage = 12.0
# Half-width of the lane.
width = 1.2
# Below half health: chance a second shot follows the first.
follow_chance = 0.55
";

const DRAW: Score = &[
    hit(0, "item.crossbow.loading_start", 0.5, 4.0),
    roll(0, "entity.skeleton.ambient", 0.75, 2.0, 3, 7, 0.06),
    roll(8, "block.powder_snow.step", 0.9, 2.0, 4, 4, 0.08),
    hit(14, "item.goat_horn.sound.2", 0.55, 3.0),
];
const REFIT: Score = &[
    hit(0, "item.crossbow.loading_middle", 0.55, 3.5),
    hit(4, "block.glass.place", 0.7, 2.5),
];
const LOOSE: Score = &[
    hit(0, "entity.arrow.shoot", 0.5, 5.0),
    hit(0, "block.glass.break", 0.7, 4.0),
    hit(1, "item.trident.throw", 0.6, 3.5),
];

fn arrow_pose(scale: f32) -> Pose {
    Pose::sized(scale).turned(shape::quat([0.0, 0.0, 1.0], -std::f32::consts::FRAC_PI_4))
}

struct Flying {
    prop: Option<Prop>,
    from: P,
    dir: [f64; 2],
    length: f64,
    at: f64,
}

pub struct FrostShot {
    from: P,
    dir: [f64; 2],
    length: f64,
    half: f64,
    range: f64,
    damage: f32,
    left: i32,
    /// Ticks until the follow-up shot begins aiming (0: none pending).
    delay: i32,
    shots_left: u8,
    focus: Option<u32>,
    flying: Vec<Flying>,
    voices: Voices,
    queue: Queue,
    locked_clicked: bool,
    tick: i32,
}

impl FrostShot {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let range = aim::value("glacial_shot.range", 40.0, 4.0, 64.0);
        let target = cx.aim_at(focus, range)?;
        let from = aim::ground(cx, cx.position()?);
        let dir = shape::flat_dir(from, target);
        let half = aim::value("glacial_shot.width", 1.2, 0.4, 4.0) * 0.5;
        let length = aim::lane_cover(cx, from, dir, range, 2.4);
        if length < 2.0 {
            return None;
        }
        let follow = enraged && rng.unit() < aim::value("glacial_shot.follow_chance", 0.55, 0.0, 1.0);
        let mut voices = Voices::default();
        if let Some(eyes) = cx.eyes() {
            voices.play(eyes, DRAW);
        }
        Some(Self {
            from,
            dir,
            length,
            half,
            range,
            damage: aim::value("glacial_shot.damage", 12.0, 0.0, 1000.0) as f32,
            left: aim::windup(rng, 22, 8, 0.25) + PALETTE.lock,
            delay: 0,
            shots_left: if follow { 2 } else { 1 },
            focus,
            flying: Vec::new(),
            voices,
            queue: cold::new_queue(),
            locked_clicked: false,
            tick: 0,
        })
    }

    pub fn with_queue(mut self, queue: Queue) -> Self {
        self.queue = queue;
        self
    }

    fn aim(&mut self, cx: &Ctx<'_>, target: P) {
        let from = self.from;
        self.dir = shape::flat_dir(from, target);
        self.length = aim::lane_cover(cx, from, self.dir, self.range, 2.4);
    }

    fn fire(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let blow = Blow::new(self.damage, Kind::Physical).push(0.5, 0.2);
        let struck = strike::lane(cx, self.from, self.dir, self.length, self.half, 2.6, blow, None);
        for entity in struck {
            cold::chill(&self.queue, entity.id(), 1);
        }
        let start = shape::up(self.from, 1.0);
        let prop = Prop::spawn(
            cx.host,
            cx.dimension,
            Body::Item("minecraft:arrow"),
            start,
            [shape::yaw_of(self.dir), 90.0],
            arrow_pose(1.8),
            Style::glowing(aim::LOCKED as i32).glide(2),
        );
        self.flying.push(Flying {
            prop,
            from: self.from,
            dir: self.dir,
            length: self.length,
            at: 0.0,
        });
        self.voices.play(self.from, LOOSE);
        // Frost tears along the lane behind the arrow.
        let tip = shape::ahead(self.from, self.dir, self.length);
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(self.from, 1.0, 6, Look::of(Pt::Snowflake).count(2)),
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::dust(aim::LOCKED, 1.6).spread(0.3, 0.3, 0.3).count(10),
            shape::up(tip, 1.0),
            Tier::Show,
        );
        let _ = rng;
    }
}

impl Attack for FrostShot {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        // Fly the arrows already loose.
        for f in &mut self.flying {
            f.at += 2.8;
            if f.at >= f.length {
                if let Some(prop) = f.prop.take() {
                    stage::later(
                        cx.host,
                        cx.dimension,
                        0,
                        stage::Keyframed::new(prop, vec![(10, arrow_pose(1.8)), (6, arrow_pose(0.01))], 0),
                    );
                }
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Snowflake).spread(0.4, 0.4, 0.4).count(8),
                    shape::up(shape::ahead(f.from, f.dir, f.length), 1.0),
                    Tier::Show,
                );
            } else if let Some(prop) = &f.prop {
                let at = shape::up(shape::ahead(f.from, f.dir, f.at), 1.0);
                prop.glide(cx.host, at, Some([shape::yaw_of(f.dir), 90.0]));
            }
        }
        self.flying.retain(|f| f.prop.is_some());

        if self.left > 0 {
            if self.left > PALETTE.lock {
                if let Some(target) = cx.aim_at(self.focus, self.range) {
                    let from = self.from;
                    let dir = shape::flat_dir(from, target);
                    self.dir = dir;
                    self.length = aim::lane_cover(cx, from, dir, self.range, 2.4);
                }
            }
            let pts = aim::lane_points(self.from, self.dir, self.length, self.half);
            PALETTE.draw(cx, &pts, self.left);
            if self.tick % 3 == 0 {
                let at = shape::ahead(self.from, self.dir, (self.tick as f64 * 1.3) % self.length.max(1.0));
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Snowflake).count(2),
                    shape::up(at, 0.4),
                    Tier::Ambient,
                );
            }
            if self.left == PALETTE.lock && !self.locked_clicked {
                self.locked_clicked = true;
                sound::play(cx.host, cx.level, "block.glass.place", shape::up(self.from, 1.0), 2.6, 1.7, Tier::Danger);
            }
            self.left -= 1;
            if self.left == 0 {
                self.fire(cx, rng);
                self.shots_left = self.shots_left.saturating_sub(1);
                if self.shots_left > 0 {
                    self.delay = 8 + (rng.unit() * 8.0) as i32;
                    if let Some(eyes) = cx.eyes() {
                        self.voices.play(eyes, REFIT);
                    }
                }
            }
        } else if self.delay > 0 {
            self.delay -= 1;
            if self.delay == 0 {
                if let Some(target) = cx.aim_at(self.focus, self.range) {
                    self.aim(cx, target);
                }
                self.left = aim::windup(rng, 14, 6, 0.3) + PALETTE.lock;
                self.locked_clicked = false;
            }
        }
        self.voices.tick(cx.host, cx.level);
        if self.left <= 0 && self.delay <= 0 && self.shots_left == 0 && self.flying.is_empty() {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for f in self.flying.drain(..) {
            if let Some(prop) = f.prop {
                prop.remove(host);
            }
        }
    }
}
