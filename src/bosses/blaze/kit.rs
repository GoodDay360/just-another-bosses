//! The Cinder Blaze's own kit: its crown of cinders, its moves, its turn, its death, and the
//! Well of Cinders its rite opens.
//!
//! Its language is heat: every danger is drawn in ember orange while it's still choosing, and
//! turns white-hot the moment it can no longer move (`LOCK` ticks before the hit).
use mod_api::{LevelRef, ServerHost};

use crate::common::boss::{Attack, Ctx};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Debris, Keyframed, Rain, Shockwave, Vortex};
use crate::common::kit::{Kit, Mood, Presence, RiteShow};
use crate::common::rng::Rng;

use super::{lattice, rods, step, sunfall};

// The palette.
/// A danger still being aimed.
pub const EMBER: u32 = 0xFF6A1A;
/// A danger locked in: it lands where it is drawn.
pub const WHITE_HOT: u32 = 0xFFF2B0;

pub const AIM: Look = Look::dust(EMBER, 1.4);
pub const LOCKED: Look = Look::dust(WHITE_HOT, 1.7);
pub const FLAME: Look = Look::of(Pt::Flame);

/// Ticks a danger stays white-hot before it lands.
pub const LOCK: i32 = 8;

/// The heat of a blow that lands: a short burst of flame and lava.
pub const FIRE_BLAST: Blast = Blast {
    radius: 2.5,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:flame", 3), ("minecraft:lava", 1), ("minecraft:large_smoke", 1)],
    sound: "minecraft:entity.generic.explode",
};

pub struct BlazeKit;

pub static KIT: BlazeKit = BlazeKit;

impl Kit for BlazeKit {
    fn prelude(&self) -> Option<Box<dyn crate::common::phases::Prelude>> {
        Some(Box::new(super::rise::Unquenched::new()))
    }

    fn count(&self) -> usize {
        4
    }

    fn config(&self) -> String {
        [rods::CONFIG, lattice::CONFIG, step::CONFIG, sunfall::CONFIG].join("\n")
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
            0 => Some(Box::new(rods::CinderRods::start(cx, rng, focus, enraged)?)),
            1 => Some(Box::new(lattice::EmberLattice::start(cx, rng, focus, enraged)?)),
            2 => Some(Box::new(step::FlareStep::start(cx, rng, focus, enraged)?)),
            3 => Some(Box::new(sunfall::Sunfall::start(cx, rng)?)),
            _ => None,
        }
    }

    fn presence(&self) -> Box<dyn Presence> {
        Box::new(Crown::default())
    }

    fn rite(&self, at: P) -> Option<Box<dyn RiteShow>> {
        Some(Box::new(WellOfCinders::new(at)))
    }
}

// --- Presence: the crown of cinders ---------------------------------------------------------

/// Pieces in its crown.
const CROWN: usize = 5;
/// The crown's block, then the white-hot one of its second wind.
const CROWN_BLOCK: &str = "minecraft:magma_block";
const CROWN_HOT: &str = "minecraft:shroomlight";

const ARRIVE: Score = &[
    hit(0, "entity.blaze.ambient", 0.5, 4.0),
    hit(0, "item.firecharge.use", 0.5, 3.0),
    roll(2, "block.fire.ambient", 0.5, 2.0, 4, 3, 0.1),
    hit(6, "item.goat_horn.sound.1", 0.55, 3.0),
];

const TURN: Score = &[
    hit(0, "entity.blaze.hurt", 0.5, 4.0),
    roll(0, "block.respawn_anchor.charge", 0.5, 3.0, 5, 8, 0.12),
    roll(4, "block.fire.ambient", 0.5, 3.0, 10, 4, 0.05),
    hit(44, "item.goat_horn.sound.7", 0.5, 4.0),
    hit(46, "entity.blaze.shoot", 0.5, 4.0),
];

const DEATH: Score = &[
    hit(0, "entity.blaze.death", 0.5, 4.0),
    hit(0, "block.fire.extinguish", 0.5, 4.0),
    roll(4, "block.lava.extinguish", 0.6, 2.0, 5, 6, -0.02),
    hit(18, "block.respawn_anchor.deplete", 0.5, 3.0),
];

