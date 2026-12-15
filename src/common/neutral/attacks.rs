//! the common::neutral brain's abilities: one implementation per [`Shape`], built from an [`Ability`].
//!
//! Every attack follows the same rules as the signature bosses (see `common::boss`): a readable
//! ground tell before every hit, the zone shown is exactly the zone that hurts, physical blows
//! check a raised shield, and every display entity (and every add) is removed when the attack
//! ends or the boss leaves.
use mod_api::{ActiveEffect, ServerHost};

use crate::common::boss::{self, Attack, Ctx, Progress, block, guarding_against, lift};
use crate::common::cue::Playing;
use crate::common::damage::Kind;
use crate::common::fx;
use crate::common::rng::Rng;

use super::profile::{Ability, Shape, Tuning};
use super::shows;
use super::sustain;

/// Starts `ability` for the boss of `profile`, or None when there's nobody to aim at.
pub fn start(
    profile: &'static super::profile::Profile,
    ability: &'static Ability,
    cx: &mut Ctx<'_>,
    rng: &mut Rng,
    last: Option<u32>,
) -> Option<Box<dyn Attack>> {
    let mut tuning = profile.tuning(ability);
    // A readable tell, but never the same length twice: jittered by up to 12%.
    tuning.windup = ((tuning.windup.max(8) as f64) * (1.0 + rng.range(-0.12, 0.12)))
        .round()
        .max(8.0) as i32;
    let (attack, sigil): (Option<Box<dyn Attack>>, bool) = match ability.shape {
        Shape::Cleave => (Some(Box::new(Cleave::start(cx, ability, tuning))), true),
        Shape::Volley => (Some(Box::new(Volley::start(cx, rng, ability, tuning, last)?)), false),
        Shape::Dash => (Some(Box::new(Dash::start(cx, rng, ability, tuning, last)?)), true),
        Shape::Nova => (Some(Box::new(Nova::start(cx, ability, tuning))), true),
        Shape::Hex => (Some(Box::new(Hex::start(cx, rng, ability, tuning, last)?)), false),
        Shape::Pull => (Some(Box::new(Pull::start(cx, ability, tuning))), true),
        Shape::Leap => (
            Some(Box::new(Leap::start(
                cx, rng, ability, tuning, last, false,
            )?)),
            false,
        ),
        Shape::Ambush => (
            Some(Box::new(Leap::start(
                cx, rng, ability, tuning, last, true,
            )?)),
            false,
        ),
        Shape::Howl => (Some(Box::new(Howl::start(cx, ability, tuning))), true),
        Shape::Verdict
        | Shape::Cage
        | Shape::Cross
        | Shape::Blink
        | Shape::Gaze
        | Shape::Bloom
        | Shape::Patch
        | Shape::Swarm
        | Shape::Spokes
        | Shape::Cone
        | Shape::Collapse
        | Shape::Drop
        | Shape::Anchor
        | Shape::Wave
        | Shape::Geysers
        | Shape::Whirlpool
        | Shape::Pursuit => (shows::start(cx, rng, ability, tuning, last), false),
    };
    let attack = attack?;
    if sigil {
        Some(Box::new(Sigil::start(cx, ability, attack)))
    } else {
        Some(attack)
    }
}

// Shared pieces.

pub(crate) fn glow(rgb: [f32; 3]) -> i32 {
    let channel = |c: f32| (c.clamp(0.0, 1.0) * 255.0).round() as i32;
    (channel(rgb[0]) << 16) | (channel(rgb[1]) << 8) | channel(rgb[2])
}

/// A ground mark standing at `at`: its item, glowing in `rgb`.
pub(crate) fn mark(cx: &mut Ctx<'_>, at: [f64; 3], item: &str, rgb: [f32; 3], scale: f32) -> Option<u32> {
    let nbt = fx::item_display(item, scale, glow(rgb), 2);
    fx::summon_helper(
        cx.host,
        cx.dimension,
        "minecraft:item_display",
        lift(at, 0.35),
        nbt,
    )
}

/// Moves a display with a glide, so its marks don't stutter.
pub(crate) fn glide(cx: &mut Ctx<'_>, id: u32, at: [f64; 3], ticks: f32) {
    if let Some(entity) = cx.host.entity(id) {
        entity.teleport_to(cx.host, at, Some([ticks, 0.0]));
    }
}

/// Everything the boss may hit whose flat distance from `center` is over `inner` and at most
/// `outer`, within `vertical` blocks of it.
pub(crate) fn zone_caught(
    cx: &Ctx<'_>,
    center: [f64; 3],
    inner: f64,
    outer: f64,
    vertical: f64,
) -> Vec<(mod_api::EntityRef, [f64; 3])> {
    let min = [
        center[0] - outer,
        center[1] - vertical,
        center[2] - outer,
    ];
    let max = [
        center[0] + outer,
        center[1] + vertical,
        center[2] + outer,
    ];
    let mut caught = Vec::new();
    for entity in cx
        .level
        .entities_in(&*cx.host, min, max)
        .unwrap_or_default()
    {
        // One position call first: an entity outside the circle costs only that, not the
        // kind/alive lookups `hits` makes.
        let Some(at) = entity.position(&*cx.host) else {
            continue;
        };
        if (at[1] - center[1]).abs() > vertical {
            continue;
        }
        let flat = ((at[0] - center[0]).powi(2) + (at[2] - center[2]).powi(2)).sqrt();
        if flat > outer || flat <= inner {
            continue;
        }
        if !cx.hits(entity) {
            continue;
        }
        caught.push((entity, at));
    }
    caught
}

/// Hurts everything the boss may hit inside `radius` of `center`, within `vertical` blocks of
/// it. This is an area blow with no single facing direction (a slam, a ring, an eruption, a
/// landing), so a raised shield does not stop it: dodge by position.
pub(crate) fn hurt_zone(
    cx: &mut Ctx<'_>,
    center: [f64; 3],
    radius: f64,
    vertical: f64,
    kind: Kind,
    damage: f32,
) -> Vec<[f64; 3]> {
    hurt_zone_fx(cx, center, radius, vertical, kind, damage, None)
}

