//! The Drowned Captain's own kit: its brine-green and brass palette, its helpers, the shells that
//! circle it, and the wake it leaves.
use mod_api::{EntityRef, ServerHost};

use crate::common::boss::{Attack, Ctx};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit};
use crate::common::cine::stage::{self, Column, Debris, Shockwave, Vortex};
use crate::common::cine::tell::Palette;
use crate::common::kit::{Kit, Mood, Presence};
use crate::common::rng::Rng;
use crate::common::sizes;

use super::{anchor, bilge, mines, trident, undertow, NAME, PHASES};

// The palette.
/// A danger still being aimed: brine green.
pub const BRINE: u32 = 0x4FC27A;
/// A danger locked in: brass gold (the trident's metal).
pub const BRASS: u32 = 0xFFC24A;
/// Quiet water-light for wakes and hints.
pub const DEPTH: u32 = 0x2A6E64;

pub const AIM: Look = Look::dust(BRINE, 1.5);
pub const LOCKED: Look = Look::dust(BRASS, 1.8);
pub const PALETTE: Palette = Palette::new(AIM, LOCKED, LOCK);

/// Ticks a danger stays brass before it lands.
pub const LOCK: i32 = 7;

/// A brine blast of the Captain's magic.
pub const BRINE_BLAST: Blast = Blast {
    radius: 2.6,
    centre: "minecraft:explosion",
    scatter: &[
        ("minecraft:splash", 3),
        ("minecraft:bubble", 2),
        ("minecraft:large_smoke", 1),
    ],
    sound: "minecraft:entity.drowned.shoot",
};

pub struct CaptainKit;

pub static KIT: CaptainKit = CaptainKit;

impl Kit for CaptainKit {
    fn prelude(&self) -> Option<Box<dyn crate::common::phases::Prelude>> {
        Some(Box::new(super::rise::SunkenAdmiral::new()))
    }

    fn rite(&self, at: [f64; 3]) -> Option<Box<dyn crate::common::kit::RiteShow>> {
        Some(super::rite::fleet_answers(at))
    }

    fn count(&self) -> usize {
        5
    }

    fn config(&self) -> String {
        [anchor::CONFIG, undertow::CONFIG, trident::CONFIG, bilge::CONFIG, mines::CONFIG].join("\n")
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
            0 => Some(Box::new(anchor::AnchorToss::start(cx, rng, focus, enraged, k)?)),
            1 => Some(Box::new(undertow::UndertowPull::start(cx, rng, focus, enraged, k)?)),
            2 => Some(Box::new(trident::TridentReturn::start(cx, rng, focus, enraged, k)?)),
            3 => Some(Box::new(bilge::BilgeBurst::start(cx, rng, focus, enraged, k)?)),
            4 => Some(Box::new(mines::BarnacleMines::start(cx, rng, focus, enraged, k)?)),
            _ => None,
        }
    }

    fn presence(&self) -> Box<dyn Presence> {
        Box::new(Wake::default())
    }
}

// --- Shared helpers -------------------------------------------------------------------------

/// The boss's scale relative to this folder's tuned constants (1.0 at the shared table's scale).
pub fn scaled(base: f64) -> f64 {
    base * sizes::scale_for(NAME, PHASES[0].key, PHASES[0].size) / PHASES[0].size
}

/// Draws a danger: brine green while it can still move, brass once locked.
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

/// Queue a score at a spot for an attack to tick.
pub fn score(sound: &mut Vec<(P, Playing)>, at: P, s: Score) {
    sound.push((at, Playing::new(s)));
}

/// A single sound now, paid from the danger pool.
pub fn warn_sound(cx: &mut Ctx<'_>, sound_id: &str, at: P, volume: f32, pitch: f32) {
    sound::play(cx.host, cx.level, sound_id, at, volume, pitch, Tier::Danger);
}

/// A shimmering sea-shell prop (one of the two that circle the Captain).
pub fn shell(cx: &mut Ctx<'_>, at: P, scale: f32, glow: i32) -> Option<Prop> {
    Prop::spawn(
        cx.host,
        cx.dimension,
        Body::Item("minecraft:nautilus_shell"),
        at,
        [0.0, 0.0],
        Pose::sized(scale),
        Style::glowing(glow).glide(2),
    )
}

// --- Presence: the shells that circle it --------------------------------------------------------

const ARRIVE: Score = &[
    hit(0, "entity.drowned.ambient", 0.55, 4.5),
    hit(0, "entity.drowned.shoot", 0.8, 3.0),
    // wake roll
    crate::common::cine::sound::roll(4, "block.bubble_column.upwards_inside", 0.6, 3.0, 4, 5, 0.05),
    hit(26, "item.trident.riptide_2", 0.7, 3.5),
];
const TURN: Score = &[
    hit(0, "entity.drowned.ambient_water", 0.45, 5.0),
    crate::common::cine::sound::roll(0, "block.bubble_column.whirlpool_inside", 0.55, 3.5, 4, 8, 0.07),
    crate::common::cine::sound::roll(4, "entity.drowned.shoot", 0.6, 3.0, 3, 8, 0.07),
    hit(40, "entity.drowned.hurt", 0.45, 4.5),
];
const DEATH: Score = &[
    hit(0, "entity.drowned.death", 0.5, 5.0),
    hit(0, "item.trident.riptide_2", 0.6, 4.0),
    crate::common::cine::sound::roll(4, "block.bubble_column.upwards_inside", 0.6, 3.0, 4, 5, -0.06),
    hit(26, "block.glass.break", 0.8, 3.0),
];

