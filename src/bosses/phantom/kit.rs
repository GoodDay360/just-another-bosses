//! The Night Phantom's own kit: its moonlit palette, its helpers, the three membranes that wheel
//! around it, and the Moonless rite.
//!
//! Its language is dusk blue-violet while a danger is still choosing and pale moon-white once it
//! is locked.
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

use super::{dive, echo, gale, perch, stare, NAME, PHASES};

// The palette.
/// A danger still being aimed: dusk violet-blue.
pub const DUSK: u32 = 0x6C63FF;
/// A danger locked in: pale moon-white.
pub const MOON: u32 = 0xEDEFFF;
/// A shadow on the ground under the hidden Phantom.
pub const SHADE: u32 = 0x2A2140;

pub const AIM: Look = Look::dust(DUSK, 1.5);
pub const LOCKED: Look = Look::dust(MOON, 1.8);
pub const PALETTE: Palette = Palette::new(AIM, LOCKED, LOCK);

/// Ticks a danger stays moon-white before it lands.
pub const LOCK: i32 = 8;

/// How high the Phantom hovers when it comes down low (in reach of a sword, and of a shield).
pub const HOVER: f64 = 2.4;
/// How high it climbs out of reach when it takes back to the dark.
pub const SOAR: f64 = 12.0;

/// The midnight blast of a phantom's dive.
pub const NIGHT_BLAST: Blast = Blast {
    radius: 2.6,
    centre: "minecraft:explosion",
    scatter: &[
        ("minecraft:large_smoke", 3),
        ("minecraft:ash", 2),
        ("minecraft:crit", 1),
    ],
    sound: "minecraft:entity.phantom.swoop",
};

pub struct PhantomKit;

pub static KIT: PhantomKit = PhantomKit;

impl Kit for PhantomKit {
    fn prelude(&self) -> Option<Box<dyn crate::common::phases::Prelude>> {
        Some(Box::new(super::rise::SleeplessSky::new()))
    }

    fn count(&self) -> usize {
        5
    }

    fn config(&self) -> String {
        [dive::CONFIG, stare::CONFIG, echo::CONFIG, perch::CONFIG, gale::CONFIG].join("\n")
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
            0 => Some(Box::new(dive::ShadowDive::start(cx, rng, focus, enraged, k)?)),
            1 => Some(Box::new(stare::SleeplessStare::start(cx, rng, focus, enraged, k)?)),
            2 => Some(Box::new(echo::NightEcho::start(cx, rng, focus, enraged, k)?)),
            3 => Some(Box::new(perch::Perch::start(cx, rng, focus, enraged, k)?)),
            4 => Some(Box::new(gale::WingGale::start(cx, rng, focus, enraged, k)?)),
            _ => None,
        }
    }

    fn presence(&self) -> Box<dyn Presence> {
        Box::new(Wings::default())
    }

    fn rite(&self, at: P) -> Option<Box<dyn RiteShow>> {
        Some(Box::new(Moonless::new(at)))
    }
}

// --- Shared helpers -------------------------------------------------------------------------

/// The boss's scale relative to this folder's tuned constants (1.0 at the shared table's scale).
pub fn scaled(base: f64) -> f64 {
    base * sizes::scale_for(NAME, PHASES[0].key, PHASES[0].size) / PHASES[0].size
}

/// Draws a danger: dusk while it can still move, moon-white once locked.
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

/// The ground under a spot where a strike will land.
pub fn landing(cx: &Ctx<'_>, target: P) -> P {
    cx.ground_below(shape::up(target, 0.5), 2.0, 6.0).unwrap_or(target)
}

/// Hits everyone inside `radius` of `center` (flat, within `height`), falloff from full at the
/// centre to `edge` at the rim. The blow arrives from `from` (a shield facing `from` stops a
/// physical hit).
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

/// Hides the Phantom (into the dark sky).
pub fn vanish(cx: &mut Ctx<'_>) {
    cx.entity.set_invisible(cx.host, true);
}

/// Brings the Phantom back into view.
pub fn reveal(cx: &mut Ctx<'_>) {
    cx.entity.set_invisible(cx.host, false);
}

/// Flies the Phantom to `at` (low, in reach) and makes it visible.
pub fn descend(cx: &mut Ctx<'_>, at: P) {
    reveal(cx);
    cx.entity.teleport_to(cx.host, at, None);
}