/// [`hurt_zone`], and lays `effect` on each one it hurts (never on a bystander).
pub(crate) fn hurt_zone_fx(
    cx: &mut Ctx<'_>,
    center: [f64; 3],
    radius: f64,
    vertical: f64,
    kind: Kind,
    damage: f32,
    effect: Option<&str>,
) -> Vec<[f64; 3]> {
    let caught = zone_caught(cx, center, 0.0, radius, vertical);
    for (entity, _) in &caught {
        let entity = *entity;
        if kind.hurt(cx.host, entity, damage, Some(cx.entity), Some(cx.entity))
            && let Some(effect) = effect
        {
            lay_effect(cx, entity, effect, 5, 0);
        }
    }
    caught.into_iter().map(|(_, at)| at).collect()
}

/// Hurts everything in the annulus between `inner` (safe) and `outer` around `center`.
pub(crate) fn hurt_annulus(
    cx: &mut Ctx<'_>,
    center: [f64; 3],
    inner: f64,
    outer: f64,
    vertical: f64,
    kind: Kind,
    damage: f32,
) -> Vec<[f64; 3]> {
    let caught = zone_caught(cx, center, inner, outer, vertical);
    for (entity, _) in &caught {
        let entity = *entity;
        kind.hurt(cx.host, entity, damage, Some(cx.entity), Some(cx.entity));
    }
    caught.into_iter().map(|(_, at)| at).collect()
}

/// [`hurt_zone`], and when `shield_from` is the launch point of a physical projectile, a raised
/// shield facing it stops the hit (`block`: the clang and the shield's wear). Soul damage is
/// never stopped.
pub(crate) fn hurt_zone_from(
    cx: &mut Ctx<'_>,
    center: [f64; 3],
    radius: f64,
    vertical: f64,
    kind: Kind,
    damage: f32,
    shield_from: Option<[f64; 3]>,
) -> Vec<[f64; 3]> {
    let caught = zone_caught(cx, center, 0.0, radius, vertical);
    for (entity, _) in &caught {
        let entity = *entity;
        if let Some(from) = shield_from
            && let Some(slot) = guarding_against(&*cx.host, entity, from, kind)
        {
            block(cx.host, cx.level, entity, slot, damage);
            continue;
        }
        kind.hurt(cx.host, entity, damage, Some(cx.entity), Some(cx.entity));
    }
    caught.into_iter().map(|(_, at)| at).collect()
}

/// Pushes `entity` away from `from` (`strength` blocks a tick) and a little upward.
pub(crate) fn push(cx: &mut Ctx<'_>, entity: mod_api::EntityRef, from: [f64; 3], strength: f64) {
    let Some(at) = entity.position(&*cx.host) else {
        return;
    };
    let dx = at[0] - from[0];
    let dz = at[2] - from[2];
    let len = (dx * dx + dz * dz).sqrt().max(0.3);
    entity.set_velocity(cx.host, [dx / len * strength, 0.32, dz / len * strength]);
}

/// Lays `effect` on `entity`: short, never a doom, always escapable.
pub(crate) fn lay_effect(cx: &mut Ctx<'_>, entity: mod_api::EntityRef, effect: &str, seconds: i32, level: i32) {
    let Some(key) = cx.host.effect_key(effect) else {
        return;
    };
    let active = ActiveEffect::new(key, seconds * 20, level, false, true, true);
    if let Some(living) = cx.host.living(entity) {
        living.add_effect(cx.host, &active);
    }
}

/// Everything the boss may hit within `radius` of `at`, vertical included.
pub(crate) fn victims_near(cx: &Ctx<'_>, at: [f64; 3], radius: f64) -> Vec<(mod_api::EntityRef, [f64; 3])> {
    let min = [at[0] - radius, at[1] - 4.0, at[2] - radius];
    let max = [at[0] + radius, at[1] + 4.0, at[2] + radius];
    let mut victims = Vec::new();
    for entity in cx
        .level
        .entities_in(&*cx.host, min, max)
        .unwrap_or_default()
    {
        let Some(pos) = entity.position(&*cx.host) else {
            continue;
        };
        let flat = ((pos[0] - at[0]).powi(2) + (pos[2] - at[2]).powi(2)).sqrt();
        if flat <= radius && (pos[1] - at[1]).abs() <= 4.0 && cx.hits(entity) {
            victims.push((entity, pos));
        }
    }
    victims
}

/// The ground point under `at` (or `at` itself when the ground is far below).
pub(crate) fn ground(cx: &Ctx<'_>, at: [f64; 3]) -> [f64; 3] {
    cx.ground_below(at, 2.0, 5.0).unwrap_or(at)
}

/// Where an attack aims: the target's spot, snapped to the ground.
pub(crate) fn aim(cx: &mut Ctx<'_>, rng: &mut Rng, reach: f64, last: Option<u32>) -> Option<([f64; 3], u32)> {
    let target = cx.pick_target(rng, reach, last)?;
    let at = target.position(&*cx.host)?;
    Some((ground(cx, at), target.id()))
}

/// One spot around `center` for a mark: on the ground, within `spread` blocks.
pub(crate) fn spot(cx: &Ctx<'_>, rng: &mut Rng, center: [f64; 3], spread: f64) -> [f64; 3] {
    let at = [
        center[0] + rng.range(-spread, spread),
        center[1],
        center[2] + rng.range(-spread, spread),
    ];
    ground(cx, at)
}

/// Draws one ring of the tell: the full danger radius, and a closing inner ring.
pub(crate) fn ring_tell(cx: &mut Ctx<'_>, center: [f64; 3], radius: f64, close: f64, rgb: [f32; 3], tick: i32) {
    // Every other tick: the ring still reads as a ring, at half the particle cost.
    if tick.rem_euclid(2) != 0 {
        return;
    }
    let t = tick as f64;
    let warning = [1.0, 0.5, 0.1];
    let ring_rgb = if close <= 0.22 { warning } else { rgb };
    let outer = fx::ring(lift(center, 0.08), radius, 56, t * 0.03);
    fx::dust_points(cx.host, cx.level, ring_rgb, 1.2, &outer);
    let inner = fx::ring(
        lift(center, 0.16),
        (radius * close).max(0.6),
        40,
        -t * 0.09,
    );
    fx::dust_points(cx.host, cx.level, warning, 1.0, &inner);
}