#[derive(Default)]
struct Crown {
    pieces: Vec<Prop>,
    spin: f64,
    hot: bool,
    tick: i32,
    /// How far the crown has flown out during the turn (1.0 at rest).
    spread: f64,
    turn_sound: Option<Playing>,
    started: bool,
}

impl Crown {
    fn ensure(&mut self, cx: &mut Ctx<'_>) {
        if !self.started {
            self.started = true;
            // A crash mid-Flare Step may have saved it hidden.
            cx.entity.set_invisible(cx.host, false);
        }
        if !self.pieces.is_empty() || self.tick % 20 != 0 {
            return;
        }
        let Some(eyes) = cx.eyes() else { return };
        for i in 0..CROWN {
            let pose = Pose::block_centred([0.32; 3]).turned(shape::quat([0.0, 1.0, 0.0], i as f32));
            let block = if self.hot { CROWN_HOT } else { CROWN_BLOCK };
            if let Some(prop) = Prop::spawn(cx.host, cx.dimension, Body::Block(block), shape::up(eyes, 0.7), [0.0, 0.0], pose, Style::glowing(EMBER as i32).glide(2)) {
                self.pieces.push(prop);
            }
        }
        self.spread = 1.0;
    }

    fn place(&mut self, cx: &mut Ctx<'_>, radius: f64, lift: f64) {
        let Some(eyes) = cx.eyes() else { return };
        let n = self.pieces.len().max(1);
        for (i, prop) in self.pieces.iter().enumerate() {
            let a = self.spin + i as f64 / n as f64 * std::f64::consts::TAU;
            let bob = ((self.tick as f64 * 0.15) + i as f64).sin() * 0.08;
            let at = [eyes[0] + radius * a.cos(), eyes[1] + lift + bob, eyes[2] + radius * a.sin()];
            prop.glide(cx.host, at, None);
        }
    }
}