/// Sends the Phantom back up into the dark, visible, out of reach. It climbs as high as there
/// is room for (a low ceiling keeps it lower rather than stuffing it into stone).
pub fn soar(cx: &mut Ctx<'_>, from: P) {
    reveal(cx);
    let mut top = from;
    for dy in [SOAR, 9.0, 6.0, 3.0] {
        let p = shape::up(from, dy);
        let box6 = [p[0] - 2.2, p[1] + 0.05, p[2] - 2.2, p[0] + 2.2, p[1] + 2.5, p[2] + 2.2];
        if !cx.level.has_collisions(cx.host, box6).unwrap_or(true) {
            top = p;
            break;
        }
    }
    cx.entity.teleport_to(cx.host, top, None);
    look::puff(
        cx.host,
        cx.level,
        &Look::of(Pt::LargeSmoke).spread(0.8, 0.6, 0.8).speed(0.05).count(16),
        shape::up(from, 0.6),
        Tier::Show,
    );
    look::puff(
        cx.host,
        cx.level,
        &Look::of(Pt::Ash).spread(0.6, 0.4, 0.6).count(10),
        shape::up(from, 0.8),
        Tier::Show,
    );
}

/// Whether the Phantom was hurt since `start_health`: the cue that knocks it from the air when it
/// is low.
pub fn struck(cx: &Ctx<'_>, start_health: f32) -> bool {
    cx.living
        .health(&*cx.host)
        .is_some_and(|health| health < start_health - 0.001)
}

/// Knocks the low Phantom out of the air: it drops to the ground beneath it. Returns where it
/// landed. Callers add their own thud score and set their `Down` phase.
pub fn knock_down(cx: &mut Ctx<'_>, rng: &mut Rng) -> P {
    let from = cx.position().unwrap_or([0.0; 3]);
    let at = cx
        .ground_below(shape::up(from, 0.6), 1.5, 8.0)
        .unwrap_or([from[0], from[1] - HOVER, from[2]]);
    reveal(cx);
    cx.entity.teleport_to(cx.host, shape::up(at, 0.05), None);
    impact::blast(
        cx.host,
        cx.level,
        None,
        shape::up(at, 0.5),
        &Blast {
            radius: 2.2,
            centre: "minecraft:explosion",
            scatter: &[
                ("minecraft:large_smoke", 3),
                ("minecraft:ash", 3),
                ("minecraft:crit", 2),
            ],
            sound: "minecraft:item.mace.smash_ground",
        },
        Tier::Show,
    );
    stage::play(
        cx.host,
        cx.dimension,
        Shockwave::new(shape::up(at, 0.08), 4.0, 9, Look::dust(DUSK, 1.6))
            .trail(Look::of(Pt::Ash)),
    );
    look::puff(
        cx.host,
        cx.level,
        &Look::of(Pt::LargeSmoke).spread(1.2, 0.4, 1.2).speed(0.06).count(20),
        shape::up(at, 0.5),
        Tier::Show,
    );
    Debris::burst(cx.host, cx.dimension, "minecraft:black_wool", shape::up(at, 0.4), 4, 0.4, 0.2, rng);
    at
}

/// Circling dizzy motes over a knocked-down Phantom (the opening).
pub fn daze(cx: &mut Ctx<'_>, left: i32) {
    if left % 3 == 0
        && let Some(feet) = cx.position()
    {
        let ring = shape::ring(shape::up(feet, 1.1), 0.8, 8, left as f64 * 0.3);
        look::draw(
            cx.host,
            cx.level,
            &Look::tinted(Pt::Effect, MOON).sized(1.5),
            &ring,
            Tier::Show,
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Ash).spread(0.7, 0.2, 0.7).count(2),
            shape::up(feet, 0.7),
            Tier::Ambient,
        );
    }
}

/// A membrane prop (one of the Phantom's circling echoes).
pub fn membrane(cx: &mut Ctx<'_>, at: P, scale: f32, glow: i32) -> Option<Prop> {
    Prop::spawn(
        cx.host,
        cx.dimension,
        Body::Item("minecraft:phantom_membrane"),
        at,
        [0.0, 0.0],
        Pose::sized(scale),
        Style::glowing(glow).glide(2),
    )
}

// --- Presence: the membranes that wheel around it ----------------------------------------------

