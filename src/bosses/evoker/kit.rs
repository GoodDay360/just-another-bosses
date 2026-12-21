//! The Rift Evoker's own kit: its palette, its six rune-and-fang spells, its totem's presence,
//! the silence where the rite carries on, and the Well of Words its rite opens.
//!
//! Its language is jade light while a spell is still choosing, bone-white once it is locked.
use mod_api::{ActiveEffect, EntityRef, LevelRef, ServerHost};

use crate::common::boss::{Attack, Ctx};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Shockwave, Vortex};
use crate::common::cine::tell;
use crate::common::kit::{Kit, Mood, Presence, RiteShow};
use crate::common::phases::Prelude;
use crate::common::rng::Rng;
use crate::common::sizes;

use super::{chase, leap, ring, runes, spiral, wololo, NAME, PHASES};

// The palette.
/// A danger still being aimed: jade.
pub const JADE: u32 = 0x2FD3A0;
/// A danger locked in: bone white.
pub const BONE: u32 = 0xFFF2C2;
/// Grey dust of a spell silenced mid-cast.
pub const ASH: u32 = 0x8A8F8C;

pub const AIM: Look = Look::dust(JADE, 1.5);
pub const LOCKED: Look = Look::dust(BONE, 1.8);
pub const PALETTE: crate::common::cine::tell::Palette =
    crate::common::cine::tell::Palette::new(AIM, LOCKED, LOCK);

/// Ticks a danger stays bone-white before it lands.
pub const LOCK: i32 = 9;

/// The bone burst of a fang strike.
pub const FANG_BLAST: Blast = Blast {
    radius: 2.2,
    centre: "minecraft:explosion",
    scatter: &[
        ("minecraft:crit", 3),
        ("minecraft:enchanted_hit", 2),
        ("minecraft:large_smoke", 1),
    ],
    sound: "minecraft:item.mace.smash_ground",
};

pub struct EvokerKit;

pub static KIT: EvokerKit = EvokerKit;

impl Kit for EvokerKit {
    fn count(&self) -> usize {
        6
    }

    fn config(&self) -> String {
        [
            runes::CONFIG,
            chase::CONFIG,
            leap::CONFIG,
            wololo::CONFIG,
            ring::CONFIG,
            spiral::CONFIG,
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
            0 => Some(Box::new(runes::SpokenRunes::start(cx, rng, focus, enraged, k)?)),
            1 => Some(Box::new(chase::FangChase::start(cx, rng, focus, enraged, k)?)),
            2 => Some(Box::new(leap::TotemLeap::start(cx, rng, focus, enraged, k)?)),
            3 => Some(Box::new(wololo::Wololo::start(cx, rng, focus, enraged, k)?)),
            4 => Some(Box::new(ring::FangRing::start(cx, rng, focus, enraged, k)?)),
            5 => Some(Box::new(spiral::RiteUnbound::start(cx, rng, focus, enraged, k)?)),
            _ => None,
        }
    }

    fn presence(&self) -> Box<dyn Presence> {
        Box::new(Halo::default())
    }

    fn prelude(&self) -> Option<Box<dyn Prelude>> {
        Some(Box::new(SecondWord::default()))
    }

    fn rite(&self, at: P) -> Option<Box<dyn RiteShow>> {
        Some(Box::new(UnspokenRite::new(at)))
    }
}

// --- Shared helpers -------------------------------------------------------------------------

/// The boss's scale relative to this folder's tuned constants (1.0 at the shared table's scale).
pub fn scaled(base: f64) -> f64 {
    base * sizes::scale_for(NAME, PHASES[0].key, PHASES[0].size) / PHASES[0].size
}

/// Draws a danger: jade while it can still move, bone-white once locked.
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

/// A rune glyph: outer circle, inner ring growing to meet it, and four glyph ticks inside.
pub fn rune_points(at: P, radius: f64, left: i32, total: i32) -> Vec<P> {
    let mut points = mark_points(at, radius, left, total);
    let ground = shape::up(at, 0.12);
    for i in 0..4 {
        let a = i as f64 * std::f64::consts::FRAC_PI_2 + 0.4;
        points.push([
            ground[0] + radius * 0.55 * a.cos(),
            ground[1],
            ground[2] + radius * 0.55 * a.sin(),
        ]);
        points.push([
            ground[0] + radius * 0.28 * a.cos(),
            ground[1],
            ground[2] + radius * 0.28 * a.sin(),
        ]);
    }
    points
}