/// The line from `from` to `to`, as dust, `n` points.
pub(crate) fn line_tell(cx: &mut Ctx<'_>, from: [f64; 3], to: [f64; 3], rgb: [f32; 3], n: usize) {
    let points = fx::line(lift(from, 0.1), lift(to, 0.1), n);
    fx::dust_points(cx.host, cx.level, rgb, 1.1, &points);
}

/// The impact burst shared by the ground shapes.
pub(crate) fn impact(cx: &mut Ctx<'_>, at: [f64; 3], radius: f64, rgb: [f32; 3], sound: &str) {
    if let Some(particles) = fx::particles() {
        fx::burst(
            cx.host,
            cx.level,
            particles.large_smoke,
            lift(at, 0.4),
            [radius * 0.35; 3],
            0.08,
            38,
        );
        fx::burst(
            cx.host,
            cx.level,
            particles.explosion,
            lift(at, 0.2),
            [0.4; 3],
            0.0,
            2,
        );
        let ring = fx::ring(lift(at, 0.2), radius, 52, 0.0);
        fx::dust_points(cx.host, cx.level, rgb, 1.6, &ring);
        fx::burst(
            cx.host,
            cx.level,
            particles.crit,
            lift(at, 0.8),
            [radius * 0.2; 3],
            0.18,
            24,
        );
    }
    fx::sound(cx.host, cx.level, sound, lift(at, 0.5), 2.4, 0.72);
    fx::sound(
        cx.host,
        cx.level,
        "minecraft:entity.generic.explode",
        lift(at, 0.5),
        2.0,
        0.65,
    );
}

pub(crate) fn discard(cx: &mut Ctx<'_>, helpers: &mut Vec<u32>) {
    for id in helpers.drain(..) {
        fx::discard_helper(cx.host, id);
    }
}

pub(crate) fn discard_on(host: &mut dyn ServerHost, helpers: &mut Vec<u32>) {
    for id in helpers.drain(..) {
        fx::discard_helper(host, id);
    }
}

/// The yaw that faces `to` from `from`, in degrees (Minecraft's convention).
pub(crate) fn yaw(from: [f64; 3], to: [f64; 3]) -> f32 {
    (-(to[0] - from[0])).atan2(to[2] - from[2]).to_degrees() as f32
}


/// An ability's rune under the boss: a glowing display of its item that follows the boss while
/// the move runs, for the shapes whose danger zone is the boss itself. It is the fifth kind of
/// display the fight shows (with the marks, the projectiles, the ritual pieces and the death
/// burst) and it makes every attack read as the boss's own.
struct Sigil {
    inner: Box<dyn Attack>,
    id: Option<u32>,
    age: i32,
}

impl Sigil {
    fn start(cx: &mut Ctx<'_>, ability: &Ability, inner: Box<dyn Attack>) -> Self {
        let id = cx
            .position()
            .map(|at| ground(cx, at))
            .and_then(|at| mark(cx, at, ability.item, ability.color, 0.7));
        Self { inner, id, age: 0 }
    }
}

impl Attack for Sigil {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.age += 1;
        if self.age % 2 == 0
            && let (Some(id), Some(at)) = (self.id, cx.position())
        {
            glide(cx, id, lift(ground(cx, at), 0.2), 4.0);
        }
        let progress = self.inner.tick(cx, rng);
        if progress == Progress::Done
            && let Some(id) = self.id.take()
        {
            fx::discard_helper(cx.host, id);
        }
        progress
    }

    fn shields(&self) -> bool {
        self.inner.shields()
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(id) = self.id.take() {
            fx::discard_helper(host, id);
        }
        self.inner.clean_up(host);
    }
}

// Cleave: a wide blow (or a short combo of them) in front of the boss.

/// The length of a blow: the first is the full wind-up, the rest of a combo are quicker, and a
/// held one gets a beat more.
pub(crate) fn window_of(tuning: Tuning, left: i32, hold: i32) -> i32 {
    let base = if left == tuning.count.max(1) {
        tuning.windup
    } else {
        (tuning.windup as f64 * 0.6) as i32
    };
    base + hold
}

pub struct Cleave {
    cue: Playing,
    tuning: Tuning,
    rgb: [f32; 3],
    /// A raised shield facing the boss stops each blow (only on marked physical cleaves).
    blockable: bool,
    /// A bite's effect, laid only on those it actually hurts.
    effect: Option<&'static str>,
    tick: i32,
    /// The spot and facing each blow lands on.
    aim_at: [f64; 3],
    /// Ticks into the current blow, and blows left.
    blow: i32,
    left: i32,
    /// Extra ticks this blow is held (30% of them), to catch an early dodge.
    hold: i32,
    rolled: bool,
    helpers: Vec<u32>,
}

impl Cleave {
    fn start(cx: &mut Ctx<'_>, ability: &Ability, tuning: Tuning) -> Self {
        let aim_at = cx
            .target_position(crate::bosses::neutrals::REACH)
            .map(|at| ground(cx, at))
            .or_else(|| cx.position())
            .unwrap_or([0.0; 3]);
        Self {
            cue: Playing::new(ability.cue),
            tuning,
            rgb: ability.color,
            blockable: ability.blockable,
            effect: ability.effect,
            tick: 0,
            aim_at,
            blow: 0,
            left: tuning.count.max(1),
            hold: 0,
            rolled: false,
            helpers: Vec::new(),
        }
    }

    /// The arc in front: dust along the danger zone, and the sweep itself just before the hit.
    fn tell(&mut self, cx: &mut Ctx<'_>) {
        let Some(from) = cx.position() else {
            return;
        };
        let towards = [
            self.aim_at[0] - from[0],
            0.0,
            self.aim_at[2] - from[2],
        ];
        let len = (towards[0] * towards[0] + towards[2] * towards[2])
            .sqrt()
            .max(0.3);
        let dir = [towards[0] / len, towards[2] / len];
        let radius = self.tuning.radius;
        let arc: Vec<[f64; 3]> = (0..=20)
            .map(|i| {
                let angle = (i as f64 / 20.0 - 0.5) * 2.1;
                let cos = angle.cos();
                let sin = angle.sin();
                let x = from[0] + (dir[0] * cos - dir[1] * sin) * radius;
                let z = from[2] + (dir[0] * sin + dir[1] * cos) * radius;
                [x, from[1] + 0.12, z]
            })
            .collect();
        let warning = window_of(self.tuning, self.left, self.hold) - self.blow <= 8;
        let rgb = if warning {
            [1.0, 0.5, 0.1]
        } else {
            self.rgb
        };
        fx::dust_points(cx.host, cx.level, rgb, 1.3, &arc);
        let inner = fx::line(
            lift(from, 0.4),
            [
                from[0] + dir[0] * radius * 0.75,
                from[1] + 0.4,
                from[2] + dir[1] * radius * 0.75,
            ],
            12,
        );
        fx::dust_points(cx.host, cx.level, [1.0, 0.75, 0.2], 0.8, &inner);
    }

