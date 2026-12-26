//! The Wrathful Dead's own kit: **Wrath Meter** drawn in the world, its circling blades, its
//! arrival, its turn below half health and its death.
//!
//! Every tick the presence notes the boss's health for the meter (`wrath::watch`); the meter is
//! shown as a ring of embers around him (twelve segments, as many lit as rage allows) and on
//! the action bar of every player in reach (`Wrath [####------]`). When it is full he glows
//! hotter until Wrath Unbound fires.
use mod_api::text::TextStyle;
use mod_api::{ServerHost, Text};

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

use super::hit::{GLOW, LOCKED};
use super::wrath::{self, Settings as WrathSettings};
use super::{REACH, arc, haunt, miasma, unbound};

pub struct WrathKit;

pub static KIT: WrathKit = WrathKit;

impl Kit for WrathKit {
    fn prelude(&self) -> Option<Box<dyn crate::common::phases::Prelude>> {
        Some(Box::new(super::rise::UnquenchedWrath::new()))
    }

    fn rite(&self, at: [f64; 3]) -> Option<Box<dyn crate::common::kit::RiteShow>> {
        Some(super::rite::wrath_wakes(at))
    }

    fn count(&self) -> usize {
        4
    }

    fn config(&self) -> String {
        [
            wrath::CONFIG,
            arc::CONFIG,
            haunt::CONFIG,
            miasma::CONFIG,
            unbound::CONFIG,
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
        let boss = cx.entity.id();
        if wrath::is_full(boss, enraged) {
            // The meter overflows: Wrath Unbound, and it drains back to zero.
            wrath::reset(boss);
            return unbound::WrathUnbound::start(cx, rng, enraged)
                .map(|m| Box::new(m) as Box<dyn Attack>);
        }
        // Index 3 only ever means Wrath Unbound, which needs a full meter; otherwise fall back
        // to a plain move.
        let index = if index == 3 { 0 } else { index };
        match index {
            0 => arc::ReapingArc::start(cx, rng, focus, enraged)
                .map(|m| Box::new(m) as Box<dyn Attack>),
            1 => haunt::ButchersHaunt::start(cx, rng, focus, enraged)
                .map(|m| Box::new(m) as Box<dyn Attack>),
            2 => miasma::GraveMiasma::start(cx, rng, focus)
                .map(|m| Box::new(m) as Box<dyn Attack>),
            _ => None,
        }
    }

    fn presence(&self) -> Box<dyn Presence> {
        Box::new(Fury::default())
    }
}

/// The red blast of the Wrathful Dead's heavier beats.
pub const FURY_BLAST: Blast = Blast {
    radius: 3.0,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:large_smoke", 3), ("minecraft:soul", 2)],
    sound: "minecraft:entity.zombified_piglin.angry",
};

const BLADES: usize = 3;
const SEGMENTS: usize = 12;

const ARRIVE: Score = &[
    hit(0, "entity.zombified_piglin.ambient", 0.5, 4.0),
    hit(0, "entity.zombified_piglin.angry", 0.55, 3.5),
    roll(3, "entity.zombie.step", 0.55, 3.0, 3, 4, 0.05),
    hit(12, "item.goat_horn.sound.2", 0.55, 4.0),
];
const TURN: Score = &[
    hit(0, "entity.zombified_piglin.angry", 0.45, 4.0),
    hit(0, "item.goat_horn.sound.2", 0.5, 4.5),
    roll(4, "entity.warden.heartbeat", 0.5, 3.5, 5, 5, 0.06),
    hit(38, "entity.generic.explode", 0.6, 3.0),
];
const DEATH: Score = &[
    hit(0, "entity.zombified_piglin.death", 0.55, 4.0),
    hit(0, "entity.generic.extinguish_fire", 0.55, 3.0),
    roll(4, "block.soul_sand.break", 0.6, 2.5, 3, 5, -0.05),
    hit(16, "entity.warden.heartbeat", 0.6, 3.0),
];

#[derive(Default)]
struct Fury {
    pieces: Vec<Prop>,
    spin: f64,
    tick: i32,
    boss: Option<u32>,
    started: bool,
    flash: i32,
    turn_sound: Option<Playing>,
}

impl Fury {
    fn ensure(&mut self, cx: &mut Ctx<'_>) {
        if !self.started {
            self.started = true;
            let id = cx.entity.id();
            self.boss = Some(id);
            wrath::begin(id);
            self.tick = 0;
        }
        if !self.pieces.is_empty() || self.tick % 20 != 0 {
            return;
        }
        let Some(feet) = cx.position() else { return };
        let k = super::hit::bulk(cx);
        for i in 0..BLADES {
            let pose = Pose::sized(0.95 * k as f32)
                .turned(shape::quat([0.0, 0.0, 1.0], -0.6 + i as f32 * 0.6));
            if let Some(prop) = Prop::spawn(
                cx.host,
                cx.dimension,
                Body::Item("minecraft:golden_sword"),
                shape::up(feet, 1.6 * k),
                [0.0, 0.0],
                pose,
                Style::glowing(GLOW).glide(2),
            ) {
                self.pieces.push(prop);
            }
        }
    }