/// The ground under a spot where a spell will land.
pub fn landing(cx: &Ctx<'_>, target: P) -> P {
    cx.ground_below(shape::up(target, 0.5), 2.0, 6.0).unwrap_or(target)
}

/// Wind-up length: `least` plus up to `jitter`, sometimes (`hold`) held 10-20 ticks longer.
pub fn windup(rng: &mut Rng, least: i32, jitter: i32, hold: f64) -> i32 {
    tell::windup(rng, least, jitter, hold)
}

/// Hits everyone inside `radius` of `center` (flat, within `height` above the centre's floor),
/// falloff from full at the centre to `edge` at the rim, the blow arriving from `from` so a
/// raised shield facing `from` stops a physical hit.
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

/// Puts vanilla effects on `victims`: each `(effect, ticks, amplifier)`.
pub fn hex(cx: &mut Ctx<'_>, victims: &[EntityRef], effects: &[(&str, i32, i32)]) {
    for &(name, ticks, amplifier) in effects {
        let Some(key) = cx.host.effect_key(name) else {
            continue;
        };
        let active = ActiveEffect::new(key, ticks.max(1), amplifier, false, true, true);
        for &entity in victims {
            if let Some(living) = cx.host.living(entity) {
                living.add_effect(cx.host, &active);
            }
        }
    }
}

/// Whether the straight line from `from` to `to` is clear of solid blocks (checked in short
/// steps with a small box). Cover the word: walls and pillars stop the Evoker's spells.
pub fn clear_line(cx: &Ctx<'_>, from: P, to: P) -> bool {
    let delta = shape::sub(to, from);
    let len = shape::len(delta);
    if len < 0.3 {
        return true;
    }
    let steps = (len / 1.0).ceil() as i32;
    for i in 1..steps {
        let k = i as f64 / steps as f64;
        let p = shape::lerp(from, to, k);
        let h = 0.12;
        if cx
            .level
            .has_collisions(
                cx.host,
                [p[0] - h, p[1] - h, p[2] - h, p[0] + h, p[1] + h, p[2] + h],
            )
            .unwrap_or(false)
        {
            return false;
        }
    }
    true
}

/// Queue a score at a spot for an attack to tick.
pub fn score(sound: &mut Vec<(P, Playing)>, at: P, s: Score) {
    sound.push((at, Playing::new(s)));
}

/// A totem display prop at `at`.
pub fn totem_prop(cx: &mut Ctx<'_>, at: P, scale: f32, hot: bool) -> Option<Prop> {
    let glow = if hot { 0xFFAA00 } else { 0x55FF88 };
    Prop::spawn(
        cx.host,
        cx.dimension,
        Body::Item("minecraft:totem_of_undying"),
        at,
        [0.0, 0.0],
        Pose::sized(scale),
        Style::glowing(glow).glide(2),
    )
}

// --- Presence: the totem that circles it -----------------------------------------------------

const ARRIVE: Score = &[
    hit(0, "entity.evoker.ambient", 0.6, 4.0),
    hit(0, "block.beacon.activate", 0.6, 3.0),
    roll(4, "entity.evoker.cast_spell", 0.55, 3.0, 3, 5, 0.08),
    hit(24, "block.end_portal_frame.fill", 0.5, 3.0),
];
const TURN: Score = &[
    hit(0, "entity.evoker.prepare_wololo", 0.5, 4.5),
    roll(0, "block.respawn_anchor.charge", 0.5, 3.0, 5, 8, 0.12),
    hit(40, "entity.evoker.prepare_attack", 0.5, 4.0),
    hit(44, "block.beacon.deactivate", 0.5, 4.0),
    hit(46, "entity.evoker.cast_spell", 0.5, 4.0),
];
const DEATH: Score = &[
    hit(0, "entity.evoker.death", 0.5, 4.0),
    hit(0, "block.beacon.deactivate", 0.5, 4.0),
    roll(6, "entity.evoker.cast_spell", 0.6, 2.5, 4, 6, -0.06),
    hit(30, "item.totem.use", 0.6, 3.0),
];

#[derive(Default)]
struct Halo {
    totem: Option<Prop>,
    extra: Vec<Prop>,
    spin: f64,
    tick: i32,
    hot: bool,
    spread: f64,
    turn_sound: Option<Playing>,
}

