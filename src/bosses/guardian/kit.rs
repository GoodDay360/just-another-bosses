//! The Tide Guardian's own kit: its sea-cyan palette, its helpers, the crystals that circle its
//! shell, the bright eye that appears when it opens, and the Tide Ward its rite raises.
//!
//! Its language is sea-cyan while a danger is still choosing and warm coral once it is locked;
//! an open eye glints mint-white.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use mod_api::{EntityRef, ServerHost};

use crate::common::boss::{Attack, Ctx};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Debris, Shockwave, Vortex};
use crate::common::cine::tell::Palette;
use crate::common::kit::{Kit, Mood, Presence, RiteShow};
use crate::common::rng::Rng;
use crate::common::sizes;

use super::{beam, flash, gate, retreat, ring, tail, NAME, PHASES};

// The palette.
/// A danger still being aimed: sea-cyan.
pub const TIDE: u32 = 0x18C8E8;
/// A danger locked in: warm coral.
pub const CORAL: u32 = 0xFF8A5C;
/// The open eye's glint.
pub const GLINT: u32 = 0x8FFFF0;

pub const AIM: Look = Look::dust(TIDE, 1.5);
pub const LOCKED: Look = Look::dust(CORAL, 1.8);
pub const PALETTE: Palette = Palette::new(AIM, LOCKED, LOCK);

/// Ticks a danger stays coral before it lands.
pub const LOCK: i32 = 8;

/// A water-blast of the Guardian's magic.
pub const TIDE_BLAST: Blast = Blast {
    radius: 2.6,
    centre: "minecraft:explosion",
    scatter: &[
        ("minecraft:splash", 3),
        ("minecraft:bubble", 2),
        ("minecraft:large_smoke", 1),
    ],
    sound: "minecraft:entity.guardian.attack",
};

pub struct GuardianKit;

pub static KIT: GuardianKit = GuardianKit;

impl Kit for GuardianKit {
    fn prelude(&self) -> Option<Box<dyn crate::common::phases::Prelude>> {
        Some(Box::new(super::rise::UnblinkingEye::new()))
    }

    fn count(&self) -> usize {
        5
    }

    fn config(&self) -> String {
        [beam::CONFIG, flash::CONFIG, tail::CONFIG, ring::CONFIG, retreat::CONFIG].join("\n")
    }

    fn start(
        &self,
        index: usize,
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
    ) -> Option<Box<dyn Attack>> {
        let k = scaled(1.0);
        match index {
            0 => Some(Box::new(beam::WatchfulBeam::start(cx, rng, focus, enraged, k)?)),
            1 => Some(Box::new(flash::BlindingFlash::start(cx, rng, focus, enraged, k)?)),
            2 => Some(Box::new(tail::TailSweep::start(cx, rng, focus, enraged, k)?)),
            3 => Some(Box::new(ring::SpikeRing::start(cx, rng, focus, enraged, k)?)),
            4 => Some(Box::new(retreat::Retreat::start(cx, rng, focus, enraged, k)?)),
            _ => None,
        }
    }

    fn presence(&self) -> Box<dyn Presence> {
        Box::new(Shell::default())
    }

    fn rite(&self, at: P) -> Option<Box<dyn RiteShow>> {
        Some(Box::new(TideWard::new(at)))
    }
}

// --- Shared helpers -------------------------------------------------------------------------

/// The boss's scale relative to this folder's tuned constants (1.0 at the shared table's scale).
pub fn scaled(base: f64) -> f64 {
    base * sizes::scale_for(NAME, PHASES[0].key, PHASES[0].size) / PHASES[0].size
}

/// Draws a danger: sea-cyan while it can still move, coral once locked.
pub fn danger(cx: &mut Ctx<'_>, points: &[P], left: i32) {
    PALETTE.draw(cx, points, left);
}

/// The ground under a spot.
pub fn ground_at(cx: &Ctx<'_>, spot: P) -> P {
    cx.ground_below(shape::up(spot, 0.5), 2.0, 8.0)
        .unwrap_or([spot[0], spot[1], spot[2]])
}

