//! The Crimson Hoglin's own kit: its orbiting crimson growths, its arrival, its second wind and
//! its death. Its language is the herd's dust and blood rose: every danger is drawn in deep rose
//! while it can still turn (and remember it turns slowly) and pales the instant it locks.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape;
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Debris, Shockwave, Vortex};
use crate::common::kit::{Kit, Mood, Presence};
use crate::common::rng::Rng;

use super::hit::{GLOW, HOT_GLOW};
use super::{gore, stampede, toss, tusks};

pub struct HoglinKit;

pub static KIT: HoglinKit = HoglinKit;

impl Kit for HoglinKit {
    fn prelude(&self) -> Option<Box<dyn crate::common::phases::Prelude>> {
        Some(Box::new(super::rise::BloodedHerd::new()))
    }

    fn rite(&self, at: [f64; 3]) -> Option<Box<dyn crate::common::kit::RiteShow>> {
        Some(super::rite::herd_wakes(at))
    }

    fn count(&self) -> usize {
        4
    }

    fn config(&self) -> String {
        [
            tusks::CONFIG,
            stampede::CONFIG,
            gore::CONFIG,
            toss::CONFIG,
        ]
        .join("\n")
    }

    fn start(
        &self,
        index: usize,
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
    ) -> Option<Box<dyn Attack>> {
        match index {
            0 => tusks::TusksShove::start(cx, rng, focus, enraged)
                .map(|m| Box::new(m) as Box<dyn Attack>),
            1 => stampede::StampedeRun::start(cx, rng, focus, enraged)
                .map(|m| Box::new(m) as Box<dyn Attack>),
            2 => gore::Gore::start(cx, rng, focus).map(|m| Box::new(m) as Box<dyn Attack>),
            3 => toss::Toss::start(cx, rng, focus).map(|m| Box::new(m) as Box<dyn Attack>),
            _ => None,
        }
    }

    fn presence(&self) -> Box<dyn Presence> {
        Box::new(Herd::default())
    }
}

/// The dust blast of the Hoglin's heavier beats.
pub const DUST_BLAST: Blast = Blast {
    radius: 3.5,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:large_smoke", 3), ("minecraft:poof", 2)],
    sound: "minecraft:entity.hoglin.hurt",
};

const PIECES: usize = 4;
const PIECE: &str = "minecraft:crimson_fungus";
const PIECE_HOT: &str = "minecraft:shroomlight";

const ARRIVE: Score = &[
    hit(0, "entity.hoglin.ambient", 0.5, 4.0),
    hit(0, "entity.hoglin.angry", 0.55, 3.5),
    roll(3, "entity.hoglin.step", 0.55, 3.0, 3, 4, 0.05),
    hit(12, "item.goat_horn.sound.5", 0.5, 4.0),
];
const TURN: Score = &[
    hit(0, "entity.hoglin.hurt", 0.5, 4.0),
    roll(0, "entity.hoglin.angry", 0.5, 3.5, 4, 7, 0.05),
    roll(4, "entity.hoglin.step", 0.5, 3.0, 6, 4, 0.04),
    hit(38, "item.goat_horn.sound.5", 0.5, 4.5),
    hit(40, "entity.ravager.roar", 0.55, 4.0),
];
const DEATH: Score = &[
    hit(0, "entity.hoglin.death", 0.5, 4.0),
    hit(0, "entity.ravager.death", 0.5, 3.5),
    roll(4, "block.crimson_stem.break", 0.55, 2.5, 4, 4, -0.04),
    hit(18, "item.goat_horn.sound.5", 0.5, 3.5),
];

#[derive(Default)]
struct Herd {
    pieces: Vec<Prop>,
    spin: f64,
    hot: bool,
    tick: i32,
    spread: f64,
    turn_sound: Option<Playing>,
    started: bool,
}

impl Herd {
    fn ensure(&mut self, cx: &mut Ctx<'_>) {
        if !self.started {
            self.started = true;
        }
        if !self.pieces.is_empty() || self.tick % 20 != 0 {
            return;
        }
        let Some(feet) = cx.position() else { return };
        let k = super::hit::bulk(cx);
        for i in 0..PIECES {
            let pose = Pose::sized(0.95 * k as f32)
                .turned(shape::quat([0.2, 1.0, 0.1], i as f32 * 0.8));
            let glow = if self.hot { HOT_GLOW } else { GLOW };
            if let Some(prop) = Prop::spawn(
                cx.host,
                cx.dimension,
                Body::Item(PIECE),
                shape::up(feet, 1.6 * k),
                [0.0, 0.0],
                pose,
                Style::glowing(glow).glide(2),
            ) {
                self.pieces.push(prop);
            }
        }
        self.spread = 1.0;
    }

    fn place(&mut self, cx: &mut Ctx<'_>, radius: f64, lift: f64) {
        let Some(feet) = cx.position() else { return };
        let n = self.pieces.len().max(1) as f64;
        for (i, prop) in self.pieces.iter().enumerate() {
            let a = self.spin + i as f64 / n * std::f64::consts::TAU;
            let bob = ((self.tick as f64 * 0.16) + i as f64 * 1.3).sin() * 0.07;
            let at = [
                feet[0] + radius * a.cos(),
                feet[1] + lift + bob,
                feet[2] + radius * a.sin(),
            ];
            prop.glide(cx.host, at, None);
        }
    }

    fn remove_all(&mut self, host: &mut dyn ServerHost) {
        for prop in self.pieces.drain(..) {
            prop.remove(host);
        }
    }
}

