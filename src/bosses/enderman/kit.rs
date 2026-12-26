//! The Rift Seer's own kit: its violet palette, its helpers, its eye ringing the head, and the
//! five moves that make up its gaze duel (see the move files).
//!
//! Its language is rift violet while a danger is still choosing and a pale flare-pink once it is
//! locked.
use mod_api::{EntityRef, ServerHost};

use crate::common::boss::{Attack, Ctx};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Debris, Shockwave};
use crate::common::kit::{Kit, Mood, Presence};
use crate::common::rng::Rng;
use crate::common::sizes;

use super::{blink, bloom, pillars, step, take, tether, NAME, PHASES};

// The palette.
/// A danger still being aimed: rift violet.
pub const VIOLET: u32 = 0x9D4DFF;
/// A danger locked in: pale flare pink.
pub const FLARE: u32 = 0xFFE6FF;
pub const AIM: Look = Look::dust(VIOLET, 1.5);
pub const LOCKED: Look = Look::dust(FLARE, 1.8);
pub const PALETTE: crate::common::cine::tell::Palette =
    crate::common::cine::tell::Palette::new(AIM, LOCKED, LOCK);

/// Ticks a danger stays pale before it lands.
pub const LOCK: i32 = 7;

/// A rift burst of soul magic.
pub const RIFT_BLAST: Blast = Blast {
    radius: 2.6,
    centre: "minecraft:explosion",
    scatter: &[
        ("minecraft:reverse_portal", 3),
        ("minecraft:portal", 2),
        ("minecraft:large_smoke", 1),
    ],
    sound: "minecraft:entity.enderman.scream",
};

pub struct SeerKit;

pub static KIT: SeerKit = SeerKit;

impl Kit for SeerKit {
    fn prelude(&self) -> Option<Box<dyn crate::common::phases::Prelude>> {
        Some(Box::new(super::rise::UnblinkingEye::new()))
    }

    fn rite(&self, at: [f64; 3]) -> Option<Box<dyn crate::common::kit::RiteShow>> {
        Some(super::rite::seer_looks(at))
    }

    fn count(&self) -> usize {
        5
    }

    fn config(&self) -> String {
        [tether::CONFIG, blink::CONFIG, take::CONFIG, step::CONFIG, bloom::CONFIG].join("\n")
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
            0 => Some(Box::new(tether::StaringTether::start(cx, rng, focus, enraged, k)?)),
            1 => Some(Box::new(blink::BlinkStrike::start(cx, rng, focus, enraged, k)?)),
            2 => Some(Box::new(take::PillarTake::start(cx, rng, focus, enraged, k)?)),
            3 => Some(Box::new(step::RiftStep::start(cx, rng, focus, enraged, k)?)),
            4 => Some(Box::new(bloom::RiftBloom::start(cx, rng, focus, enraged, k)?)),
            _ => None,
        }
    }

    fn presence(&self) -> Box<dyn Presence> {
        Box::new(Seer::default())
    }
}

// --- Shared helpers -------------------------------------------------------------------------

/// The boss's scale relative to this folder's tuned constants (1.0 at the shared table's scale).
pub fn scaled(base: f64) -> f64 {
    base * sizes::scale_for(NAME, PHASES[0].key, PHASES[0].size) / PHASES[0].size
}

/// Draws a danger: violet while it can still move, pale flare-pink once locked.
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
/// centre to `edge` at the rim, the blow arriving from `from`.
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

/// Puts a vanilla effect on `victims` (`name`, ticks, amplifier). Milk clears it.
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

