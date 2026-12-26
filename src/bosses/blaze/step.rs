//! Flare Step: the Blaze goes out like a doused fire (a hiss of smoke, and it's gone) and a
//! ring kindles on the ground behind its target. A second ring inside it grows to meet the
//! first: when they touch, the Blaze bursts out of the ground in a nova of flame. Step out of
//! the ring before then. In its second wind it steps twice.
//!
//! Soul fire: armor and shields don't help.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Shockwave};
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::kit::{self, FIRE_BLAST, FLAME, LOCK, WHITE_HOT};

pub const CONFIG: &str = "\
[flare_step]
# It vanishes and bursts out behind its target in a ring of flame (twice in its second wind).
range = 24.0
damage = 11.0
radius = 4.4
";

/// How far behind the target it surfaces.
const BEHIND: f64 = 3.0;

const VANISH: Score = &[
    hit(0, "block.fire.extinguish", 0.5, 4.0),
    hit(0, "entity.blaze.hurt", 0.5, 2.0),
    roll(3, "block.lava.pop", 0.5, 2.0, 4, 4, 0.1),
];
const KINDLE: Score = &[roll(0, "block.fire.ambient", 0.6, 3.0, 5, 3, 0.12), hit(6, "block.respawn_anchor.charge", 0.7, 2.0)];
const BURST: Score = &[
    hit(0, "entity.blaze.shoot", 0.5, 4.0),
    hit(0, "item.firecharge.use", 0.5, 3.0),
    hit(1, "block.basalt.break", 0.5, 3.0),
    hit(2, "entity.blaze.ambient", 0.5, 3.0),
];

enum Step {
    /// Gone; the ring kindles. `left` ticks to the burst.
    Hidden { left: i32, total: i32 },
    /// Out, a breath before the next step or the end.
    Out { left: i32 },
}

pub struct FlareStep {
    boss: u32,
    focus: Option<u32>,
    range: f64,
    damage: f32,
    radius: f64,
    steps_left: i32,
    at: P,
    step: Step,
    sound: Vec<(P, Playing)>,
    hidden: bool,
}

impl FlareStep {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let v = config::current(super::NAME);
        let range = v.ranged("flare_step.range", 24.0, 4.0, 64.0);
        cx.aim_at(focus, range)?;
        let mut me = Self {
            boss: cx.entity.id(),
            focus,
            range,
            damage: v.ranged("flare_step.damage", 11.0, 0.0, 1000.0) as f32,
            radius: v.ranged("flare_step.radius", 4.4, 1.0, 8.0),
            steps_left: if enraged { 2 } else { 1 },
            at: cx.position()?,
            step: Step::Out { left: 0 },
            sound: Vec::new(),
            hidden: false,
        };
        me.vanish(cx, rng, 15);
        Some(me)
    }

    fn vanish(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, least: i32) {
        let Some(me) = cx.position() else { return };
        let body = shape::up(me, 1.0);
        look::puff(cx.host, cx.level, &Look::of(Pt::LargeSmoke).spread(0.6, 0.9, 0.6).speed(0.05).count(40), body, Tier::Show);
        look::puff(cx.host, cx.level, &Look::of(Pt::Cloud).spread(0.4, 0.6, 0.4).speed(0.08).count(12), body, Tier::Show);
        self.sound.push((body, Playing::new(VANISH)));
        cx.entity.set_invisible(cx.host, true);
        self.hidden = true;
        // Surfaces behind its target, as seen from where it stood.
        if let Some(target) = cx.aim_at(self.focus, self.range * 1.5) {
            let dir = shape::flat_dir(me, target);
            let spot = shape::ahead(target, dir, BEHIND);
            self.at = cx.ground_below(shape::up(spot, 1.0), 3.0, 8.0).or_else(|| cx.ground_below(shape::up(target, 0.5), 2.0, 6.0)).unwrap_or(target);
        }
        self.sound.push((self.at, Playing::new(KINDLE)));
        let total = kit::windup(rng, least, 7, 0.2) + LOCK;
        self.step = Step::Hidden { left: total, total };
        self.steps_left -= 1;
    }

    fn burst(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let at = self.at;
        cx.entity.teleport_to(cx.host, shape::up(at, 0.2), None);
        cx.entity.set_invisible(cx.host, false);
        self.hidden = false;
        let blow = Blow::new(self.damage, Kind::Soul).push(1.1, 0.5);
        strike::disc(cx, at, self.radius, 3.0, blow, 0.5, None);
        impact::flash(cx.host, cx.level, shape::up(at, 1.0), WHITE_HOT, Tier::Show);
        impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 0.5), &Blast { radius: 4.2, ..FIRE_BLAST }, Tier::Show);
        stage::play(cx.host, cx.dimension, Shockwave::new(at, self.radius + 1.5, 7, FLAME).trail(Look::of(Pt::Lava)));
        stage::play(cx.host, cx.dimension, Column::new(at, 5.0, 0.5, 4, 4, Look::of(Pt::Flame).spread(0.15, 0.3, 0.15)));
        look::puff(cx.host, cx.level, &Look::block("minecraft:netherrack").spread(1.2, 0.2, 1.2).speed(0.25).count(24), at, Tier::Show);
        self.sound.push((at, Playing::new(BURST)));
        let _ = rng;
    }
}

impl Attack for FlareStep {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        match self.step {
            Step::Hidden { left, total } => {
                let locked = left <= LOCK;
                let ground = shape::up(self.at, 0.1);
                let mut points = shape::ring(ground, self.radius, 26, 0.0);
                let grow = 1.0 - (left - 1).max(0) as f64 / total as f64;
                points.extend(shape::ring(ground, (self.radius * grow).max(0.3), (18.0 * grow) as usize + 4, left as f64 * 0.2));
                kit::danger(cx, &points, locked);
                if left % 4 == 0 {
                    look::puff(cx.host, cx.level, &Look::of(Pt::SmallFlame).spread(self.radius * 0.4, 0.05, self.radius * 0.4).count(6), ground, Tier::Ambient);
                }
                if left == LOCK {
                    sound::play(cx.host, cx.level, "block.respawn_anchor.set_spawn", ground, 2.0, 0.8, Tier::Danger);
                }
                self.step = if left <= 1 {
                    self.burst(cx, rng);
                    Step::Out { left: 6 }
                } else {
                    Step::Hidden { left: left - 1, total }
                };
            }
            Step::Out { left } => {
                if left <= 1 {
                    if self.steps_left > 0 {
                        self.vanish(cx, rng, 10);
                    } else {
                        return self.finish(cx);
                    }
                } else {
                    self.step = Step::Out { left: left - 1 };
                }
            }
        }
        self.sound.retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if self.hidden
            && let Some(entity) = host.entity(self.boss)
        {
            entity.set_invisible(host, false);
        }
        self.hidden = false;
    }
}

impl FlareStep {
    fn finish(&mut self, cx: &mut Ctx<'_>) -> Progress {
        if self.hidden {
            cx.entity.set_invisible(cx.host, false);
            self.hidden = false;
        }
        Progress::Done
    }
}