/// The ground under a spot where a strike will land (keeps the spot's height when there is no
/// floor below, such as over open water).
pub fn landing(cx: &Ctx<'_>, target: P) -> P {
    cx.ground_below(shape::up(target, 0.5), 2.0, 6.0).unwrap_or(target)
}

/// Puts a vanilla effect on `victims`. Milk clears it.
pub fn apply_effect(cx: &mut Ctx<'_>, victims: &[EntityRef], name: &str, ticks: i32, amplifier: i32) {
    let Some(key) = cx.host.effect_key(name) else {
        return;
    };
    let active = mod_api::ActiveEffect::new(key, ticks.max(1), amplifier, false, true, true);
    for &entity in victims {
        if let Some(living) = cx.host.living(entity) {
            living.add_effect(cx.host, &active);
        }
    }
}

/// Queue a score at a spot for an attack to tick.
pub fn score(sound: &mut Vec<(P, Playing)>, at: P, s: Score) {
    sound.push((at, Playing::new(s)));
}

/// A single sound now, paid from the danger pool.
pub fn warn_sound(cx: &mut Ctx<'_>, sound_id: &str, at: P, volume: f32, pitch: f32) {
    sound::play(cx.host, cx.level, sound_id, at, volume, pitch, Tier::Danger);
}

/// The eye flag of the calling boss.
pub fn eye_flag(cx: &Ctx<'_>) -> Arc<AtomicBool> {
    gate::eye(cx.entity.id())
}

/// Opens or shuts the Guardian's eye (the flag the shell watcher reads).
pub fn set_eye(flag: &AtomicBool, open: bool) {
    flag.store(open, Ordering::Relaxed);
}

/// The eye-open glint: a mint ring and motes around it while the shell is parted.
pub fn glint(cx: &mut Ctx<'_>, k: f64, tick: i32) {
    if let Some(eyes) = cx.eyes() {
        let ring = shape::ring(eyes, 0.8 * k, 10, tick as f64 * 0.25);
        look::draw(cx.host, cx.level, &Look::dust(GLINT, 1.6), &ring, Tier::Danger);
        look::puff(
            cx.host,
            cx.level,
            &Look::tinted(Pt::Glow, GLINT).spread(0.3 * k, 0.3 * k, 0.3 * k).count(2),
            eyes,
            Tier::Danger,
        );
    }
}

// --- Presence: the crystals that circle its shell, and its open eye ---------------------------

const ARRIVE: Score = &[
    hit(0, "entity.guardian.ambient", 0.55, 4.5),
    hit(0, "block.conduit.activate", 0.55, 3.5),
    roll(4, "block.bubble_column.upwards_inside", 0.6, 3.0, 4, 5, 0.05),
    hit(26, "entity.guardian.attack", 0.65, 3.5),
];
const TURN: Score = &[
    hit(0, "entity.guardian.hurt", 0.5, 5.0),
    roll(0, "block.conduit.activate", 0.5, 3.5, 5, 7, 0.09),
    roll(4, "block.bubble_column.whirlpool_inside", 0.55, 3.5, 4, 8, 0.06),
    hit(42, "entity.guardian.death", 0.55, 4.0),
];
const DEATH: Score = &[
    hit(0, "entity.guardian.death", 0.5, 5.0),
    hit(0, "block.conduit.deactivate", 0.55, 4.0),
    roll(4, "entity.guardian.ambient", 0.55, 3.0, 4, 6, -0.07),
    hit(26, "block.glass.break", 0.8, 3.0),
];

#[derive(Default)]
struct Shell {
    crystals: Vec<Prop>,
    extra: Vec<Prop>,
    eye: Option<Prop>,
    owner: u32,
    owner_set: bool,
    hot: bool,
    spin: f64,
    tick: i32,
    spread: f64,
    turn_sound: Option<Playing>,
}

