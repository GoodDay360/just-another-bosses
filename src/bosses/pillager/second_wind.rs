//! The Raid Captain's second wind: it hears the horn it blew for its lost raid and answers it
//! itself. It stands a moment, brass and drums roll out of its post, and it comes on faster
//! and dirtier. No damage: a pause and a show, the opening for the player to breathe.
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
    hit(0, "entity.pillager.hurt", 0.5, 5.0),
    hit(0, "item.goat_horn.sound.5", 0.5, 5.0),
    roll(3, "event.raid.horn", 0.6, 3.5, 2, 10, 0.04),
    roll(8, "item.mace.smash_ground", 0.55, 3.0, 5, 6, 0.03),
    hit(26, "item.goat_horn.sound.7", 0.5, 5.0),
    hit(28, "entity.generic.explode", 0.6, 4.0),
];
const CRACK: Score = &[
    hit(0, "entity.pillager.celebrate", 0.5, 4.5),
    roll(0, "entity.arrow.shoot", 0.55, 4.0, 4, 2, 0.08),
    hit(2, "block.wood.break", 0.6, 4.0),
];

const TURN_BLAST: Blast = Blast {
    radius: 4.0,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:poof", 4), ("minecraft:large_smoke", 2)],
    sound: "minecraft:entity.generic.explode",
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
            stage::play(cx.host, cx.dimension, Vortex { center: shape::up(at, 0.2), radius: 7.0, height: 4.0, ticks: 26, arms: 6, inward: true, look: Look::dust(AIM, 1.4).count(2), t: 0 });
        }
        if self.t < 26 && self.t % 3 == 0 {
            let k = self.t as f64 / 26.0;
            let pts = shape::ring(shape::up(at, 0.2), 6.5 * (1.0 - k) + 0.6, 20, self.t as f64 * 0.2);
            look::draw(cx.host, cx.level, &Look::dust(LOCKED, 1.6), &pts, Tier::Danger);
            look::puff(cx.host, cx.level, &Look::dust(AIM, 1.2).spread(1.2, 0.4, 1.2).count(5), shape::up(at, 1.0), Tier::Ambient);
        }
        if self.t == 27 {
            stage::play(cx.host, cx.dimension, Shockwave::new(at, 8.0, 12, Look::dust(LOCKED, 1.6)).trail(Look::of(Pt::Poof)));
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 1.0), &TURN_BLAST, Tier::Show);
            self.voices.play(shape::up(at, 1.0), CRACK);
            sound::play(cx.host, cx.level, "item.mace.smash_ground", shape::up(at, 0.5), 3.5, 0.55, Tier::Show);
            // A volley of signal arrows fanned up and out: the raid's colours in the air.
            for i in 0..6 {
                let a = i as f64 / 6.0 * std::f64::consts::TAU;
                let dir = [a.cos(), a.sin()];
                let from = shape::up(at, 1.2);
                stage::play(
                    cx.host,
                    cx.dimension,
                    stage::Beam { from, to: shape::ahead(from, dir, 5.0), ticks: 5, look: Look::dust(AIM, 1.5), density: 2.5, t: 0 },
                );
            }
            let _ = rng;
        }
        self.voices.tick(cx.host, cx.level);
        if self.t >= 46 {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn mod_api::ServerHost) {}
}