#[derive(Default)]
struct Wake {
    props: Vec<Prop>,
    extra: Vec<Prop>,
    spin: f64,
    tick: i32,
    hot: bool,
    spread: f64,
    turn_sound: Option<Playing>,
}

impl Wake {
    fn ensure(&mut self, cx: &mut Ctx<'_>) {
        if !self.props.is_empty() || self.tick % 10 != 0 {
            return;
        }
        let Some(feet) = cx.position() else { return };
        let glow = if self.hot { 0xFF8A4A } else { 0x4FC27A };
        for i in 0..2 {
            let a = i as f64 * std::f64::consts::PI + self.spin;
            let at = [
                feet[0] + 0.9 * a.cos(),
                feet[1] + 1.6,
                feet[2] + 0.9 * a.sin(),
            ];
            if let Some(prop) = shell(cx, at, 0.65, glow) {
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
            let bob = ((self.tick as f64 * 0.16) + i as f64).sin() * 0.08;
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
                    feet[1] + lift * 0.85,
                    feet[2] + radius * 1.6 * a.sin(),
                ],
                None,
            );
        }
    }
}

impl Presence for Wake {
    fn arrive(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) {
        self.ensure(cx);
        self.tick = 1;
        let Some(feet) = cx.position() else { return };
        let at = shape::up(feet, 0.1);
        stage::play(
            cx.host,
            cx.dimension,
            stage::Sound::new(shape::up(feet, 1.2), ARRIVE),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(at, 5.0, 14, Look::dust(BRINE, 1.7)).trail(Look::of(Pt::Splash)),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(at, 3.6, 0.5, 12, 20, Look::of(Pt::Bubble).spread(0.15, 0.3, 0.15)),
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::LargeSmoke).spread(0.6, 0.4, 0.6).count(18),
            shape::up(feet, 0.5),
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
        self.spin += if self.hot { 0.24 } else { 0.12 };
        if self.tick % 2 == 0 {
            let radius = (if mood.enraged { 1.2 } else { 0.9 }) * self.spread;
            self.place(cx, radius, 1.6);
        }
        if self.tick % 4 == 0
            && let Some(feet) = cx.position()
        {
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::Bubble).spread(0.35, 0.25, 0.35).count(1),
                shape::up(feet, 0.4),
                Tier::Ambient,
            );
            if rng.unit() < 0.3 {
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::dust(BRINE, 1.1).spread(0.3, 0.25, 0.3).count(1),
                    shape::up(feet, 0.9),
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
                    radius: 7.0,
                    height: 3.5,
                    ticks: 38,
                    arms: 6,
                    inward: true,
                    look: Look::of(Pt::Bubble),
                    t: 0,
                },
            );
        }
        if let Some(playing) = &mut self.turn_sound
            && !playing.tick(cx.host, cx.level, shape::up(feet, 1.0))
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
            self.place(cx, 0.9 * self.spread, 1.6 + 0.3 * (self.spread - 1.0));
        }
        if t == 36 && self.extra.is_empty() {
            self.hot = true;
            for i in 0..2 {
                let a = i as f64 * std::f64::consts::PI;
                let spot = [feet[0] + 1.6 * a.cos(), feet[1] + 1.2, feet[2] + 1.6 * a.sin()];
                if let Some(prop) = shell(cx, spot, 0.5, 0xFF8A4A) {
                    self.extra.push(prop);
                }
            }
        }
        if t == 38 {
            impact::flash(cx.host, cx.level, shape::up(feet, 1.1), BRASS, Tier::Show);
            impact::blast(
                cx.host,
                cx.level,
                Some(cx.entity),
                shape::up(feet, 0.8),
                &Blast {
                    radius: 4.5,
                    centre: "minecraft:explosion_emitter",
                    ..BRINE_BLAST
                },
                Tier::Show,
            );
            stage::play(
                cx.host,
                cx.dimension,
                Shockwave::new(at, 9.0, 14, Look::dust(BRINE, 1.7)).trail(Look::of(Pt::Splash)),
            );
            stage::play(
                cx.host,
                cx.dimension,
                Column::new(at, 6.0, 0.6, 5, 12, Look::of(Pt::Bubble).spread(0.15, 0.35, 0.15)),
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
            stage::Sound::new(shape::up(feet, 1.2), DEATH),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(at, 6.5, 0.6, 16, 28, Look::of(Pt::Bubble).spread(0.2, 0.4, 0.2)),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(at, if last { 8.5 } else { 4.5 }, 16, Look::dust(BRINE, 1.7))
                .trail(Look::of(Pt::Splash)),
        );
        impact::blast(
            cx.host,
            cx.level,
            None,
            shape::up(feet, 0.9),
            &Blast {
                radius: if last { 4.0 } else { 2.2 },
                centre: "minecraft:explosion",
                scatter: &[
                    ("minecraft:splash", 3),
                    ("minecraft:bubble", 2),
                    ("minecraft:large_smoke", 1),
                ],
                sound: "minecraft:entity.drowned.death",
            },
            Tier::Show,
        );
        if last {
            Debris::burst(cx.host, cx.dimension, "minecraft:prismarine_bricks", shape::up(feet, 0.5), 5, 0.45, 0.18, rng);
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