const ARRIVE: Score = &[
    hit(0, "entity.phantom.ambient", 0.6, 4.5),
    hit(0, "entity.phantom.flap", 0.55, 3.5),
    roll(4, "entity.phantom.swoop", 0.7, 3.0, 3, 6, 0.06),
    hit(26, "entity.phantom.swoop", 0.55, 4.0),
];
const TURN: Score = &[
    hit(0, "entity.phantom.ambient", 0.45, 5.0),
    roll(0, "entity.phantom.flap", 0.5, 3.5, 5, 7, 0.08),
    roll(6, "entity.phantom.swoop", 0.65, 3.0, 3, 8, 0.07),
    hit(40, "entity.phantom.swoop", 0.45, 5.0),
    hit(42, "entity.phantom.bite", 0.5, 4.0),
];
const DEATH: Score = &[
    hit(0, "entity.phantom.death", 0.5, 5.0),
    hit(0, "entity.phantom.swoop", 0.55, 4.5),
    roll(4, "entity.phantom.flap", 0.55, 3.0, 4, 6, -0.06),
    hit(28, "entity.phantom.ambient", 0.7, 3.0),
];

#[derive(Default)]
struct Wings {
    props: Vec<Prop>,
    extra: Vec<Prop>,
    spin: f64,
    tick: i32,
    hot: bool,
    spread: f64,
    turn_sound: Option<Playing>,
}

impl Wings {
    fn ensure(&mut self, cx: &mut Ctx<'_>) {
        if !self.props.is_empty() || self.tick % 10 != 0 {
            return;
        }
        let Some(feet) = cx.position() else { return };
        let glow = if self.hot { 0xFF4D6D } else { 0x6C63FF };
        for i in 0..3 {
            let a = i as f64 / 3.0 * std::f64::consts::TAU;
            let at = [
                feet[0] + 2.0 * a.cos(),
                feet[1] + 1.4,
                feet[2] + 2.0 * a.sin(),
            ];
            if let Some(prop) = membrane(cx, at, 1.25, glow) {
                self.props.push(prop);
            }
        }
        self.spread = 1.0;
    }