impl Halo {
    fn ensure(&mut self, cx: &mut Ctx<'_>) {
        if self.totem.is_some() || self.tick % 10 != 0 {
            return;
        }
        let Some(feet) = cx.position() else { return };
        let size = scaled(1.0);
        let at = shape::up(feet, 1.8 * size);
        self.totem = totem_prop(cx, at, (1.1 * size) as f32, self.hot);
        self.spread = 1.0;
    }

    fn place(&mut self, cx: &mut Ctx<'_>, radius: f64, lift: f64) {
        let Some(feet) = cx.position() else { return };
        let size = scaled(1.0);
        let n = 1 + self.extra.len();
        for i in 0..n {
            let a = self.spin + i as f64 / n as f64 * std::f64::consts::TAU;
            let bob = ((self.tick as f64 * 0.15) + i as f64).sin() * 0.08 * size;
            let at = [
                feet[0] + radius * a.cos(),
                feet[1] + lift + bob,
                feet[2] + radius * a.sin(),
            ];
            if i == 0 {
                if let Some(prop) = &self.totem {
                    prop.glide(cx.host, at, None);
                }
            } else if let Some(prop) = self.extra.get(i - 1) {
                prop.glide(cx.host, at, None);
            }
        }
    }
}

impl Presence for Halo {
    fn arrive(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) {
        self.ensure(cx);
        self.tick = 1;
        let Some(feet) = cx.position() else { return };
        let size = scaled(1.0);
        let at = shape::up(feet, 0.1);
        stage::play(
            cx.host,
            cx.dimension,
            stage::Sound::new(shape::up(feet, 1.4 * size), ARRIVE),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(at, 6.0 * size, 16, Look::dust(JADE, 1.7)).trail(Look::of(Pt::Enchant)),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(
                at,
                3.6 * size,
                0.6 * size,
                10,
                16,
                Look::of(Pt::Enchant).spread(0.2, 0.3, 0.2),
            ),
        );
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, mood: Mood, rng: &mut Rng) {
        self.ensure(cx);
        self.tick += 1;
        let speed = if mood.enraged { 0.2 } else { 0.1 };
        self.spin += speed;
        let size = mood.size;
        if self.tick % 2 == 0 {
            let radius = (if mood.enraged { 1.9 } else { 1.5 }) * size * self.spread;
            self.place(cx, radius, 1.8 * size);
        }
        if self.tick % 4 == 0
            && let Some(feet) = cx.position()
        {
            let body = shape::up(feet, 1.0 * size);
            look::puff(
                cx.host,
                cx.level,
                &Look::dust(JADE, 1.2).spread(0.45 * size, 0.5, 0.45 * size).count(1),
                body,
                Tier::Ambient,
            );
            if rng.unit() < 0.3 {
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Enchant).spread(0.5, 0.6, 0.5).count(2),
                    shape::up(body, 0.9 * size),
                    Tier::Ambient,
                );
            }
        }
    }

    fn enrage_ticks(&self) -> i32 {
        54
    }

    fn enrage(&mut self, cx: &mut Ctx<'_>, t: i32, rng: &mut Rng) {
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
                    radius: 8.0 * size,
                    height: 5.0 * size,
                    ticks: 40,
                    arms: 6,
                    inward: true,
                    look: Look::of(Pt::Enchant),
                    t: 0,
                },
            );
        }
        if let Some(playing) = &mut self.turn_sound
            && !playing.tick(cx.host, cx.level, shape::up(feet, 1.2 * size))
        {
            self.turn_sound = None;
        }
        self.spin += 0.32;
        self.tick += 1;
        if t < 42 {
            self.spread = 1.0 + 2.6 * shape::ease_out(t as f64 / 28.0);
        } else {
            self.spread = 1.0 + 2.6 * (1.0 - shape::ease_in((t - 42) as f64 / 6.0));
        }
        if t % 2 == 0 {
            self.place(cx, 1.5 * size * self.spread, 1.8 * size + 0.4 * (self.spread - 1.0));
        }
        if t % 3 == 0 {
            look::puff(
                cx.host,
                cx.level,
                &Look::dust(JADE, 1.5).spread(0.8 * self.spread, 0.6, 0.8 * self.spread).count(8),
                shape::up(feet, 1.6 * size),
                Tier::Show,
            );
        }
        if t == 42 && self.extra.is_empty() {
            // Its second wind: the totem splits into three circling echoes.
            for i in 0..3 {
                let a = i as f64 / 3.0 * std::f64::consts::TAU;
                let spot = [
                    feet[0] + 2.0 * size * a.cos(),
                    feet[1] + 1.8 * size,
                    feet[2] + 2.0 * size * a.sin(),
                ];
                self.hot = true;
                if let Some(prop) = totem_prop(cx, spot, (0.8 * size) as f32, true) {
                    self.extra.push(prop);
                }
            }
            self.place(cx, 1.9 * size, 1.8 * size);
        }
        if t == 44 {
            impact::flash(cx.host, cx.level, shape::up(feet, 1.6 * size), BONE, Tier::Show);
            impact::blast(
                cx.host,
                cx.level,
                Some(cx.entity),
                shape::up(feet, 1.0),
                &Blast {
                    radius: 5.0,
                    centre: "minecraft:explosion_emitter",
                    ..FANG_BLAST
                },
                Tier::Show,
            );
            stage::play(
                cx.host,
                cx.dimension,
                Shockwave::new(at, 12.0 * size, 16, Look::dust(JADE, 1.8))
                    .trail(Look::of(Pt::Enchant)),
            );
            stage::play(
                cx.host,
                cx.dimension,
                Column::new(
                    at,
                    9.0 * size,
                    0.8 * size,
                    6,
                    14,
                    Look::of(Pt::SoulFlame).spread(0.2, 0.4, 0.2),
                ),
            );
        }
        let _ = rng;
    }

    fn death(&mut self, cx: &mut Ctx<'_>, last: bool, rng: &mut Rng) {
        let Some(feet) = cx.position() else { return };
        let size = scaled(1.0);
        let at = shape::up(feet, 0.1);
        for prop in self.extra.drain(..) {
            if let Some(from) = prop.position(&*cx.host) {
                let v = [rng.range(-0.15, 0.15), 0.25, rng.range(-0.15, 0.15)];
                stage::Debris::fling(cx.host, cx.dimension, "minecraft:bone_block", from, v, at[1], 0.28, rng);
            }
            prop.remove(cx.host);
        }
        if let Some(prop) = self.totem.take() {
            prop.remove(cx.host);
        }
        stage::play(
            cx.host,
            cx.dimension,
            stage::Sound::new(shape::up(feet, 1.5 * size), DEATH),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(
                at,
                7.0 * size,
                0.6 * size,
                16,
                30,
                Look::of(Pt::Enchant).spread(0.2, 0.4, 0.2),
            ),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(at, if last { 9.0 * size } else { 5.0 * size }, 18, Look::dust(JADE, 1.8))
                .trail(Look::of(Pt::SoulFlame)),
        );
        impact::blast(
            cx.host,
            cx.level,
            None,
            shape::up(feet, 1.0),
            &Blast {
                radius: if last { 4.5 } else { 2.5 },
                centre: "minecraft:explosion",
                scatter: &[
                    ("minecraft:enchanted_hit", 3),
                    ("minecraft:crit", 2),
                    ("minecraft:large_smoke", 1),
                ],
                sound: "minecraft:entity.evoker.death",
            },
            Tier::Show,
        );
        Debris::burst(cx.host, cx.dimension, "minecraft:bone_block", at, if last { 6 } else { 3 }, 0.5, 0.28, rng);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(prop) = self.totem.take() {
            prop.remove(host);
        }
        for prop in self.extra.drain(..) {
            prop.remove(host);
        }
    }
}