impl Shell {
    fn ensure(&mut self, cx: &mut Ctx<'_>) {
        if !self.crystals.is_empty() || self.tick % 10 != 0 {
            return;
        }
        let Some(feet) = cx.position() else { return };
        let glow = if self.hot { 0xFF8A5C } else { 0x33FFFF };
        for i in 0..3 {
            let a = i as f64 / 3.0 * std::f64::consts::TAU;
            let at = [
                feet[0] + 1.7 * a.cos(),
                feet[1] + 1.3,
                feet[2] + 1.7 * a.sin(),
            ];
            if let Some(prop) = crystal(cx, at, 1.1, glow) {
                self.crystals.push(prop);
            }
        }
        self.spread = 1.0;
    }

    fn place(&mut self, cx: &mut Ctx<'_>, radius: f64, lift: f64) {
        let Some(feet) = cx.position() else { return };
        let n = self.crystals.len().max(1);
        for (i, prop) in self.crystals.iter().enumerate() {
            let a = self.spin + i as f64 / n as f64 * std::f64::consts::TAU;
            let bob = ((self.tick as f64 * 0.16) + i as f64).sin() * 0.1;
            prop.glide(
                cx.host,
                [
                    feet[0] + radius * a.cos(),
                    feet[1] + lift + bob,
                    feet[2] + radius * a.sin(),
                ],
                None,
            );
        }
        let m = self.extra.len().max(1);
        for (i, prop) in self.extra.iter().enumerate() {
            let a = -self.spin * 1.35 + i as f64 / m as f64 * std::f64::consts::TAU;
            prop.glide(
                cx.host,
                [
                    feet[0] + radius * 1.55 * a.cos(),
                    feet[1] + lift * 0.8,
                    feet[2] + radius * 1.55 * a.sin(),
                ],
                None,
            );
        }
    }

    /// The eye: a bright `ender_eye` floating at its face while the shell is parted.
    fn sync_eye(&mut self, cx: &mut Ctx<'_>) {
        let open = self.owner_set && gate::is_open(self.owner);
        match (open, self.eye.is_some()) {
            (true, false) => {
                if let Some(eyes) = cx.eyes() {
                    self.eye = Prop::spawn(
                        cx.host,
                        cx.dimension,
                        Body::Item("minecraft:ender_eye"),
                        eyes,
                        [0.0, 0.0],
                        Pose::sized(1.0),
                        Style::glowing(GLINT as i32).glide(2),
                    );
                }
            }
            (false, true) => {
                if let Some(prop) = self.eye.take() {
                    prop.remove(cx.host);
                }
            }
            _ => {}
        }
        if open
            && let (Some(prop), Some(eyes)) = (&self.eye, cx.eyes())
        {
            prop.glide(cx.host, eyes, None);
        }
    }
}

fn crystal(cx: &mut Ctx<'_>, at: P, scale: f32, glow: i32) -> Option<Prop> {
    Prop::spawn(
        cx.host,
        cx.dimension,
        Body::Item("minecraft:prismarine_crystals"),
        at,
        [0.0, 0.0],
        Pose::sized(scale),
        Style::glowing(glow).glide(2),
    )
}

