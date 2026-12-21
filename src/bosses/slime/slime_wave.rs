//! Slime Wave: the Slime flattens and a ring of slime bursts out around its whole body.
//!
//! The ring is drawn on the ground around it and closes in the last ticks; everything inside
//! is hit at once (Physical; a shield facing the Slime stops it) and thrown back. Its size and
//! the blow grow with Devour stacks.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave};
use crate::common::cine::tell::Voices;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};
use super::devour::Devour;

pub const CONFIG: &str = "\
[slime_wave]
# A ring bursts out around the Slime, shoving away what stands there.
radius = 6.5
damage = 9.0
weight = 1.0
";

const CALL: Score = &[
    hit(0, "entity.slime.squish", 0.5, 4.0),
    roll(0, "block.slime_block.step", 0.65, 3.5, 5, 3, 0.08),
    hit(12, "item.goat_horn.sound.0", 0.55, 3.5),
];
const SNAP: Score = &[
    hit(0, "block.slime_block.break", 0.5, 5.0),
    hit(0, "entity.generic.explode", 0.65, 4.0),
    roll(1, "entity.slime.squish", 0.55, 4.0, 4, 2, 0.06),
];

const WAVE_BLAST: Blast = Blast {
    radius: 3.8,
    centre: "minecraft:explosion_emitter",
    scatter: &[("minecraft:item_slime", 5), ("minecraft:poof", 3)],
    sound: "minecraft:block.slime_block.break",
};

pub struct SlimeWave {
    devour: Devour,
    center: P,
    radius: f64,
    damage: f32,
    left: i32,
    total: i32,
    locked: bool,
    voices: Voices,
    tail: i32,
    done: bool,
}

impl SlimeWave {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, devour: Devour) -> Option<Self> {
        let center = aim::ground(cx, cx.position()?);
        let left = aim::windup(rng, 18, 7, 0.2) + PALETTE.lock;
        let mut voices = Voices::default();
        voices.play(shape::up(center, 0.5), CALL);
        let base = aim::value("slime_wave.radius", 6.5, 2.5, 12.0);
        let damage = aim::value("slime_wave.damage", 9.0, 0.0, 1000.0);
        Some(Self {
            radius: devour.widen(base),
            damage: (damage * devour.power()) as f32,
            devour,
            center,
            left,
            total: left,
            locked: false,
            voices,
            tail: 5,
            done: false,
        })
    }
}

impl Attack for SlimeWave {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        if self.done {
            self.tail -= 1;
            self.voices.tick(cx.host, cx.level);
            if self.tail <= 0 {
                return Progress::Done;
            }
            return Progress::Running;
        }
        if let Some(me) = cx.position() {
            self.center = aim::ground(cx, me);
        }
        let pts = aim::circle_points(self.center, self.radius, self.left.max(1), self.total.max(1));
        PALETTE.draw(cx, &pts, self.left);
        if self.left % 3 == 0 {
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::ItemSlime).spread(self.radius * 0.4, 0.1, self.radius * 0.4).count(3),
                shape::up(self.center, 0.15),
                Tier::Ambient,
            );
        }
        if self.left == PALETTE.lock && !self.locked {
            self.locked = true;
            sound::play(cx.host, cx.level, "entity.slime.attack", shape::up(self.center, 0.5), 2.8, 0.95, Tier::Danger);
        }
        self.left -= 1;
        if self.left <= 0 {
            self.done = true;
            self.tail = 5;
            let blow = Blow::new(self.damage, Kind::Physical).push(1.1, 0.35);
            strike::disc(cx, self.center, self.radius, 3.0, blow, 0.65, None);
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(self.center, 0.7), &WAVE_BLAST, Tier::Show);
            stage::play(
                cx.host,
                cx.dimension,
                Shockwave::new(self.center, self.radius + 2.0, 9, Look::of(Pt::ItemSlime).count(2))
                    .trail(Look::dust(aim::LOCKED, 1.3)),
            );
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::ItemSlime).spread(self.radius * 0.5, 0.4, self.radius * 0.5).speed(0.12).count(22),
                shape::up(self.center, 0.5),
                Tier::Show,
            );
            sound::play(cx.host, cx.level, "block.slime_block.break", shape::up(self.center, 0.4), 3.2, 0.6, Tier::Danger);
            self.voices.play(shape::up(self.center, 0.4), SNAP);
            let _ = (&self.devour, rng);
        }
        self.voices.tick(cx.host, cx.level);
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