/// Whether the straight line from `from` to `to` is clear of world blocks.
pub fn clear_line(cx: &Ctx<'_>, from: P, to: P) -> bool {
    let delta = shape::sub(to, from);
    let len = shape::len(delta);
    if len < 0.3 {
        return true;
    }
    let steps = (len / 0.6).ceil() as i32;
    for i in 1..steps {
        let p = shape::lerp(from, to, i as f64 / steps as f64);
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

/// **The Gaze's line of sight:** clear of world blocks *and* of every standing obsidian pillar.
pub fn gaze_clear(cx: &Ctx<'_>, from: P, to: P) -> bool {
    clear_line(cx, from, to) && !pillars::blocks_line(from, to)
}

/// Whether the spot is in water (water or a water-filled block at the feet, body or head).
/// Water breaks the stare.
pub fn in_water(cx: &Ctx<'_>, at: P) -> bool {
    let (x, y, z) = (at[0].floor() as i32, at[1].floor() as i32, at[2].floor() as i32);
    for dy in 0..3 {
        let Some(state) = cx.level.block_state(cx.host, [x, y + dy, z]) else {
            continue;
        };
        if let Some(name) = cx.host.block_state_string(state)
            && name.contains("water")
        {
            return true;
        }
    }
    false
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

/// A rift-orb display prop (an ender eye, glowing violet).
pub fn eye_prop(cx: &mut Ctx<'_>, at: P, scale: f32, glow: i32) -> Option<Prop> {
    Prop::spawn(
        cx.host,
        cx.dimension,
        Body::Item("minecraft:ender_eye"),
        at,
        [0.0, 0.0],
        Pose::sized(scale),
        Style::glowing(glow).glide(2),
    )
}

// --- Presence: the eyes that ring its head -----------------------------------------------------

const ARRIVE: Score = &[
    hit(0, "entity.enderman.scream", 0.85, 4.5),
    hit(0, "entity.enderman.teleport", 0.75, 3.5),
    roll(4, "block.portal.ambient", 0.55, 3.0, 4, 6, 0.06),
    hit(26, "block.respawn_anchor.charge", 0.6, 3.0),
];
const DEATH: Score = &[
    hit(0, "entity.enderman.death", 0.7, 4.5),
    hit(0, "entity.enderman.teleport", 0.6, 4.0),
    roll(4, "entity.enderman.ambient", 0.55, 3.0, 3, 6, -0.06),
    hit(24, "block.respawn_anchor.deplete", 0.6, 3.5),
];

#[derive(Default)]
struct Seer {
    eyes: Vec<Prop>,
    owner: u32,
    owner_set: bool,
    hot: bool,
    spin: f64,
    tick: i32,
}

impl Seer {
    fn ensure(&mut self, cx: &mut Ctx<'_>) {
        if !self.eyes.is_empty() || self.tick % 10 != 0 {
            return;
        }
        let Some(feet) = cx.position() else { return };
        let size = scaled(1.0);
        let glow = if self.hot { 0xFF3D8B } else { 0xB46BFF };
        for i in 0..2 {
            let a = i as f64 * std::f64::consts::PI + self.spin;
            let at = [
                feet[0] + 0.8 * size * a.cos(),
                feet[1] + 2.65 * size,
                feet[2] + 0.8 * size * a.sin(),
            ];
            if let Some(prop) = eye_prop(cx, at, (0.7 * size) as f32, glow) {
                self.eyes.push(prop);
            }
        }
    }

    fn place(&mut self, cx: &mut Ctx<'_>) {
        let Some(feet) = cx.position() else { return };
        let size = scaled(1.0);
        let n = self.eyes.len();
        for (i, prop) in self.eyes.iter().enumerate() {
            let a = self.spin + i as f64 / n.max(1) as f64 * std::f64::consts::TAU;
            let bob = ((self.tick as f64 * 0.18) + i as f64).sin() * 0.06 * size;
            let at = [
                feet[0] + 0.8 * size * a.cos(),
                feet[1] + 2.65 * size + bob,
                feet[2] + 0.8 * size * a.sin(),
            ];
            prop.glide(cx.host, at, Some([shape::yaw_of([a.cos(), a.sin()]), 0.0]));
        }
    }
}

impl Presence for Seer {
    fn arrive(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) {
        self.owner = cx.entity.id();
        self.owner_set = true;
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
            Shockwave::new(at, 6.0 * size, 16, Look::dust(VIOLET, 1.7))
                .trail(Look::of(Pt::ReversePortal)),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(
                at,
                4.0 * size,
                0.6 * size,
                12,
                18,
                Look::of(Pt::ReversePortal).spread(0.15, 0.3, 0.15),
            ),
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::LargeSmoke).spread(0.7 * size, 0.5, 0.7 * size).count(22),
            shape::up(feet, 0.5),
            Tier::Show,
        );
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, mood: Mood, rng: &mut Rng) {
        if !self.owner_set {
            self.owner = cx.entity.id();
            self.owner_set = true;
        }
        // The pillars it raised live on the arena floor, ticking and sinking here.
        pillars::tick(cx);
        if mood.enraged && !self.hot {
            self.hot = true;
            for prop in self.eyes.drain(..) {
                prop.remove(cx.host);
            }
            self.tick = 0;
        }
        self.ensure(cx);
        self.tick += 1;
        self.spin += if self.hot { 0.26 } else { 0.13 };
        if self.tick % 2 == 0 {
            self.place(cx);
        }
        let size = mood.size;
        if self.tick % 4 == 0
            && let Some(feet) = cx.position()
        {
            look::puff(
                cx.host,
                cx.level,
                &Look::dust(if self.hot { 0xFF3D8B } else { VIOLET }, 1.2)
                    .spread(0.5 * size, 0.3, 0.5 * size)
                    .count(1),
                shape::up(feet, 0.3 * size + 1.2),
                Tier::Ambient,
            );
            if rng.unit() < 0.35 {
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::ReversePortal).spread(0.35, 0.2, 0.35).count(2),
                    shape::up(feet, 0.4),
                    Tier::Ambient,
                );
            }
        }
    }

    fn enrage(&mut self, _cx: &mut Ctx<'_>, _t: i32, _rng: &mut Rng) {}

    fn death(&mut self, cx: &mut Ctx<'_>, last: bool, rng: &mut Rng) {
        let Some(feet) = cx.position() else { return };
        let size = scaled(1.0);
        let at = shape::up(feet, 0.1);
        for prop in self.eyes.drain(..) {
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
                8.0 * size,
                0.7 * size,
                18,
                30,
                Look::of(Pt::ReversePortal).spread(0.2, 0.4, 0.2),
            ),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(at, if last { 10.0 * size } else { 5.0 * size }, 18, Look::dust(VIOLET, 1.8))
                .trail(Look::of(Pt::Portal)),
        );
        impact::blast(
            cx.host,
            cx.level,
            None,
            shape::up(feet, 1.2),
            &Blast {
                radius: 4.0,
                centre: "minecraft:explosion",
                scatter: &[
                    ("minecraft:reverse_portal", 3),
                    ("minecraft:portal", 2),
                    ("minecraft:large_smoke", 1),
                ],
                sound: "minecraft:entity.enderman.death",
            },
            Tier::Show,
        );
        Debris::burst(
            cx.host,
            cx.dimension,
            pillars::BLOCK,
            shape::up(feet, 0.6),
            if last { 6 } else { 3 },
            0.5,
            0.26,
            rng,
        );
        // Its pillars fall with it.
        pillars::clear_boss(cx.host, self.owner);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for prop in self.eyes.drain(..) {
            prop.remove(host);
        }
        if self.owner_set {
            pillars::clear_boss(host, self.owner);
        }
    }
}
