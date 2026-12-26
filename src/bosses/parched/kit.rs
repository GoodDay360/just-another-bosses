//! The Desert Parched's own kit: its sun-gold palette, its helpers, the three bones that circle
//! it, and the Sun's Due its rite readies.
//!
//! Its language is sun gold while a danger is still choosing and burnt crimson once it is locked.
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

use super::{debt, hail, mirage, shards, sunsweep, volley, NAME, PHASES};

// The palette.
/// A danger still being aimed: sun gold.
pub const GOLD: u32 = 0xFFCC33;
/// A danger locked in: burnt crimson.
pub const CRIMSON: u32 = 0xE0452B;
/// The Debt's own light.
pub const DUE: u32 = 0xFFE27A;

pub const AIM: Look = Look::dust(GOLD, 1.5);
pub const LOCKED: Look = Look::dust(CRIMSON, 1.8);
pub const PALETTE: Palette = Palette::new(AIM, LOCKED, LOCK);

/// Ticks a danger stays crimson before it lands.
pub const LOCK: i32 = 8;

/// A blast of sun-heat (soul).
pub const SUN_BLAST: Blast = Blast {
    radius: 2.6,
    centre: "minecraft:explosion",
    scatter: &[
        ("minecraft:flame", 3),
        ("minecraft:smoke", 2),
        ("minecraft:white_ash", 2),
    ],
    sound: "minecraft:entity.blaze.shoot",
};

pub struct ParchedKit;

pub static KIT: ParchedKit = ParchedKit;

impl Kit for ParchedKit {
    fn prelude(&self) -> Option<Box<dyn crate::common::phases::Prelude>> {
        Some(Box::new(super::rise::DryAnswer::new()))
    }

    fn count(&self) -> usize {
        6
    }

    fn config(&self) -> String {
        [
            debt::CONFIG,
            sunsweep::CONFIG,
            shards::CONFIG,
            mirage::CONFIG,
            volley::CONFIG,
            hail::CONFIG,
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
        let k = scaled(1.0);
        match index {
            0 => Some(Box::new(debt::DebtMark::start(cx, rng, focus, enraged, k)?)),
            1 => Some(Box::new(sunsweep::SunSweep::start(cx, rng, focus, enraged, k)?)),
            2 => Some(Box::new(shards::BoneShards::start(cx, rng, focus, enraged, k)?)),
            3 => Some(Box::new(mirage::Mirage::start(cx, rng, focus, enraged, k)?)),
            4 => Some(Box::new(volley::WitheringVolley::start(cx, rng, focus, enraged, k)?)),
            5 => Some(Box::new(hail::ArrowHail::start(cx, rng, focus, enraged, k)?)),
            _ => None,
        }
    }

    fn presence(&self) -> Box<dyn Presence> {
        Box::new(Glare::default())
    }

    fn rite(&self, at: P) -> Option<Box<dyn RiteShow>> {
        Some(Box::new(SunsDue::new(at)))
    }
}

// --- Shared helpers -------------------------------------------------------------------------

/// The boss's scale relative to this folder's tuned constants (1.0 at the shared table's scale).
pub fn scaled(base: f64) -> f64 {
    base * sizes::scale_for(NAME, PHASES[0].key, PHASES[0].size) / PHASES[0].size
}

/// Draws a danger: gold while it can still move, crimson once locked.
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

/// An arrow display prop (a loosed or homing shaft), glowing.
pub fn arrow(cx: &mut Ctx<'_>, at: P, scale: f32, glow: i32, yaw: f32) -> Option<Prop> {
    Prop::spawn(
        cx.host,
        cx.dimension,
        Body::Item("minecraft:arrow"),
        at,
        [yaw, 0.0],
        Pose::sized(scale),
        Style::glowing(glow).glide(2),
    )
}

// --- Presence: the bones that circle it --------------------------------------------------------

const ARRIVE: Score = &[
    hit(0, "entity.parched.ambient", 0.55, 4.5),
    hit(0, "entity.skeleton.shoot", 0.6, 3.5),
    roll(4, "block.sand.break", 0.6, 3.0, 3, 5, 0.05),
    hit(26, "entity.parched.hurt", 0.65, 3.5),
];
const TURN: Score = &[
    hit(0, "entity.parched.hurt", 0.5, 5.0),
    roll(0, "block.respawn_anchor.charge", 0.55, 3.0, 4, 7, 0.1),
    roll(4, "block.sand.break", 0.55, 3.0, 4, 7, 0.08),
    hit(44, "entity.blaze.shoot", 0.5, 4.5),
];
const DEATH: Score = &[
    hit(0, "entity.parched.death", 0.5, 5.0),
    hit(0, "entity.skeleton.death", 0.7, 4.0),
    roll(4, "block.sand.break", 0.6, 3.0, 4, 5, -0.05),
    hit(26, "block.glass.break", 0.8, 3.0),
];

#[derive(Default)]
struct Glare {
    props: Vec<Prop>,
    extra: Vec<Prop>,
    spin: f64,
    tick: i32,
    hot: bool,
    spread: f64,
    turn_sound: Option<Playing>,
}

impl Glare {
    fn ensure(&mut self, cx: &mut Ctx<'_>) {
        if !self.props.is_empty() || self.tick % 10 != 0 {
            return;
        }
        let Some(feet) = cx.position() else { return };
        let glow = if self.hot { 0xFF6600 } else { 0xFFDD88 };
        for i in 0..3 {
            let a = i as f64 / 3.0 * std::f64::consts::TAU;
            let at = [
                feet[0] + 1.7 * a.cos(),
                feet[1] + 1.4,
                feet[2] + 1.7 * a.sin(),
            ];
            if let Some(prop) = bone(cx, at, 1.05, glow) {
                self.props.push(prop);
            }
        }
        self.spread = 1.0;
    }