use crate::common::cine::stage::Debris;

// --- The phase transition prelude: the word gathers again ------------------------------------

const SECOND: Score = &[
    roll(0, "entity.evoker.prepare_wololo", 0.5, 4.0, 2, 26, 0.08),
    hit(46, "item.totem.use", 0.55, 4.0),
    hit(52, "block.beacon.activate", 0.5, 4.0),
];

#[derive(Default)]
struct SecondWord {
    totem: Option<Prop>,
    playing: Option<Playing>,
    done: bool,
}

const PRELUDE_TICKS: i32 = 80;

impl Prelude for SecondWord {
    fn ticks(&self) -> i32 {
        PRELUDE_TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, dimension: &str, level: LevelRef, at: P, t: i32) {
        if t == 0 {
            let top = shape::up(at, 9.0);
            let style = Style::glowing(0x55FF88).glide(4);
            self.totem = Prop::spawn(
                host,
                dimension,
                Body::Item("minecraft:totem_of_undying"),
                top,
                [0.0, 0.0],
                Pose::sized(0.4),
                style,
            );
            self.playing = Some(Playing::new(SECOND));
        }
        if let Some(playing) = &mut self.playing
            && !playing.tick(host, level, shape::up(at, 1.5))
        {
            self.playing = None;
        }
        let p = (t as f64 / (PRELUDE_TICKS - 14) as f64).min(1.0);
        let eased = shape::ease(p);
        let center = shape::up(at, 2.4);
        if let Some(prop) = &mut self.totem {
            prop.glide(host, [center[0], center[1] + 6.6 * (1.0 - eased), center[2]], None);
            if t == 2 {
                prop.pose(host, Pose::sized(1.2).turned(shape::quat([0.0, 1.0, 0.0], 0.6)), 20, Tier::Show);
            }
        }
        if t % 3 == 0 && t < PRELUDE_TICKS - 10 {
            let radius = 4.5 * (1.0 - eased) + 0.7;
            let ring = shape::ring(shape::up(at, 0.12), radius, 14, t as f64 * 0.2);
            look::draw(host, level, &Look::dust(JADE, 1.5), &ring, Tier::Show);
            let inner = shape::ring(shape::up(at, 0.12), radius * 0.55, 9, -t as f64 * 0.25);
            look::draw(host, level, &Look::dust(BONE, 1.4), &inner, Tier::Show);
            if t % 6 == 0 {
                look::puff(
                    host,
                    level,
                    &Look::of(Pt::Enchant).spread(0.5, 0.4, 0.5).count(3),
                    shape::up(at, 2.4),
                    Tier::Ambient,
                );
            }
        }
        if t == PRELUDE_TICKS - 12 && !self.done {
            self.done = true;
            impact::flash(host, level, center, BONE, Tier::Show);
            stage::play(
                host,
                dimension,
                Shockwave::new(shape::up(at, 0.1), 6.0, 12, Look::dust(JADE, 1.8)),
            );
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(prop) = self.totem.take() {
            prop.remove(host);
        }
    }
}

// --- The rite: the Unspoken Rite --------------------------------------------------------------

const RITE_TICKS: i32 = 110;

const RITE_OPEN: Score = &[
    hit(0, "block.enchantment_table.use", 0.5, 3.5),
    roll(0, "entity.evoker.cast_spell", 0.5, 2.5, 4, 8, 0.05),
    hit(8, "item.goat_horn.sound.5", 0.5, 3.5),
];
const RITE_GATHER: Score = &[
    roll(0, "block.respawn_anchor.charge", 0.5, 2.5, 5, 8, 0.08),
    roll(12, "block.end_portal_frame.fill", 0.5, 2.5, 4, 10, 0.06),
];
const RITE_FINALE: Score = &[
    hit(0, "entity.evoker.cast_spell", 0.5, 5.0),
    hit(0, "block.beacon.activate", 0.5, 4.5),
    hit(0, "entity.generic.explode", 0.5, 4.0),
    roll(4, "entity.evoker.prepare_wololo", 0.5, 3.0, 2, 6, -0.05),
];

struct UnspokenRite {
    at: P,
    totem: Option<Prop>,
    echoes: Vec<Prop>,
    sound: Option<Playing>,
    started: bool,
}

impl UnspokenRite {
    fn new(at: P) -> Self {
        Self {
            at: [at[0], at[1] - 0.6, at[2]],
            totem: None,
            echoes: Vec::new(),
            sound: None,
            started: false,
        }
    }

