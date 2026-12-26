//! The Glacier Bear's own kit: its frost palette, its helpers, the ice shards that circle it, the
//! shell of blue ice while Ice Armor holds, and the winter that gathers back for its second phase.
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

use super::{charge, cold, frost, hibernate, quake, NAME, PHASES};

// The palette.
/// A danger still being aimed: pale frost.
pub const FROST: u32 = 0xBFE8FF;
/// A danger locked in: deep freeze blue.
pub const FREEZE: u32 = 0x4D9BFF;
/// Ice glint white.
pub const GLINT: u32 = 0xEAF6FF;

pub const AIM: Look = Look::dust(FROST, 1.5);
pub const LOCKED: Look = Look::dust(FREEZE, 1.8);
pub const PALETTE: Palette = Palette::new(AIM, LOCKED, LOCK);

/// Ticks a danger stays deep blue before it lands.
pub const LOCK: i32 = 8;

/// A frost blast of the winter.
pub const SNOW_BLAST: Blast = Blast {
    radius: 3.0,
    centre: "minecraft:explosion",
    scatter: &[
        ("minecraft:snowflake", 3),
        ("minecraft:white_ash", 2),
        ("minecraft:cloud", 2),
    ],
    sound: "minecraft:entity.polar_bear.warning",
};

pub struct WinterKit;

pub static KIT: WinterKit = WinterKit;

impl Kit for WinterKit {
    fn rite(&self, at: [f64; 3]) -> Option<Box<dyn crate::common::kit::RiteShow>> {
        Some(super::rite::long_winter(at))
    }

    fn count(&self) -> usize {
        5
    }

    fn config(&self) -> String {
        let mut text = String::new();
        text.push_str(cold::CONFIG);
        text.push_str(quake::CONFIG);
        text.push_str(charge::CONFIG);
        text.push_str(frost::CONFIG);
        text.push_str(hibernate::CONFIG);
        text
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
            0 => Some(Box::new(quake::SnowQuake::start(cx, rng, focus, enraged, k)?)),
            1 => Some(Box::new(charge::IceCharge::start(cx, rng, focus, enraged, k)?)),
            2 => Some(Box::new(frost::BlizzardAura::start(cx, rng, focus, enraged, k)?)),
            3 => Some(Box::new(frost::IceArmor::start(cx, rng, focus, enraged, k)?)),
            4 => Some(Box::new(hibernate::Hibernate::start(cx, rng, focus, enraged, k)?)),
            _ => None,
        }
    }

    fn presence(&self) -> Box<dyn Presence> {
        Box::new(Winter::default())
    }

    fn prelude(&self) -> Option<Box<dyn Prelude>> {
        Some(Box::new(RisingWinter::default()))
    }
}

// --- Shared helpers -------------------------------------------------------------------------

/// The boss's scale relative to this folder's tuned constants (1.0 at the shared table's scale).
pub fn scaled(base: f64) -> f64 {
    use crate::common::sizes;
    base * sizes::scale_for(NAME, PHASES[0].key, PHASES[0].size) / PHASES[0].size
}

/// Draws a danger: pale frost while it can still move, deep blue once locked.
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

/// Queue a score at a spot for an attack to tick.
pub fn score(sound: &mut Vec<(P, Playing)>, at: P, s: Score) {
    sound.push((at, Playing::new(s)));
}

/// A single sound now, paid from the danger pool.
pub fn warn_sound(cx: &mut Ctx<'_>, sound_id: &str, at: P, volume: f32, pitch: f32) {
    sound::play(cx.host, cx.level, sound_id, at, volume, pitch, Tier::Danger);
}

