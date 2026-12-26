//! The Wailing Ghast's own kit: its cold tear palette, its five grief spells, its orbiting tears,
//! and the Well of Tears its rite opens.
//!
//! Its language is pale tear-blue while a danger is still choosing and stark white once locked.
use mod_api::{EntityRef, LevelRef, ServerHost};

use crate::common::boss::{Attack, Ctx};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Debris, Rain, Shockwave, Vortex};
use crate::common::kit::{Kit, Mood, Presence, RiteShow};
use crate::common::rng::Rng;
use crate::common::sizes;

use super::{bloom, echo, pull, rain, wail, NAME, PHASES};

// The palette.
/// A danger still being aimed: tear blue.
pub const TEAR: u32 = 0x9AD8FF;
/// A danger locked in: stark white.
pub const LOCKED_RGB: u32 = 0xFFFFFF;
/// A ghost mark (an echo of a spot you stood on): a dimmer blue.
pub const GHOST: u32 = 0x5C8FB8;

pub const AIM: Look = Look::dust(TEAR, 1.5);
pub const LOCKED: Look = Look::dust(LOCKED_RGB, 1.8);
pub const PALETTE: crate::common::cine::tell::Palette =
    crate::common::cine::tell::Palette::new(AIM, LOCKED, LOCK);

/// Ticks a danger stays white before it lands.
pub const LOCK: i32 = 8;

/// The tear blast of a grief strike.
pub const TEAR_BLAST: Blast = Blast {
    radius: 3.0,
    centre: "minecraft:explosion",
    scatter: &[
        ("minecraft:soul", 3),
        ("minecraft:soul_fire_flame", 2),
        ("minecraft:large_smoke", 1),
    ],
    sound: "minecraft:entity.ghast.shoot",
};

pub struct GhastKit;

pub static KIT: GhastKit = GhastKit;

impl Kit for GhastKit {
    fn prelude(&self) -> Option<Box<dyn crate::common::phases::Prelude>> {
        Some(Box::new(super::rise::EndlessCry::new()))
    }

    fn count(&self) -> usize {
        5
    }

    fn config(&self) -> String {
        [echo::CONFIG, rain::CONFIG, pull::CONFIG, wail::CONFIG, bloom::CONFIG].join("\n")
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
            0 => Some(Box::new(echo::WailEcho::start(cx, rng, focus, enraged, k)?)),
            1 => Some(Box::new(rain::SorrowRain::start(cx, rng, focus, enraged, k)?)),
            2 => Some(Box::new(pull::MourningPull::start(cx, rng, focus, enraged, k)?)),
            3 => Some(Box::new(wail::GroundedWail::start(cx, rng, focus, enraged, k)?)),
            4 => Some(Box::new(bloom::SorrowBloom::start(cx, rng, focus, enraged, k)?)),
            _ => None,
        }
    }

    fn presence(&self) -> Box<dyn Presence> {
        Box::new(Crier::default())
    }

    fn rite(&self, at: P) -> Option<Box<dyn RiteShow>> {
        Some(Box::new(WellOfTears::new(at)))
    }
}

// --- Shared helpers -------------------------------------------------------------------------

/// The boss's scale relative to this folder's tuned constants (1.0 at the shared table's scale).
pub fn scaled(base: f64) -> f64 {
    base * sizes::scale_for(NAME, PHASES[0].key, PHASES[0].size) / PHASES[0].size
}

/// Draws a danger: tear blue while it can still move, white once locked.
pub fn danger(cx: &mut Ctx<'_>, points: &[P], left: i32) {
    PALETTE.draw(cx, points, left);
}

/// Draws a ghost (echo) mark: dim blue while it gathers, white once locked.
pub fn ghost_draw(cx: &mut Ctx<'_>, points: &[P], left: i32) {
    let look = if left <= LOCK {
        &LOCKED
    } else {
        &Look::dust(GHOST, 1.3)
    };
    look::draw(cx.host, cx.level, look, points, Tier::Danger);
}