    /// The blow itself: everything in the arc, pushed away.
    fn land(&mut self, cx: &mut Ctx<'_>) {
        if let Some(particles) = fx::particles() {
            let Some(from) = cx.position() else { return };
            let sweep = fx::ring(
                lift(from, 1.0),
                self.tuning.radius * 0.9,
                36,
                self.tick as f64 * 0.1,
            );
            let options = mod_api::ParticleOptions {
                color: [self.rgb[0], self.rgb[1], self.rgb[2], 1.0],
                scale: 2.0,
                ..mod_api::ParticleOptions::simple(particles.dust)
            };
            cx.level.send_particles(
                cx.host,
                &options,
                None,
                lift(from, 1.0),
                [1.6, 0.5, 1.6],
                0.3,
                40,
            );
            let _ = sweep;
        }
        let Some(from) = cx.position() else {
            return;
        };
        let towards = [
            self.aim_at[0] - from[0],
            0.0,
            self.aim_at[2] - from[2],
        ];
        let len = (towards[0] * towards[0] + towards[2] * towards[2])
            .sqrt()
            .max(0.3);
        let dir = [towards[0] / len, towards[2] / len];
        let caught = victims_near(cx, from, self.tuning.radius + 0.6);
        let mut hit = Vec::new();
        for (entity, at) in caught {
            let to = [at[0] - from[0], at[2] - from[2]];
            let tlen = (to[0] * to[0] + to[1] * to[1]).sqrt().max(0.2);
            let dot = (to[0] / tlen) * dir[0] + (to[1] / tlen) * dir[1];
            if dot < 0.3 {
                continue;
            }
            if self.blockable
                && let Some(slot) = guarding_against(&*cx.host, entity, from, self.tuning.kind)
            {
                block(cx.host, cx.level, entity, slot, self.tuning.damage);
                continue;
            }
            self.tuning.kind.hurt(
                cx.host,
                entity,
                self.tuning.damage,
                Some(cx.entity),
                Some(cx.entity),
            );
            if let Some(effect) = self.effect {
                lay_effect(cx, entity, effect, 5, 0);
            }
            push(cx, entity, from, 0.55);
            hit.push(at);
        }
        if !hit.is_empty() {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.player.attack.sweep",
                from,
                2.2,
                0.75,
            );
        }
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.player.attack.strong",
            from,
            1.8,
            0.6,
        );
        // The boss faces what it just struck, ready for the next blow of the combo.
        cx.entity
            .set_rotation(cx.host, yaw(from, self.aim_at), 0.0);
    }
}

impl Attack for Cleave {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        let Some(now) = cx.position() else {
            discard(cx, &mut self.helpers);
            return Progress::Done;
        };
        if self.blow == 0 && !self.rolled {
            self.rolled = true;
            self.hold = if rng.unit() < 0.3 { 10 } else { 0 };
        }
        // Later blows of a combo are quicker; any blow can be held.
        let window = window_of(self.tuning, self.left, self.hold);
        // The aim follows until the last 8 ticks, then locks: the zone shown is the zone hit.
        if self.blow + 8 < window
            && let Some(at) = cx.target_position(crate::bosses::neutrals::REACH)
        {
            self.aim_at = ground(cx, at);
        }
        self.aim_at = ground(cx, self.aim_at);
        self.tell(cx);
        self.blow += 1;
        if self.blow >= window {
            self.land(cx);
            self.blow = 0;
            self.rolled = false;
            self.left -= 1;
            if self.left <= 0 {
                discard(cx, &mut self.helpers);
                return Progress::Done;
            }
            // Re-aim at the nearest fighter for the next blow.
            let near = victims_near(cx, now, self.tuning.radius + 6.0);
            if let Some((_, at)) = near.into_iter().min_by(|a, b| {
                boss::distance(a.1, now).total_cmp(&boss::distance(b.1, now))
            }) {
                self.aim_at = ground(cx, at);
            }
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        discard_on(host, &mut self.helpers);
    }
}

// Volley: projectile displays thrown at marked spots, landing one after another.

struct Dart {
    spot: [f64; 3],
    land: i32,
    display: Option<u32>,
    mark: Option<u32>,
    fallen: bool,
}

pub struct Volley {
    cue: Playing,
    tuning: Tuning,
    rgb: [f32; 3],
    ability: &'static Ability,
    /// Where the volley was thrown from (the boss's eyes): the facing a shield must meet.
    origin: [f64; 3],
    darts: Vec<Dart>,
    tick: i32,
    helpers: Vec<u32>,
}

impl Volley {
    fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        ability: &'static Ability,
        tuning: Tuning,
        _last: Option<u32>,
    ) -> Option<Self> {
        let from = cx.eyes()?;
        let mut volley = Self {
            cue: Playing::new(ability.cue),
            tuning,
            rgb: ability.color,
            ability,
            origin: from,
            darts: Vec::new(),
            tick: 0,
            helpers: Vec::new(),
        };
        let fighters: Vec<[f64; 3]> = cx.fighters(crate::bosses::neutrals::REACH);
        for index in 0..tuning.count.max(1) {
            let around = fighters
                .get(index as usize % fighters.len().max(1))
                .copied()
                .or_else(|| cx.target_position(crate::bosses::neutrals::REACH))
                .unwrap_or(from);
            let at = spot(cx, rng, ground(cx, around), 3.2);
            let mark = mark(cx, at, ability.item, ability.color, 0.9);
            let nbt = fx::item_display(ability.item, 1.0, glow(ability.color), 1);
            let display = fx::summon_helper(
                cx.host,
                cx.dimension,
                "minecraft:item_display",
                lift(at, 11.0),
                nbt,
            );
            if let Some(id) = mark {
                volley.helpers.push(id);
            }
            if let Some(id) = display {
                volley.helpers.push(id);
            }
            volley.darts.push(Dart {
                spot: at,
                land: tuning.windup + index * 6,
                display,
                mark,
                fallen: false,
            });
        }
        Some(volley)
    }
}

