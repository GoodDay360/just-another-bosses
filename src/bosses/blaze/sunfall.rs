//! Sunfall (second wind only): the Blaze climbs into the air and gathers the fire it stole
//! into a sun over its head, a core of magma swelling and turning as flame spirals into it.
//! On the ground below, a wide ring marks the fall; a second ring grows from the centre to meet
//! it, and when they touch (white-hot for the last beat) the Blaze drives the sun into the
//! earth. Everything inside the ring burns, hardest at the centre: run out of it. Then the
//! Blaze lies spent among the embers for a moment: the opening.
//!
//! Soul fire: armor and shields don't help.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Debris, Rain, Shockwave, Vortex};
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::kit::{self, EMBER, FIRE_BLAST, FLAME, LOCK, WHITE_HOT};

pub const CONFIG: &str = "\
[sunfall]
# Second wind only: it climbs, gathers a sun and drives it down; everything inside the marked
# ring burns (full damage at the centre, `edge_share` of it at the rim). Run out of the ring.
damage = 12.0
edge_share = 0.4
radius = 11.5
";

/// Ticks: climbing, gathering (the ring's countdown), the fall, lying spent.
const CLIMB: i32 = 14;
const GATHER: i32 = 38;
const FALL: i32 = 4;
const SPENT: i32 = 16;
const HEIGHT: f64 = 6.0;

const GATHER_SCORE: Score = &[
    hit(0, "entity.blaze.ambient", 0.5, 4.0),
    hit(0, "item.goat_horn.sound.3", 0.5, 4.0),
    roll(4, "block.fire.ambient", 0.5, 3.0, 12, 4, 0.05),
    roll(10, "block.respawn_anchor.charge", 0.5, 3.0, 5, 9, 0.14),
    roll(30, "block.beacon.ambient", 0.6, 3.0, 4, 6, 0.2),
];
const IMPACT: Score = &[
    hit(0, "entity.generic.explode", 0.5, 5.0),
    hit(0, "item.mace.smash_ground_heavy", 0.5, 4.0),
    hit(1, "entity.lightning_bolt.thunder", 0.6, 2.0),
    hit(3, "entity.blaze.death", 0.5, 2.0),
    roll(6, "block.lava.extinguish", 0.6, 2.5, 4, 5, -0.03),
];

pub struct Sunfall {
    t: i32,
    ground: P,
    damage: f32,
    edge: f32,
    radius: f64,
    sun: Option<Prop>,
    sound: Vec<(P, Playing)>,
}

impl Sunfall {
    pub fn start(cx: &mut Ctx<'_>, _rng: &mut Rng) -> Option<Self> {
        let v = config::current(super::NAME);
        if cx.fighters(32.0).is_empty() && cx.target().is_none() {
            return None;
        }
        let me = cx.position()?;
        let ground = cx.ground_below(shape::up(me, 0.5), 2.0, 12.0).unwrap_or(me);
        Some(Self {
            t: 0,
            ground,
            damage: v.ranged("sunfall.damage", 12.0, 0.0, 1000.0) as f32,
            edge: v.ranged("sunfall.edge_share", 0.4, 0.0, 1.0) as f32,
            radius: v.ranged("sunfall.radius", 11.5, 3.0, 20.0),
            sun: None,
            sound: Vec::new(),
        })
    }

    fn sun_at(&self) -> P {
        shape::up(self.ground, HEIGHT + 3.2)
    }

    fn hover(&self, cx: &mut Ctx<'_>, height: f64) {
        cx.entity.teleport_to(cx.host, shape::up(self.ground, height), None);
    }
}