    fn center(&self) -> P {
        shape::up(self.at, 2.4)
    }
}

impl RiteShow for UnspokenRite {
    fn length(&self) -> i32 {
        RITE_TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, dimension: &str, t: i32, rng: &mut Rng) {
        let at = self.at;
        let center = self.center();
        if t == 0 {
            self.started = true;
            self.sound = Some(Playing::new(RITE_OPEN));
            let style = Style::glowing(0x55FF88).glide(3);
            self.totem = Prop::spawn(
                host,
                dimension,
                Body::Item("minecraft:totem_of_undying"),
                shape::up(at, 0.4),
                [0.0, 0.0],
                Pose::sized(0.3),
                style,
            );
            for i in 0..6 {
                let a = i as f64 / 6.0 * std::f64::consts::TAU;
                let spot = [at[0] + 3.4 * a.cos(), at[1] + 0.6, at[2] + 3.4 * a.sin()];
                if let Some(prop) = Prop::spawn(
                    host,
                    dimension,
                    Body::Item("minecraft:bone_block"),
                    spot,
                    [0.0, 0.0],
                    Pose::sized(0.35),
                    Style::glowing(0xB8FFD8).glide(2),
                ) {
                    self.echoes.push(prop);
                }
            }
            stage::play(
                host,
                dimension,
                Column::new(at, 5.0, 0.6, 20, 40, Look::of(Pt::Enchant).spread(0.15, 0.3, 0.15)),
            );
        }
        // The totem rises out of the altar and grows, turning slowly.
        if t == 3 {
            if let Some(prop) = &mut self.totem {
                prop.pose(
                    host,
                    Pose::sized(1.4).turned(shape::quat([0.0, 1.0, 0.0], 0.8)),
                    40,
                    Tier::Show,
                );
            }
        }
        if t == 45 {
            self.sound = Some(Playing::new(RITE_GATHER));
            stage::play(
                host,
                dimension,
                Vortex {
                    center: at,
                    radius: 6.0,
                    height: 4.5,
                    ticks: 55,
                    arms: 5,
                    inward: true,
                    look: Look::dust(JADE, 1.5),
                    t: 0,
                },
            );
        }
        if t >= 10 && t < RITE_TICKS - 12 {
            let p = ((t - 10) as f64 / (RITE_TICKS - 22) as f64).min(1.0);
            if let Some(prop) = &self.totem {
                prop.glide(host, shape::up(at, 0.4 + 2.0 * shape::ease(p)), None);
            }
            let radius = 3.4 * (1.0 - 0.72 * shape::ease(p));
            for (i, prop) in self.echoes.iter().enumerate() {
                let a = i as f64 / 6.0 * std::f64::consts::TAU + t as f64 * 0.12;
                prop.glide(
                    host,
                    [at[0] + radius * a.cos(), at[1] + 0.6 + 1.4 * shape::ease(p), at[2] + radius * a.sin()],
                    None,
                );
            }
            if t % 3 == 0 {
                let ring = shape::ring(shape::up(at, 0.12), 4.6 * (1.0 - 0.6 * p), 18, t as f64 * 0.15);
                look::draw(host, level, &Look::dust(JADE, 1.5), &ring, Tier::Show);
                let inner = shape::ring(shape::up(center, 0.0), 2.2 * (1.0 - 0.5 * p), 12, -t as f64 * 0.2);
                look::draw(host, level, &Look::dust(BONE, 1.4), &inner, Tier::Show);
            }
        }
        if t > RITE_TICKS - 30 && t % 4 == 0 {
            look::puff(
                host,
                level,
                &Look::dust(BONE, 2.0).spread(0.6, 0.6, 0.6).count(5),
                center,
                Tier::Show,
            );
            if rng.unit() < 0.5 {
                sound::play(host, level, "block.end_portal_frame.fill", center, 2.0, 0.7, Tier::Show);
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
        if let Some(prop) = self.totem.take() {
            prop.remove(host);
        }
        for prop in self.echoes.drain(..) {
            stage::play(host, dimension, stage::Keyframed::new(prop, vec![(10, Pose::sized(0.01))], 0));
        }
        impact::flash(host, level, center, BONE, Tier::Show);
        impact::blast(
            host,
            level,
            None,
            shape::up(at, 0.6),
            &Blast {
                radius: 5.5,
                centre: "minecraft:explosion_emitter",
                ..FANG_BLAST
            },
            Tier::Show,
        );
        stage::play(host, dimension, stage::Sound::new(center, RITE_FINALE));
        stage::play(
            host,
            dimension,
            Column::new(at, 12.0, 0.7, 6, 16, Look::of(Pt::Enchant).spread(0.25, 0.4, 0.25)),
        );
        stage::play(
            host,
            dimension,
            Shockwave::new(at, 9.0, 16, Look::dust(JADE, 1.8)).trail(Look::of(Pt::SoulFlame)),
        );
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(prop) = self.totem.take() {
            prop.remove(host);
        }
        for prop in self.echoes.drain(..) {
            prop.remove(host);
        }
    }
}