impl Attack for Volley {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        let mut flying = false;
        let shield_from = if self.ability.blockable {
            Some(self.origin)
        } else {
            None
        };
        for dart in &mut self.darts {
            if dart.fallen {
                continue;
            }
            flying = true;
            if let Some(id) = dart.display {
                // The trident hovers by the caster, then flies an arc to its mark.
                const FLIGHT: i32 = 10;
                let at = if self.tick <= dart.land - FLIGHT {
                    lift(
                        self.origin,
                        1.2 + ((self.tick as f64) * 0.25 + dart.spot[0]).sin() * 0.15,
                    )
                } else {
                    let p = ((self.tick - (dart.land - FLIGHT)) as f64 / FLIGHT as f64)
                        .clamp(0.0, 1.0);
                    let arc = (p * std::f64::consts::PI).sin() * 3.0;
                    [
                        self.origin[0] + (dart.spot[0] - self.origin[0]) * p,
                        self.origin[1]
                            + (dart.spot[1] + 0.4 - self.origin[1]) * p
                            + arc,
                        self.origin[2] + (dart.spot[2] - self.origin[2]) * p,
                    ]
                };
                glide(cx, id, at, 1.5);
            }
            if self.tick < dart.land {
                continue;
            }
            dart.fallen = true;
            hurt_zone_from(
                cx,
                dart.spot,
                self.tuning.radius,
                3.0,
                self.tuning.kind,
                self.tuning.damage,
                shield_from,
            );
            impact(
                cx,
                dart.spot,
                self.tuning.radius,
                self.rgb,
                self.ability.sound,
            );
            if let Some(id) = dart.display.take() {
                fx::discard_helper(cx.host, id);
            }
            if let Some(id) = dart.mark.take() {
                fx::discard_helper(cx.host, id);
            }
        }
        if !flying || self.tick > self.tuning.windup + self.darts.len() as i32 * 6 + 10 {
            discard(cx, &mut self.helpers);
            return Progress::Done;
        }
        if self.tick.rem_euclid(2) == 0 {
            for dart in &self.darts {
                if !dart.fallen {
                    let ring = fx::ring(lift(dart.spot, 0.1), self.tuning.radius, 24, 0.0);
                    fx::dust_points(cx.host, cx.level, [1.0, 0.5, 0.1], 0.9, &ring);
                }
            }
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        discard_on(host, &mut self.helpers);
    }
}

// Dash: a locked lane the boss rushes down.

pub struct Dash {
    cue: Playing,
    tuning: Tuning,
    rgb: [f32; 3],
    ability: &'static Ability,
    from: [f64; 3],
    to: [f64; 3],
    tick: i32,
    hit: Vec<u32>,
    struck: bool,
}

impl Dash {
    fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        ability: &'static Ability,
        tuning: Tuning,
        last: Option<u32>,
    ) -> Option<Self> {
        let from = cx.position()?;
        let (target, _) = aim(cx, rng, crate::bosses::neutrals::REACH, last)?;
        let dx = target[0] - from[0];
        let dz = target[2] - from[2];
        let len = (dx * dx + dz * dz).sqrt().max(0.5);
        // Past the target, so a step aside is still punished: the lane itself is the tell.
        let overshoot = 3.5;
        let to = [
            target[0] + dx / len * overshoot,
            target[1],
            target[2] + dz / len * overshoot,
        ];
        Some(Self {
            cue: Playing::new(ability.cue),
            tuning,
            rgb: ability.color,
            ability,
            from,
            to,
            tick: 0,
            hit: Vec::new(),
            struck: false,
        })
    }
}