impl Presence for Crown {
    fn arrive(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        self.ensure(cx);
        let Some(at) = cx.position() else { return };
        stage::play(cx.host, cx.dimension, stage::Sound::new(at, ARRIVE));
        stage::play(cx.host, cx.dimension, Shockwave::new(at, 7.0, 14, FLAME).trail(Look::of(Pt::LargeSmoke)));
        stage::play(cx.host, cx.dimension, Column::new(at, 7.0, 0.6, 8, 10, Look::of(Pt::Flame).spread(0.15, 0.3, 0.15)));
        impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 1.0), &FIRE_BLAST, Tier::Show);
        Debris::burst(cx.host, cx.dimension, "minecraft:netherrack", at, 5, 0.5, 0.4, rng);
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, mood: Mood, rng: &mut Rng) {
        self.ensure(cx);
        self.tick += 1;
        let speed = if mood.enraged { 0.22 } else { 0.12 };
        self.spin += speed;
        if self.tick % 2 == 0 && self.turn_sound.is_none() {
            let radius = if mood.enraged { 0.8 } else { 0.6 } * mood.size;
            self.place(cx, radius, 0.75 * mood.size);
        }
        // Its heat: embers dripping from the body, ash drifting up; thicker in its second wind.
        if self.tick % 3 == 0
            && let Some(at) = cx.position()
        {
            let body = shape::up(at, 1.0 * mood.size);
            look::puff(cx.host, cx.level, &Look::of(Pt::Lava).spread(0.4, 0.5, 0.4).count(1), body, Tier::Ambient);
            look::puff(cx.host, cx.level, &Look::of(Pt::WhiteAsh).spread(1.2, 1.0, 1.2).count(4), body, Tier::Ambient);
            if mood.enraged {
                look::puff(cx.host, cx.level, &Look::of(Pt::Flame).spread(0.5, 0.8, 0.5).speed(0.02).count(3), body, Tier::Ambient);
                if rng.unit() < 0.25 {
                    look::puff(cx.host, cx.level, &Look::of(Pt::LargeSmoke).spread(0.3, 0.2, 0.3).speed(0.03).count(1), shape::up(body, 1.2), Tier::Ambient);
                }
            }
        }
    }

    fn enrage_ticks(&self) -> i32 {
        60
    }

    fn enrage(&mut self, cx: &mut Ctx<'_>, t: i32, rng: &mut Rng) {
        self.ensure(cx);
        let Some(at) = cx.position() else { return };
        if t == 0 {
            self.turn_sound = Some(Playing::new(TURN));
            stage::play(cx.host, cx.dimension, Vortex { center: at, radius: 8.0, height: 5.0, ticks: 40, arms: 6, inward: true, look: FLAME, t: 0 });
        }
        if let Some(playing) = &mut self.turn_sound
            && !playing.tick(cx.host, cx.level, shape::up(at, 1.0))
        {
            self.turn_sound = None;
        }
        // The crown flies apart and burns, then snaps back white-hot.
        self.spin += 0.3;
        self.tick += 1;
        if t < 44 {
            self.spread = 1.0 + 3.0 * shape::ease_out(t as f64 / 30.0);
        } else {
            self.spread = 1.0 + 3.0 * (1.0 - shape::ease_in((t - 44) as f64 / 6.0));
        }
        if t % 2 == 0 {
            self.place(cx, 0.6 * self.spread, 0.75 + 0.4 * (self.spread - 1.0));
        }
        if t % 3 == 0 {
            look::puff(cx.host, cx.level, &Look::of(Pt::Flame).spread(0.8 * self.spread, 0.8, 0.8 * self.spread).speed(0.04).count(10), shape::up(at, 1.4), Tier::Show);
        }
        if t == 44 && !self.hot {
            self.hot = true;
            for prop in &self.pieces {
                prop.set_block(cx.host, CROWN_HOT, Tier::Show);
            }
        }
        if t == 46 {
            impact::flash(cx.host, cx.level, shape::up(at, 1.5), WHITE_HOT, Tier::Show);
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 1.0), &Blast { radius: 5.0, centre: "minecraft:explosion_emitter", ..FIRE_BLAST }, Tier::Show);
            stage::play(cx.host, cx.dimension, Shockwave::new(at, 12.0, 16, FLAME).trail(Look::of(Pt::Lava)));
            stage::play(cx.host, cx.dimension, Column::new(at, 12.0, 0.8, 6, 14, Look::of(Pt::Flame).spread(0.2, 0.4, 0.2)));
            Debris::burst(cx.host, cx.dimension, "minecraft:magma_block", at, 6, 0.6, 0.45, rng);
        }
    }

    fn death(&mut self, cx: &mut Ctx<'_>, _last: bool, rng: &mut Rng) {
        let Some(at) = cx.position() else { return };
        // The crown falls as cooling rubble; its fire goes up as smoke.
        for prop in self.pieces.drain(..) {
            if let Some(from) = prop.position(&*cx.host) {
                let v = [rng.range(-0.15, 0.15), 0.25, rng.range(-0.15, 0.15)];
                Debris::fling(cx.host, cx.dimension, "minecraft:magma_block", from, v, at[1], 0.32, rng);
            }
            prop.remove(cx.host);
        }
        stage::play(cx.host, cx.dimension, stage::Sound::new(at, DEATH));
        stage::play(cx.host, cx.dimension, Column::new(at, 16.0, 0.5, 30, 40, Look::of(Pt::SignalSmoke).spread(0.2, 0.4, 0.2).speed(0.02)));
        stage::play(cx.host, cx.dimension, Rain { center: shape::up(at, 1.0), radius: 5.0, height: 6.0, rate: 6, ticks: 90, look: Look::of(Pt::Ash).count(3), t: 0 });
        impact::blast(cx.host, cx.level, None, shape::up(at, 1.0), &Blast { radius: 3.0, centre: "minecraft:explosion", scatter: &[("minecraft:large_smoke", 3), ("minecraft:flame", 1)], sound: "minecraft:block.fire.extinguish" }, Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for prop in self.pieces.drain(..) {
            prop.remove(host);
        }
    }
}

// --- The rite: the Well of Cinders ----------------------------------------------------------

/// How long the well burns before the Blaze climbs out of it.
const RITE_TICKS: i32 = 130;