impl Presence for Shell {
    fn arrive(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) {
        self.owner = cx.entity.id();
        self.owner_set = true;
        gate::keep_alive(cx);
        self.ensure(cx);
        self.tick = 1;
        let Some(feet) = cx.position() else { return };
        let at = shape::up(feet, 0.1);
        stage::play(
            cx.host,
            cx.dimension,
            stage::Sound::new(shape::up(feet, 1.3), ARRIVE),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(at, 6.0, 16, Look::dust(TIDE, 1.7)).trail(Look::of(Pt::Bubble)),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(
                at,
                4.2,
                0.7,
                14,
                24,
                Look::of(Pt::Bubble).spread(0.2, 0.35, 0.2),
            ),
        );
        sound::play(cx.host, cx.level, "block.conduit.activate", shape::up(feet, 1.0), 3.0, 0.7, Tier::Show);
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, mood: Mood, rng: &mut Rng) {
        if !self.owner_set {
            self.owner = cx.entity.id();
            self.owner_set = true;
        }
        // Keep the shell watcher running (it applies the eye gate after the brain's scaling).
        if self.tick % 5 == 0 {
            gate::keep_alive(cx);
        }
        self.sync_eye(cx);
        if mood.enraged && !self.hot {
            self.hot = true;
            for prop in self.crystals.drain(..) {
                prop.remove(cx.host);
            }
            self.tick = 0;
        }
        self.ensure(cx);
        self.tick += 1;
        self.spin += if self.hot { 0.22 } else { 0.1 };
        if self.tick % 2 == 0 {
            let radius = (if mood.enraged { 2.1 } else { 1.7 }) * self.spread;
            self.place(cx, radius, 1.3);
        }
        if self.tick % 4 == 0
            && let Some(feet) = cx.position()
        {
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::Bubble).spread(0.6, 0.4, 0.6).count(1),
                shape::up(feet, 1.0),
                Tier::Ambient,
            );
            if rng.unit() < 0.3 {
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::dust(TIDE, 1.1).spread(0.5, 0.4, 0.5).count(1),
                    shape::up(feet, 0.8),
                    Tier::Ambient,
                );
            }
        }
    }

    fn enrage_ticks(&self) -> i32 {
        50
    }

    fn enrage(&mut self, cx: &mut Ctx<'_>, t: i32, _rng: &mut Rng) {
        self.ensure(cx);
        let Some(feet) = cx.position() else { return };
        let at = shape::up(feet, 0.1);
        if t == 0 {
            self.turn_sound = Some(Playing::new(TURN));
            stage::play(
                cx.host,
                cx.dimension,
                Vortex {
                    center: feet,
                    radius: 8.0,
                    height: 5.0,
                    ticks: 42,
                    arms: 6,
                    inward: true,
                    look: Look::of(Pt::Bubble),
                    t: 0,
                },
            );
        }
        if let Some(playing) = &mut self.turn_sound
            && !playing.tick(cx.host, cx.level, shape::up(feet, 1.2))
        {
            self.turn_sound = None;
        }
        self.tick += 1;
        if t < 38 {
            self.spread = 1.0 + 2.2 * shape::ease_out(t as f64 / 28.0);
        } else {
            self.spread = 1.0 + 2.2 * (1.0 - shape::ease_in((t - 38) as f64 / 6.0));
        }
        if t % 2 == 0 {
            self.place(cx, 1.7 * self.spread, 1.3 + 0.4 * (self.spread - 1.0));
        }
        if t == 38 && self.extra.is_empty() {
            self.hot = true;
            for i in 0..3 {
                let a = i as f64 / 3.0 * std::f64::consts::TAU;
                let spot = [feet[0] + 2.8 * a.cos(), feet[1] + 1.0, feet[2] + 2.8 * a.sin()];
                if let Some(prop) = crystal(cx, spot, 0.85, 0xFF8A5C) {
                    self.extra.push(prop);
                }
            }
        }
        if t == 42 {
            impact::flash(cx.host, cx.level, shape::up(feet, 1.4), GLINT, Tier::Show);
            impact::blast(
                cx.host,
                cx.level,
                Some(cx.entity),
                shape::up(feet, 1.0),
                &Blast {
                    radius: 5.5,
                    centre: "minecraft:explosion_emitter",
                    ..TIDE_BLAST
                },
                Tier::Show,
            );
            stage::play(
                cx.host,
                cx.dimension,
                Shockwave::new(at, 12.0, 16, Look::dust(TIDE, 1.8)).trail(Look::of(Pt::Bubble)),
            );
            stage::play(
                cx.host,
                cx.dimension,
                Column::new(
                    at,
                    9.0,
                    0.8,
                    6,
                    14,
                    Look::of(Pt::Bubble).spread(0.2, 0.4, 0.2),
                ),
            );
        }
    }

    fn death(&mut self, cx: &mut Ctx<'_>, last: bool, rng: &mut Rng) {
        let Some(feet) = cx.position() else { return };
        let at = shape::up(feet, 0.1);
        for prop in self.crystals.drain(..) {
            prop.remove(cx.host);
        }
        for prop in self.extra.drain(..) {
            prop.remove(cx.host);
        }
        if let Some(prop) = self.eye.take() {
            prop.remove(cx.host);
        }
        gate::seal(self.owner);
        stage::play(
            cx.host,
            cx.dimension,
            stage::Sound::new(shape::up(feet, 1.4), DEATH),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(
                at,
                8.0,
                0.7,
                18,
                34,
                Look::of(Pt::Bubble).spread(0.2, 0.4, 0.2),
            ),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(at, if last { 11.0 } else { 5.0 }, 18, Look::dust(TIDE, 1.8))
                .trail(Look::of(Pt::Splash)),
        );
        impact::blast(
            cx.host,
            cx.level,
            None,
            shape::up(feet, 1.2),
            &Blast {
                radius: if last { 5.0 } else { 2.5 },
                centre: "minecraft:explosion",
                scatter: &[
                    ("minecraft:splash", 3),
                    ("minecraft:bubble", 3),
                    ("minecraft:large_smoke", 1),
                ],
                sound: "minecraft:entity.guardian.death",
            },
            Tier::Show,
        );
        if last {
            Debris::burst(cx.host, cx.dimension, "minecraft:prismarine_bricks", at, 6, 0.5, 0.22, rng);
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for prop in self.crystals.drain(..) {
            prop.remove(host);
        }
        for prop in self.extra.drain(..) {
            prop.remove(host);
        }
        if let Some(prop) = self.eye.take() {
            prop.remove(host);
        }
        if self.owner_set {
            gate::seal(self.owner);
        }
    }
}