    fn place(&mut self, cx: &mut Ctx<'_>, radius: f64, lift: f64) {
        let Some(feet) = cx.position() else { return };
        let n = self.props.len().max(1);
        for (i, prop) in self.props.iter().enumerate() {
            let a = self.spin + i as f64 / n as f64 * std::f64::consts::TAU;
            let bob = ((self.tick as f64 * 0.16) + i as f64).sin() * 0.1;
            prop.glide(
                cx.host,
                [
                    feet[0] + radius * a.cos(),
                    feet[1] + lift + bob,
                    feet[2] + radius * a.sin(),
                ],
                Some([(a.to_degrees() as f32) + 90.0, 0.0]),
            );
        }
        let m = self.extra.len().max(1);
        for (i, prop) in self.extra.iter().enumerate() {
            let a = -self.spin * 1.35 + i as f64 / m as f64 * std::f64::consts::TAU;
            prop.glide(
                cx.host,
                [
                    feet[0] + radius * 1.6 * a.cos(),
                    feet[1] + lift * 0.85,
                    feet[2] + radius * 1.6 * a.sin(),
                ],
                None,
            );
        }
    }
}

fn bone(cx: &mut Ctx<'_>, at: P, scale: f32, glow: i32) -> Option<Prop> {
    Prop::spawn(
        cx.host,
        cx.dimension,
        Body::Item("minecraft:bone"),
        at,
        [0.0, 0.0],
        Pose::sized(scale),
        Style::glowing(glow).glide(2),
    )
}

impl Presence for Glare {
    fn arrive(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) {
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
            Shockwave::new(at, 5.2, 14, Look::dust(GOLD, 1.7)).trail(Look::of(Pt::Smoke)),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(at, 3.8, 0.5, 12, 20, Look::of(Pt::WhiteAsh).spread(0.2, 0.35, 0.2)),
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::block("minecraft:sand").spread(0.6, 0.3, 0.6).speed(0.1).count(16),
            shape::up(feet, 0.3),
            Tier::Show,
        );
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, mood: Mood, rng: &mut Rng) {
        if mood.enraged && !self.hot {
            self.hot = true;
            for prop in self.props.drain(..) {
                prop.remove(cx.host);
            }
            self.tick = 0;
        }
        self.ensure(cx);
        self.tick += 1;
        self.spin += if self.hot { 0.22 } else { 0.1 };
        if self.tick % 2 == 0 {
            let radius = (if mood.enraged { 2.0 } else { 1.7 }) * self.spread;
            self.place(cx, radius, 1.4);
        }
        if self.tick % 4 == 0
            && let Some(feet) = cx.position()
        {
            look::puff(
                cx.host,
                cx.level,
                &Look::dust(GOLD, 1.1).spread(0.45, 0.3, 0.45).count(1),
                shape::up(feet, 0.6),
                Tier::Ambient,
            );
            if rng.unit() < 0.35 {
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Smoke).spread(0.35, 0.3, 0.35).count(1),
                    shape::up(feet, 0.5),
                    Tier::Ambient,
                );
            }
        }
    }

    fn enrage_ticks(&self) -> i32 {
        48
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
                    height: 4.5,
                    ticks: 42,
                    arms: 6,
                    inward: true,
                    look: Look::of(Pt::Smoke),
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
            self.place(cx, 1.7 * self.spread, 1.4 + 0.4 * (self.spread - 1.0));
        }
        if t == 38 && self.extra.is_empty() {
            self.hot = true;
            for i in 0..3 {
                let a = i as f64 / 3.0 * std::f64::consts::TAU;
                let spot = [feet[0] + 2.8 * a.cos(), feet[1] + 1.1, feet[2] + 2.8 * a.sin()];
                if let Some(prop) = bone(cx, spot, 0.85, 0xFF6600) {
                    self.extra.push(prop);
                }
            }
        }
        if t == 42 {
            impact::flash(cx.host, cx.level, shape::up(feet, 1.3), DUE, Tier::Show);
            impact::blast(
                cx.host,
                cx.level,
                Some(cx.entity),
                shape::up(feet, 0.9),
                &Blast {
                    radius: 5.5,
                    centre: "minecraft:explosion_emitter",
                    ..SUN_BLAST
                },
                Tier::Show,
            );
            stage::play(
                cx.host,
                cx.dimension,
                Shockwave::new(at, 12.0, 16, Look::dust(GOLD, 1.8)).trail(Look::of(Pt::Smoke)),
            );
            stage::play(
                cx.host,
                cx.dimension,
                Column::new(at, 9.0, 0.7, 6, 14, Look::of(Pt::WhiteAsh).spread(0.2, 0.4, 0.2)),
            );
        }
    }

    fn death(&mut self, cx: &mut Ctx<'_>, last: bool, rng: &mut Rng) {
        let Some(feet) = cx.position() else { return };
        let at = shape::up(feet, 0.1);
        for prop in self.props.drain(..) {
            prop.remove(cx.host);
        }
        for prop in self.extra.drain(..) {
            prop.remove(cx.host);
        }
        stage::play(
            cx.host,
            cx.dimension,
            stage::Sound::new(shape::up(feet, 1.3), DEATH),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(at, 8.0, 0.6, 18, 32, Look::of(Pt::WhiteAsh).spread(0.2, 0.4, 0.2)),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(at, if last { 10.0 } else { 5.0 }, 18, Look::dust(GOLD, 1.8))
                .trail(Look::of(Pt::Smoke)),
        );
        impact::blast(
            cx.host,
            cx.level,
            None,
            shape::up(feet, 1.1),
            &Blast {
                radius: if last { 5.0 } else { 2.5 },
                centre: "minecraft:explosion",
                scatter: &[
                    ("minecraft:flame", 3),
                    ("minecraft:smoke", 2),
                    ("minecraft:white_ash", 2),
                ],
                sound: "minecraft:entity.parched.death",
            },
            Tier::Show,
        );
        if last {
            Debris::burst(cx.host, cx.dimension, "minecraft:smooth_sandstone", at, 6, 0.5, 0.2, rng);
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for prop in self.props.drain(..) {
            prop.remove(host);
        }
        for prop in self.extra.drain(..) {
            prop.remove(host);
        }
    }
}

