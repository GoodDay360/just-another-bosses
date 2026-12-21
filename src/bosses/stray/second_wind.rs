//! The Rimebound Archer's second wind: the cold in its bones turns to blue ice. It stands a
//! moment, cracks open a ring of frost around its post, and comes on faster and meaner.
//! No damage: a pause and a show, the opening for the player to breathe and re-read it.
use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Spikes, Vortex};
use crate::common::cine::tell::Voices;
use crate::common::rng::Rng;

use super::aim::{self, PALETTE};

const TURN: Score = &[
    hit(0, "entity.stray.hurt", 0.5, 5.0),
    roll(0, "block.powder_snow.place", 0.5, 4.0, 8, 3, 0.06),
    roll(4, "entity.wither_skeleton.ambient", 0.7, 2.0, 2, 6, 0.05),
    hit(24, "item.goat_horn.sound.7", 0.5, 5.0),
    hit(27, "block.glass.break", 0.5, 4.0),
];
const CRACK: Score = &[
    hit(0, "entity.generic.explode", 0.6, 4.0),
    roll(0, "block.glass.break", 0.5, 4.0, 5, 2, 0.1),
    roll(2, "block.snow.break", 0.55, 4.0, 5, 2, 0.05),
];

const CRACK_BLAST: Blast = Blast {
    radius: 4.5,
    centre: "minecraft:explosion_emitter",
    scatter: &[("minecraft:snowflake", 5), ("minecraft:large_smoke", 2)],
    sound: "minecraft:block.glass.break",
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
        voices.play(shape::up(at, 1.2), TURN);
        let _ = rng;
        Some(Self { at, t: 0, voices })
    }
}

impl Attack for SecondWind {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.t += 1;
        if let Some(pos) = cx.position() {
            self.at = aim::ground(cx, pos);
        }
        let at = self.at;
        if self.t == 1 {
            stage::play(cx.host, cx.dimension, Vortex { center: shape::up(at, 0.2), radius: 7.0, height: 4.5, ticks: 30, arms: 6, inward: true, look: Look::of(Pt::Snowflake).count(2), t: 0 });
            stage::play(cx.host, cx.dimension, stage::Column::new(at, 10.0, 0.7, 12, 16, Look::of(Pt::Snowflake).spread(0.2, 0.4, 0.2).count(3)));
        }
        if self.t < 26 && self.t % 3 == 0 {
            let k = self.t as f64 / 26.0;
            let pts = shape::ring(shape::up(at, 0.2), 6.5 * (1.0 - k) + 0.6, 22, self.t as f64 * 0.2);
            PALETTE.draw(cx, &pts, 1);
            look::puff(cx.host, cx.level, &Look::dust(aim::LOCKED, 1.4).spread(1.2, 0.5, 1.2).count(6), shape::up(at, 1.2), Tier::Ambient);
        }
        if self.t == 27 {
            let ring = shape::ring(shape::up(at, 0.0), 3.4, 9, 0.0);
            Spikes::erupt(cx.host, cx.dimension, "minecraft:blue_ice", &ring, 2.6, 0.7, 2, 30, 10, rng);
            stage::play(cx.host, cx.dimension, Shockwave::new(at, 8.0, 12, Look::of(Pt::Snowflake).count(3)).trail(Look::dust(aim::AIM, 1.3)));
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 1.0), &CRACK_BLAST, Tier::Show);
            self.voices.play(shape::up(at, 1.0), CRACK);
            sound::play(cx.host, cx.level, "entity.player.hurt_freeze", shape::up(at, 1.2), 2.5, 0.6, Tier::Show);
        }
        self.voices.tick(cx.host, cx.level);
        if self.t >= 46 {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn mod_api::ServerHost) {}
}
