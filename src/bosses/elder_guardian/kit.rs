//! The Ancient Guardian's own kit: its abyssal palette, its helpers, the heart that circles its
//! shell, the curse-light it carries while pylons stand, and the tide that raises its second
//! phase.
//!
//! Its language is deep sea-blue while a danger is still choosing and curse violet once it is
//! locked.
use mod_api::{EntityRef, LevelRef, ServerHost};

use crate::common::boss::{Attack, Ctx};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Debris, Shockwave, Vortex};
use crate::common::cine::tell::Palette;
use crate::common::kit::{Kit, Mood, Presence};
use crate::common::phases::Prelude;
use crate::common::rng::Rng;
use crate::common::sizes;

use super::{
    beam_cross, curse, pressure, push, sweep, whirl, NAME, PHASES, pylons,
};

// The palette.
/// A danger still being aimed: deep sea-blue.
pub const ABYSS: u32 = 0x2E9BFF;
/// A danger locked in: curse violet.
pub const CURSE: u32 = 0xC36BFF;
/// Bright abyssal glint (beams, open water light).
pub const GLINT: u32 = 0x9FE8FF;

pub const AIM: Look = Look::dust(ABYSS, 1.5);
pub const LOCKED: Look = Look::dust(CURSE, 1.8);
pub const PALETTE: Palette = Palette::new(AIM, LOCKED, LOCK);

/// Ticks a danger stays curse-violet before it lands.
pub const LOCK: i32 = 8;

/// An abyssal blast of the Ancient Guardian's magic.
pub const DEEP_BLAST: Blast = Blast {
    radius: 3.0,
    centre: "minecraft:explosion",
    scatter: &[
        ("minecraft:splash", 3),
        ("minecraft:bubble", 2),
        ("minecraft:reverse_portal", 2),
    ],
    sound: "minecraft:entity.guardian.attack",
};

pub struct AncientKit;

pub static KIT: AncientKit = AncientKit;

impl Kit for AncientKit {
    fn rite(&self, at: P) -> Option<Box<dyn crate::common::kit::RiteShow>> {
        Some(super::rite::hall_wakes(at))
    }

    fn count(&self) -> usize {
        6
    }

    fn config(&self) -> String {
        [
            curse::CONFIG,
            beam_cross::CONFIG,
            push::CONFIG,
            pressure::CONFIG,
            whirl::CONFIG,
            sweep::CONFIG,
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
            0 => Some(Box::new(curse::HallCurse::start(cx, rng, focus, enraged, k)?)),
            1 => Some(Box::new(beam_cross::BeamCross::start(cx, rng, focus, enraged, k)?)),
            2 => Some(Box::new(push::TidePush::start(cx, rng, focus, enraged, k)?)),
            3 => Some(Box::new(pressure::DeepPressure::start(cx, rng, focus, enraged, k)?)),
            4 => Some(Box::new(whirl::Whirlpool::start(cx, rng, focus, enraged, k)?)),
            5 => Some(Box::new(sweep::SweepingBeam::start(cx, rng, focus, enraged, k)?)),
            _ => None,
        }
    }

    fn presence(&self) -> Box<dyn Presence> {
        Box::new(Deep::default())
    }

    fn prelude(&self) -> Option<Box<dyn Prelude>> {
        Some(Box::new(RisingTide::default()))
    }
}

// --- Shared helpers -------------------------------------------------------------------------

/// The boss's scale relative to this folder's tuned constants (1.0 at the shared table's scale).
pub fn scaled(base: f64) -> f64 {
    base * sizes::scale_for(NAME, PHASES[0].key, PHASES[0].size) / PHASES[0].size
}

/// Draws a danger: sea-blue while it can still move, curse violet once locked.
pub fn danger(cx: &mut Ctx<'_>, points: &[P], left: i32) {
    PALETTE.draw(cx, points, left);
}

