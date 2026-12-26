//! The Pearl Endermite's own kit: its pearl-teal palette, its helpers, the two pearls that wheel
//! around it, and the Pearl Door its rite opens.
//!
//! Its language is pearl teal while a danger is still choosing and pale mint once it is locked.
use mod_api::{EntityRef, ServerHost};

use crate::common::boss::{Attack, Ctx};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Debris, Rain, Shockwave, Vortex};
use crate::common::cine::tell::Palette;
use crate::common::kit::{Kit, Mood, Presence, RiteShow};
use crate::common::rng::Rng;
use crate::common::sizes;

use super::{bite, burrow, debt, pearls, rush, spin, NAME, PHASES};

// The palette.
/// A danger still being aimed: pearl teal.
pub const PEARL: u32 = 0x2FE0B8;
/// A danger locked in: pale mint.
pub const MINT: u32 = 0xEAFFF8;
/// Quiet teal for tracks and afterimages.
pub const DEEP: u32 = 0x1E6F60;

pub const AIM: Look = Look::dust(PEARL, 1.4);
pub const LOCKED: Look = Look::dust(MINT, 1.8);
pub const PALETTE: Palette = Palette::new(AIM, LOCKED, LOCK);

/// Ticks a danger stays mint-white before it lands.
pub const LOCK: i32 = 8;

/// A pearl-light burst.
pub const PEARL_BLAST: Blast = Blast {
    radius: 2.2,
    centre: "minecraft:explosion",
    scatter: &[
        ("minecraft:reverse_portal", 3),
        ("minecraft:portal", 2),
        ("minecraft:crit", 1),
    ],
    sound: "minecraft:entity.endermite.hurt",
};

pub struct PearlKit;

pub static KIT: PearlKit = PearlKit;

impl Kit for PearlKit {
    fn prelude(&self) -> Option<Box<dyn crate::common::phases::Prelude>> {
        Some(Box::new(super::rise::OpenedDoor::new()))
    }

    fn count(&self) -> usize {
        5
    }

    fn config(&self) -> String {
        [rush::CONFIG, bite::CONFIG, debt::CONFIG, spin::CONFIG, burrow::CONFIG].join("\n")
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
            0 => Some(Box::new(rush::GateRush::start(cx, rng, focus, enraged, k)?)),
            1 => Some(Box::new(bite::BlinkBite::start(cx, rng, focus, enraged, k)?)),
            2 => Some(Box::new(debt::DebtMark::start(cx, rng, focus, enraged, k)?)),
            3 => Some(Box::new(spin::OrbitSpin::start(cx, rng, focus, enraged, k)?)),
            4 => Some(Box::new(burrow::BurrowBite::start(cx, rng, focus, enraged, k)?)),
            _ => None,
        }
    }

    fn presence(&self) -> Box<dyn Presence> {
        Box::new(Loom::default())
    }

    fn rite(&self, at: P) -> Option<Box<dyn RiteShow>> {
        Some(Box::new(PearlDoor::new(at)))
    }
}

// --- Shared helpers -------------------------------------------------------------------------

/// The boss's scale relative to this folder's tuned constants (1.0 at the shared table's scale).
pub fn scaled(base: f64) -> f64 {
    base * sizes::scale_for(NAME, PHASES[0].key, PHASES[0].size) / PHASES[0].size
}

/// Draws a danger: teal while it can still move, mint-white once locked.
pub fn danger(cx: &mut Ctx<'_>, points: &[P], left: i32) {
    PALETTE.draw(cx, points, left);
}

/// A marked circle: the outer ring is the true hitbox and the inner ring grows to meet it as
/// `left` runs out (the last `LOCK` ticks in the locked look).
pub fn mark_points(at: P, radius: f64, left: i32, total: i32) -> Vec<P> {
    let ground = shape::up(at, 0.12);
    let n = ((radius * 8.0) as usize).clamp(12, 52);
    let mut points = shape::ring(ground, radius, n, 0.0);
    let grow = 1.0 - (left - 1).max(0) as f64 / total.max(1) as f64;
    let inner = (radius * grow).max(0.22);
    points.extend(shape::ring(
        ground,
        inner,
        ((n as f64) * grow) as usize + 4,
        left as f64 * 0.15,
    ));
    points
}

/// The ground under a spot.
pub fn ground_at(cx: &Ctx<'_>, spot: P) -> P {
    cx.ground_below(shape::up(spot, 0.5), 2.0, 8.0)
        .unwrap_or([spot[0], spot[1], spot[2]])
}

