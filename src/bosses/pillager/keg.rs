//! Powder Keg (the captain's firebomb): a keg of blasting powder is hurled in an arc onto a
//! marked circle, sits hissing on a lit fuse, and bursts in fire.
//!
//! The burst is Soul (it goes through armour and ignores a shield). The fire it leaves on the
//! ground only burns whoever stands in it, shrinking as it dies out, so the way out is out.
//! Below half health the captain throws a second keg a beat later.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Debris, Shockwave};
use crate::common::cine::tell::{Mark, Voices, tick_marks};
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};

pub const CONFIG: &str = "\
[firebomb]
# Below half health: a powder keg hurled onto a marked circle bursts (Soul), then burns.
range = 30.0
damage = 9.0
radius = 5.0
fuse_seconds = 1.0
burn_damage = 3.0
burn_seconds = 3.5
";

const THROW: Score = &[
    hit(0, "entity.pillager.celebrate", 0.65, 4.0),
    hit(0, "item.firecharge.use", 0.55, 3.5),
    roll(4, "block.fire.ambient", 0.7, 2.5, 5, 4, 0.05),
    hit(12, "item.goat_horn.sound.3", 0.55, 3.5),
];
const BOOM: Score = &[
    hit(0, "entity.generic.explode", 0.6, 5.0),
    roll(0, "block.fire.ambient", 0.55, 4.0, 6, 3, 0.06),
    roll(2, "block.lava.pop", 0.65, 3.0, 4, 4, -0.05),
];
const BURN: Score = &[
    roll(0, "block.fire.ambient", 0.6, 2.5, 6, 8, -0.04),
    hit(0, "block.fire.extinguish", 0.75, 2.5),
];

const KEG_BLAST: Blast = Blast {
    radius: 5.5,
    centre: "minecraft:explosion_emitter",
    scatter: &[("minecraft:flame", 4), ("minecraft:large_smoke", 3), ("minecraft:lava", 1)],
    sound: "minecraft:entity.generic.explode",
};

/// Ticks the thrown keg spends in the air.
const FLIGHT: i32 = 12;

struct Bomb {
    delay: i32,
    started: bool,
    land: P,
    start: P,
    radius: f64,
    mark: Option<Mark>,
    keg: Option<Prop>,
    landed: bool,
    exploded: bool,
    fuse: i32,
    burn_left: i32,
    burn_in: i32,
    burn_tick: i32,
    voices: Voices,
}

pub struct PowderKeg {
    bombs: Vec<Bomb>,
    damage: f32,
    burn_damage: f32,
    burn_seconds: i32,
    tick: i32,
}

impl PowderKeg {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let range = aim::value("firebomb.range", 30.0, 4.0, 64.0);
        let radius = aim::value("firebomb.radius", 5.0, 1.5, 10.0);
        let fuse = (aim::value("firebomb.fuse_seconds", 1.0, 0.3, 5.0) * 20.0).round() as i32;
        let first = cx.aim_at(focus, range)?;
        let me = cx.eyes()?;
        let mut spots = vec![aim::ground(cx, first)];
        if enraged {
            let other = cx
                .fighters(range)
                .into_iter()
                .find(|p| shape::flat_distance(*p, first) > radius * 1.5);
            if let Some(other) = other {
                spots.push(aim::ground(cx, other));
            }
        }
        let mut voices = Voices::default();
        voices.play(me, THROW);
        let bombs = spots
            .into_iter()
            .enumerate()
            .map(|(i, land)| Bomb {
                delay: i as i32 * 10,
                started: false,
                land,
                start: me,
                radius,
                mark: None,
                keg: None,
                landed: false,
                exploded: false,
                fuse,
                burn_left: 0,
                burn_in: 0,
                burn_tick: 0,
                voices: Voices::default(),
            })
            .collect();
        let _ = rng;
        Some(Self {
            bombs,
            damage: aim::value("firebomb.damage", 9.0, 0.0, 1000.0) as f32,
            burn_damage: aim::value("firebomb.burn_damage", 3.0, 0.0, 1000.0) as f32,
            burn_seconds: (aim::value("firebomb.burn_seconds", 3.5, 0.5, 12.0) * 20.0).round() as i32,
            tick: 0,
        })
    }
}