/// A marked circle: the outer ring is the true hitbox and the inner ring grows to meet it as
/// `left` runs out (the last `LOCK` ticks in the locked look).
pub fn mark_points(at: P, radius: f64, left: i32, total: i32) -> Vec<P> {
    let ground = shape::up(at, 0.12);
    let n = ((radius * 7.0) as usize).clamp(12, 56);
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

/// A crystal/orb prop.
pub fn orb(cx: &mut Ctx<'_>, item: &'static str, at: P, scale: f32, glow: i32) -> Option<Prop> {
    Prop::spawn(
        cx.host,
        cx.dimension,
        Body::Item(item),
        at,
        [0.0, 0.0],
        Pose::sized(scale),
        Style::glowing(glow).glide(2),
    )
}

// --- Presence: the heart that circles it, and the curse-light while pylons stand ----------------

const ARRIVE: Score = &[
    hit(0, "entity.elder_guardian.ambient", 0.5, 4.5),
    hit(0, "block.conduit.activate", 0.55, 3.5),
    roll(4, "entity.elder_guardian.curse", 0.6, 3.0, 3, 6, 0.05),
    hit(28, "entity.elder_guardian.ambient_land", 0.6, 4.0),
];
const TURN: Score = &[
    hit(0, "entity.elder_guardian.curse", 0.5, 5.0),
    roll(0, "block.respawn_anchor.charge", 0.5, 3.5, 6, 7, 0.09),
    roll(6, "block.bubble_column.whirlpool_inside", 0.55, 3.5, 4, 8, 0.06),
    hit(44, "entity.elder_guardian.ambient_land", 0.45, 5.0),
    hit(46, "entity.elder_guardian.curse", 0.5, 4.5),
];
const DEATH: Score = &[
    hit(0, "entity.elder_guardian.death", 0.5, 5.0),
    hit(0, "block.conduit.deactivate", 0.55, 4.0),
    roll(4, "entity.elder_guardian.ambient", 0.55, 3.0, 4, 6, -0.06),
    hit(28, "block.glass.break", 0.8, 3.0),
];

#[derive(Default)]
struct Deep {
    props: Vec<Prop>,
    extra: Vec<Prop>,
    owner: u32,
    owner_set: bool,
    hot: bool,
    spin: f64,
    tick: i32,
    spread: f64,
    turn_sound: Option<Playing>,
}

impl Deep {
    fn ensure(&mut self, cx: &mut Ctx<'_>) {
        if !self.props.is_empty() || self.tick % 10 != 0 {
            return;
        }
        let Some(feet) = cx.position() else { return };
        let hot_glow = self.hot;
        let items: [(&'static str, f32, i32); 3] = [
            ("minecraft:heart_of_the_sea", 1.4, if hot_glow { 0xAA55FF } else { 0x33FFFF }),
            ("minecraft:prismarine_crystals", 1.0, if hot_glow { 0xAA55FF } else { 0x33FFFF }),
            ("minecraft:prismarine_crystals", 1.0, if hot_glow { 0xAA55FF } else { 0x33FFFF }),
        ];
        for (i, (item, scale, glow)) in items.into_iter().enumerate() {
            let a = i as f64 / 3.0 * std::f64::consts::TAU;
            let at = [feet[0] + 2.4 * a.cos(), feet[1] + 2.2, feet[2] + 2.4 * a.sin()];
            if let Some(prop) = orb(cx, item, at, scale, glow) {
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
            let bob = ((self.tick as f64 * 0.14) + i as f64).sin() * 0.15;
            prop.glide(
                cx.host,
                [
                    feet[0] + radius * a.cos(),
                    feet[1] + lift + bob,
                    feet[2] + radius * a.sin(),
                ],
                Some([shape::yaw_of([a.cos(), a.sin()]), 0.0]),
            );
        }
        let m = self.extra.len().max(1);
        for (i, prop) in self.extra.iter().enumerate() {
            let a = -self.spin * 1.35 + i as f64 / m as f64 * std::f64::consts::TAU;
            prop.glide(
                cx.host,
                [
                    feet[0] + radius * 1.6 * a.cos(),
                    feet[1] + lift * 0.8,
                    feet[2] + radius * 1.6 * a.sin(),
                ],
                None,
            );
        }
    }
}

impl Presence for Deep {
    fn arrive(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) {
        self.owner = cx.entity.id();
        self.owner_set = true;
        self.ensure(cx);
        self.tick = 1;
        let Some(feet) = cx.position() else { return };
        let at = shape::up(feet, 0.1);
        stage::play(
            cx.host,
            cx.dimension,
            stage::Sound::new(shape::up(feet, 1.5), ARRIVE),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(at, 8.0, 18, Look::dust(ABYSS, 1.7)).trail(Look::of(Pt::Bubble)),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(at, 6.0, 0.9, 16, 26, Look::of(Pt::Bubble).spread(0.25, 0.4, 0.25)),
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::LargeSmoke).spread(1.2, 0.6, 1.2).count(24),
            shape::up(feet, 1.0),
            Tier::Show,
        );
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, mood: Mood, rng: &mut Rng) {
        if !self.owner_set {
            self.owner = cx.entity.id();
            self.owner_set = true;
        }
        pylons::tick(cx);
        if mood.enraged && !self.hot {
            self.hot = true;
            for prop in self.props.drain(..) {
                prop.remove(cx.host);
            }
            self.tick = 0;
        }
        self.ensure(cx);
        self.tick += 1;
        self.spin += if self.hot { 0.2 } else { 0.1 };
        if self.tick % 2 == 0 {
            let radius = (if mood.enraged { 2.8 } else { 2.4 }) * self.spread;
            self.place(cx, radius, 2.2);
        }
        if self.tick % 4 == 0
            && let Some(feet) = cx.position()
        {
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::Bubble).spread(0.8, 0.5, 0.8).count(1),
                shape::up(feet, 1.4),
                Tier::Ambient,
            );
            if rng.unit() < 0.3 {
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::dust(ABYSS, 1.2).spread(0.7, 0.5, 0.7).count(1),
                    shape::up(feet, 1.0),
                    Tier::Ambient,
                );
            }
            // Curse-light clings to it while any pylon stands.
            if pylons::count(self.owner) > 0 {
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::dust(CURSE, 1.4).spread(0.9, 0.8, 0.9).count(2),
                    shape::up(feet, 1.8),
                    Tier::Ambient,
                );
                if rng.unit() < 0.4 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::ReversePortal).spread(0.7, 0.7, 0.7).count(2),
                        shape::up(feet, 1.6),
                        Tier::Ambient,
                    );
                }
            }
        }
    }

    fn enrage_ticks(&self) -> i32 {
        52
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
                    radius: 10.0,
                    height: 7.0,
                    ticks: 46,
                    arms: 7,
                    inward: true,
                    look: Look::dust(CURSE, 1.5),
                    t: 0,
                },
            );
        }
        if let Some(playing) = &mut self.turn_sound
            && !playing.tick(cx.host, cx.level, shape::up(feet, 1.8))
        {
            self.turn_sound = None;
        }
        self.tick += 1;
        if t < 40 {
            self.spread = 1.0 + 2.0 * shape::ease_out(t as f64 / 30.0);
        } else {
            self.spread = 1.0 + 2.0 * (1.0 - shape::ease_in((t - 40) as f64 / 6.0));
        }
        if t % 2 == 0 {
            self.place(cx, 2.4 * self.spread, 2.2 + 0.5 * (self.spread - 1.0));
        }
        if t == 40 && self.extra.is_empty() {
            self.hot = true;
            for i in 0..3 {
                let a = i as f64 / 3.0 * std::f64::consts::TAU;
                let spot = [feet[0] + 3.4 * a.cos(), feet[1] + 1.6, feet[2] + 3.4 * a.sin()];
                if let Some(prop) = orb(cx, "minecraft:prismarine_crystals", spot, 0.9, 0xAA55FF) {
                    self.extra.push(prop);
                }
            }
        }
        if t == 44 {
            impact::flash(cx.host, cx.level, shape::up(feet, 1.8), GLINT, Tier::Show);
            impact::blast(
                cx.host,
                cx.level,
                Some(cx.entity),
                shape::up(feet, 1.2),
                &Blast {
                    radius: 6.0,
                    centre: "minecraft:explosion_emitter",
                    ..DEEP_BLAST
                },
                Tier::Show,
            );
            stage::play(
                cx.host,
                cx.dimension,
                Shockwave::new(at, 15.0, 18, Look::dust(ABYSS, 1.8)).trail(Look::of(Pt::Bubble)),
            );
            stage::play(
                cx.host,
                cx.dimension,
                Column::new(at, 11.0, 1.0, 6, 16, Look::of(Pt::Bubble).spread(0.25, 0.45, 0.25)),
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
        pylons::clear_boss(cx.host, self.owner);
        stage::play(
            cx.host,
            cx.dimension,
            stage::Sound::new(shape::up(feet, 1.6), DEATH),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(at, 10.0, 0.9, 18, 36, Look::of(Pt::Bubble).spread(0.25, 0.45, 0.25)),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(at, if last { 14.0 } else { 7.0 }, 20, Look::dust(ABYSS, 1.8))
                .trail(Look::of(Pt::Splash)),
        );
        impact::blast(
            cx.host,
            cx.level,
            None,
            shape::up(feet, 1.4),
            &Blast {
                radius: if last { 6.0 } else { 3.0 },
                centre: "minecraft:explosion",
                scatter: &[
                    ("minecraft:splash", 3),
                    ("minecraft:bubble", 3),
                    ("minecraft:reverse_portal", 1),
                ],
                sound: "minecraft:entity.elder_guardian.death",
            },
            Tier::Show,
        );
        if last {
            Debris::burst(cx.host, cx.dimension, "minecraft:prismarine_bricks", at, 7, 0.55, 0.28, rng);
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for prop in self.props.drain(..) {
            prop.remove(host);
        }
        for prop in self.extra.drain(..) {
            prop.remove(host);
        }
        if self.owner_set {
            pylons::clear_boss(host, self.owner);
        }
    }
}

// --- The phase transition prelude: the deep rises -----------------------------------------------

const PRELUDE_TICKS: i32 = 80;

const RISE: Score = &[
    roll(0, "block.bubble_column.whirlpool_inside", 0.55, 4.0, 4, 10, 0.05),
    roll(4, "block.conduit.activate", 0.55, 3.5, 3, 12, 0.08),
    hit(46, "entity.elder_guardian.ambient_land", 0.5, 4.5),
    hit(50, "entity.elder_guardian.curse", 0.5, 4.0),
];

#[derive(Default)]
struct RisingTide {
    core: Option<Prop>,
    shards: Vec<Prop>,
    sound: Option<Playing>,
    done: bool,
}

impl Prelude for RisingTide {
    fn ticks(&self) -> i32 {
        PRELUDE_TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, dimension: &str, level: LevelRef, at: P, t: i32) {
        if t == 0 {
            self.sound = Some(Playing::new(RISE));
            self.core = Prop::spawn(
                host,
                dimension,
                Body::Item("minecraft:heart_of_the_sea"),
                shape::up(at, 0.4),
                [0.0, 0.0],
                Pose::sized(0.3),
                Style::glowing(0x33FFFF).glide(4),
            );
            for i in 0..5 {
                let a = i as f64 / 5.0 * std::f64::consts::TAU;
                let spot = [at[0] + 3.2 * a.cos(), at[1] + 0.2, at[2] + 3.2 * a.sin()];
                if let Some(prop) = orb_plain(host, dimension, "minecraft:prismarine_crystals", spot, 0.45, CURSE as i32) {
                    self.shards.push(prop);
                }
            }
            stage::play(
                host,
                dimension,
                Vortex {
                    center: at,
                    radius: 6.0,
                    height: 4.5,
                    ticks: 68,
                    arms: 6,
                    inward: true,
                    look: Look::dust(ABYSS, 1.4),
                    t: 0,
                },
            );
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, shape::up(at, 1.8))
        {
            self.sound = None;
        }
        let p = (t as f64 / (PRELUDE_TICKS - 14) as f64).min(1.0);
        let eased = shape::ease(p);
        if let Some(prop) = &mut self.core {
            prop.glide(host, shape::up(at, 0.4 + 2.6 * eased), None);
            if t == 2 {
                prop.pose(
                    host,
                    Pose::sized(1.5).turned(shape::quat([0.0, 1.0, 0.0], 0.8)),
                    24,
                    Tier::Show,
                );
            }
        }
        let n = self.shards.len().max(1);
        for (i, prop) in self.shards.iter().enumerate() {
            let a = i as f64 / n as f64 * std::f64::consts::TAU + t as f64 * 0.08;
            let r = 3.2 - 2.0 * eased;
            prop.glide(
                host,
                [at[0] + r * a.cos(), at[1] + 0.2 + 2.0 * eased, at[2] + r * a.sin()],
                Some([(t as f32 * 30.0) + i as f32 * 72.0, 0.0]),
            );
        }
        if t % 3 == 0 && t < PRELUDE_TICKS - 8 {
            let ring = shape::ring(shape::up(at, 0.12), 4.4 * (1.0 - 0.72 * eased) + 0.5, 18, t as f64 * 0.15);
            look::draw(host, level, &Look::dust(ABYSS, 1.5), &ring, Tier::Show);
            let inner = shape::ring(shape::up(at, 0.12), 2.0 * (1.0 - 0.5 * eased), 12, -t as f64 * 0.2);
            look::draw(host, level, &Look::dust(CURSE, 1.3), &inner, Tier::Show);
        }
        if t > PRELUDE_TICKS - 22 && t % 4 == 0 {
            look::puff(
                host,
                level,
                &Look::dust(GLINT, 2.0).spread(0.6, 0.6, 0.6).count(5),
                shape::up(at, 2.4),
                Tier::Show,
            );
        }
        if t == PRELUDE_TICKS - 10 && !self.done {
            self.done = true;
            impact::flash(host, level, shape::up(at, 2.0), GLINT, Tier::Show);
            stage::play(
                host,
                dimension,
                Shockwave::new(shape::up(at, 0.1), 8.0, 14, Look::dust(ABYSS, 1.8)).trail(Look::of(Pt::Bubble)),
            );
        }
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

fn orb_plain(host: &mut dyn ServerHost, dimension: &str, item: &'static str, at: P, scale: f32, glow: i32) -> Option<Prop> {
    Prop::spawn(
        host,
        dimension,
        Body::Item(item),
        at,
        [0.0, 0.0],
        Pose::sized(scale),
        Style::glowing(glow).glide(2),
    )
}