impl Attack for Dash {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        if self.tick <= self.tuning.windup {
            // The lane and its edges, every other tick (a lane reads the same at half the
            // particle packets).
            if self.tick.rem_euclid(2) == 0 {
                line_tell(cx, self.from, self.to, self.rgb, 30);
                // The lane's edges, so the danger is never wider than it looks.
                let dx = self.to[0] - self.from[0];
                let dz = self.to[2] - self.from[2];
                let len = (dx * dx + dz * dz).sqrt().max(0.5);
                let side = [-dz / len * self.tuning.radius, dx / len * self.tuning.radius];
                let left = fx::line(
                    [self.from[0] + side[0], self.from[1] + 0.1, self.from[2] + side[1]],
                    [self.to[0] + side[0], self.to[1] + 0.1, self.to[2] + side[1]],
                    24,
                );
                let right = fx::line(
                    [self.from[0] - side[0], self.from[1] + 0.1, self.from[2] - side[1]],
                    [self.to[0] - side[0], self.to[1] + 0.1, self.to[2] - side[1]],
                    24,
                );
                fx::dust_points(cx.host, cx.level, [1.0, 0.5, 0.1], 0.8, &left);
                fx::dust_points(cx.host, cx.level, [1.0, 0.5, 0.1], 0.8, &right);
            }
            if self.tick == self.tuning.windup {
                if let Some(particles) = fx::particles() {
                    fx::burst(
                        cx.host,
                        cx.level,
                        particles.large_smoke,
                        self.from,
                        [0.9; 3],
                        0.05,
                        14,
                    );
                }
                fx::sound(
                    cx.host,
                    cx.level,
                    self.ability.sound,
                    self.from,
                    2.0,
                    0.8,
                );
            }
            return Progress::Running;
        }
        // The rush itself: 10 ticks down the lane, everywhere at once within its width.
        let dash = (self.tick - self.tuning.windup).min(10);
        let p = dash as f64 / 10.0;
        let at = [
            self.from[0] + (self.to[0] - self.from[0]) * p,
            self.from[1] + (self.to[1] - self.from[1]) * p,
            self.from[2] + (self.to[2] - self.from[2]) * p,
        ];
        cx.entity.teleport_to(cx.host, at, None);
        if let Some(particles) = fx::particles() {
            let trail = fx::line(self.from, at, 12);
            fx::dust_points(cx.host, cx.level, self.rgb, 1.4, &trail);
            fx::burst(
                cx.host,
                cx.level,
                particles.smoke,
                at,
                [0.6; 3],
                0.05,
                5,
            );
        }
        for (entity, pos) in victims_near(cx, at, self.tuning.radius) {
            if self.hit.contains(&entity.id()) {
                continue;
            }
            let flat = ((pos[0] - self.from[0]).powi(2) + (pos[2] - self.from[2]).powi(2))
                <= (self.to[0] - self.from[0]).powi(2) + (self.to[2] - self.from[2]).powi(2)
                    + self.tuning.radius.powi(2);
            if !flat {
                continue;
            }
            self.hit.push(entity.id());
            // The blow comes from the head of the lane, not from wherever the boss is passing:
            // the shield must face the charge.
            if self.ability.blockable
                && let Some(slot) =
                    guarding_against(&*cx.host, entity, self.from, self.tuning.kind)
            {
                block(cx.host, cx.level, entity, slot, self.tuning.damage);
                continue;
            }
            self.struck = true;
            self.tuning.kind.hurt(
                cx.host,
                entity,
                self.tuning.damage,
                Some(cx.entity),
                Some(cx.entity),
            );
            push(cx, entity, self.from, 0.9);
        }
        if dash >= 10 {
            if self.struck {
                fx::sound(
                    cx.host,
                    cx.level,
                    self.ability.sound,
                    at,
                    2.2,
                    0.7,
                );
            }
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}

// Nova: a ring around the boss.

pub struct Nova {
    cue: Playing,
    tuning: Tuning,
    rgb: [f32; 3],
    ability: &'static Ability,
    tick: i32,
    burst: i32,
    fired: bool,
}

impl Nova {
    fn start(cx: &mut Ctx<'_>, ability: &'static Ability, tuning: Tuning) -> Self {
        let _ = cx;
        Self {
            cue: Playing::new(ability.cue),
            tuning,
            rgb: ability.color,
            ability,
            tick: 0,
            burst: 0,
            fired: false,
        }
    }
}

impl Attack for Nova {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        let Some(from) = cx.position() else {
            return Progress::Done;
        };
        if !self.fired {
            let close = 1.0 - (self.tick as f64 / self.tuning.windup.max(1) as f64).min(1.0);
            ring_tell(cx, from, self.tuning.radius, close, self.rgb, self.tick);
            let column = fx::line(lift(from, 0.3), lift(from, 4.0), 12);
            fx::dust_points(cx.host, cx.level, self.rgb, 1.5, &column);
            if self.tick >= self.tuning.windup {
                self.fired = true;
                self.burst = 0;
                hurt_zone(
                    cx,
                    from,
                    self.tuning.radius,
                    4.0,
                    self.tuning.kind,
                    self.tuning.damage,
                );
                for (entity, _) in victims_near(cx, from, self.tuning.radius) {
                    push(cx, entity, from, 0.8);
                }
                impact(cx, from, self.tuning.radius, self.rgb, self.ability.sound);
            }
            return Progress::Running;
        }
        self.burst += 1;
        let p = self.burst as f64 / 12.0;
        let radius = self.tuning.radius * p;
        if radius > 0.5 {
            let ring = fx::ring(lift(from, 0.15), radius, 64, self.burst as f64 * 0.08);
            fx::dust_points(cx.host, cx.level, self.rgb, 1.4, &ring);
        }
        if self.burst >= 12 {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}

// Hex: marks struck from above, each laying its effect.

pub struct Hex {
    cue: Playing,
    tuning: Tuning,
    rgb: [f32; 3],
    ability: &'static Ability,
    marks: Vec<([f64; 3], i32, Option<u32>)>,
    tick: i32,
    helpers: Vec<u32>,
}

impl Hex {
    fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        ability: &'static Ability,
        tuning: Tuning,
        last: Option<u32>,
    ) -> Option<Self> {
        let mut hex = Self {
            cue: Playing::new(ability.cue),
            tuning,
            rgb: ability.color,
            ability,
            marks: Vec::new(),
            tick: 0,
            helpers: Vec::new(),
        };
        let fighters: Vec<[f64; 3]> = cx.fighters(crate::bosses::neutrals::REACH);
        if fighters.is_empty() && cx.target_position(crate::bosses::neutrals::REACH).is_none() {
            return None;
        }
        let _ = last;
        for index in 0..tuning.count.max(1) {
            let around = fighters
                .get(index as usize % fighters.len().max(1))
                .copied()
                .or_else(|| cx.target_position(crate::bosses::neutrals::REACH))
                .unwrap_or_else(|| cx.position().unwrap_or([0.0; 3]));
            let at = spot(cx, rng, ground(cx, around), 3.0);
            let id = mark(cx, at, ability.item, ability.color, 1.0);
            if let Some(id) = id {
                hex.helpers.push(id);
            }
            hex.marks
                .push((at, tuning.windup + index * 8, id));
        }
        Some(hex)
    }
}

impl Attack for Hex {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        let mut waiting = false;
        for index in 0..self.marks.len() {
            let (at, land, _) = self.marks[index];
            if self.tick >= land {
                continue;
            }
            waiting = true;
            let close = 1.0 - (self.tick as f64 / land.max(1) as f64).min(1.0);
            // Alternate which marks draw on each tick, so three rings never land in one tick.
            ring_tell(cx, at, self.tuning.radius, close, self.rgb, self.tick + index as i32);
        }
        // Strikes in order, so the eye can follow each one.
        for index in 0..self.marks.len() {
            let (at, land, mark) = self.marks[index];
            if self.tick != land {
                continue;
            }
            // A spore column rises and bursts at the mark (distinct from any other ability).
            let column = fx::line(lift(at, 12.0), lift(at, 0.1), 26);
            fx::dust_points(cx.host, cx.level, self.rgb, 1.4, &column);
            let base = fx::ring(lift(at, 0.3), self.tuning.radius * 0.85, 28, self.tick as f64 * 0.1);
            fx::dust_points(cx.host, cx.level, self.rgb, 1.1, &base);
            if let Some(particles) = fx::particles() {
                fx::burst(
                    cx.host,
                    cx.level,
                    particles.witch,
                    lift(at, 0.6),
                    [0.6, 0.4, 0.6],
                    0.28,
                    24,
                );
                fx::burst(
                    cx.host,
                    cx.level,
                    particles.smoke,
                    lift(at, 0.3),
                    [self.tuning.radius * 0.35; 3],
                    0.05,
                    16,
                );
            }
            hurt_zone_fx(
                cx,
                at,
                self.tuning.radius,
                3.0,
                self.tuning.kind,
                self.tuning.damage,
                self.ability.effect,
            );
            fx::sound(cx.host, cx.level, self.ability.sound, lift(at, 0.5), 2.2, 0.85);
            if let Some(id) = mark {
                fx::discard_helper(cx.host, id);
            }
            self.marks[index] = (at, land, None);
        }
        if !waiting {
            discard(cx, &mut self.helpers);
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        discard_on(host, &mut self.helpers);
    }
}

// Pull: everything around the boss is dragged in, then slammed down.

pub struct Pull {
    cue: Playing,
    tuning: Tuning,
    rgb: [f32; 3],
    ability: &'static Ability,
    tick: i32,
    pulled: bool,
    helpers: Vec<u32>,
    /// The pieces of its construct orbiting the boss, drawn inward as the pull charges.
    orbit: Vec<u32>,
}

impl Pull {
    fn start(cx: &mut Ctx<'_>, ability: &'static Ability, tuning: Tuning) -> Self {
        let mut orbit = Vec::new();
        if let Some(from) = cx.position() {
            let at = ground(cx, from);
            for index in 0..4 {
                let angle = index as f64 / 4.0 * std::f64::consts::TAU;
                let spot = [
                    at[0] + angle.cos() * 2.2,
                    at[1] + 1.4,
                    at[2] + angle.sin() * 2.2,
                ];
                let nbt = fx::item_display(ability.item, 1.1, glow(ability.color), 2);
                if let Some(id) = fx::summon_helper(
                    cx.host,
                    cx.dimension,
                    "minecraft:item_display",
                    spot,
                    nbt,
                ) {
                    orbit.push(id);
                }
            }
        }
        let mut helpers = Vec::new();
        helpers.extend(orbit.iter().copied());
        Self {
            cue: Playing::new(ability.cue),
            tuning,
            rgb: ability.color,
            ability,
            tick: 0,
            pulled: false,
            helpers,
            orbit,
        }
    }
}

impl Attack for Pull {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        let Some(from) = cx.position() else {
            discard(cx, &mut self.helpers);
            return Progress::Done;
        };
        if self.tick.rem_euclid(2) == 0 && !self.orbit.is_empty() {
            let t = self.tick as f64;
            let radius = if self.pulled {
                0.4
            } else {
                2.2 * (1.0 - (t / self.tuning.windup.max(1) as f64).min(1.0) * 0.55)
            };
            for (index, id) in self.orbit.iter().enumerate() {
                let angle = index as f64 / self.orbit.len() as f64 * std::f64::consts::TAU
                    - t * 0.18;
                let spot = [
                    from[0] + angle.cos() * radius,
                    from[1] + 1.4 + (t * 0.2 + index as f64).sin() * 0.25,
                    from[2] + angle.sin() * radius,
                ];
                glide(cx, *id, spot, 2.0);
            }
        }
        if !self.pulled {
            let close = 1.0 - (self.tick as f64 / self.tuning.windup.max(1) as f64).min(1.0);
            ring_tell(cx, from, self.tuning.radius, close, self.rgb, self.tick);
            if self.tick % 2 == 0 {
                // The spiral: the tell of a pull, drawn inward.
                let t = self.tick as f64 * 0.25;
                let spiral: Vec<[f64; 3]> = (0..28)
                    .map(|i| {
                        let r = self.tuning.radius * (0.25 + i as f64 / 28.0 * 0.75);
                        let a = t + i as f64 * 0.22;
                        [from[0] + a.cos() * r, from[1] + 0.4, from[2] + a.sin() * r]
                    })
                    .collect();
                fx::dust_points(cx.host, cx.level, self.rgb, 1.2, &spiral);
            }
            if self.tick >= self.tuning.windup {
                self.pulled = true;
                for (entity, at) in victims_near(cx, from, self.tuning.radius) {
                    let dx = from[0] - at[0];
                    let dz = from[2] - at[2];
                    let len = (dx * dx + dz * dz).sqrt().max(0.5);
                    entity.set_velocity(
                        cx.host,
                        [dx / len * 1.15, 0.42, dz / len * 1.15],
                    );
                    // A soul tether: the drag has a sound, not only a tell.
                    fx::sound(
                        cx.host,
                        cx.level,
                        "minecraft:entity.warden.sonic_charge",
                        at,
                        1.6,
                        0.6,
                    );
                }
                fx::sound(
                    cx.host,
                    cx.level,
                    self.ability.sound,
                    from,
                    2.2,
                    0.7,
                );
            }
            return Progress::Running;
        }
        let since = self.tick - self.tuning.windup;
        if since >= 10 {
            hurt_zone(
                cx,
                from,
                self.tuning.radius.min(5.0),
                3.0,
                self.tuning.kind,
                self.tuning.damage,
            );
            impact(
                cx,
                from,
                self.tuning.radius.min(5.0),
                self.rgb,
                self.ability.sound,
            );
            discard(cx, &mut self.helpers);
            return Progress::Done;
        }
        let close = 1.0 - since as f64 / 10.0;
        ring_tell(cx, from, self.tuning.radius.min(5.0), close, self.rgb, self.tick);
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        discard_on(host, &mut self.helpers);
    }
}