// --- The rite: the Tide Ward -------------------------------------------------------------------

const RITE_TICKS: i32 = 110;

const RITE_OPEN: Score = &[
    hit(0, "block.conduit.activate", 0.5, 4.0),
    hit(0, "entity.guardian.ambient", 0.6, 4.0),
    roll(4, "block.bubble_column.upwards_inside", 0.6, 3.0, 4, 6, 0.05),
];
const RITE_GATHER: Score = &[
    roll(0, "block.bubble_column.whirlpool_inside", 0.55, 3.5, 5, 8, 0.05),
    roll(10, "block.conduit.ambient", 0.6, 3.0, 4, 9, 0.06),
];
const RITE_FINALE: Score = &[
    hit(0, "entity.guardian.attack", 0.5, 5.0),
    hit(0, "item.goat_horn.sound.5", 0.55, 4.0),
    hit(0, "entity.generic.explode", 0.55, 4.0),
    roll(4, "block.conduit.activate", 0.6, 3.0, 3, 6, -0.05),
];

struct TideWard {
    at: P,
    core: Option<Prop>,
    shards: Vec<Prop>,
    sound: Option<Playing>,
}

impl TideWard {
    fn new(at: P) -> Self {
        Self {
            at: [at[0], at[1] - 0.6, at[2]],
            core: None,
            shards: Vec::new(),
            sound: None,
        }
    }

    fn center(&self) -> P {
        shape::up(self.at, 1.6)
    }
}

