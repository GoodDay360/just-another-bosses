//! The Molten Cube's presence: the hot shell (white-orange, flame-lit, immune while it holds
//! Resistance V), the crusted shell after a landing (grey basalt and ash, wide open), the turn
//! and death.
use mod_api::ServerHost;

use crate::common::boss::Ctx;
use crate::common::cine::budget::Tier;
use crate::common::damage::Kind;
use crate::common::strike::{self, Blow};
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Debris, Rain, Shockwave, Spikes, Vortex};
use crate::common::kit::{Mood, Presence};
use crate::common::rng::Rng;

use super::aim::{self, LOCKED};
use super::state;

const ARRIVE: Score = &[
    hit(0, "entity.magma_cube.squish", 0.5, 4.5),
    hit(0, "block.lava.pop", 0.5, 3.5),
    roll(4, "block.fire.ambient", 0.55, 3.0, 5, 3, 0.06),
    hit(14, "item.goat_horn.sound.2", 0.55, 4.0),
];
#[allow(dead_code)]
const COOL: Score = &[
    hit(0, "block.fire.extinguish", 0.55, 4.5),
    hit(0, "block.lava.extinguish", 0.6, 4.0),
    roll(2, "block.basalt.place", 0.8, 3.0, 4, 3, 0.08),
];
#[allow(dead_code)]
const HEAT: Score = &[
    hit(0, "block.lava.pop", 0.5, 4.5),
    hit(0, "entity.blaze.burn", 0.55, 4.0),
    roll(2, "block.fire.ambient", 0.55, 3.5, 5, 2, 0.08),
];
const TURN: Score = &[
    hit(0, "entity.magma_cube.hurt", 0.5, 5.0),
    hit(0, "block.lava.pop", 0.5, 4.0),
    roll(0, "block.fire.ambient", 0.5, 3.5, 6, 4, 0.06),
    hit(22, "item.goat_horn.sound.7", 0.5, 5.0),
    hit(26, "entity.generic.explode", 0.6, 4.0),
];
const DEATH: Score = &[
    hit(0, "entity.magma_cube.death", 0.5, 5.0),
    hit(0, "block.lava.extinguish", 0.55, 4.5),
    roll(2, "block.fire.extinguish", 0.6, 3.5, 5, 3, -0.03),
    hit(18, "item.goat_horn.sound.3", 0.6, 4.0),
];

const HEAT_BLAST: Blast = Blast {
    radius: 3.2,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:flame", 4), ("minecraft:lava", 2), ("minecraft:large_smoke", 1)],
    sound: "minecraft:block.lava.pop",
};
const TURN_BLAST: Blast = Blast {
    radius: 4.5,
    centre: "minecraft:explosion_emitter",
    scatter: &[("minecraft:flame", 5), ("minecraft:lava", 2)],
    sound: "minecraft:entity.generic.explode",
};
const DEATH_BLAST: Blast = Blast {
    radius: 3.5,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:flame", 4), ("minecraft:large_smoke", 2)],
    sound: "minecraft:entity.magma_cube.death",
};

/// Crust lasts this long after a Bounce landing (config `crust.crust_seconds`).
pub fn crust_ticks() -> i32 {
    (aim::value("crust.crust_seconds", 2.4, 0.5, 8.0) * 20.0).round() as i32
}

pub struct Magma {
    owner: Option<u32>,
    tick: i32,
    turn_sound: Option<sound::Playing>,
    intro_sound: Option<sound::Playing>,
    was_hot: bool,
}

impl Default for Magma {
    fn default() -> Self {
        Self {
            owner: None,
            tick: 0,
            turn_sound: None,
            intro_sound: None,
            was_hot: true,
        }
    }
}

fn in_water(cx: &Ctx<'_>, at: P) -> bool {
    let x = at[0].floor() as i32;
    let y = at[1].floor() as i32;
    let z = at[2].floor() as i32;
    for dy in 0..=1 {
        let Some(state) = cx.level.block_state(&*cx.host, [x, y + dy, z]) else {
            continue;
        };
        let Some(name) = cx.host.block_state_string(state) else {
            continue;
        };
        let base = name.split('[').next().unwrap_or(&name);
        if base == "minecraft:water" || base == "minecraft:flowing_water" || base == "minecraft:bubble_column" {
            return true;
        }
    }
    false
}

impl Magma {
    fn body(&self, cx: &Ctx<'_>) -> P {
        let Some(at) = cx.position() else { return [0.0; 3] };
        let [_, h] = cx.entity.dimensions(&*cx.host).unwrap_or([1.0, 1.0]);
        shape::up(at, h * 0.5)
    }
}

