//! The Devouring Slime's second wind: it stops, swells, and shakes the arena. No damage.
use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::cine::tell::Voices;
use crate::common::rng::Rng;

use super::aim::{self, AIM, LOCKED};

const TURN: Score = &[
    hit(0, "entity.slime.hurt", 0.55, 5.0),
    roll(0, "entity.slime.squish", 0.55, 4.0, 6, 3, 0.08),
    hit(20, "item.goat_horn.sound.7", 0.5, 5.0),
    hit(22, "entity.generic.explode", 0.6, 4.0),
];
const CRACK: Score = &[
    hit(0, "block.slime_block.break", 0.55, 5.0),
    hit(0, "entity.slime.attack", 0.6, 4.5),
    roll(2, "entity.slime.squish", 0.65, 4.0, 4, 2, 0.06),
];

const TURN_BLAST: Blast = Blast {
    radius: 4.0,
    centre: "minecraft:explosion_emitter",
    scatter: &[("minecraft:item_slime", 5), ("minecraft:poof", 2)],
    sound: "minecraft:block.slime_block.break",
};

pub struct SecondWind {
    at: P,
    t: i32,
    voices: Voices,
}

impl SecondWind {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng) -> Option<Self> {
        let at = aim::ground(cx, cx.position()?);
        let mut voices = Voices::default();
        voices.play(shape::up(at, 0.8), TURN);
        let _ = rng;
        Some(Self { at, t: 0, voices })
    }
}

impl Attack for SecondWind {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.t += 1;
        if let Some(me) = cx.position() {
            self.at = aim::ground(cx, me);
        }
        let at = self.at;
        if self.t == 1 {
            stage::play(cx.host, cx.dimension, Vortex { center: shape::up(at, 0.2), radius: 7.0, height: 3.0, ticks: 24, arms: 6, inward: true, look: Look::dust(LOCKED, 1.4).count(2), t: 0 });
        }
        if self.t < 24 && self.t % 3 == 0 {
            let k = self.t as f64 / 24.0;
            let pts = shape::ring(shape::up(at, 0.14), 6.0 * (1.0 - k) + 0.6, 22, self.t as f64 * 0.2);
            look::draw(cx.host, cx.level, &Look::dust(LOCKED, 1.5), &pts, Tier::Danger);
            look::puff(cx.host, cx.level, &Look::dust(AIM, 1.2).spread(1.0, 0.3, 1.0).count(4), shape::up(at, 0.5), Tier::Ambient);
        }
        if self.t == 25 {
            stage::play(cx.host, cx.dimension, Shockwave::new(at, 7.5, 10, Look::of(Pt::ItemSlime).count(2)).trail(Look::dust(AIM, 1.2)));
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 0.6), &TURN_BLAST, Tier::Show);
            sound::play(cx.host, cx.level, "block.slime_block.break", shape::up(at, 0.4), 3.4, 0.55, Tier::Danger);
            self.voices.play(shape::up(at, 0.5), CRACK);
            let _ = rng;
        }
        self.voices.tick(cx.host, cx.level);
        if self.t >= 44 {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn mod_api::ServerHost) {}
}
