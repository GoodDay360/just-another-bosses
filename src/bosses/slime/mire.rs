//! Mire: a marked circle is splashed with slime that bursts, then lies soft on the ground.
//!
//! The burst is Soul (through armour). The mire itself deals no damage: it slows anyone inside
//! (Slowness II, refreshed while they stand in it) and hides one slime morsel in its middle —
//! grab it through the mire, or let the Slime wobble in and eat it.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave};
use crate::common::cine::tell::{Mark, Voices, tick_marks};
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};
use super::devour::{self, Devour};

pub const CONFIG: &str = "\
[mire]
# A sticky patch bursts (Soul), then slows whoever stands in it (no damage) and hides a morsel.
range = 28.0
damage = 8.0
radius = 5.5
seconds = 5.0
weight = 1.0
";

const CALL: Score = &[
    hit(0, "entity.slime.squish", 0.55, 4.0),
    hit(0, "block.slime_block.place", 0.6, 3.5),
    roll(3, "block.slime_block.step", 0.7, 3.0, 4, 3, 0.08),
    hit(12, "item.goat_horn.sound.3", 0.55, 3.5),
];
const BURST: Score = &[
    hit(0, "entity.generic.splash", 0.6, 4.5),
    hit(0, "block.slime_block.break", 0.6, 4.0),
    roll(2, "entity.slime.squish", 0.6, 3.5, 3, 3, 0.06),
];

const MIRE_BLAST: Blast = Blast {
    radius: 4.0,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:item_slime", 4), ("minecraft:poof", 2)],
    sound: "minecraft:entity.generic.splash",
};

struct Patch {
    at: P,
    radius: f64,
    mark: Mark,
    burst: bool,
    linger: i32,
    tick: i32,
}

pub struct Mire {
    devour: Devour,
    patches: Vec<Patch>,
    damage: f32,
    duration: i32,
    voices: Voices,
    tick: i32,
}

impl Mire {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool, devour: Devour) -> Option<Self> {
        let range = aim::value("mire.range", 28.0, 4.0, 64.0);
        let radius = aim::value("mire.radius", 5.5, 1.5, 10.0);
        let first = cx.aim_at(focus, range)?;
        let mut spots = vec![aim::ground(cx, first)];
        if enraged {
            let other = cx
                .fighters(range)
                .into_iter()
                .find(|p| shape::flat_distance(*p, first) > radius * 1.7)
                .unwrap_or_else(|| {
                    let a = rng.unit() * std::f64::consts::TAU;
                    [first[0] + 7.0 * a.cos(), first[1], first[2] + 7.0 * a.sin()]
                });
            spots.push(aim::ground(cx, other));
        }
        let mut voices = Voices::default();
        let mut patches = Vec::new();
        for (i, at) in spots.into_iter().enumerate() {
            let wind = aim::windup(rng, 20, 6, 0.15) + PALETTE.lock + i as i32 * 12;
            voices.play(at, CALL);
            patches.push(Patch {
                at,
                radius,
                mark: Mark::new(at, radius, wind, 0),
                burst: false,
                linger: 0,
                tick: 0,
            });
        }
        Some(Self {
            devour,
            patches,
            damage: aim::value("mire.damage", 8.0, 0.0, 1000.0) as f32,
            duration: (aim::value("mire.seconds", 5.0, 1.0, 15.0) * 20.0).round() as i32,
            voices,
            tick: 0,
        })
    }
}

impl Attack for Mire {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        let mut bursts = Vec::new();
        for index in 0..self.patches.len() {
            let p = &mut self.patches[index];
            if !p.burst {
                let mut one = vec![p.mark];
                let landed = tick_marks(cx, &PALETTE, &mut one);
                if let Some(m) = one.pop() {
                    p.mark = m;
                }
                if !landed.is_empty() {
                    bursts.push(index);
                }
            } else if p.linger > 0 {
                let at = p.at;
                let radius = p.radius;
                if p.tick % 2 == 0 {
                    let pts = shape::ring(shape::up(at, 0.12), radius, 28, p.tick as f64 * 0.06);
                    look::draw(cx.host, cx.level, &Look::dust(aim::AIM, 1.3), &pts, Tier::Danger);
                    let swirl = shape::ring(shape::up(at, 0.18), radius * 0.55, 14, -p.tick as f64 * 0.12);
                    look::draw(cx.host, cx.level, &Look::of(Pt::ItemSlime), &swirl, Tier::Ambient);
                }
                for (entity, _) in aim::near(cx, at, radius) {
                    lay_slow(cx, entity);
                }
                if p.tick % 18 == 0 {
                    let a = rng.unit() * std::f64::consts::TAU;
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::ItemSlime).spread(0.2, 0.1, 0.2).count(3),
                        [at[0] + radius * 0.4 * a.cos(), at[1] + 0.2, at[2] + radius * 0.4 * a.sin()],
                        Tier::Ambient,
                    );
                }
                p.tick += 1;
                p.linger -= 1;
            }
        }
        for index in bursts {
            let (at, radius) = (self.patches[index].at, self.patches[index].radius);
            let blow = Blow::new(self.damage, Kind::Soul).push(0.2, 0.1);
            strike::disc(cx, at, radius, 3.0, blow, 0.5, None);
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 0.7), &MIRE_BLAST, Tier::Show);
            stage::play(
                cx.host,
                cx.dimension,
                Shockwave::new(at, radius + 1.5, 9, Look::of(Pt::ItemSlime).count(2)).trail(Look::dust(aim::AIM, 1.2)),
            );
            sound::play(cx.host, cx.level, "entity.generic.splash", shape::up(at, 0.4), 3.0, 0.7, Tier::Danger);
            sound::play(cx.host, cx.level, "block.slime_block.break", shape::up(at, 0.4), 2.8, 0.65, Tier::Danger);
            self.voices.play(at, BURST);
            // A morsel sits in the middle of the mire.
            let ticks = (aim::value("devour.morsel_seconds", 12.0, 3.0, 60.0) * 20.0).round() as i32;
            let _ = devour::scatter(cx, at, 1, ticks, &self.devour, rng);
            let p = &mut self.patches[index];
            p.burst = true;
            p.linger = self.duration.max(1);
            p.tick = 0;
        }
        self.voices.tick(cx.host, cx.level);
        if self.patches.iter().all(|p| p.burst && p.linger <= 0) {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}

fn lay_slow(cx: &mut Ctx<'_>, entity: mod_api::EntityRef) {
    if let Some(living) = cx.host.living(entity)
        && let Some(key) = cx.host.effect_key("minecraft:slowness")
    {
        let effect = mod_api::ActiveEffect::new(key, 60, 1, false, false, true);
        living.add_effect(cx.host, &effect);
    }
}