    fn place(&mut self, cx: &mut Ctx<'_>, radius: f64, lift: f64) {
        let Some(feet) = cx.position() else { return };
        let n = self.pieces.len().max(1) as f64;
        for (i, prop) in self.pieces.iter().enumerate() {
            let a = self.spin + i as f64 / n * std::f64::consts::TAU;
            let bob = ((self.tick as f64 * 0.16) + i as f64).sin() * 0.07;
            prop.glide(
                cx.host,
                [feet[0] + radius * a.cos(), feet[1] + lift + bob, feet[2] + radius * a.sin()],
                None,
            );
        }
    }

    fn remove_all(&mut self, host: &mut dyn ServerHost) {
        for prop in self.pieces.drain(..) {
            prop.remove(host);
        }
    }

    fn meter(&mut self, cx: &mut Ctx<'_>, mood: Mood, k: f64) {
        let Some(boss) = self.boss else { return };
        let Some(feet) = cx.position() else { return };
        let settings = WrathSettings::load();
        let rage = wrath::rage(boss);
        let frac = (rage / settings.max.max(1.0)).clamp(0.0, 1.0);
        let full = wrath::is_full(boss, mood.enraged);
        if self.tick % 2 == 0 {
            let radius = 1.3 * mood.size.max(0.5);
            let lit = (frac * SEGMENTS as f32).ceil() as usize;
            for i in 0..SEGMENTS {
                let a = i as f64 / SEGMENTS as f64 * std::f64::consts::TAU
                    + self.tick as f64 * 0.03;
                let at = [
                    feet[0] + radius * a.cos(),
                    feet[1] + 0.18,
                    feet[2] + radius * a.sin(),
                ];
                let look = if i < lit {
                    if full {
                        &LOCKED
                    } else {
                        &Look::of(Pt::SmallFlame)
                    }
                } else {
                    &Look::dust(0x3A1414, 0.9)
                };
                look::puff(cx.host, cx.level, look, at, Tier::Ambient);
                let _ = k;
            }
        }
        if full && self.tick % 3 == 0 {
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::SmallFlame).spread(0.8 * k, 0.8 * k, 0.8 * k).speed(0.05).count(3),
                shape::up(feet, 1.3 * k),
                Tier::Show,
            );
        }
        // The action bar meter: every half second.
        if self.tick % 10 == 0 {
            let filled = (frac * 10.0).ceil() as usize;
            let filled = filled.min(10);
            let bar = format!("Wrath [{}{}]", "#".repeat(filled), "-".repeat(10 - filled));
            let color = if full {
                "dark_red"
            } else if frac >= 0.6 {
                "red"
            } else {
                "gold"
            };
            let mut style = TextStyle::default();
            style.color = Some(color.to_owned());
            style.bold = Some(true);
            style.italic = Some(false);
            let text = Text::literal(bar).with_style(style);
            let players = cx.level.online_players(&*cx.host).unwrap_or_default();
            for player in players {
                let near = player
                    .entity()
                    .position(&*cx.host)
                    .is_some_and(|at| shape::flat_distance(at, feet) <= REACH);
                if near {
                    let _ = player.action_bar(cx.host, text.clone());
                }
            }
        }
    }
}