    fn place(&mut self, cx: &mut Ctx<'_>, radius: f64, lift: f64) {
        let Some(feet) = cx.position() else { return };
        let n = self.props.len();
        for (i, prop) in self.props.iter().enumerate() {
            let a = self.spin + i as f64 / n.max(1) as f64 * std::f64::consts::TAU;
            let bob = ((self.tick as f64 * 0.16) + i as f64).sin() * 0.1;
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
        let m = self.extra.len();
        for (i, prop) in self.extra.iter().enumerate() {
            let a = -self.spin * 1.3 + i as f64 / m.max(1) as f64 * std::f64::consts::TAU;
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

impl Presence for Wings {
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
            Shockwave::new(at, 6.5, 16, Look::dust(DUSK, 1.7)).trail(Look::of(Pt::Ash)),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(
                at,
                4.2,
                0.7,
                12,
                18,
                Look::of(Pt::Ash).spread(0.25, 0.35, 0.25),
            ),
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::LargeSmoke).spread(1.2, 0.5, 1.2).count(22),
            shape::up(feet, 0.8),
            Tier::Show,
        );
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, mood: Mood, rng: &mut Rng) {
        self.ensure(cx);
        self.tick += 1;
        self.spin += if mood.enraged { 0.22 } else { 0.11 };
        if self.tick % 2 == 0 {
            let radius = (if mood.enraged { 2.4 } else { 2.0 }) * self.spread;
            self.place(cx, radius, 1.4);
        }
        if self.tick % 4 == 0
            && let Some(feet) = cx.position()
        {
            look::puff(
                cx.host,
                cx.level,
                &Look::dust(DUSK, 1.2).spread(0.9, 0.5, 0.9).count(1),
                shape::up(feet, 0.8),
                Tier::Ambient,
            );
            if rng.unit() < 0.4 {
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Ash).spread(0.8, 0.5, 0.8).count(2),
                    shape::up(feet, 1.0),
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
                    radius: 9.0,
                    height: 5.0,
                    ticks: 40,
                    arms: 6,
                    inward: true,
                    look: Look::of(Pt::Ash),
                    t: 0,
                },
            );
        }
        if let Some(playing) = &mut self.turn_sound
            && !playing.tick(cx.host, cx.level, shape::up(feet, 1.2))
        {
            self.turn_sound = None;
        }
        self.spin += 0.3;
        self.tick += 1;
        if t < 40 {
            self.spread = 1.0 + 2.4 * shape::ease_out(t as f64 / 28.0);
        } else {
            self.spread = 1.0 + 2.4 * (1.0 - shape::ease_in((t - 40) as f64 / 6.0));
        }
        if t % 2 == 0 {
            self.place(cx, 2.0 * self.spread, 1.4 + 0.4 * (self.spread - 1.0));
        }
        if t % 3 == 0 {
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::Ash).spread(1.0 * self.spread, 0.8, 1.0 * self.spread).count(8),
                shape::up(feet, 1.4),
                Tier::Show,
            );
        }
        if t == 40 && self.extra.is_empty() {
            // Its second wind: three crimson-eyed echoes join the wheel.
            self.hot = true;
            for i in 0..3 {
                let a = i as f64 / 3.0 * std::f64::consts::TAU;
                let spot = [
                    feet[0] + 3.2 * a.cos(),
                    feet[1] + 1.1,
                    feet[2] + 3.2 * a.sin(),
                ];
                if let Some(prop) = membrane(cx, spot, 1.0, 0xFF4D6D) {
                    self.extra.push(prop);
                }
            }
            self.place(cx, 2.4, 1.4);
        }
        if t == 42 {
            impact::flash(cx.host, cx.level, shape::up(feet, 1.4), MOON, Tier::Show);
            impact::blast(
                cx.host,
                cx.level,
                Some(cx.entity),
                shape::up(feet, 1.0),
                &Blast {
                    radius: 5.5,
                    centre: "minecraft:explosion_emitter",
                    ..NIGHT_BLAST
                },
                Tier::Show,
            );
            stage::play(
                cx.host,
                cx.dimension,
                Shockwave::new(at, 13.0, 16, Look::dust(DUSK, 1.8)).trail(Look::of(Pt::Ash)),
            );
            stage::play(
                cx.host,
                cx.dimension,
                Column::new(
                    at,
                    10.0,
                    0.8,
                    6,
                    14,
                    Look::of(Pt::LargeSmoke).spread(0.2, 0.4, 0.2),
                ),
            );
        }
    }

    fn death(&mut self, cx: &mut Ctx<'_>, last: bool, rng: &mut Rng) {
        let Some(feet) = cx.position() else { return };
        let at = shape::up(feet, 0.1);
        for prop in self.extra.drain(..) {
            if let Some(from) = prop.position(&*cx.host) {
                let v = [rng.range(-0.15, 0.15), 0.25, rng.range(-0.15, 0.15)];
                Debris::fling(cx.host, cx.dimension, "minecraft:black_wool", from, v, at[1], 0.22, rng);
            }
            prop.remove(cx.host);
        }
        for prop in self.props.drain(..) {
            prop.remove(cx.host);
        }
        stage::play(
            cx.host,
            cx.dimension,
            stage::Sound::new(shape::up(feet, 1.4), DEATH),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Rain {
                center: shape::up(feet, 0.5),
                radius: 5.0,
                height: 7.0,
                rate: 6,
                ticks: if last { 80 } else { 50 },
                look: Look::of(Pt::Ash).count(2),
                t: 0,
            },
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(
                at,
                8.0,
                0.7,
                18,
                32,
                Look::of(Pt::LargeSmoke).spread(0.2, 0.4, 0.2),
            ),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(at, if last { 11.0 } else { 6.0 }, 18, Look::dust(DUSK, 1.8))
                .trail(Look::of(Pt::Ash)),
        );
        impact::blast(
            cx.host,
            cx.level,
            None,
            shape::up(feet, 1.2),
            &Blast {
                radius: if last { 5.0 } else { 3.0 },
                centre: "minecraft:explosion",
                scatter: &[
                    ("minecraft:large_smoke", 3),
                    ("minecraft:ash", 3),
                    ("minecraft:crit", 1),
                ],
                sound: "minecraft:entity.phantom.death",
            },
            Tier::Show,
        );
        if last {
            Debris::burst(cx.host, cx.dimension, "minecraft:black_wool", shape::up(feet, 0.5), 6, 0.5, 0.22, rng);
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

// --- The rite: the Moonless ---------------------------------------------------------------------

const RITE_TICKS: i32 = 110;

const RITE_OPEN: Score = &[
    hit(0, "entity.phantom.ambient", 0.6, 4.0),
    roll(0, "entity.phantom.flap", 0.5, 3.5, 5, 8, 0.05),
    hit(10, "item.goat_horn.sound.1", 0.55, 3.5),
];
const RITE_GATHER: Score = &[
    roll(0, "entity.phantom.swoop", 0.7, 3.0, 4, 8, 0.05),
    roll(12, "entity.phantom.flap", 0.55, 3.0, 4, 8, 0.08),
];
const RITE_FINALE: Score = &[
    hit(0, "entity.phantom.swoop", 0.5, 5.0),
    hit(0, "item.goat_horn.sound.7", 0.5, 4.5),
    hit(0, "entity.generic.explode", 0.55, 4.0),
    roll(4, "entity.phantom.ambient", 0.6, 3.0, 3, 6, -0.05),
];

struct Moonless {
    at: P,
    core: Option<Prop>,
    shards: Vec<Prop>,
    sound: Option<Playing>,
}

impl Moonless {
    fn new(at: P) -> Self {
        Self {
            at: [at[0], at[1] - 0.6, at[2]],
            core: None,
            shards: Vec::new(),
            sound: None,
        }
    }

    fn center(&self) -> P {
        shape::up(self.at, 2.2)
    }
}

impl RiteShow for Moonless {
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
                Body::Item("minecraft:phantom_membrane"),
                shape::up(at, 0.4),
                [0.0, 0.0],
                Pose::sized(0.3),
                Style::glowing(0xEDEFFF).glide(3),
            );
            for i in 0..6 {
                let a = i as f64 / 6.0 * std::f64::consts::TAU;
                let spot = [at[0] + 3.2 * a.cos(), at[1] + 0.2, at[2] + 3.2 * a.sin()];
                if let Some(prop) = Prop::spawn(
                    host,
                    dimension,
                    Body::Block("minecraft:black_wool"),
                    spot,
                    [0.0, 0.0],
                    Pose::block([0.4, 0.4, 0.4]),
                    Style::glowing(0x6C63FF).glide(2),
                ) {
                    self.shards.push(prop);
                }
            }
            stage::play(
                host,
                dimension,
                Column::new(at, 5.0, 0.7, 20, 36, Look::of(Pt::Ash).spread(0.2, 0.35, 0.2)),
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
                    radius: 6.5,
                    height: 4.5,
                    ticks: 54,
                    arms: 6,
                    inward: true,
                    look: Look::dust(DUSK, 1.4),
                    t: 0,
                },
            );
            stage::play(
                host,
                dimension,
                Rain {
                    center: shape::up(at, 0.5),
                    radius: 5.5,
                    height: 7.0,
                    rate: 3,
                    ticks: 80,
                    look: Look::of(Pt::Ash).count(1),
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
            let a = i as f64 / n as f64 * std::f64::consts::TAU + t as f64 * 0.05;
            let r = 3.2 - 1.5 * eased;
            prop.glide(
                host,
                [at[0] + r * a.cos(), at[1] + 0.2 + 1.6 * eased, at[2] + r * a.sin()],
                Some([(t as f32 * 25.0) + i as f32 * 60.0, 0.0]),
            );
        }
        if t % 3 == 0 && t < RITE_TICKS - 10 {
            let ring = shape::ring(shape::up(at, 0.12), 4.2 * (1.0 - 0.7 * eased) + 0.5, 18, t as f64 * 0.15);
            look::draw(host, level, &Look::dust(DUSK, 1.5), &ring, Tier::Show);
            let inner = shape::ring(shape::up(center, 0.0), 2.0 * (1.0 - 0.5 * eased), 12, -t as f64 * 0.2);
            look::draw(host, level, &Look::dust(MOON, 1.3), &inner, Tier::Show);
        }
        if t > RITE_TICKS - 24 && t % 4 == 0 {
            look::puff(
                host,
                level,
                &Look::dust(MOON, 2.0).spread(0.7, 0.7, 0.7).count(5),
                center,
                Tier::Show,
            );
            if rng.unit() < 0.5 {
                sound::play(host, level, "entity.phantom.ambient", center, 2.0, 0.7, Tier::Show);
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
            stage::play(host, dimension, stage::Keyframed::new(prop, vec![(10, Pose::block([0.01, 0.01, 0.01]))], 0));
        }
        impact::flash(host, level, center, MOON, Tier::Show);
        impact::blast(
            host,
            level,
            None,
            shape::up(at, 0.8),
            &Blast {
                radius: 5.5,
                centre: "minecraft:explosion_emitter",
                ..NIGHT_BLAST
            },
            Tier::Show,
        );
        stage::play(host, dimension, stage::Sound::new(center, RITE_FINALE));
        stage::play(
            host,
            dimension,
            Column::new(at, 12.0, 0.8, 6, 16, Look::of(Pt::Ash).spread(0.3, 0.5, 0.3)),
        );
        stage::play(
            host,
            dimension,
            Shockwave::new(at, 9.5, 18, Look::dust(DUSK, 1.8)).trail(Look::of(Pt::LargeSmoke)),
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