// --- The rite: the Sun's Due -------------------------------------------------------------------

const RITE_TICKS: i32 = 110;

const RITE_OPEN: Score = &[
    hit(0, "entity.parched.ambient", 0.55, 4.0),
    hit(0, "block.sand.break", 0.55, 3.5),
    roll(4, "block.respawn_anchor.charge", 0.55, 3.0, 4, 6, 0.05),
    hit(10, "item.goat_horn.sound.5", 0.6, 3.5),
];
const RITE_GATHER: Score = &[
    roll(0, "entity.skeleton.shoot", 0.6, 3.0, 4, 8, 0.05),
    roll(10, "block.fire.ambient", 0.6, 3.0, 4, 8, 0.06),
];
const RITE_FINALE: Score = &[
    hit(0, "entity.blaze.shoot", 0.5, 5.0),
    hit(0, "item.goat_horn.sound.7", 0.5, 4.5),
    hit(0, "entity.generic.explode", 0.55, 4.0),
    roll(4, "entity.parched.ambient", 0.6, 3.0, 3, 6, -0.05),
];

struct SunsDue {
    at: P,
    core: Option<Prop>,
    shards: Vec<Prop>,
    sound: Option<Playing>,
}

impl SunsDue {
    fn new(at: P) -> Self {
        Self {
            at: [at[0], at[1] - 0.6, at[2]],
            core: None,
            shards: Vec::new(),
            sound: None,
        }
    }

