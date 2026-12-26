//! The Greedy Villager's ender pearl: it throws a pearl across the arena like a player and
//! blinks to wherever it lands — once in the first phase, twice in the second. No damage; it
//! is how the Villager keeps its distance and gets behind you.
//!
//! The pearl is a glowing `ender_pearl` item display arcing from its hand to the landing spot
//! (a ground-checked point 5-9 blocks out from its prey); it throws with the vanilla sound and
//! lands in a burst of portal motes and the enderman's teleport crack.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound;
use crate::common::rng::Rng;

use super::hit;
use super::{NAME, REACH};

const PEARL: u32 = 0x3FE0C0;
const MINT: u32 = 0xA8FFE0;

/// Ticks a pearl hangs in the air.
const FLIGHT: i32 = 10;

pub struct PearlToss {
    from: P,
    to: P,
    prop: Option<Prop>,
    hops_left: i32,
    flight: i32,
    aim: Option<u32>,
}

impl PearlToss {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, hops: i32) -> Option<Self> {
        let from = cx.position()?;
        let k = hit::bulk(cx);
        let to = landing(cx, rng, focus)?;
        let hand = [from[0], from[1] + 1.35 * k, from[2]];
        let pose = Pose::sized(0.85).turned(shape::quat([0.0, 1.0, 0.0], rng.unit() as f32 * 6.0));
        let prop = Prop::spawn(
            cx.host,
            cx.dimension,
            Body::Item("minecraft:ender_pearl"),
            hand,
            [0.0, 0.0],
            pose,
            Style::glowing(PEARL as i32).glide(2),
        );
        sound::play(cx.host, cx.level, "entity.ender_pearl.throw", hand, 2.6, 1.0, Tier::Show);
        look::puff(
            cx.host,
            cx.level,
            &Look::dust(MINT, 1.2).spread(0.25, 0.25, 0.25).count(8),
            hand,
            Tier::Show,
        );
        Some(Self {
            from: hand,
            to,
            prop,
            hops_left: hops.max(1),
            flight: 0,
            aim: focus,
        })
    }

    fn arc(&self, k: f64) -> P {
        let mid = [
            (self.from[0] + self.to[0]) * 0.5,
            self.from[1].max(self.to[1]) + 2.6,
            (self.from[2] + self.to[2]) * 0.5,
        ];
        // Quadratic bezier through the high middle.
        let a = [
            self.from[0] + (mid[0] - self.from[0]) * k,
            self.from[1] + (mid[1] - self.from[1]) * k,
            self.from[2] + (mid[2] - self.from[2]) * k,
        ];
        let b = [
            mid[0] + (self.to[0] - mid[0]) * k,
            mid[1] + (self.to[1] - mid[1]) * k,
            mid[2] + (self.to[2] - mid[2]) * k,
        ];
        [
            a[0] + (b[0] - a[0]) * k,
            a[1] + (b[1] - a[1]) * k,
            a[2] + (b[2] - a[2]) * k,
        ]
    }

    fn land(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) {
        if let Some(prop) = self.prop.take() {
            prop.remove(cx.host);
        }
        // Blink: a puff where it left, a crack where it arrives.
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::ReversePortal).spread(0.5, 0.8, 0.5).speed(0.08).count(14),
            self.from,
            Tier::Show,
        );
        cx.entity.teleport_to(cx.host, self.to, None);
        sound::play(cx.host, cx.level, "entity.enderman.teleport", self.to, 2.4, 1.25, Tier::Show);
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Portal).spread(0.5, 0.9, 0.5).speed(0.1).count(18),
            shape::up(self.to, 1.0),
            Tier::Show,
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::dust(PEARL, 1.4).spread(0.4, 0.6, 0.4).count(12),
            shape::up(self.to, 1.0),
            Tier::Show,
        );
    }
}

/// A ground-checked spot 5 to 9 blocks out from the Villager's prey.
fn landing(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>) -> Option<P> {
    let me = cx.position()?;
    let aim = cx.aim_at(focus, REACH).unwrap_or(me);
    for _ in 0..8 {
        let a = rng.unit() * std::f64::consts::TAU;
        let r = rng.range(5.0, 9.0);
        let spot = [aim[0] + a.cos() * r, aim[1] + 1.0, aim[2] + a.sin() * r];
        // Not right on top of where it already stands.
        if shape::flat_distance(spot, me) < 2.5 {
            continue;
        }
        if let Some(ground) = cx.ground_below(spot, 3.0, 8.0) {
            return Some(ground);
        }
    }
    cx.ground_below([aim[0], aim[1] + 1.0, aim[2]], 3.0, 8.0)
}

impl Attack for PearlToss {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.flight += 1;
        let k = (self.flight as f64 / FLIGHT as f64).clamp(0.0, 1.0);
        let here = self.arc(k);
        if let Some(prop) = &self.prop {
            prop.glide(cx.host, here, Some([self.flight as f32 * 55.0, 0.0]));
        }
        if self.flight % 2 == 0 {
            look::puff(
                cx.host,
                cx.level,
                &Look::dust(PEARL, 1.1).spread(0.12, 0.12, 0.12).speed(0.02).count(1),
                here,
                Tier::Ambient,
            );
        }
        if self.flight >= FLIGHT {
            self.land(cx, rng);
            self.hops_left -= 1;
            if self.hops_left > 0
                && let Some(to) = landing(cx, rng, self.aim)
                && let Some(from) = cx.position()
            {
                let hand = [from[0], from[1] + 1.4, from[2]];
                let pose = Pose::sized(0.85);
                self.prop = Prop::spawn(
                    cx.host,
                    cx.dimension,
                    Body::Item("minecraft:ender_pearl"),
                    hand,
                    [0.0, 0.0],
                    pose,
                    Style::glowing(PEARL as i32).glide(2),
                );
                sound::play(cx.host, cx.level, "entity.ender_pearl.throw", hand, 2.4, 1.1, Tier::Show);
                self.from = hand;
                self.to = to;
                self.flight = 0;
                return Progress::Running;
            }
            return Progress::Done;
        }
        let _ = NAME;
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(prop) = self.prop.take() {
            prop.remove(host);
        }
    }
}