/// A marked circle: the outer ring is the true hitbox and the inner ring grows to meet it as
/// `left` runs out (the last `LOCK` ticks in the locked look).
pub fn mark_points(at: P, radius: f64, left: i32, total: i32) -> Vec<P> {
    let ground = shape::up(at, 0.12);
    let n = ((radius * 8.0) as usize).clamp(12, 56);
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

/// A ghost mark: the ring plus a cross of four ticks inside it (so it never reads as a live mark).
pub fn echo_points(at: P, radius: f64, left: i32, total: i32) -> Vec<P> {
    let mut points = mark_points(at, radius, left, total);
    let ground = shape::up(at, 0.12);
    for i in 0..4 {
        let a = i as f64 * std::f64::consts::FRAC_PI_2 + left as f64 * 0.03;
        points.push([
            ground[0] + radius * 0.45 * a.cos(),
            ground[1],
            ground[2] + radius * 0.45 * a.sin(),
        ]);
    }
    points
}

/// The ground under a spot where a grief strike will land.
pub fn landing(cx: &Ctx<'_>, target: P) -> P {
    cx.ground_below(shape::up(target, 0.5), 2.0, 6.0).unwrap_or(target)
}

/// Hits everyone inside `radius` of `center` (flat, within `height` above it), falloff from full
/// at the centre to `edge` at the rim, pushing away from `center`.
pub fn hit_disc(
    cx: &mut Ctx<'_>,
    center: P,
    radius: f64,
    height: f64,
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
        if strike::land(cx, entity, center, b, None) {
            struck.push(entity);
        }
    }
    struck
}

/// A small box collision test: whether solid blocks occupy the point (half-size `h`).
pub fn solid_at(cx: &Ctx<'_>, at: P, h: f64) -> bool {
    cx.level
        .has_collisions(
            cx.host,
            [at[0] - h, at[1] - h, at[2] - h, at[0] + h, at[1] + h, at[2] + h],
        )
        .unwrap_or(false)
}

/// Whether the straight line from `from` to `to` is clear of solid blocks.
pub fn clear_line(cx: &Ctx<'_>, from: P, to: P) -> bool {
    let delta = shape::sub(to, from);
    let len = shape::len(delta);
    if len < 0.3 {
        return true;
    }
    let steps = (len / 1.0).ceil() as i32;
    for i in 1..steps {
        let p = shape::lerp(from, to, i as f64 / steps as f64);
        if solid_at(cx, p, 0.12) {
            return false;
        }
    }
    true
}

/// The height of overhead cover above `at` (up to `height`), or None when open to the sky.
/// Tears falling from above break on whatever this finds.
pub fn cover_above(cx: &Ctx<'_>, at: P, height: f64) -> Option<f64> {
    let mut h = 1.8;
    while h <= height {
        if solid_at(cx, [at[0], at[1] + h, at[2]], 0.18) {
            return Some(h);
        }
        h += 0.5;
    }
    None
}

/// Queue a score at a spot for an attack to tick.
pub fn score(sound: &mut Vec<(P, Playing)>, at: P, s: Score) {
    sound.push((at, Playing::new(s)));
}

/// A single sound now, paid from the danger pool.
pub fn warn_sound(cx: &mut Ctx<'_>, sound_id: &str, at: P, volume: f32, pitch: f32) {
    sound::play(cx.host, cx.level, sound_id, at, volume, pitch, Tier::Danger);
}

/// A ghast-tear display prop at `at`.
pub fn tear_prop(cx: &mut Ctx<'_>, at: P, scale: f32, glow: i32) -> Option<Prop> {
    Prop::spawn(
        cx.host,
        cx.dimension,
        Body::Item("minecraft:ghast_tear"),
        at,
        [0.0, 0.0],
        Pose::sized(scale),
        Style::glowing(glow).glide(3),
    )
}

/// A spot on the ground under the Ghast with enough room for its wide body (7 blocks across at
/// its size): used when a wail is broken and it crashes down. Falls back to the plain ground
/// under it when nothing nearby is clear.
pub fn grounding_spot(cx: &Ctx<'_>, from: P) -> P {
    let mut spots = vec![[from[0], from[1], from[2]]];
    for ring in [4.0, 7.0, 10.0] {
        for i in 0..8 {
            let a = i as f64 / 8.0 * std::f64::consts::TAU;
            spots.push([from[0] + ring * a.cos(), from[1], from[2] + ring * a.sin()]);
        }
    }
    for spot in &spots {
        let Some(ground) = cx.ground_below(shape::up(*spot, 0.5), 0.5, 48.0) else {
            continue;
        };
        let clear = !cx
            .level
            .has_collisions(
                cx.host,
                [
                    ground[0] - 3.3,
                    ground[1] + 0.15,
                    ground[2] - 3.3,
                    ground[0] + 3.3,
                    ground[1] + 3.2,
                    ground[2] + 3.3,
                ],
            )
            .unwrap_or(true);
        if clear {
            return ground;
        }
    }
    cx.ground_below([from[0], from[1], from[2]], 0.5, 48.0)
        .unwrap_or(from)
}