/// The ground under a spot where a strike will land.
pub fn landing(cx: &Ctx<'_>, target: P) -> P {
    cx.ground_below(shape::up(target, 0.5), 2.0, 6.0).unwrap_or(target)
}

/// Hits everyone inside `radius` of `center` (flat, within `height`), falloff from full at the
/// centre to `edge` at the rim. The blow arrives from `from`.
pub fn hit_disc(
    cx: &mut Ctx<'_>,
    center: P,
    radius: f64,
    height: f64,
    from: P,
    blow: crate::common::strike::Blow,
    edge: f32,
) -> Vec<EntityRef> {
    use crate::common::strike;
    let mut struck = Vec::new();
    for (entity, at) in strike::within(cx, center, radius, height) {
        let d = shape::flat_distance(at, center);
        let k = 1.0 - (1.0 - edge) * (d / radius.max(0.01)) as f32;
        let b = crate::common::strike::Blow {
            damage: blow.damage * k,
            ..blow
        };
        if strike::land(cx, entity, from, b, None) {
            struck.push(entity);
        }
    }
    struck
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

/// Draws one `Look` once at `at` in `tier`.
pub fn look_puff(cx: &mut Ctx<'_>, look: &Look, at: P, tier: Tier) {
    look::puff(cx.host, cx.level, look, at, tier);
}

/// A pearl orb prop (one of the two that wheel around the Endermite).
pub fn orb(cx: &mut Ctx<'_>, at: P, scale: f32, glow: i32) -> Option<Prop> {
    Prop::spawn(
        cx.host,
        cx.dimension,
        Body::Item("minecraft:ender_pearl"),
        at,
        [0.0, 0.0],
        Pose::sized(scale),
        Style::glowing(glow).glide(2),
    )
}

/// Hides / shows the Endermite itself.
pub fn hide(cx: &mut Ctx<'_>) {
    cx.entity.set_invisible(cx.host, true);
}

pub fn show(cx: &mut Ctx<'_>) {
    cx.entity.set_invisible(cx.host, false);
}

// --- Presence: the pearls that wheel around it -------------------------------------------------

const ARRIVE: Score = &[
    hit(0, "entity.endermite.ambient", 0.55, 4.0),
    hit(0, "entity.enderman.teleport", 0.7, 3.5),
    roll(4, "block.portal.ambient", 0.6, 2.5, 3, 6, 0.06),
    hit(26, "entity.endermite.hurt", 0.6, 3.5),
];
const TURN: Score = &[
    hit(0, "entity.endermite.hurt", 0.45, 5.0),
    roll(0, "block.respawn_anchor.charge", 0.55, 3.0, 5, 7, 0.1),
    roll(4, "block.portal.ambient", 0.5, 3.0, 4, 7, 0.07),
    hit(38, "entity.endermite.death", 0.55, 4.0),
];
const DEATH: Score = &[
    hit(0, "entity.endermite.death", 0.5, 5.0),
    hit(0, "entity.enderman.teleport", 0.65, 4.0),
    roll(4, "block.portal.ambient", 0.6, 3.0, 3, 5, -0.07),
    hit(22, "block.glass.break", 0.7, 3.5),
];

#[derive(Default)]
struct Loom {
    orbs: Vec<Prop>,
    extra: Vec<Prop>,
    owner: u32,
    owner_set: bool,
    hot: bool,
    spin: f64,
    tick: i32,
    turn_sound: Option<Playing>,
    spread: f64,
}

impl Loom {
    fn ensure(&mut self, cx: &mut Ctx<'_>) {
        if !self.orbs.is_empty() || self.tick % 10 != 0 {
            return;
        }
        let Some(feet) = cx.position() else { return };
        let glow = if self.hot { 0xFF5C8A } else { PEARL as i32 };
        for i in 0..2 {
            let a = i as f64 * std::f64::consts::PI + self.spin;
            let at = [
                feet[0] + 0.55 * a.cos(),
                feet[1] + 0.85,
                feet[2] + 0.55 * a.sin(),
            ];
            if let Some(prop) = orb(cx, at, 0.45, glow) {
                self.orbs.push(prop);
            }
        }
        self.spread = 1.0;
    }

    fn place(&mut self, cx: &mut Ctx<'_>, radius: f64, lift: f64) {
        let Some(feet) = cx.position() else { return };
        let n = self.orbs.len().max(1);
        for (i, prop) in self.orbs.iter().enumerate() {
            let a = self.spin + i as f64 / n as f64 * std::f64::consts::TAU;
            let bob = ((self.tick as f64 * 0.2) + i as f64).sin() * 0.05;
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
            let a = -self.spin * 1.4 + i as f64 / m as f64 * std::f64::consts::TAU;
            prop.glide(
                cx.host,
                [
                    feet[0] + radius * 1.7 * a.cos(),
                    feet[1] + lift * 0.8,
                    feet[2] + radius * 1.7 * a.sin(),
                ],
                None,
            );
        }
    }

    /// The three anchors it leaves around itself when it arrives.
    fn seed(cx: &mut Ctx<'_>, rng: &mut Rng) {
        let Some(feet) = cx.position() else { return };
        let base = rng.range(0.0, std::f64::consts::TAU);
        for i in 0..3 {
            let a = base + i as f64 / 3.0 * std::f64::consts::TAU;
            let raw = [feet[0] + 3.4 * a.cos(), feet[1], feet[2] + 3.4 * a.sin()];
            let spot = ground_at(cx, raw);
            pearls::plant(cx, spot);
        }
    }
}

impl Presence for Loom {
    fn arrive(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        self.owner = cx.entity.id();
        self.owner_set = true;
        self.ensure(cx);
        self.tick = 1;
        let Some(feet) = cx.position() else { return };
        let at = shape::up(feet, 0.1);
        stage::play(
            cx.host,
            cx.dimension,
            stage::Sound::new(shape::up(feet, 0.6), ARRIVE),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(at, 4.5, 14, Look::dust(PEARL, 1.6)).trail(Look::of(Pt::ReversePortal)),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(
                at,
                3.0,
                0.45,
                10,
                16,
                Look::of(Pt::ReversePortal).spread(0.12, 0.3, 0.12),
            ),
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::LargeSmoke).spread(0.5, 0.35, 0.5).count(18),
            shape::up(feet, 0.4),
            Tier::Show,
        );
        Loom::seed(cx, rng);
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, mood: Mood, rng: &mut Rng) {
        if !self.owner_set {
            self.owner = cx.entity.id();
            self.owner_set = true;
        }
        // The pearls: a strike breaks one, otherwise it bobs.
        pearls::tick(cx);
        if mood.enraged && !self.hot {
            self.hot = true;
            for prop in self.orbs.drain(..) {
                prop.remove(cx.host);
            }
            self.tick = 0;
        }
        self.ensure(cx);
        self.tick += 1;
        self.spin += if self.hot { 0.26 } else { 0.14 };
        if self.tick % 2 == 0 {
            self.place(cx, 0.55 * self.spread, 0.85);
        }
        if self.tick % 5 == 0
            && let Some(feet) = cx.position()
        {
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::Portal).spread(0.35, 0.2, 0.35).count(1),
                shape::up(feet, 0.3),
                Tier::Ambient,
            );
            if rng.unit() < 0.3 {
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::dust(if self.hot { 0xFF5C8A } else { PEARL }, 1.1)
                        .spread(0.3, 0.2, 0.3)
                        .count(1),
                    shape::up(feet, 0.6),
                    Tier::Ambient,
                );
            }
        }
    }

    fn enrage_ticks(&self) -> i32 {
        44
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
                    radius: 6.0,
                    height: 3.0,
                    ticks: 38,
                    arms: 6,
                    inward: true,
                    look: Look::of(Pt::ReversePortal),
                    t: 0,
                },
            );
        }
        if let Some(playing) = &mut self.turn_sound
            && !playing.tick(cx.host, cx.level, shape::up(feet, 0.7))
        {
            self.turn_sound = None;
        }
        self.tick += 1;
        if t < 36 {
            self.spread = 1.0 + 2.2 * shape::ease_out(t as f64 / 26.0);
        } else {
            self.spread = 1.0 + 2.2 * (1.0 - shape::ease_in((t - 36) as f64 / 6.0));
        }
        if t % 2 == 0 {
            self.place(cx, 0.55 * self.spread, 0.85 + 0.2 * (self.spread - 1.0));
        }
        if t == 36 && self.extra.is_empty() {
            // Its second wind: two hot echoes join the wheel.
            self.hot = true;
            for i in 0..2 {
                let a = i as f64 * std::f64::consts::PI;
                let spot = [feet[0] + 1.3 * a.cos(), feet[1] + 0.7, feet[2] + 1.3 * a.sin()];
                if let Some(prop) = orb(cx, spot, 0.36, 0xFF5C8A) {
                    self.extra.push(prop);
                }
            }
        }
        if t == 38 {
            impact::flash(cx.host, cx.level, shape::up(feet, 0.7), MINT, Tier::Show);
            impact::blast(
                cx.host,
                cx.level,
                Some(cx.entity),
                shape::up(feet, 0.5),
                &Blast {
                    radius: 4.0,
                    centre: "minecraft:explosion_emitter",
                    ..PEARL_BLAST
                },
                Tier::Show,
            );
            stage::play(
                cx.host,
                cx.dimension,
                Shockwave::new(at, 8.0, 14, Look::dust(PEARL, 1.7)).trail(Look::of(Pt::Portal)),
            );
            stage::play(
                cx.host,
                cx.dimension,
                Column::new(
                    at,
                    6.0,
                    0.5,
                    5,
                    12,
                    Look::of(Pt::ReversePortal).spread(0.15, 0.35, 0.15),
                ),
            );
        }
    }

    fn death(&mut self, cx: &mut Ctx<'_>, last: bool, rng: &mut Rng) {
        let Some(feet) = cx.position() else { return };
        let at = shape::up(feet, 0.1);
        for prop in self.orbs.drain(..) {
            prop.remove(cx.host);
        }
        for prop in self.extra.drain(..) {
            prop.remove(cx.host);
        }
        // Its pearls shatter with it.
        pearls::clear_boss(cx.host, self.owner);
        stage::play(
            cx.host,
            cx.dimension,
            stage::Sound::new(shape::up(feet, 0.6), DEATH),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(
                at,
                5.0,
                0.5,
                16,
                26,
                Look::of(Pt::ReversePortal).spread(0.15, 0.35, 0.15),
            ),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(at, if last { 7.0 } else { 4.0 }, 16, Look::dust(PEARL, 1.7))
                .trail(Look::of(Pt::Portal)),
        );
        impact::blast(
            cx.host,
            cx.level,
            None,
            shape::up(feet, 0.6),
            &Blast {
                radius: if last { 3.5 } else { 2.0 },
                centre: "minecraft:explosion",
                scatter: &[
                    ("minecraft:reverse_portal", 3),
                    ("minecraft:portal", 2),
                    ("minecraft:large_smoke", 1),
                ],
                sound: "minecraft:entity.endermite.death",
            },
            Tier::Show,
        );
        if last {
            Debris::burst(cx.host, cx.dimension, "minecraft:obsidian", shape::up(feet, 0.4), 5, 0.4, 0.16, rng);
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for prop in self.orbs.drain(..) {
            prop.remove(host);
        }
        for prop in self.extra.drain(..) {
            prop.remove(host);
        }
        if self.owner_set {
            pearls::clear_boss(host, self.owner);
        }
    }
}