impl Presence for Herd {
    fn arrive(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        self.ensure(cx);
        let Some(feet) = cx.position() else { return };
        let k = super::hit::bulk(cx);
        let chest = shape::up(feet, 1.4 * k);
        stage::play(cx.host, cx.dimension, stage::Sound::new(chest, ARRIVE));
        stage::play(cx.host, cx.dimension, Shockwave::new(feet, 7.0, 14, super::hit::AIM));
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(feet, 6.0, 0.8 * k, 8, 10, Look::of(Pt::LargeSmoke).spread(0.2, 0.3, 0.2)),
        );
        impact::blast(cx.host, cx.level, Some(cx.entity), chest, &DUST_BLAST, Tier::Show);
        Debris::burst(cx.host, cx.dimension, "minecraft:crimson_stem", feet, 6, 0.5, 0.35, rng);
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, mood: Mood, _rng: &mut Rng) {
        self.ensure(cx);
        self.tick += 1;
        let size = mood.size.max(0.5);
        self.spin += if mood.enraged { 0.22 } else { 0.1 };
        if self.tick % 2 == 0 {
            let radius = (if mood.enraged { 1.9 } else { 1.6 }) * size;
            self.place(cx, radius, 1.6 * size);
        }
        if self.tick % 4 == 0
            && let Some(feet) = cx.position()
        {
            let body = shape::up(feet, 0.6 * size);
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::LargeSmoke).spread(0.5 * size, 0.3, 0.5 * size).speed(0.03).count(2),
                body,
                Tier::Ambient,
            );
            look::puff(
                cx.host,
                cx.level,
                &Look::dust(if mood.enraged { HOT_GLOW as u32 } else { GLOW as u32 }, 1.1)
                    .spread(0.8, 0.5, 0.8)
                    .count(2),
                body,
                Tier::Ambient,
            );
        }
    }

    fn enrage_ticks(&self) -> i32 {
        56
    }

    fn enrage(&mut self, cx: &mut Ctx<'_>, t: i32, rng: &mut Rng) {
        self.ensure(cx);
        let Some(feet) = cx.position() else { return };
        let k = super::hit::bulk(cx);
        let chest = shape::up(feet, 1.4 * k);
        if t == 0 {
            self.turn_sound = Some(Playing::new(TURN));
            stage::play(
                cx.host,
                cx.dimension,
                Vortex {
                    center: chest,
                    radius: 7.0,
                    height: 3.5,
                    ticks: 40,
                    arms: 6,
                    inward: true,
                    look: Look::of(Pt::LargeSmoke),
                    t: 0,
                },
            );
        }
        if let Some(playing) = &mut self.turn_sound
            && !playing.tick(cx.host, cx.level, chest)
        {
            self.turn_sound = None;
        }
        self.spin += 0.3;
        self.tick += 1;
        if t < 40 {
            self.spread = 1.0 + 2.5 * shape::ease_out(t as f64 / 28.0);
        } else {
            self.spread = 1.0 + 2.5 * (1.0 - shape::ease_in((t - 40) as f64 / 8.0));
        }
        if t % 2 == 0 {
            self.place(cx, 0.9 * self.spread * k, 1.4 + 0.3 * (self.spread - 1.0));
        }
        if t % 3 == 0 {
            look::puff(
                cx.host,
                cx.level,
                &Look::dust(0xB3243A, 1.4)
                    .spread(0.9 * self.spread, 0.7, 0.9 * self.spread)
                    .speed(0.03)
                    .count(8),
                shape::up(feet, 1.2),
                Tier::Show,
            );
        }
        if t == 40 && !self.hot {
            self.hot = true;
            for prop in &self.pieces {
                prop.set_block(cx.host, PIECE_HOT, Tier::Show);
            }
        }
        if t == 42 {
            impact::flash(cx.host, cx.level, shape::up(feet, 1.5), 0xFFE0E8, Tier::Show);
            impact::blast(
                cx.host,
                cx.level,
                Some(cx.entity),
                shape::up(feet, 1.2),
                &Blast { radius: 5.0, centre: "minecraft:explosion_emitter", ..DUST_BLAST },
                Tier::Show,
            );
            stage::play(cx.host, cx.dimension, Shockwave::new(feet, 11.0, 16, super::hit::AIM));
            stage::play(
                cx.host,
                cx.dimension,
                Column::new(feet, 11.0, 0.9, 6, 14, Look::of(Pt::LargeSmoke).spread(0.2, 0.4, 0.2)),
            );
            Debris::burst(cx.host, cx.dimension, "minecraft:crimson_stem", feet, 8, 0.65, 0.4, rng);
        }
    }

    fn death(&mut self, cx: &mut Ctx<'_>, _last: bool, rng: &mut Rng) {
        let Some(feet) = cx.position() else {
            self.remove_all(cx.host);
            return;
        };
        let k = super::hit::bulk(cx);
        let chest = shape::up(feet, 1.2 * k);
        for prop in self.pieces.drain(..) {
            if let Some(at) = prop.position(&*cx.host) {
                Debris::fling(
                    cx.host,
                    cx.dimension,
                    "minecraft:crimson_stem",
                    at,
                    [rng.range(-0.15, 0.15), 0.22, rng.range(-0.15, 0.15)],
                    feet[1],
                    0.3,
                    rng,
                );
            }
            prop.remove(cx.host);
        }
        stage::play(cx.host, cx.dimension, stage::Sound::new(chest, DEATH));
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(feet, 13.0, 0.7, 24, 34, Look::of(Pt::SignalSmoke).spread(0.2, 0.4, 0.2).speed(0.02)),
        );
        impact::blast(cx.host, cx.level, None, chest, &DUST_BLAST, Tier::Show);
        Debris::burst(cx.host, cx.dimension, "minecraft:crimson_stem", feet, 10, 0.7, 0.4, rng);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        self.remove_all(host);
    }
}