// --- Presence: the tears that circle it ------------------------------------------------------

const ARRIVE: Score = &[
    hit(0, "entity.ghast.ambient", 0.5, 4.5),
    hit(0, "block.respawn_anchor.charge", 0.55, 3.0),
    roll(4, "entity.ghast.ambient", 0.55, 3.0, 4, 5, 0.06),
    hit(26, "item.goat_horn.sound.1", 0.5, 4.0),
];
const TURN: Score = &[
    hit(0, "entity.ghast.scream", 0.45, 5.0),
    roll(0, "block.respawn_anchor.charge", 0.5, 3.0, 6, 7, 0.1),
    roll(8, "entity.ghast.ambient", 0.5, 3.0, 4, 8, 0.08),
    hit(46, "entity.ghast.shoot", 0.5, 4.5),
    hit(46, "entity.lightning_bolt.thunder", 0.6, 3.0),
];
const DEATH: Score = &[
    hit(0, "entity.ghast.death", 0.5, 5.0),
    hit(0, "block.glass.break", 0.6, 4.0),
    roll(4, "entity.ghast.ambient", 0.6, 3.0, 4, 6, -0.07),
    hit(30, "block.respawn_anchor.deplete", 0.5, 3.5),
];

#[derive(Default)]
struct Crier {
    tears: Vec<Prop>,
    extra: Vec<Prop>,
    spin: f64,
    tick: i32,
    hot: bool,
    spread: f64,
    turn_sound: Option<Playing>,
}

impl Crier {
    fn ensure(&mut self, cx: &mut Ctx<'_>) {
        if !self.tears.is_empty() || self.tick % 10 != 0 {
            return;
        }
        let Some(feet) = cx.position() else { return };
        let size = scaled(1.0);
        let glow = if self.hot { 0xAA55FF } else { 0xFFFFFF };
        for i in 0..3 {
            let a = i as f64 / 3.0 * std::f64::consts::TAU;
            let at = [
                feet[0] + 2.6 * size * a.cos(),
                feet[1] + 2.2 * size,
                feet[2] + 2.6 * size * a.sin(),
            ];
            if let Some(prop) = tear_prop(cx, at, (1.3 * size) as f32, glow) {
                self.tears.push(prop);
            }
        }
        self.spread = 1.0;
    }