impl Attack for PowderKeg {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        let burn_every = 14;
        for i in 0..self.bombs.len() {
            let b = &mut self.bombs[i];
            if !b.started {
                if b.delay > 0 {
                    b.delay -= 1;
                    if b.delay > 0 {
                        continue;
                    }
                }
                b.started = true;
                // The mark blooms for the air time plus the fuse.
                b.mark = Some(Mark::new(b.land, b.radius, FLIGHT + b.fuse + PALETTE.lock, 0));
                b.keg = Prop::spawn(
                    cx.host,
                    cx.dimension,
                    Body::Block("minecraft:tnt"),
                    b.start,
                    [0.0, 0.0],
                    Pose::block_centred([0.62; 3]),
                    Style::glowing(aim::AIM as i32).glide(2),
                );
            }
            if let Some(mark) = b.mark {
                let mut one = vec![mark];
                let landed = tick_marks(cx, &PALETTE, &mut one);
                if let Some(m) = one.pop() {
                    b.mark = Some(m);
                }
                let total = (FLIGHT + b.fuse + PALETTE.lock).max(1);
                let elapsed = total - b.mark.map_or(0, |m| m.left);
                // The thrown keg arcs in, then sits on the ground hissing.
                if elapsed <= FLIGHT {
                    let k = (elapsed as f64 / FLIGHT as f64).clamp(0.0, 1.0);
                    let mut at = shape::lerp(b.start, shape::up(b.land, 0.35), k);
                    at[1] += (k * std::f64::consts::PI).sin() * 4.0;
                    if let Some(keg) = &mut b.keg {
                        keg.glide(cx.host, at, None);
                        if self.tick % 2 == 0 {
                            keg.pose(cx.host, Pose::block_centred([0.62; 3]).turned(shape::quat([0.0, 1.0, 0.0], (self.tick as f32) * 0.4)), 6, Tier::Ambient);
                        }
                    }
                    if self.tick % 2 == 0 {
                        look::puff(cx.host, cx.level, &Look::of(Pt::Smoke).spread(0.15, 0.15, 0.15).count(2), at, Tier::Ambient);
                    }
                } else {
                    if !b.landed {
                        b.landed = true;
                        sound::play(cx.host, cx.level, "block.wood.place", shape::up(b.land, 0.3), 2.0, 0.6, Tier::Danger);
                    }
                    if let Some(keg) = &b.keg {
                        keg.glide(cx.host, shape::up(b.land, 0.35), None);
                    }
                    // The fuse: sparks and smoke from the keg's cap.
                    if self.tick % 3 == 0 {
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::Flame).spread(0.1, 0.1, 0.1).count(2),
                            shape::up(b.land, 0.8),
                            Tier::Show,
                        );
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::dust(aim::LOCKED, 1.2).spread(0.2, 0.2, 0.2).count(4),
                            shape::up(b.land, 0.85),
                            Tier::Ambient,
                        );
                    }
                    if (self.tick + i as i32) % 12 == 0 {
                        sound::play(cx.host, cx.level, "block.tnt.primed", shape::up(b.land, 0.4), 1.6, 1.3, Tier::Ambient);
                    }
                }
                if !landed.is_empty() {
                    b.mark = None;
                }
                if !landed.is_empty() && !b.exploded {
                    b.exploded = true;
                    let at = b.land;
                    let radius = b.radius;
                    let damage = self.damage;
                    let blow = Blow::new(damage, Kind::Soul).push(0.9, 0.5);
                    strike::disc(cx, at, radius, 4.0, blow, 0.55, None);
                    if let Some(keg) = b.keg.take() {
                        keg.remove(cx.host);
                    }
                    impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 1.0), &KEG_BLAST, Tier::Show);
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Shockwave::new(at, radius + 2.0, 11, Look::of(Pt::Flame).count(2))
                            .trail(Look::of(Pt::Lava)),
                    );
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Column::new(at, 9.0, radius * 0.5, 6, 12, Look::of(Pt::Flame).spread(0.6, 0.4, 0.6).count(2)),
                    );
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::LargeSmoke).spread(radius * 0.5, 0.8, radius * 0.5).count(18),
                        shape::up(at, 1.0),
                        Tier::Show,
                    );
                    Debris::burst(cx.host, cx.dimension, "minecraft:coarse_dirt", at, 6, 0.6, 0.32, rng);
                    b.voices.play(at, BOOM);
                    b.burn_left = self.burn_seconds;
                    b.burn_in = burn_every;
                    b.burn_tick = 0;
                }
            }
            if b.exploded && b.burn_left > 0 {
                let left = b.burn_left;
                let total = self.burn_seconds.max(1) as f64;
                let shrink = 0.7 + 0.3 * (left as f64 / total);
                let radius = b.radius * shrink;
                let at = b.land;
                if b.burn_tick % 3 == 0 {
                    let pts = shape::ring(shape::up(at, 0.14), radius, 22, b.burn_tick as f64 * 0.1);
                    PALETTE.draw(cx, &pts, 1);
                    let inner = shape::ring(shape::up(at, 0.18), radius * 0.55, 12, -(b.burn_tick as f64) * 0.15);
                    look::draw(cx.host, cx.level, &Look::of(Pt::SmallFlame), &inner, Tier::Ambient);
                }
                if b.burn_tick % 2 == 0 {
                    let a = (b.burn_tick as f64 * 1.7).sin().abs() * radius * 0.7;
                    let c = (b.burn_tick as f64 * 2.3).cos().abs() * radius * 0.7;
                    look::puff(cx.host, cx.level, &Look::of(Pt::Lava).spread(0.2, 0.05, 0.2).count(1), shape::up([at[0] + a, at[1], at[2] + c], 0.2), Tier::Ambient);
                }
                b.burn_in -= 1;
                if b.burn_in <= 0 {
                    b.burn_in = burn_every;
                    let blow = Blow::new(self.burn_damage, Kind::Soul).push(0.0, 0.1);
                    for (entity, _) in strike::within(cx, at, radius, 3.0) {
                        strike::land(cx, entity, at, blow, None);
                    }
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Flame).spread(radius * 0.5, 0.3, radius * 0.5).count(8),
                        shape::up(at, 0.4),
                        Tier::Show,
                    );
                }
                b.burn_tick += 1;
                b.burn_left -= 1;
                if b.burn_left == 0 {
                    b.voices.play(at, BURN);
                }
            }
            b.voices.tick(cx.host, cx.level);
        }
        let done = self.bombs.iter().all(|b| b.exploded && b.burn_left <= 0);
        if done {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for b in &mut self.bombs {
            if let Some(keg) = b.keg.take() {
                keg.remove(host);
            }
        }
    }
}