impl RiteShow for TideWard {
    fn length(&self) -> i32 {
        RITE_TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, level: mod_api::LevelRef, dimension: &str, t: i32, rng: &mut Rng) {
        let at = self.at;
        let center = self.center();
        if t == 0 {
            self.sound = Some(Playing::new(RITE_OPEN));
            self.core = Prop::spawn(
                host,
                dimension,
                Body::Item("minecraft:heart_of_the_sea"),
                shape::up(at, 0.4),
                [0.0, 0.0],
                Pose::sized(0.3),
                Style::glowing(TIDE as i32).glide(3),
            );
            for i in 0..4 {
                let a = i as f64 / 4.0 * std::f64::consts::TAU;
                let spot = [at[0] + 3.0 * a.cos(), at[1] + 0.3, at[2] + 3.0 * a.sin()];
                if let Some(prop) = Prop::spawn(
                    host,
                    dimension,
                    Body::Item("minecraft:prismarine_crystals"),
                    spot,
                    [0.0, 0.0],
                    Pose::sized(0.5),
                    Style::glowing(GLINT as i32).glide(2),
                ) {
                    self.shards.push(prop);
                }
            }
            stage::play(
                host,
                dimension,
                Column::new(at, 4.4, 0.6, 20, 36, Look::of(Pt::Bubble).spread(0.2, 0.35, 0.2)),
            );
        }
        if t == 2
            && let Some(prop) = &mut self.core
        {
            prop.pose(
                host,
                Pose::sized(1.4).turned(shape::quat([0.0, 1.0, 0.0], 0.8)),
                40,
                Tier::Show,
            );
        }
        if t == 46 {
            self.sound = Some(Playing::new(RITE_GATHER));
            stage::play(
                host,
                dimension,
                Vortex {
                    center: at,
                    radius: 6.4,
                    height: 4.5,
                    ticks: 54,
                    arms: 6,
                    inward: true,
                    look: Look::of(Pt::Bubble),
                    t: 0,
                },
            );
        }
        let p = (t as f64 / (RITE_TICKS - 18) as f64).min(1.0);
        let eased = shape::ease(p);
        if let Some(prop) = &self.core {
            prop.glide(host, shape::up(at, 0.4 + 2.2 * eased), None);
        }
        let n = self.shards.len().max(1);
        for (i, prop) in self.shards.iter().enumerate() {
            let a = i as f64 / n as f64 * std::f64::consts::TAU + t as f64 * 0.06;
            let r = 3.0 - 1.4 * eased;
            prop.glide(
                host,
                [at[0] + r * a.cos(), at[1] + 0.3 + 1.6 * eased, at[2] + r * a.sin()],
                Some([(t as f32 * 30.0) + i as f32 * 90.0, 0.0]),
            );
        }
        if t % 3 == 0 && t < RITE_TICKS - 10 {
            let ring = shape::ring(shape::up(at, 0.12), 4.0 * (1.0 - 0.72 * eased) + 0.5, 18, t as f64 * 0.15);
            look::draw(host, level, &Look::dust(TIDE, 1.5), &ring, Tier::Show);
            let inner = shape::ring(shape::up(center, 0.0), 1.9 * (1.0 - 0.5 * eased), 12, -t as f64 * 0.2);
            look::draw(host, level, &Look::dust(GLINT, 1.3), &inner, Tier::Show);
        }
        if t > RITE_TICKS - 24 && t % 4 == 0 {
            look::puff(
                host,
                level,
                &Look::dust(GLINT, 1.9).spread(0.6, 0.6, 0.6).count(5),
                center,
                Tier::Show,
            );
            if rng.unit() < 0.5 {
                sound::play(host, level, "entity.guardian.ambient", center, 2.0, 0.8, Tier::Show);
            }
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, center)
        {
            self.sound = None;
        }
    }

    fn finale(&mut self, host: &mut dyn ServerHost, level: mod_api::LevelRef, dimension: &str, _boss: Option<u32>, _rng: &mut Rng) {
        let at = self.at;
        let center = self.center();
        if let Some(prop) = self.core.take() {
            prop.remove(host);
        }
        for prop in self.shards.drain(..) {
            stage::play(host, dimension, stage::Keyframed::new(prop, vec![(9, Pose::sized(0.01))], 0));
        }
        impact::flash(host, level, center, GLINT, Tier::Show);
        impact::blast(
            host,
            level,
            None,
            shape::up(at, 0.6),
            &Blast {
                radius: 5.5,
                centre: "minecraft:explosion_emitter",
                ..TIDE_BLAST
            },
            Tier::Show,
        );
        stage::play(host, dimension, stage::Sound::new(center, RITE_FINALE));
        stage::play(
            host,
            dimension,
            Column::new(at, 11.0, 0.8, 6, 16, Look::of(Pt::Bubble).spread(0.3, 0.45, 0.3)),
        );
        stage::play(
            host,
            dimension,
            Shockwave::new(at, 9.0, 16, Look::dust(TIDE, 1.8)).trail(Look::of(Pt::Splash)),
        );
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(prop) = self.core.take() {
            prop.remove(host);
        }
        for prop in self.shards.drain(..) {
            prop.remove(host);
        }
    }
}