// Leap (and Ambush): a jump onto a marked spot, optionally from high above.

pub struct Leap {
    cue: Playing,
    tuning: Tuning,
    rgb: [f32; 3],
    ability: &'static Ability,
    start: [f64; 3],
    center: [f64; 3],
    ambush: bool,
    tick: i32,
    mark: Option<u32>,
}

impl Leap {
    fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        ability: &'static Ability,
        tuning: Tuning,
        last: Option<u32>,
        ambush: bool,
    ) -> Option<Self> {
        let start = cx.position()?;
        let (center, _) = aim(cx, rng, crate::bosses::neutrals::REACH, last)?;
        let mut leap = Self {
            cue: Playing::new(ability.cue),
            tuning,
            rgb: ability.color,
            ability,
            start,
            center,
            ambush,
            tick: 0,
            mark: None,
        };
        leap.mark = mark(cx, center, ability.item, ability.color, 1.2);
        if ambush {
            // An ambusher vanishes and reappears above the mark.
            if let Some(particles) = fx::particles() {
                fx::burst(
                    cx.host,
                    cx.level,
                    particles.large_smoke,
                    start,
                    [0.8; 3],
                    0.05,
                    18,
                );
            }
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.enderman.teleport",
                start,
                1.8,
                1.2,
            );
            // Never into a ceiling: the highest open spot above the mark, down to 3 blocks.
            let mut height = 9.0;
            while height > 3.0 {
                let probe = [
                    center[0] - 0.3,
                    center[1] + height,
                    center[2] - 0.3,
                    center[0] + 0.3,
                    center[1] + height + 1.0,
                    center[2] + 0.3,
                ];
                if !cx.level.has_collisions(&*cx.host, probe).unwrap_or(false) {
                    break;
                }
                height -= 1.0;
            }
            cx.entity
                .teleport_to(cx.host, lift(center, height), None);
        }
        Some(leap)
    }
}