impl Presence for Fury {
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
            Column::new(feet, 6.0, 0.7 * k, 8, 10, Look::of(Pt::LargeSmoke).spread(0.2, 0.3, 0.2)),
        );
        impact::blast(cx.host, cx.level, Some(cx.entity), chest, &FURY_BLAST, Tier::Show);
        Debris::burst(cx.host, cx.dimension, "minecraft:netherrack", feet, 6, 0.5, 0.3, rng);
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, mood: Mood, _rng: &mut Rng) {
        self.ensure(cx);
        self.tick += 1;
        let k = super::hit::bulk(cx);
        if let Some(boss) = self.boss {
            let health = cx.living.health(&*cx.host).unwrap_or(0.0);
            if wrath::watch(boss, health).is_some() {
                self.flash = 5;
            }
        }
        let size = mood.size.max(0.5);
        self.spin += if mood.enraged { 0.2 } else { 0.1 };
        if self.tick % 2 == 0 {
            let radius = (if mood.enraged { 1.75 } else { 1.5 }) * size;
            self.place(cx, radius, 1.6 * size);
        }
        if self.tick % 4 == 0
            && let Some(feet) = cx.position()
        {
            let body = shape::up(feet, 1.0 * k);
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::LargeSmoke).spread(0.5 * size, 0.5 * size, 0.5 * size).speed(0.03).count(2),
                body,
                Tier::Ambient,
            );
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::SmallFlame).spread(0.7 * size, 0.5 * size, 0.7 * size).speed(0.02).count(2),
                body,
                Tier::Ambient,
            );
        }
        if self.flash > 0 {
            self.flash -= 1;
            if let Some(feet) = cx.position() {
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Crit).spread(0.6 * k, 0.7 * k, 0.6 * k).speed(0.08).count(6),
                    shape::up(feet, 1.3 * k),
                    Tier::Show,
                );
            }
        }
        self.meter(cx, mood, k);
    }

    fn enrage_ticks(&self) -> i32 {
        52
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
                    radius: 6.0,
                    height: 4.0,
                    ticks: 38,
                    arms: 6,
                    inward: true,
                    look: Look::of(Pt::SmallFlame),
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
        if t % 2 == 0 {
            self.place(cx, (1.5 + 0.4 * ((t as f64 * 0.2).sin().abs())) * k, 1.6);
        }
        if t % 3 == 0 {
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::SmallFlame).spread(0.9 * k, 0.8 * k, 0.9 * k).speed(0.04).count(8),
                chest,
                Tier::Show,
            );
        }
        if t == 38 {
            impact::flash(cx.host, cx.level, shape::up(feet, 1.4), 0xFFD6C9, Tier::Show);
            impact::blast(
                cx.host,
                cx.level,
                Some(cx.entity),
                shape::up(feet, 1.0),
                &Blast { radius: 5.0, centre: "minecraft:explosion_emitter", ..FURY_BLAST },
                Tier::Show,
            );
            stage::play(cx.host, cx.dimension, Shockwave::new(feet, 10.0, 16, super::hit::AIM));
            Debris::burst(cx.host, cx.dimension, "minecraft:netherrack", feet, 8, 0.6, 0.3, rng);
        }
    }

    fn death(&mut self, cx: &mut Ctx<'_>, _last: bool, rng: &mut Rng) {
        let Some(feet) = cx.position() else {
            self.remove_all(cx.host);
            return;
        };
        let k = super::hit::bulk(cx);
        let chest = shape::up(feet, 1.3 * k);
        for prop in self.pieces.drain(..) {
            if let Some(at) = prop.position(&*cx.host) {
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::SmallFlame).spread(0.2, 0.2, 0.2).count(4),
                    at,
                    Tier::Show,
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
        impact::blast(cx.host, cx.level, None, chest, &FURY_BLAST, Tier::Show);
        Debris::burst(cx.host, cx.dimension, "minecraft:netherrack", feet, 10, 0.7, 0.3, rng);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        self.remove_all(host);
        if let Some(boss) = self.boss {
            wrath::clear(boss);
        }
        self.boss = None;
    }
}