const RITE_OPEN: Score = &[
    hit(0, "block.respawn_anchor.charge", 0.5, 3.0),
    roll(0, "block.lava.pop", 0.5, 2.0, 12, 5, 0.04),
    hit(8, "item.goat_horn.sound.5", 0.5, 3.0),
];
const RITE_DRUMS: Score = &[
    roll(0, "item.mace.smash_ground", 0.5, 2.5, 6, 8, 0.02),
    roll(16, "entity.blaze.ambient", 0.5, 2.0, 3, 12, 0.1),
    roll(28, "block.fire.ambient", 0.6, 3.0, 8, 2, 0.1),
];
const RITE_FINALE: Score = &[
    hit(0, "item.goat_horn.sound.7", 0.5, 5.0),
    hit(0, "entity.generic.explode", 0.5, 4.0),
    hit(2, "entity.blaze.shoot", 0.5, 4.0),
    roll(4, "block.fire.ambient", 0.5, 3.0, 6, 4, -0.03),
];

struct WellOfCinders {
    at: P,
    core: Option<Prop>,
    rods: Vec<Prop>,
    sound: Option<Playing>,
}

impl WellOfCinders {
    fn new(at: P) -> Self {
        Self {
            at: [at[0], at[1] - 0.6, at[2]],
            core: None,
            rods: Vec::new(),
            sound: None,
        }
    }

    fn core_at(&self, t: i32) -> P {
        let k = shape::ease((t as f64 / 70.0).min(1.0));
        shape::up(self.at, 0.2 + 2.6 * k)
    }
}