impl Presence for Magma {
    fn arrive(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) {
        let owner = cx.entity.id();
        self.owner = Some(owner);
        state::ensure(owner);
        state::keep_hot(cx, owner);
        self.was_hot = true;
        self.intro_sound = Some(sound::Playing::new(ARRIVE));
        if let Some(at) = cx.position() {
            let ground = aim::ground(cx, at);
            stage::play(cx.host, cx.dimension, Shockwave::new(ground, 6.5, 12, Look::of(Pt::Flame).count(2)).trail(Look::of(Pt::Lava)));
            stage::play(cx.host, cx.dimension, Column::new(ground, 7.0, 0.8, 8, 10, Look::of(Pt::Flame).spread(0.25, 0.4, 0.25).count(3)));
            stage::play(cx.host, cx.dimension, Rain { center: shape::up(ground, 0.0), radius: 5.0, height: 5.0, rate: 4, ticks: 40, look: Look::of(Pt::Lava).count(2), t: 0 });
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(ground, 0.5), &DEATH_BLAST, Tier::Show);
        }
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, _mood: Mood, _rng: &mut Rng) {
        let owner = cx.entity.id();
        self.owner = Some(owner);
        self.tick += 1;
        state::ensure(owner);
        let hot = state::is_hot(owner);
        // The water bucket: a hot shell quenched in water cools at once.
        if hot
            && let Some(at) = cx.position()
            && in_water(cx, at)
        {
            state::cool(cx, crust_ticks());
            let steam = shape::up(at, 0.8);
            look::puff(cx.host, cx.level, &Look::of(Pt::Cloud).spread(0.6, 0.6, 0.6).speed(0.12).count(16), steam, Tier::Show);
            look::puff(cx.host, cx.level, &Look::of(Pt::LargeSmoke).spread(0.5, 0.5, 0.5).count(10), steam, Tier::Show);
            sound::play(cx.host, cx.level, "block.fire.extinguish", steam, 3.4, 0.6, Tier::Danger);
            sound::play(cx.host, cx.level, "block.lava.extinguish", steam, 3.0, 0.7, Tier::Danger);
        }
        let (reheated, bursts) = state::age(cx, owner);
        // Cinder Buds: a bud that runs out its fuse (or is killed) bursts for Soul damage.
        for at in bursts {
            let radius = aim::value("cinder_buds.burst_radius", 3.2, 1.0, 8.0);
            let damage = aim::value("cinder_buds.burst_damage", 9.0, 0.0, 1000.0) as f32;
            let blow = Blow::new(damage, Kind::Soul).push(0.6, 0.3);
            strike::disc(cx, at, radius, 3.0, blow, 0.5, None);
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::Flame).spread(radius * 0.45, 0.4, radius * 0.45).speed(0.06).count(18),
                shape::up(at, 0.5),
                Tier::Show,
            );
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::Lava).spread(radius * 0.35, 0.3, radius * 0.35).count(10),
                shape::up(at, 0.4),
                Tier::Show,
            );
            sound::play(cx.host, cx.level, "block.lava.pop", shape::up(at, 0.5), 3.0, 0.7, Tier::Danger);
            sound::play(cx.host, cx.level, "entity.magma_cube.squish", shape::up(at, 0.5), 2.8, 0.8, Tier::Danger);
            stage::play(
                cx.host,
                cx.dimension,
                Shockwave::new(shape::up(at, 0.1), radius + 1.2, 8, Look::of(Pt::Flame).count(2)).trail(Look::of(Pt::Lava)),
            );
        }
        let hot = state::is_hot(owner);
        let body = self.body(cx);
        let at = cx.position().unwrap_or([0.0; 3]);
        if reheated {
            // Back to white-hot: the window closes with a flare.
            state::keep_hot(cx, owner);
            look::puff(cx.host, cx.level, &Look::of(Pt::Flame).spread(0.8, 0.8, 0.8).speed(0.05).count(26), body, Tier::Show);
            look::puff(cx.host, cx.level, &Look::of(Pt::Lava).spread(0.5, 0.5, 0.5).count(12), body, Tier::Show);
            let g = aim::ground(cx, at);
            stage::play(cx.host, cx.dimension, Shockwave::new(g, 4.5, 8, Look::of(Pt::Flame).count(2)));
            impact::blast(cx.host, cx.level, Some(cx.entity), body, &HEAT_BLAST, Tier::Show);
            sound::play(cx.host, cx.level, "block.lava.pop", body, 3.2, 0.55, Tier::Danger);
            sound::play(cx.host, cx.level, "entity.blaze.burn", body, 3.0, 0.6, Tier::Danger);
            for (i, (sound_id, pitch, vol)) in [("block.lava.pop", 0.55f32, 3.0f32), ("entity.blaze.burn", 0.6, 3.0)].into_iter().enumerate() {
                sound::play(cx.host, cx.level, sound_id, body, vol, pitch, if i == 0 { Tier::Danger } else { Tier::Ambient });
            }
        }
        if hot != self.was_hot {
            self.was_hot = hot;
            if !hot {
                sound::play(cx.host, cx.level, "block.fire.extinguish", body, 3.0, 0.65, Tier::Danger);
                sound::play(cx.host, cx.level, "block.lava.extinguish", body, 2.8, 0.7, Tier::Danger);
            }
        }
        if hot {
            state::keep_hot(cx, owner);
            if self.tick % 3 == 0 {
                look::puff(cx.host, cx.level, &Look::of(Pt::Flame).spread(0.5, 0.6, 0.5).speed(0.02).count(3), body, Tier::Ambient);
                look::puff(cx.host, cx.level, &Look::of(Pt::Lava).spread(0.4, 0.2, 0.4).count(1), shape::up(at, 0.2), Tier::Ambient);
            }
            if self.tick % 12 == 0 {
                look::puff(cx.host, cx.level, &Look::dust(LOCKED, 1.4).spread(0.6, 0.4, 0.6).count(4), body, Tier::Ambient);
            }
        } else {
            // Crusted: grey basalt and ash, with the cooling window drawn as a closing ring.
            let left = state::crust_left(owner);
            let total = crust_ticks().max(1);
            if self.tick % 3 == 0 {
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::block("minecraft:basalt").spread(0.5, 0.6, 0.5).count(3),
                    body,
                    Tier::Ambient,
                );
                look::puff(cx.host, cx.level, &Look::of(Pt::WhiteAsh).spread(0.5, 0.6, 0.5).count(3), body, Tier::Ambient);
            }
            if self.tick % 12 == 0 {
                sound::play(cx.host, cx.level, "block.stone.hit", body, 1.6, 0.65, Tier::Ambient);
            }
            let pts = aim::circle_points(aim::ground(cx, at), 3.2 * (left as f64 / total as f64).max(0.15), left.max(1), total);
            look::draw(cx.host, cx.level, &Look::dust(0x9AA3AD, 1.3), &pts, Tier::Danger);
        }
        if let Some(playing) = &mut self.intro_sound
            && let Some(eyes) = cx.eyes()
            && !playing.tick(cx.host, cx.level, eyes)
        {
            self.intro_sound = None;
        }
        if let Some(playing) = &mut self.turn_sound
            && let Some(eyes) = cx.eyes()
            && !playing.tick(cx.host, cx.level, eyes)
        {
            self.turn_sound = None;
        }
    }

    fn enrage_ticks(&self) -> i32 {
        50
    }

    fn enrage(&mut self, cx: &mut Ctx<'_>, t: i32, rng: &mut Rng) {
        let Some(at) = cx.position() else { return };
        let ground = aim::ground(cx, at);
        if t == 0 {
            self.turn_sound = Some(sound::Playing::new(TURN));
            stage::play(cx.host, cx.dimension, Vortex { center: shape::up(ground, 0.2), radius: 7.0, height: 4.0, ticks: 32, arms: 6, inward: true, look: Look::of(Pt::Flame).count(2), t: 0 });
        }
        if t < 30 && t % 3 == 0 {
            let k = t as f64 / 30.0;
            let pts = shape::ring(shape::up(ground, 0.15), 6.5 * (1.0 - k) + 0.6, 22, t as f64 * 0.2);
            look::draw(cx.host, cx.level, &Look::dust(LOCKED, 1.5), &pts, Tier::Danger);
        }
        if t == 30 {
            let ring = shape::ring(shape::up(ground, 0.0), 2.6, 8, 0.0);
            Spikes::erupt(cx.host, cx.dimension, "minecraft:magma_block", &ring, 1.8, 0.6, 2, 18, 8, rng);
            Debris::burst(cx.host, cx.dimension, "minecraft:magma_block", shape::up(ground, 0.5), 8, 0.6, 0.3, rng);
            stage::play(cx.host, cx.dimension, Shockwave::new(ground, 7.5, 10, Look::of(Pt::Flame).count(2)).trail(Look::of(Pt::Lava)));
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(ground, 0.5), &TURN_BLAST, Tier::Show);
        }
    }

    fn death(&mut self, cx: &mut Ctx<'_>, _last: bool, rng: &mut Rng) {
        let Some(at) = cx.position() else { return };
        let ground = aim::ground(cx, at);
        Debris::burst(cx.host, cx.dimension, "minecraft:magma_block", shape::up(ground, 0.5), 9, 0.65, 0.3, rng);
        stage::play(cx.host, cx.dimension, stage::Sound::new(shape::up(ground, 0.6), DEATH));
        stage::play(cx.host, cx.dimension, Shockwave::new(ground, 7.0, 12, Look::of(Pt::Flame).count(2)).trail(Look::of(Pt::Lava)));
        stage::play(cx.host, cx.dimension, Column::new(ground, 10.0, 0.7, 10, 12, Look::of(Pt::Flame).spread(0.25, 0.4, 0.25).count(3)));
        stage::play(cx.host, cx.dimension, Rain { center: shape::up(ground, 0.0), radius: 6.5, height: 7.0, rate: 5, ticks: 60, look: Look::of(Pt::Ash).count(2), t: 0 });
        impact::blast(cx.host, cx.level, None, shape::up(ground, 0.5), &DEATH_BLAST, Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(owner) = self.owner.take() {
            state::remove(owner, host);
        }
        self.turn_sound = None;
        self.intro_sound = None;
    }
}