// --- The rite: the Pearl Door ------------------------------------------------------------------

const RITE_TICKS: i32 = 100;

const RITE_OPEN: Score = &[
    hit(0, "block.glass.break", 0.8, 3.0),
    hit(0, "entity.enderman.teleport", 0.75, 3.5),
    roll(4, "block.portal.ambient", 0.6, 2.8, 4, 6, 0.06),
    hit(14, "entity.endermite.ambient", 0.55, 3.5),
];
const RITE_GATHER: Score = &[
    roll(0, "block.respawn_anchor.charge", 0.55, 3.0, 5, 7, 0.08),
    roll(10, "entity.enderman.teleport", 0.8, 2.5, 3, 10, 0.08),
];
const RITE_FINALE: Score = &[
    hit(0, "entity.enderman.teleport", 0.5, 5.0),
    hit(0, "item.goat_horn.sound.5", 0.55, 4.0),
    hit(0, "entity.generic.explode", 0.55, 4.0),
    roll(4, "entity.endermite.ambient", 0.6, 3.0, 3, 5, -0.05),
];

struct PearlDoor {
    at: P,
    core: Option<Prop>,
    pearls: Vec<Prop>,
    sound: Option<Playing>,
}

impl PearlDoor {
    fn new(at: P) -> Self {
        Self {
            at: [at[0], at[1] - 0.6, at[2]],
            core: None,
            pearls: Vec::new(),
            sound: None,
        }
    }