impl RiteShow for WellOfCinders {
    fn length(&self) -> i32 {
        RITE_TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, dimension: &str, t: i32, rng: &mut Rng) {
        let at = self.at;
        if t == 0 {
            self.sound = Some(Playing::new(RITE_OPEN));
            // The eight altar cells boil over.
            for (dx, dz) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                let cell = [at[0] + dx as f64, at[1] + 0.1, at[2] + dz as f64];
                stage::play(host, dimension, Column::new(cell, 2.5, 0.2, 20, 90, Look::of(Pt::Flame).spread(0.1, 0.2, 0.1)));
            }
            let pose = Pose::block_centred([0.2; 3]);
            self.core = Prop::spawn(host, dimension, Body::Block("minecraft:magma_block"), self.core_at(0), [0.0, 0.0], pose, Style::glowing(EMBER as i32).glide(3));
        }
        // The core grows and tumbles as it rises, over the whole rite.
        if t == 3
            && let Some(core) = &mut self.core
        {
            core.pose(host, Pose::block_centred([0.9; 3]).turned(shape::quat(shape_axis(), 1.6)), 40, Tier::Show);
        }
        if t == 43
            && let Some(core) = &mut self.core
        {
            core.pose(host, Pose::block_centred([1.4; 3]).turned(shape::quat(shape_axis(), 3.4)), 40, Tier::Show);
        }
        if t == 83
            && let Some(core) = &mut self.core
        {
            core.pose(host, Pose::block_centred([1.8; 3]).turned(shape::quat(shape_axis(), 5.6)), 40, Tier::Show);
        }
        if t % 3 == 0
            && let Some(core) = &self.core
        {
            core.glide(host, self.core_at(t), None);
        }
        if t == 20 {
            stage::play(host, dimension, Vortex { center: at, radius: 6.0, height: 5.0, ticks: 90, arms: 5, inward: true, look: FLAME, t: 0 });
            stage::play(host, dimension, Rain { center: at, radius: 7.0, height: 7.0, rate: 5, ticks: 100, look: Look::of(Pt::Ash).count(2), t: 0 });
        }
        // Three rods come down from the dark and circle the core, closing in.
        if t == 60 {
            self.sound = Some(Playing::new(RITE_DRUMS));
            for i in 0..3 {
                let pose = Pose::sized(1.6).turned(shape::quat([0.0, 0.0, 1.0], -std::f32::consts::FRAC_PI_4));
                let a = i as f64 * std::f64::consts::TAU / 3.0;
                let from = [at[0] + 4.0 * a.cos(), at[1] + 10.0, at[2] + 4.0 * a.sin()];
                if let Some(rod) = Prop::spawn(host, dimension, Body::Item("minecraft:blaze_rod"), from, [0.0, 0.0], pose, Style::glowing(EMBER as i32).glide(3)) {
                    self.rods.push(rod);
                }
            }
        }
        if t > 60 && t % 2 == 0 {
            let k = shape::ease(((t - 60) as f64 / 60.0).min(1.0));
            let core = self.core_at(t);
            let n = self.rods.len().max(1);
            for (i, rod) in self.rods.iter().enumerate() {
                let a = t as f64 * 0.18 + i as f64 * std::f64::consts::TAU / n as f64;
                let r = 4.0 - 2.6 * k;
                let y = core[1] + 7.0 * (1.0 - k);
                rod.glide(host, [at[0] + r * a.cos(), y, at[2] + r * a.sin()], Some([(a.to_degrees() as f32) + 90.0, 0.0]));
            }
        }
        if t > 100 && t % 4 == 0 {
            // The core cracks: white-hot flashes through it.
            let core = self.core_at(t);
            look::puff(host, level, &Look::of(Pt::Lava).spread(0.6, 0.6, 0.6).count(4), core, Tier::Show);
            look::puff(host, level, &Look::dust(WHITE_HOT, 2.0).spread(0.7, 0.7, 0.7).count(6), core, Tier::Show);
            if rng.unit() < 0.5 {
                sound::play(host, level, "block.pointed_dripstone.drip_lava_into_cauldron", core, 2.0, 0.5, Tier::Show);
            }
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, at)
        {
            self.sound = None;
        }
    }

    fn finale(&mut self, host: &mut dyn ServerHost, level: LevelRef, dimension: &str, _boss: Option<u32>, rng: &mut Rng) {
        let at = self.at;
        let core = self.core_at(RITE_TICKS);
        // The core bursts: the Blaze steps out of the fire.
        if let Some(prop) = self.core.take() {
            prop.remove(host);
        }
        // The rods burn away to nothing where they hang.
        for rod in self.rods.drain(..) {
            stage::play(host, dimension, Keyframed::new(rod, vec![(10, Pose::sized(0.01))], 0));
        }
        impact::flash(host, level, core, WHITE_HOT, Tier::Show);
        impact::blast(host, level, None, core, &Blast { radius: 6.0, centre: "minecraft:explosion_emitter", ..FIRE_BLAST }, Tier::Show);
        stage::play(host, dimension, stage::Sound::new(at, RITE_FINALE));
        stage::play(host, dimension, Column::new(at, 14.0, 0.9, 6, 16, Look::of(Pt::Flame).spread(0.3, 0.5, 0.3)));
        stage::play(host, dimension, Shockwave::new(at, 10.0, 18, FLAME).trail(Look::of(Pt::Lava)));
        Debris::burst(host, dimension, "minecraft:magma_block", at, 8, 0.65, 0.5, rng);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(prop) = self.core.take() {
            prop.remove(host);
        }
        for rod in self.rods.drain(..) {
            rod.remove(host);
        }
    }
}

/// A tilted axis, so the core tumbles rather than spins flat.
fn shape_axis() -> [f32; 3] {
    let v = shape::norm([0.3, 1.0, 0.2]);
    [v[0] as f32, v[1] as f32, v[2] as f32]
}

/// Draws a danger: aimed (ember) or locked (white-hot).
pub fn danger(cx: &mut Ctx<'_>, points: &[P], locked: bool) {
    let look = if locked { LOCKED } else { AIM };
    look::draw(cx.host, cx.level, &look, points, Tier::Danger);
}

/// Wind-up length for a move: `least` plus up to `jitter`, sometimes (`hold`) held longer to
/// catch an early dodge.
pub fn windup(rng: &mut Rng, least: i32, jitter: i32, hold_chance: f64) -> i32 {
    let base = least + (rng.unit() * jitter as f64) as i32;
    if rng.unit() < hold_chance {
        base + 10 + (rng.unit() * 10.0) as i32
    } else {
        base
    }
}