    fn place(&mut self, cx: &mut Ctx<'_>, radius: f64, lift: f64) {
        let Some(feet) = cx.position() else { return };
        let size = scaled(1.0);
        let n = self.tears.len();
        if n == 0 {
            return;
        }
        for (i, prop) in self.tears.iter().enumerate() {
            let a = self.spin + i as f64 / n as f64 * std::f64::consts::TAU;
            let bob = ((self.tick as f64 * 0.15) + i as f64).sin() * 0.1 * size;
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
        let m = self.extra.len();
        for (i, prop) in self.extra.iter().enumerate() {
            let a = -self.spin * 1.4 + i as f64 / m.max(1) as f64 * std::f64::consts::TAU;
            prop.glide(
                cx.host,
                [
                    feet[0] + radius * 1.45 * a.cos(),
                    feet[1] + lift * 0.75,
                    feet[2] + radius * 1.45 * a.sin(),
                ],
                None,
            );
        }
    }
}

impl Presence for Crier {
    fn arrive(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) {
        self.ensure(cx);
        self.tick = 1;
        let Some(feet) = cx.position() else { return };
        let size = scaled(1.0);
        let at = shape::up(feet, 0.1);
        stage::play(
            cx.host,
            cx.dimension,
            stage::Sound::new(shape::up(feet, 1.6 * size), ARRIVE),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(at, 7.0 * size, 16, Look::dust(TEAR, 1.7)).trail(Look::of(Pt::Soul)),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(
                at,
                5.0 * size,
                0.8 * size,
                12,
                18,
                Look::of(Pt::Soul).spread(0.2, 0.35, 0.2),
            ),
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Cloud).spread(1.2 * size, 0.8, 1.2 * size).count(18),
            shape::up(feet, 1.2 * size),
            Tier::Show,
        );
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, mood: Mood, rng: &mut Rng) {
        self.ensure(cx);
        self.tick += 1;
        let speed = if mood.enraged { 0.16 } else { 0.08 };
        self.spin += speed;
        let size = mood.size;
        if self.tick % 2 == 0 {
            let radius = (if mood.enraged { 3.0 } else { 2.6 }) * size * self.spread;
            self.place(cx, radius, 2.2 * size);
        }
        if self.tick % 4 == 0
            && let Some(eyes) = cx.eyes()
        {
            look::puff(
                cx.host,
                cx.level,
                &Look::dust(TEAR, 1.2).spread(0.8 * size, 0.5, 0.8 * size).count(1),
                eyes,
                Tier::Ambient,
            );
            if rng.unit() < 0.35 {
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Soul).spread(0.9, 0.5, 0.9).count(1),
                    shape::up(eyes, -1.0 * size),
                    Tier::Ambient,
                );
            }
        }
    }

    fn enrage_ticks(&self) -> i32 {
        60
    }

    fn enrage(&mut self, cx: &mut Ctx<'_>, t: i32, _rng: &mut Rng) {
        self.ensure(cx);
        let Some(feet) = cx.position() else { return };
        let size = scaled(1.0);
        let at = shape::up(feet, 0.1);
        if t == 0 {
            self.turn_sound = Some(Playing::new(TURN));
            stage::play(
                cx.host,
                cx.dimension,
                Vortex {
                    center: feet,
                    radius: 10.0 * size,
                    height: 6.0 * size,
                    ticks: 46,
                    arms: 7,
                    inward: true,
                    look: Look::dust(GHOST, 1.5),
                    t: 0,
                },
            );
        }
        if let Some(playing) = &mut self.turn_sound
            && !playing.tick(cx.host, cx.level, shape::up(feet, 1.6 * size))
        {
            self.turn_sound = None;
        }
        self.spin += 0.28;
        self.tick += 1;
        if t < 44 {
            self.spread = 1.0 + 2.2 * shape::ease_out(t as f64 / 30.0);
        } else {
            self.spread = 1.0 + 2.2 * (1.0 - shape::ease_in((t - 44) as f64 / 6.0));
        }
        if t % 2 == 0 {
            self.place(cx, 2.6 * size * self.spread, 2.2 * size + 0.5 * (self.spread - 1.0));
        }
        if t % 3 == 0 {
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::Soul).spread(1.0 * self.spread, 0.8, 1.0 * self.spread).count(8),
                shape::up(feet, 2.0 * size),
                Tier::Show,
            );
        }
        if t == 42 && self.extra.is_empty() {
            // Its second wind: three violet tears join the ring.
            self.hot = true;
            for i in 0..3 {
                let a = i as f64 / 3.0 * std::f64::consts::TAU;
                let spot = [
                    feet[0] + 3.8 * size * a.cos(),
                    feet[1] + 1.7 * size,
                    feet[2] + 3.8 * size * a.sin(),
                ];
                if let Some(prop) = tear_prop(cx, spot, (1.0 * size) as f32, 0xAA55FF) {
                    self.extra.push(prop);
                }
            }
            self.place(cx, 3.0 * size, 2.2 * size);
        }
        if t == 44 {
            impact::flash(cx.host, cx.level, shape::up(feet, 2.0 * size), 0xFFFFFF, Tier::Show);
            impact::blast(
                cx.host,
                cx.level,
                Some(cx.entity),
                shape::up(feet, 1.2),
                &Blast {
                    radius: 6.0,
                    centre: "minecraft:explosion_emitter",
                    ..TEAR_BLAST
                },
                Tier::Show,
            );
            stage::play(
                cx.host,
                cx.dimension,
                Shockwave::new(at, 15.0 * size, 18, Look::dust(TEAR, 1.8))
                    .trail(Look::of(Pt::SoulFlame)),
            );
            stage::play(
                cx.host,
                cx.dimension,
                Column::new(
                    at,
                    12.0 * size,
                    0.9 * size,
                    6,
                    16,
                    Look::of(Pt::Soul).spread(0.2, 0.4, 0.2),
                ),
            );
        }
    }

    fn death(&mut self, cx: &mut Ctx<'_>, last: bool, rng: &mut Rng) {
        let Some(feet) = cx.position() else { return };
        let size = scaled(1.0);
        let at = shape::up(feet, 0.1);
        for prop in self.extra.drain(..) {
            if let Some(from) = prop.position(&*cx.host) {
                let v = [rng.range(-0.15, 0.15), 0.25, rng.range(-0.15, 0.15)];
                Debris::fling(cx.host, cx.dimension, "minecraft:crying_obsidian", from, v, at[1], 0.26, rng);
            }
            prop.remove(cx.host);
        }
        for prop in self.tears.drain(..) {
            prop.remove(cx.host);
        }
        stage::play(
            cx.host,
            cx.dimension,
            stage::Sound::new(shape::up(feet, 1.6 * size), DEATH),
        );
        stage::play(
            cx.host,
            cx.dimension,
            stage::Rain {
                center: shape::up(feet, 0.5),
                radius: 5.0 * size,
                height: 8.0 * size,
                rate: 6,
                ticks: if last { 90 } else { 50 },
                look: Look::of(Pt::Soul).count(2),
                t: 0,
            },
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(
                at,
                9.0 * size,
                0.7 * size,
                18,
                34,
                Look::of(Pt::Soul).spread(0.2, 0.4, 0.2),
            ),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(at, if last { 12.0 * size } else { 6.0 * size }, 20, Look::dust(TEAR, 1.8))
                .trail(Look::of(Pt::Cloud)),
        );
        impact::blast(
            cx.host,
            cx.level,
            None,
            shape::up(feet, 1.4),
            &Blast {
                radius: if last { 5.5 } else { 3.0 },
                centre: "minecraft:explosion",
                scatter: &[
                    ("minecraft:soul", 3),
                    ("minecraft:soul_fire_flame", 2),
                    ("minecraft:large_smoke", 1),
                ],
                sound: "minecraft:entity.ghast.death",
            },
            Tier::Show,
        );
        if last {
            Debris::burst(cx.host, cx.dimension, "minecraft:crying_obsidian", at, 6, 0.55, 0.26, rng);
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for prop in self.tears.drain(..) {
            prop.remove(host);
        }
        for prop in self.extra.drain(..) {
            prop.remove(host);
        }
    }
}