/// An ice-shard display prop.
pub fn shard(cx: &mut Ctx<'_>, item: &'static str, at: P, scale: f32, glow: i32) -> Option<Prop> {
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

// --- Presence: the ice shards that circle it, its armor shell, and the cold it radiates -------

const ARRIVE: Score = &[
    hit(0, "entity.polar_bear.warning", 0.55, 4.5),
    hit(0, "block.powder_snow.place", 0.55, 3.5),
    roll(4, "block.snow.break", 0.55, 3.0, 4, 5, 0.05),
    hit(28, "entity.polar_bear.ambient", 0.6, 4.0),
];
const TURN: Score = &[
    hit(0, "entity.polar_bear.warning", 0.45, 5.0),
    roll(0, "block.powder_snow.break", 0.5, 3.5, 5, 7, 0.08),
    roll(4, "entity.polar_bear.growl", 0.5, 3.5, 4, 8, 0.07),
    hit(44, "entity.warden.roar", 0.55, 3.5),
];
const DEATH: Score = &[
    hit(0, "entity.polar_bear.death", 0.5, 5.0),
    hit(0, "block.glass.break", 0.6, 4.0),
    roll(4, "block.snow.break", 0.6, 3.0, 4, 5, -0.05),
    hit(26, "block.powder_snow.break", 0.6, 3.5),
];

#[derive(Default)]
struct Winter {
    shards: Vec<Prop>,
    extra: Vec<Prop>,
    shell: Vec<Prop>,
    spin: f64,
    tick: i32,
    hot: bool,
    spread: f64,
    turn_sound: Option<Playing>,
}

impl Winter {
    fn ensure(&mut self, cx: &mut Ctx<'_>) {
        if !self.shards.is_empty() || self.tick % 10 != 0 {
            return;
        }
        let Some(feet) = cx.position() else { return };
        let glow = if self.hot { 0x33CCFF } else { 0xAADDFF };
        for i in 0..3 {
            let a = i as f64 / 3.0 * std::f64::consts::TAU;
            let at = [
                feet[0] + 1.9 * a.cos(),
                feet[1] + 1.6,
                feet[2] + 1.9 * a.sin(),
            ];
            if let Some(prop) = shard(cx, "minecraft:packed_ice", at, 0.75, glow) {
                self.shards.push(prop);
            }
        }
        self.spread = 1.0;
    }

    fn place(&mut self, cx: &mut Ctx<'_>, radius: f64, lift: f64) {
        let Some(feet) = cx.position() else { return };
        let n = self.shards.len().max(1);
        for (i, prop) in self.shards.iter().enumerate() {
            let a = self.spin + i as f64 / n as f64 * std::f64::consts::TAU;
            let bob = ((self.tick as f64 * 0.15) + i as f64).sin() * 0.12;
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
        // The Ice Armor shell: three blue-ice plates circling close to the hide.
        if !self.shell.is_empty() {
            let m = self.shell.len();
            for (i, prop) in self.shell.iter().enumerate() {
                let a = -self.spin * 1.2 + i as f64 / m as f64 * std::f64::consts::TAU;
                prop.glide(
                    cx.host,
                    [
                        feet[0] + radius * 0.85 * a.cos(),
                        feet[1] + lift * 0.7 + ((self.tick as f64 * 0.2) + i as f64).sin() * 0.08,
                        feet[2] + radius * 0.85 * a.sin(),
                    ],
                    Some([(a.to_degrees() as f32) + 90.0, 0.0]),
                );
            }
        }
    }

    fn sync_shell(&mut self, cx: &mut Ctx<'_>) {
        let on = cold::ice_armor();
        match (on, self.shell.is_empty()) {
            (true, true) => {
                for i in 0..3 {
                    if let Some(feet) = cx.position() {
                        let a = i as f64 / 3.0 * std::f64::consts::TAU;
                        let at = [feet[0] + a.cos(), feet[1] + 1.1, feet[2] + a.sin()];
                        if let Some(prop) = shard(cx, "minecraft:blue_ice", at, 0.85, GLINT as i32) {
                            self.shell.push(prop);
                        }
                    }
                }
            }
            (false, false) => {
                for prop in self.shell.drain(..) {
                    prop.remove(cx.host);
                }
            }
            _ => {}
        }
    }
}

impl Presence for Winter {
    fn arrive(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) {
        self.ensure(cx);
        self.tick = 1;
        let Some(feet) = cx.position() else { return };
        let at = shape::up(feet, 0.1);
        stage::play(
            cx.host,
            cx.dimension,
            stage::Sound::new(shape::up(feet, 1.4), ARRIVE),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(at, 6.0, 16, Look::dust(FROST, 1.7)).trail(Look::of(Pt::Snowflake)),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(at, 4.4, 0.8, 14, 24, Look::of(Pt::Snowflake).spread(0.2, 0.35, 0.2)),
        );
        impact::blast(
            cx.host,
            cx.level,
            Some(cx.entity),
            shape::up(feet, 0.6),
            &Blast {
                radius: 3.0,
                centre: "minecraft:explosion",
                scatter: &[("minecraft:snowflake", 3), ("minecraft:white_ash", 2)],
                sound: "minecraft:block.powder_snow.place",
            },
            Tier::Show,
        );
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, mood: Mood, rng: &mut Rng) {
        // The Long Winter: the cold meter ticks every tick, by phase.
        cold::tick(cx, mood.phase);
        if mood.enraged && !self.hot {
            self.hot = true;
            for prop in self.shards.drain(..) {
                prop.remove(cx.host);
            }
            self.tick = 0;
        }
        self.sync_shell(cx);
        self.ensure(cx);
        self.tick += 1;
        self.spin += if self.hot { 0.2 } else { 0.1 };
        if self.tick % 2 == 0 {
            let radius = (if mood.enraged { 2.2 } else { 1.9 }) * self.spread;
            self.place(cx, radius, 1.6);
        }
        if self.tick % 4 == 0
            && let Some(feet) = cx.position()
        {
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::Snowflake).spread(0.9, 0.5, 0.9).count(1),
                shape::up(feet, 1.2),
                Tier::Ambient,
            );
            if rng.unit() < 0.3 {
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::dust(FROST, 1.1).spread(0.8, 0.4, 0.8).count(1),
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
                    look: Look::of(Pt::Snowflake),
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
            self.place(cx, 1.9 * self.spread, 1.6 + 0.4 * (self.spread - 1.0));
        }
        if t == 38 && self.extra.is_empty() {
            self.hot = true;
            for i in 0..3 {
                let a = i as f64 / 3.0 * std::f64::consts::TAU;
                let spot = [feet[0] + 3.0 * a.cos(), feet[1] + 1.4, feet[2] + 3.0 * a.sin()];
                if let Some(prop) = shard(cx, "minecraft:blue_ice", spot, 0.65, 0x33CCFF) {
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
                    ..SNOW_BLAST
                },
                Tier::Show,
            );
            stage::play(
                cx.host,
                cx.dimension,
                Shockwave::new(at, 12.0, 16, Look::dust(FROST, 1.8)).trail(Look::of(Pt::Snowflake)),
            );
            stage::play(
                cx.host,
                cx.dimension,
                Column::new(at, 9.0, 0.8, 6, 14, Look::of(Pt::WhiteAsh).spread(0.2, 0.4, 0.2)),
            );
        }
    }

    fn death(&mut self, cx: &mut Ctx<'_>, last: bool, rng: &mut Rng) {
        let Some(feet) = cx.position() else { return };
        let at = shape::up(feet, 0.1);
        for prop in self.shards.drain(..) {
            prop.remove(cx.host);
        }
        for prop in self.extra.drain(..) {
            prop.remove(cx.host);
        }
        for prop in self.shell.drain(..) {
            prop.remove(cx.host);
        }
        cold::forget(cx.host);
        stage::play(
            cx.host,
            cx.dimension,
            stage::Sound::new(shape::up(feet, 1.4), DEATH),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(at, 8.0, 0.7, 18, 34, Look::of(Pt::Snowflake).spread(0.2, 0.4, 0.2)),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(at, if last { 11.0 } else { 5.0 }, 18, Look::dust(FROST, 1.8))
                .trail(Look::of(Pt::WhiteAsh)),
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
                    ("minecraft:snowflake", 3),
                    ("minecraft:white_ash", 3),
                    ("minecraft:cloud", 1),
                ],
                sound: "minecraft:entity.polar_bear.death",
            },
            Tier::Show,
        );
        if last {
            Debris::burst(cx.host, cx.dimension, "minecraft:packed_ice", at, 6, 0.5, 0.24, rng);
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for prop in self.shards.drain(..) {
            prop.remove(host);
        }
        for prop in self.extra.drain(..) {
            prop.remove(host);
        }
        for prop in self.shell.drain(..) {
            prop.remove(host);
        }
        cold::forget(host);
    }
}