impl Attack for Leap {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        let close = 1.0 - (self.tick as f64 / self.tuning.windup.max(1) as f64).min(1.0);
        ring_tell(cx, self.center, self.tuning.radius, close, self.rgb, self.tick);
        if self.tick > self.tuning.windup {
            let p = ((self.tick - self.tuning.windup) as f64 / 12.0).min(1.0);
            let at = if self.ambush {
                [
                    self.center[0],
                    self.center[1] + 9.0 * (1.0 - p),
                    self.center[2],
                ]
            } else {
                let from = self.start;
                [
                    from[0] + (self.center[0] - from[0]) * p,
                    from[1] + (self.center[1] - from[1]) * p
                        + (p * std::f64::consts::PI).sin() * 5.0,
                    from[2] + (self.center[2] - from[2]) * p,
                ]
            };
            cx.entity.teleport_to(cx.host, at, None);
            if let Some(particles) = fx::particles() {
                let trail = fx::line(self.start, at, 10);
                fx::dust_points(cx.host, cx.level, self.rgb, 1.1, &trail);
                fx::burst(
                    cx.host,
                    cx.level,
                    particles.smoke,
                    at,
                    [0.6; 3],
                    0.02,
                    4,
                );
            }
            if p >= 1.0 {
                hurt_zone(
                    cx,
                    self.center,
                    self.tuning.radius,
                    3.0,
                    self.tuning.kind,
                    self.tuning.damage,
                );
                impact(
                    cx,
                    self.center,
                    self.tuning.radius,
                    self.rgb,
                    self.ability.sound,
                );
                if let Some(id) = self.mark.take() {
                    fx::discard_helper(cx.host, id);
                }
                return Progress::Done;
            }
            return Progress::Running;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(id) = self.mark.take() {
            fx::discard_helper(host, id);
        }
    }
}

// Howl: the pack's cry, a self-buff and a call to the pack.

pub struct Howl {
    cue: Playing,
    tuning: Tuning,
    rgb: [f32; 3],
    summon: &'static str,
    tick: i32,
    called: bool,
    helpers: Vec<u32>,
    orbit: Vec<u32>,
}

impl Howl {
    fn start(cx: &mut Ctx<'_>, ability: &Ability, tuning: Tuning) -> Self {
        let mut orbit = Vec::new();
        if let Some(from) = cx.position() {
            let at = ground(cx, from);
            for index in 0..3 {
                let angle = index as f64 / 3.0 * std::f64::consts::TAU;
                let spot = [
                    at[0] + angle.cos() * 1.8,
                    at[1] + 2.6,
                    at[2] + angle.sin() * 1.8,
                ];
                let nbt = fx::item_display(ability.item, 1.0, glow(ability.color), 2);
                if let Some(id) = fx::summon_helper(
                    cx.host,
                    cx.dimension,
                    "minecraft:item_display",
                    spot,
                    nbt,
                ) {
                    orbit.push(id);
                }
            }
        }
        let mut helpers = Vec::new();
        helpers.extend(orbit.iter().copied());
        Self {
            cue: Playing::new(ability.cue),
            tuning,
            rgb: ability.color,
            summon: ability.summon.unwrap_or("minecraft:wolf"),
            tick: 0,
            called: false,
            helpers,
            orbit,
        }
    }
}

impl Attack for Howl {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        let Some(from) = cx.position() else {
            discard(cx, &mut self.helpers);
            return Progress::Done;
        };
        if self.tick.rem_euclid(2) == 0 {
            for (index, id) in self.orbit.iter().enumerate() {
                let angle = index as f64 / self.orbit.len() as f64 * std::f64::consts::TAU
                    + self.tick as f64 * 0.16;
                let spot = [
                    from[0] + angle.cos() * 1.8,
                    from[1] + 2.6 + (self.tick as f64 * 0.25 + index as f64).sin() * 0.3,
                    from[2] + angle.sin() * 1.8,
                ];
                glide(cx, *id, spot, 2.0);
            }
        }
        if let Some(particles) = fx::particles() {
            let halo = fx::ring(lift(from, 0.4), 2.6, 30, self.tick as f64 * 0.12);
            fx::dust_points(cx.host, cx.level, self.rgb, 1.2, &halo);
            if self.tick % 4 == 0 {
                fx::burst(
                    cx.host,
                    cx.level,
                    particles.crit,
                    lift(from, 1.0),
                    [1.2; 3],
                    0.12,
                    8,
                );
            }
        }
        if !self.called && self.tick >= 10 {
            self.called = true;
            let buffs = [
                ("minecraft:speed", 10, 2),
                ("minecraft:strength", 10, 1),
                ("minecraft:resistance", 8, 0),
            ];
            for (effect, seconds, level) in buffs {
                lay_effect(cx, cx.entity, effect, seconds, level);
            }
            let mut where_to = Vec::new();
            for index in 0..self.tuning.count.max(1) {
                let angle = index as f64 / self.tuning.count.max(1) as f64
                    * std::f64::consts::TAU
                    + rng.unit();
                where_to.push(ground(
                    cx,
                    [
                        from[0] + angle.cos() * 3.5,
                        from[1],
                        from[2] + angle.sin() * 3.5,
                    ],
                ));
            }
            sustain::summon(
                cx.host,
                cx.dimension,
                self.summon,
                &where_to,
                super::profile::SUMMONED_LIFETIME,
                self.rgb,
            );
        }
        if self.tick > 40 {
            discard(cx, &mut self.helpers);
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        discard_on(host, &mut self.helpers);
    }
}