    fn center(&self) -> P {
        shape::up(self.at, 1.2)
    }
}

impl RiteShow for PearlDoor {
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
                Body::Item("minecraft:ender_pearl"),
                shape::up(at, 0.5),
                [0.0, 0.0],
                Pose::sized(0.3),
                Style::glowing(PEARL as i32).glide(3),
            );
            for i in 0..4 {
                let a = i as f64 / 4.0 * std::f64::consts::TAU;
                let spot = [at[0] + 2.8 * a.cos(), at[1] + 0.4, at[2] + 2.8 * a.sin()];
                if let Some(prop) = Prop::spawn(
                    host,
                    dimension,
                    Body::Item("minecraft:ender_pearl"),
                    spot,
                    [0.0, 0.0],
                    Pose::sized(0.5),
                    Style::glowing(MINT as i32).glide(2),
                ) {
                    self.pearls.push(prop);
                }
            }
            stage::play(
                host,
                dimension,
                Column::new(at, 4.0, 0.5, 18, 30, Look::of(Pt::ReversePortal).spread(0.15, 0.3, 0.15)),
            );
        }
        if t == 2
            && let Some(prop) = &mut self.core
        {
            prop.pose(
                host,
                Pose::sized(1.3).turned(shape::quat([0.0, 1.0, 0.0], 0.8)),
                36,
                Tier::Show,
            );
        }
        if t == 40 {
            self.sound = Some(Playing::new(RITE_GATHER));
            stage::play(
                host,
                dimension,
                Vortex {
                    center: at,
                    radius: 5.5,
                    height: 3.5,
                    ticks: 46,
                    arms: 6,
                    inward: true,
                    look: Look::dust(PEARL, 1.4),
                    t: 0,
                },
            );
            stage::play(
                host,
                dimension,
                Rain {
                    center: shape::up(at, 0.4),
                    radius: 4.0,
                    height: 6.0,
                    rate: 3,
                    ticks: 70,
                    look: Look::of(Pt::Portal).count(1),
                    t: 0,
                },
            );
        }
        let p = (t as f64 / (RITE_TICKS - 16) as f64).min(1.0);
        let eased = shape::ease(p);
        if let Some(prop) = &self.core {
            prop.glide(host, shape::up(at, 0.5 + 1.6 * eased), None);
        }
        let n = self.pearls.len().max(1);
        for (i, prop) in self.pearls.iter().enumerate() {
            let a = i as f64 / n as f64 * std::f64::consts::TAU + t as f64 * 0.08;
            let r = 2.8 * (1.0 - 0.8 * eased);
            prop.glide(
                host,
                [at[0] + r * a.cos(), at[1] + 0.4 + 1.0 * eased, at[2] + r * a.sin()],
                Some([(t as f32 * 30.0) + i as f32 * 90.0, 0.0]),
            );
        }
        if t % 3 == 0 && t < RITE_TICKS - 10 {
            let ring = shape::ring(shape::up(at, 0.12), 3.6 * (1.0 - 0.72 * eased) + 0.4, 16, t as f64 * 0.18);
            look::draw(host, level, &Look::dust(PEARL, 1.4), &ring, Tier::Show);
            let inner = shape::ring(shape::up(center, 0.0), 1.6 * (1.0 - 0.5 * eased), 10, -t as f64 * 0.22);
            look::draw(host, level, &Look::dust(MINT, 1.2), &inner, Tier::Show);
        }
        if t > RITE_TICKS - 22 && t % 4 == 0 {
            look::puff(
                host,
                level,
                &Look::dust(MINT, 1.8).spread(0.5, 0.5, 0.5).count(4),
                center,
                Tier::Show,
            );
            if rng.unit() < 0.5 {
                sound::play(host, level, "entity.endermite.ambient", center, 2.0, 0.8, Tier::Show);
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
        for prop in self.pearls.drain(..) {
            stage::play(host, dimension, stage::Keyframed::new(prop, vec![(8, Pose::sized(0.01))], 0));
        }
        impact::flash(host, level, center, MINT, Tier::Show);
        impact::blast(
            host,
            level,
            None,
            shape::up(at, 0.5),
            &Blast {
                radius: 4.5,
                centre: "minecraft:explosion_emitter",
                ..PEARL_BLAST
            },
            Tier::Show,
        );
        stage::play(host, dimension, stage::Sound::new(center, RITE_FINALE));
        stage::play(
            host,
            dimension,
            Column::new(at, 9.0, 0.6, 6, 14, Look::of(Pt::ReversePortal).spread(0.2, 0.4, 0.2)),
        );
        stage::play(
            host,
            dimension,
            Shockwave::new(at, 7.5, 16, Look::dust(PEARL, 1.7)).trail(Look::of(Pt::Portal)),
        );
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(prop) = self.core.take() {
            prop.remove(host);
        }
        for prop in self.pearls.drain(..) {
            prop.remove(host);
        }
    }
}