// --- The rite: the Well of Tears --------------------------------------------------------------

const RITE_TICKS: i32 = 120;

const RITE_OPEN: Score = &[
    hit(0, "entity.ghast.ambient", 0.5, 4.0),
    roll(0, "block.respawn_anchor.charge", 0.5, 2.8, 6, 7, 0.06),
    hit(10, "item.goat_horn.sound.1", 0.5, 3.5),
];
const RITE_GATHER: Score = &[
    roll(0, "entity.ghast.ambient", 0.5, 3.0, 5, 8, 0.07),
    roll(12, "block.soul_sand.break", 0.55, 2.5, 5, 7, 0.05),
];
const RITE_FINALE: Score = &[
    hit(0, "entity.ghast.scream", 0.45, 5.0),
    hit(0, "item.goat_horn.sound.7", 0.5, 4.5),
    hit(0, "entity.generic.explode", 0.5, 4.5),
    roll(4, "entity.ghast.ambient", 0.55, 3.0, 3, 7, -0.05),
];

struct WellOfTears {
    at: P,
    tear: Option<Prop>,
    obelisks: Vec<Prop>,
    sound: Option<Playing>,
}

impl WellOfTears {
    fn new(at: P) -> Self {
        Self {
            at: [at[0], at[1] - 0.6, at[2]],
            tear: None,
            obelisks: Vec::new(),
            sound: None,
        }
    }

    fn center(&self) -> P {
        shape::up(self.at, 2.6)
    }
}