impl Attack for Sunfall {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        let t = self.t;
        self.t += 1;
        let ring_ground = shape::up(self.ground, 0.15);
        let fall_at = CLIMB + GATHER;
        if t == 0 {
            self.sound.push((self.sun_at(), Playing::new(GATHER_SCORE)));
            look::puff(cx.host, cx.level, &Look::of(Pt::Flame).spread(0.5, 0.2, 0.5).speed(0.15).count(30), ring_ground, Tier::Show);
        }
        if t < CLIMB {
            self.hover(cx, HEIGHT * shape::ease((t + 1) as f64 / CLIMB as f64));
        } else if t < fall_at {
            self.hover(cx, HEIGHT + ((t as f64) * 0.2).sin() * 0.15);
        }
        if t == 6 {
            let pose = Pose::block_centred([0.3; 3]);
            self.sun = Prop::spawn(cx.host, cx.dimension, Body::Block("minecraft:magma_block"), self.sun_at(), [0.0, 0.0], pose, Style::glowing(EMBER as i32).glide(3));
            stage::play(cx.host, cx.dimension, Vortex { center: shape::up(self.ground, HEIGHT), radius: 11.0, height: 5.0, ticks: GATHER + CLIMB - 8, arms: 7, inward: true, look: FLAME, t: 0 });
            stage::play(cx.host, cx.dimension, Rain { center: self.ground, radius: self.radius + 2.0, height: 8.0, rate: 6, ticks: GATHER + CLIMB, look: Look::of(Pt::Ash).count(2), t: 0 });
        }
        if t == 9
            && let Some(sun) = &mut self.sun
        {
            let axis = [0.36, 0.86, 0.36];
            sun.pose(cx.host, Pose::block_centred([2.8; 3]).turned(shape::quat(axis, 3.0)), (fall_at - 9).min(59), Tier::Show);
        }
        // The countdown on the ground, from the start of the gathering to the fall.
        if (CLIMB..fall_at).contains(&t) {
            let left = fall_at - t;
            let locked = left <= LOCK;
            let grow = shape::ease_in(1.0 - left as f64 / GATHER as f64);
            let mut points = shape::ring(ring_ground, self.radius, 48, 0.0);
            if t % 2 == 0 || locked {
                points.extend(shape::ring(ring_ground, (self.radius * grow).max(0.4), (36.0 * grow) as usize + 6, t as f64 * 0.1));
            }
            kit::danger(cx, &points, locked);
            if left == LOCK {
                sound::play(cx.host, cx.level, "block.respawn_anchor.set_spawn", ring_ground, 3.0, 0.5, Tier::Danger);
                impact::flash(cx.host, cx.level, self.sun_at(), WHITE_HOT, Tier::Show);
            }
            if t % 3 == 0 {
                look::puff(cx.host, cx.level, &Look::of(Pt::Lava).spread(1.0, 1.0, 1.0).count(2), self.sun_at(), Tier::Ambient);
                look::puff(cx.host, cx.level, &Look::dust(WHITE_HOT, 2.5).spread(1.2, 1.2, 1.2).count(4), self.sun_at(), Tier::Ambient);
            }
        }
        // The fall: the sun and the Blaze come down together.
        if (fall_at..fall_at + FALL).contains(&t) {
            let k = shape::ease_in((t - fall_at + 1) as f64 / FALL as f64);
            let height = HEIGHT * (1.0 - k);
            self.hover(cx, height);
            if let Some(sun) = &self.sun {
                sun.glide(cx.host, shape::up(self.ground, height + 3.2 * (1.0 - k) + 0.6), None);
            }
            look::puff(cx.host, cx.level, &Look::of(Pt::Flame).spread(0.6, 1.0, 0.6).speed(0.05).count(12), shape::up(self.ground, height + 1.0), Tier::Show);
        }
        if t == fall_at + FALL {
            let blow = Blow::new(self.damage, Kind::Soul).push(1.4, 0.7);
            strike::disc(cx, self.ground, self.radius, 4.0, blow, self.edge, None);
            if let Some(sun) = self.sun.take() {
                sun.remove(cx.host);
            }
            let at = self.ground;
            impact::flash(cx.host, cx.level, shape::up(at, 1.0), WHITE_HOT, Tier::Show);
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 0.5), &Blast { radius: 8.5, centre: "minecraft:explosion_emitter", ..FIRE_BLAST }, Tier::Show);
            stage::play(cx.host, cx.dimension, Shockwave::new(at, self.radius + 3.0, 14, FLAME).trail(Look::of(Pt::Lava)));
            stage::play(cx.host, cx.dimension, Shockwave::new(at, self.radius + 6.0, 22, Look::of(Pt::LargeSmoke).speed(0.02)));
            stage::play(cx.host, cx.dimension, Column::new(at, 16.0, 1.0, 5, 12, Look::of(Pt::Flame).spread(0.3, 0.6, 0.3)));
            Debris::burst(cx.host, cx.dimension, "minecraft:magma_block", at, 9, 0.75, 0.5, rng);
            Debris::burst(cx.host, cx.dimension, "minecraft:netherrack", at, 6, 0.6, 0.45, rng);
            look::puff(cx.host, cx.level, &Look::block("minecraft:netherrack").spread(3.0, 0.3, 3.0).speed(0.3).count(60), at, Tier::Show);
            self.sound.push((at, Playing::new(IMPACT)));
        }
        if t > fall_at + FALL && t % 4 == 0 {
            // Spent: embers flicker on the burnt ground around it.
            look::puff(cx.host, cx.level, &Look::of(Pt::SmallFlame).spread(self.radius * 0.4, 0.1, self.radius * 0.4).count(10), shape::up(self.ground, 0.2), Tier::Ambient);
        }
        self.sound.retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
        if t >= fall_at + FALL + SPENT {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(sun) = self.sun.take() {
            sun.remove(host);
        }
    }
}