// --- The phase transition prelude: the winter gathers back -------------------------------------

const PRELUDE_TICKS: i32 = 80;

const RISE: Score = &[
    roll(0, "block.powder_snow.place", 0.55, 4.0, 4, 10, 0.05),
    roll(4, "entity.polar_bear.growl", 0.55, 3.5, 3, 10, 0.06),
    hit(44, "entity.polar_bear.warning", 0.5, 4.5),
    hit(50, "entity.warden.roar", 0.55, 4.0),
];

#[derive(Default)]
struct RisingWinter {
    core: Option<Prop>,
    shards: Vec<Prop>,
    sound: Option<Playing>,
    done: bool,
}

impl Prelude for RisingWinter {
    fn ticks(&self) -> i32 {
        PRELUDE_TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, dimension: &str, level: LevelRef, at: P, t: i32) {
        if t == 0 {
            self.sound = Some(Playing::new(RISE));
            self.core = Prop::spawn(
                host,
                dimension,
                Body::Block("minecraft:packed_ice"),
                shape::up(at, 0.2),
                [0.0, 0.0],
                Pose::block([0.3, 0.3, 0.3]),
                Style::glowing(0xAADDFF).glide(4),
            );
            for i in 0..5 {
                let a = i as f64 / 5.0 * std::f64::consts::TAU;
                let spot = [at[0] + 3.2 * a.cos(), at[1] + 0.3, at[2] + 3.2 * a.sin()];
                if let Some(prop) = plain(host, dimension, "minecraft:blue_ice", spot, 0.35, 0x4D9BFF) {
                    self.shards.push(prop);
                }
            }
            stage::play(
                host,
                dimension,
                Vortex {
                    center: at,
                    radius: 6.2,
                    height: 4.5,
                    ticks: 66,
                    arms: 6,
                    inward: true,
                    look: Look::dust(FROST, 1.4),
                    t: 0,
                },
            );
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, shape::up(at, 1.6))
        {
            self.sound = None;
        }
        let p = (t as f64 / (PRELUDE_TICKS - 14) as f64).min(1.0);
        let eased = shape::ease(p);
        if let Some(prop) = &mut self.core {
            prop.glide(host, shape::up(at, 0.2 + 2.0 * eased), None);
            if t == 2 {
                prop.pose(
                    host,
                    Pose::block([1.6, 1.6 + 1.2 * eased as f32, 1.6]),
                    30,
                    Tier::Show,
                );
            }
        }
        let n = self.shards.len().max(1);
        for (i, prop) in self.shards.iter().enumerate() {
            let a = i as f64 / n as f64 * std::f64::consts::TAU + t as f64 * 0.08;
            let r = 3.2 - 2.2 * eased;
            prop.glide(
                host,
                [at[0] + r * a.cos(), at[1] + 0.3 + 2.0 * eased, at[2] + r * a.sin()],
                Some([(t as f32 * 30.0) + i as f32 * 72.0, 0.0]),
            );
        }
        if t % 3 == 0 && t < PRELUDE_TICKS - 8 {
            let ring = shape::ring(shape::up(at, 0.12), 4.4 * (1.0 - 0.72 * eased) + 0.5, 18, t as f64 * 0.15);
            look::draw(host, level, &Look::dust(FROST, 1.5), &ring, Tier::Show);
            let inner = shape::ring(shape::up(at, 0.12), 2.0 * (1.0 - 0.5 * eased), 12, -t as f64 * 0.2);
            look::draw(host, level, &Look::dust(FREEZE, 1.3), &inner, Tier::Show);
        }
        if t > PRELUDE_TICKS - 22 && t % 4 == 0 {
            look::puff(
                host,
                level,
                &Look::of(Pt::Snowflake).spread(0.8, 0.8, 0.8).count(4),
                shape::up(at, 2.0),
                Tier::Show,
            );
        }
        if t == PRELUDE_TICKS - 10 && !self.done {
            self.done = true;
            impact::flash(host, level, shape::up(at, 2.0), GLINT, Tier::Show);
            stage::play(
                host,
                dimension,
                Shockwave::new(shape::up(at, 0.1), 8.0, 14, Look::dust(FROST, 1.8)).trail(Look::of(Pt::Snowflake)),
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

fn plain(host: &mut dyn ServerHost, dimension: &str, item: &'static str, at: P, scale: f32, glow: i32) -> Option<Prop> {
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