impl RiteShow for WellOfTears {
    fn length(&self) -> i32 {
        RITE_TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, dimension: &str, t: i32, rng: &mut Rng) {
        let at = self.at;
        let center = self.center();
        if t == 0 {
            self.sound = Some(Playing::new(RITE_OPEN));
            let style = Style::glowing(0xFFFFFF).glide(3);
            self.tear = Prop::spawn(
                host,
                dimension,
                Body::Item("minecraft:ghast_tear"),
                shape::up(at, 0.3),
                [0.0, 0.0],
                Pose::sized(0.3),
                style,
            );
            for i in 0..6 {
                let a = i as f64 / 6.0 * std::f64::consts::TAU;
                let spot = [at[0] + 3.2 * a.cos(), at[1] + 0.2, at[2] + 3.2 * a.sin()];
                if let Some(prop) = Prop::spawn(
                    host,
                    dimension,
                    Body::Block("minecraft:crying_obsidian"),
                    spot,
                    [0.0, 0.0],
                    Pose::block([0.45, 0.45, 0.45]),
                    Style::glowing(0x9AD8FF).glide(2),
                ) {
                    self.obelisks.push(prop);
                }
            }
            stage::play(
                host,
                dimension,
                Column::new(at, 5.0, 0.7, 22, 36, Look::of(Pt::Soul).spread(0.15, 0.3, 0.15)),
            );
        }
        if t == 2
            && let Some(prop) = &mut self.tear
        {
            prop.pose(
                host,
                Pose::sized(1.7).turned(shape::quat([0.0, 1.0, 0.0], 0.8)),
                44,
                Tier::Show,
            );
        }
        if t == 48 {
            self.sound = Some(Playing::new(RITE_GATHER));
            stage::play(
                host,
                dimension,
                Vortex {
                    center: at,
                    radius: 7.0,
                    height: 5.0,
                    ticks: 58,
                    arms: 6,
                    inward: true,
                    look: Look::dust(TEAR, 1.5),
                    t: 0,
                },
            );
            stage::play(
                host,
                dimension,
                Rain {
                    center: shape::up(at, 0.5),
                    radius: 6.0,
                    height: 8.0,
                    rate: 4,
                    ticks: 90,
                    look: Look::of(Pt::Soul).count(1),
                    t: 0,
                },
            );
        }
        let p = (t as f64 / (RITE_TICKS - 20) as f64).min(1.0);
        let eased = shape::ease(p);
        if let Some(prop) = &self.tear {
            prop.glide(host, shape::up(at, 0.3 + 2.8 * eased), None);
        }
        let n = self.obelisks.len().max(1);
        for (i, prop) in self.obelisks.iter().enumerate() {
            let a = i as f64 / n as f64 * std::f64::consts::TAU + t as f64 * 0.05;
            let r = 3.2 - 1.2 * eased;
            prop.glide(
                host,
                [at[0] + r * a.cos(), at[1] + 0.2 + 1.8 * eased, at[2] + r * a.sin()],
                Some([(t as f32 * 30.0) + i as f32 * 60.0, 0.0]),
            );
        }
        if t % 3 == 0 && t < RITE_TICKS - 10 {
            let ring = shape::ring(shape::up(at, 0.12), 4.4 * (1.0 - 0.72 * eased) + 0.5, 18, t as f64 * 0.15);
            look::draw(host, level, &Look::dust(TEAR, 1.5), &ring, Tier::Show);
            let inner = shape::ring(shape::up(center, 0.0), 2.0 * (1.0 - 0.5 * eased), 12, -t as f64 * 0.2);
            look::draw(host, level, &Look::dust(0xFFFFFF, 1.3), &inner, Tier::Show);
        }
        if t > RITE_TICKS - 26 && t % 4 == 0 {
            look::puff(
                host,
                level,
                &Look::dust(0xFFFFFF, 2.0).spread(0.7, 0.7, 0.7).count(5),
                center,
                Tier::Show,
            );
            if rng.unit() < 0.5 {
                sound::play(host, level, "block.respawn_anchor.charge", center, 2.0, 0.8, Tier::Show);
            }
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, center)
        {
            self.sound = None;
        }
    }

    fn finale(&mut self, host: &mut dyn ServerHost, level: LevelRef, dimension: &str, _boss: Option<u32>, _rng: &mut Rng) {
        let at = self.at;
        let center = self.center();
        if let Some(prop) = self.tear.take() {
            prop.remove(host);
        }
        for prop in self.obelisks.drain(..) {
            stage::play(host, dimension, stage::Keyframed::new(prop, vec![(10, Pose::block([0.01, 0.01, 0.01]))], 0));
        }
        impact::flash(host, level, center, 0xFFFFFF, Tier::Show);
        impact::blast(
            host,
            level,
            None,
            shape::up(at, 0.8),
            &Blast {
                radius: 6.0,
                centre: "minecraft:explosion_emitter",
                ..TEAR_BLAST
            },
            Tier::Show,
        );
        stage::play(host, dimension, stage::Sound::new(center, RITE_FINALE));
        stage::play(
            host,
            dimension,
            Column::new(at, 13.0, 0.8, 6, 16, Look::of(Pt::Soul).spread(0.3, 0.5, 0.3)),
        );
        stage::play(
            host,
            dimension,
            Shockwave::new(at, 10.0, 18, Look::dust(TEAR, 1.8)).trail(Look::of(Pt::SoulFlame)),
        );
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(prop) = self.tear.take() {
            prop.remove(host);
        }
        for prop in self.obelisks.drain(..) {
            prop.remove(host);
        }
    }
}