    fn center(&self) -> P {
        shape::up(self.at, 1.8)
    }
}

impl RiteShow for SunsDue {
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
                Body::Item("minecraft:bone"),
                shape::up(at, 0.4),
                [0.0, 0.0],
                Pose::sized(0.3),
                Style::glowing(0xFFDD88).glide(3),
            );
            for i in 0..4 {
                let a = i as f64 / 4.0 * std::f64::consts::TAU;
                let spot = [at[0] + 3.0 * a.cos(), at[1] + 0.3, at[2] + 3.0 * a.sin()];
                if let Some(prop) = Prop::spawn(
                    host,
                    dimension,
                    Body::Item("minecraft:gold_nugget"),
                    spot,
                    [0.0, 0.0],
                    Pose::sized(0.6),
                    Style::glowing(CRIMSON as i32).glide(2),
                ) {
                    self.shards.push(prop);
                }
            }
            stage::play(
                host,
                dimension,
                Column::new(at, 4.2, 0.5, 20, 34, Look::block("minecraft:sand").spread(0.2, 0.35, 0.2)),
            );
        }
        if t == 2
            && let Some(prop) = &mut self.core
        {
            prop.pose(
                host,
                Pose::sized(1.7).turned(shape::quat([0.0, 1.0, 0.0], 0.8)),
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
                    radius: 6.2,
                    height: 4.2,
                    ticks: 54,
                    arms: 6,
                    inward: true,
                    look: Look::dust(GOLD, 1.4),
                    t: 0,
                },
            );
        }
        let p = (t as f64 / (RITE_TICKS - 18) as f64).min(1.0);
        let eased = shape::ease(p);
        if let Some(prop) = &self.core {
            prop.glide(host, shape::up(at, 0.4 + 2.4 * eased), None);
        }
        let n = self.shards.len().max(1);
        for (i, prop) in self.shards.iter().enumerate() {
            let a = i as f64 / n as f64 * std::f64::consts::TAU + t as f64 * 0.06;
            let r = 3.0 - 1.5 * eased;
            prop.glide(
                host,
                [at[0] + r * a.cos(), at[1] + 0.3 + 1.8 * eased, at[2] + r * a.sin()],
                Some([(t as f32 * 30.0) + i as f32 * 90.0, 0.0]),
            );
        }
        if t % 3 == 0 && t < RITE_TICKS - 10 {
            let ring = shape::ring(shape::up(at, 0.12), 4.2 * (1.0 - 0.72 * eased) + 0.5, 18, t as f64 * 0.15);
            look::draw(host, level, &Look::dust(GOLD, 1.5), &ring, Tier::Show);
            let inner = shape::ring(shape::up(center, 0.0), 1.9 * (1.0 - 0.5 * eased), 12, -t as f64 * 0.2);
            look::draw(host, level, &Look::dust(DUE, 1.3), &inner, Tier::Show);
        }
        if t > RITE_TICKS - 24 && t % 4 == 0 {
            look::puff(
                host,
                level,
                &Look::dust(DUE, 2.0).spread(0.6, 0.6, 0.6).count(5),
                center,
                Tier::Show,
            );
            if rng.unit() < 0.5 {
                sound::play(host, level, "block.sand.break", center, 2.0, 0.8, Tier::Show);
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
        impact::flash(host, level, center, DUE, Tier::Show);
        impact::blast(
            host,
            level,
            None,
            shape::up(at, 0.6),
            &Blast {
                radius: 5.5,
                centre: "minecraft:explosion_emitter",
                ..SUN_BLAST
            },
            Tier::Show,
        );
        stage::play(host, dimension, stage::Sound::new(center, RITE_FINALE));
        stage::play(
            host,
            dimension,
            Column::new(at, 11.0, 0.7, 6, 16, Look::of(Pt::WhiteAsh).spread(0.3, 0.45, 0.3)),
        );
        stage::play(
            host,
            dimension,
            Shockwave::new(at, 9.0, 16, Look::dust(GOLD, 1.8)).trail(Look::of(Pt::Smoke)),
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
