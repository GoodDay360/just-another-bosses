//! Toxic Veil: below half health the Stalker spits a cloud of venom mist onto the mark.
//!
//! The circle bursts once (Soul), then the mist lies there for a few seconds: it deals no
//! damage after the burst, but anyone standing inside it keeps taking venom bites until they
//! step out — and enough venom bursts. It is a zone you walk out of, not a race you win.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::cine::tell::{Mark, Voices, tick_marks};
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};
use super::venom;

pub const CONFIG: &str = "\
[toxic_veil]
# Below half health: a venom mist bursts on the mark, then lingers and bites whoever stays in it.
range = 28.0
damage = 9.0
radius = 5.25
seconds = 2.8
weight = 1.0
";

const SPIT: Score = &[
    hit(0, "entity.cave_spider.ambient", 0.55, 4.0),
    hit(0, "entity.spider.hiss", 0.75, 3.5),
    roll(4, "block.cobweb.place", 0.75, 3.0, 4, 3, 0.07),
    hit(14, "item.goat_horn.sound.5", 0.55, 3.5),
];
const BURST: Score = &[
    hit(0, "entity.spider.death", 0.65, 4.5),
    hit(0, "entity.generic.explode", 0.75, 3.5),
    roll(2, "block.bubble_column.upwards_inside", 0.7, 3.0, 4, 3, -0.04),
];

const VEIL_BLAST: Blast = Blast {
    radius: 3.2,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:poof", 4), ("minecraft:spore_blossom_air", 3)],
    sound: "minecraft:entity.spider.hiss",
};

/// Ticks between venom bites in the lingering mist.
const BITE_EVERY: i32 = 22;

pub struct ToxicVeil {
    owner: u32,
    at: P,
    radius: f64,
    mark: Mark,
    damage: f32,
    burst: bool,
    linger: i32,
    bite_in: i32,
    voices: Voices,
    tick: i32,
}

impl ToxicVeil {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        if !enraged {
            return None;
        }
        let range = aim::value("toxic_veil.range", 28.0, 4.0, 64.0);
        let target = cx.aim_at(focus, range)?;
        let at = aim::ground(cx, target);
        let radius = aim::value("toxic_veil.radius", 5.25, 1.5, 10.0);
        let wind = aim::windup(rng, 21, 6, 0.2) + PALETTE.lock;
        let mut voices = Voices::default();
        voices.play(at, SPIT);
        Some(Self {
            owner: cx.entity.id(),
            at,
            radius,
            mark: Mark::new(at, radius, wind, 0),
            damage: aim::value("toxic_veil.damage", 9.0, 0.0, 1000.0) as f32,
            burst: false,
            linger: (aim::value("toxic_veil.seconds", 2.8, 0.5, 12.0) * 20.0).round() as i32,
            bite_in: 0,
            voices,
            tick: 0,
        })
    }
}

impl Attack for ToxicVeil {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        if !self.burst {
            let mut one = vec![self.mark];
            let landed = tick_marks(cx, &PALETTE, &mut one);
            if let Some(m) = one.pop() {
                self.mark = m;
            }
            if !landed.is_empty() {
                self.burst = true;
                self.bite_in = 18;
                let blow = Blow::new(self.damage, Kind::Soul).push(0.4, 0.2);
                for (entity, _) in aim::near(cx, self.at, self.radius) {
                    if strike::land(cx, entity, self.at, blow, None) {
                        venom::bite(self.owner, entity.id());
                    }
                }
                impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(self.at, 0.8), &VEIL_BLAST, Tier::Show);
                stage::play(
                    cx.host,
                    cx.dimension,
                    Shockwave::new(self.at, self.radius + 1.6, 9, Look::dust(aim::LOCKED, 1.4)).trail(Look::of(Pt::SporeAir)),
                );
                look::puff(cx.host, cx.level, &Look::of(Pt::SporeAir).spread(self.radius * 0.5, 0.6, self.radius * 0.5).speed(0.1).count(22), shape::up(self.at, 0.8), Tier::Show);
                sound::play(cx.host, cx.level, "entity.spider.hiss", shape::up(self.at, 0.6), 3.0, 0.8, Tier::Danger);
                self.voices.play(shape::up(self.at, 0.6), BURST);
            }
        } else if self.linger > 0 {
            let at = self.at;
            let radius = self.radius;
            if self.bite_in <= 0 {
                self.bite_in = BITE_EVERY;
                for (entity, _) in aim::near(cx, at, radius) {
                    venom::bite(self.owner, entity.id());
                }
                sound::play(cx.host, cx.level, "entity.spider.hiss", shape::up(at, 0.5), 2.0, 1.25, Tier::Ambient);
            }
            self.bite_in -= 1;
            if self.tick % 3 == 0 {
                let pts = shape::ring(shape::up(at, 0.16), radius, 26, self.tick as f64 * 0.1);
                look::draw(cx.host, cx.level, &Look::dust(aim::AIM, 1.3), &pts, Tier::Ambient);
                let swirl = shape::ring(shape::up(at, 0.35), radius * 0.55, 14, -self.tick as f64 * 0.16);
                look::draw(cx.host, cx.level, &Look::of(Pt::SporeAir), &swirl, Tier::Ambient);
            }
            if self.tick % 24 == 0 {
                stage::play(
                    cx.host,
                    cx.dimension,
                    Vortex { center: shape::up(at, 0.15), radius: radius * 0.8, height: 1.6, ticks: 20, arms: 4, inward: true, look: Look::of(Pt::SporeAir), t: 0 },
                );
            }
            let _ = rng;
            self.linger -= 1;
        }
        self.voices.tick(cx.host, cx.level);
        if self.burst && self.linger <= 0 {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
