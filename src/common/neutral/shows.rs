//! the common::neutral brain's showpiece abilities: each boss's own constructs, tethers, arena effects and
//! chases. One implementation per [`Shape`] that is not a plain blow (those live in
//! `attacks.rs`). Every one builds its tell to match the zone that hurts, locks blue then
//! orange, removes every display it summoned, and only hurts what `Ctx::hits` allows.
use mod_api::ServerHost;

use crate::common::boss::{self, Attack, Ctx, Progress, block, guarding_against, lift};
use crate::common::cue::Playing;
use crate::common::fx;
use crate::common::rng::Rng;

use super::attacks::{
    aim, discard, discard_on, glide, glow, ground, hurt_annulus, hurt_zone, hurt_zone_fx,
    impact, lay_effect, mark, push, ring_tell, spot, victims_near, yaw, zone_caught,
};
use super::profile::{Ability, Shape, Tuning};

type Boxed = Option<Box<dyn Attack>>;

/// Starts the showpiece `ability` for its shape.
pub(crate) fn start(
    cx: &mut Ctx<'_>,
    rng: &mut Rng,
    ability: &'static Ability,
    tuning: Tuning,
    last: Option<u32>,
) -> Boxed {
    match ability.shape {
        Shape::Verdict => Some(Box::new(Verdict::start(cx, rng, ability, tuning, last)?)),
        Shape::Cage => Some(Box::new(Cage::start(cx, rng, ability, tuning, last)?)),
        Shape::Cross => Some(Box::new(Cross::start(cx, ability, tuning))),
        Shape::Blink => Some(Box::new(Blink::start(cx, rng, ability, tuning, last)?)),
        Shape::Gaze => Some(Box::new(Gaze::start(cx, rng, ability, tuning, last)?)),
        Shape::Bloom => Some(Box::new(Bloom::start(cx, ability, tuning)?)),
        Shape::Patch => Some(Box::new(Patch::start(cx, rng, ability, tuning)?)),
        Shape::Swarm => Some(Box::new(Swarm::start(cx, ability, tuning))),
        Shape::Spokes => Some(Box::new(Spokes::start(cx, ability, tuning))),
        Shape::Cone => Some(Box::new(Cone::start(cx, ability, tuning))),
        Shape::Collapse => Some(Box::new(Collapse::start(cx, rng, ability, tuning, last)?)),
        Shape::Drop => Some(Box::new(Fall::start(cx, rng, ability, tuning)?)),
        Shape::Anchor => Some(Box::new(Anchor::start(cx, rng, ability, tuning, last)?)),
        Shape::Wave => Some(Box::new(Wave::start(cx, rng, ability, tuning, last)?)),
        Shape::Geysers => Some(Box::new(Geysers::start(cx, rng, ability, tuning, last)?)),
        Shape::Whirlpool => Some(Box::new(Whirlpool::start(cx, rng, ability, tuning, last)?)),
        Shape::Pursuit => Some(Box::new(Pursuit::start(cx, ability, tuning))),
        _ => None,
    }
}

const WARN: [f32; 3] = [1.0, 0.5, 0.1];

/// A floating item display at `at`, glowing in `rgb`.
fn spawn_item(
    cx: &mut Ctx<'_>,
    at: [f64; 3],
    item: &str,
    rgb: [f32; 3],
    scale: f32,
) -> Option<u32> {
    let nbt = fx::item_display(item, scale, glow(rgb), 1);
    fx::summon_helper(cx.host, cx.dimension, "minecraft:item_display", at, nbt)
}

fn flat(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

// Verdict: a heavy iron construct assembles above the mark and crashes down.

struct Verdict {
    cue: Playing,
    tuning: Tuning,
    rgb: [f32; 3],
    ability: &'static Ability,
    center: [f64; 3],
    tick: i32,
    helpers: Vec<u32>,
    head: Option<u32>,
    shards: Vec<u32>,
}

impl Verdict {
    fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        ability: &'static Ability,
        tuning: Tuning,
        last: Option<u32>,
    ) -> Option<Self> {
        let (center, _) = aim(cx, rng, crate::bosses::neutrals::REACH, last)?;
        let mut v = Self {
            cue: Playing::new(ability.cue),
            tuning,
            rgb: ability.color,
            ability,
            center,
            tick: 0,
            helpers: Vec::new(),
            head: None,
            shards: Vec::new(),
        };
        if let Some(id) = spawn_item(cx, lift(center, 9.0), ability.item, ability.color, 2.6) {
            v.head = Some(id);
            v.helpers.push(id);
        }
        for index in 0..4 {
            let angle = index as f64 / 4.0 * std::f64::consts::TAU;
            let at = [
                center[0] + angle.cos() * 1.1,
                center[1] + 9.0,
                center[2] + angle.sin() * 1.1,
            ];
            if let Some(id) = spawn_item(cx, at, "minecraft:iron_block", ability.color, 0.75) {
                v.shards.push(id);
                v.helpers.push(id);
            }
        }
        Some(v)
    }
}

impl Attack for Verdict {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        let windup = self.tuning.windup.max(1);
        let close = 1.0 - (self.tick as f64 / windup as f64).min(1.0);
        ring_tell(cx, self.center, self.tuning.radius, close, self.rgb, self.tick);
        let p = (self.tick as f64 / windup as f64).min(1.0);
        let height = 9.0 - p * p * 5.0;
        let shake = if windup - self.tick <= 8 {
            ((self.tick * 7) % 5) as f64 * 0.06 - 0.12
        } else {
            0.0
        };
        if let Some(id) = self.head {
            glide(
                cx,
                id,
                [
                    self.center[0] + shake,
                    self.center[1] + height + 0.6,
                    self.center[2] - shake,
                ],
                1.0,
            );
        }
        if self.tick % 2 == 0 {
            let angle = self.tick as f64 * 0.08;
            for (index, id) in self.shards.iter().enumerate() {
                let a = angle + index as f64 / 4.0 * std::f64::consts::TAU;
                glide(
                    cx,
                    *id,
                    [
                        self.center[0] + a.cos() * 1.1,
                        self.center[1] + height + 0.2,
                        self.center[2] + a.sin() * 1.1,
                    ],
                    2.0,
                );
            }
        }
        if self.tick % 3 == 0 {
            let guide = fx::line(lift(self.center, 0.3), lift(self.center, height), 10);
            fx::dust_points(cx.host, cx.level, self.rgb, 0.9, &guide);
        }
        if self.tick >= windup {
            hurt_zone(
                cx,
                self.center,
                self.tuning.radius,
                3.0,
                self.tuning.kind,
                self.tuning.damage,
            );
            impact(cx, self.center, self.tuning.radius, self.rgb, self.ability.sound);
            discard(cx, &mut self.helpers);
            self.head = None;
            self.shards.clear();
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        discard_on(host, &mut self.helpers);
    }
}

// Cage: an annulus of iron bars slams down around the mark; the centre is safe.

struct Cage {
    cue: Playing,
    tuning: Tuning,
    rgb: [f32; 3],
    ability: &'static Ability,
    center: [f64; 3],
    inner: f64,
    tick: i32,
    helpers: Vec<u32>,
    bars: Vec<u32>,
}

impl Cage {
    fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        ability: &'static Ability,
        tuning: Tuning,
        last: Option<u32>,
    ) -> Option<Self> {
        let (center, _) = aim(cx, rng, crate::bosses::neutrals::REACH, last)?;
        let inner = (tuning.radius * 0.38).max(1.2).min((tuning.radius - 1.2).max(0.6));
        let mut cage = Self {
            cue: Playing::new(ability.cue),
            tuning,
            rgb: ability.color,
            ability,
            center,
            inner,
            tick: 0,
            helpers: Vec::new(),
            bars: Vec::new(),
        };
        let mid = (inner + tuning.radius) * 0.5;
        for index in 0..8 {
            let angle = index as f64 / 8.0 * std::f64::consts::TAU;
            let at = [
                center[0] + angle.cos() * mid,
                center[1] + 3.2,
                center[2] + angle.sin() * mid,
            ];
            if let Some(id) = spawn_item(cx, at, ability.item, ability.color, 1.0) {
                cage.bars.push(id);
                cage.helpers.push(id);
            }
        }
        Some(cage)
    }
}

impl Attack for Cage {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        let windup = self.tuning.windup.max(1);
        let close = 1.0 - (self.tick as f64 / windup as f64).min(1.0);
        if self.tick % 2 == 0 {
            let rgb = if close <= 0.22 { WARN } else { self.rgb };
            let outer = fx::ring(lift(self.center, 0.08), self.tuning.radius, 40, self.tick as f64 * 0.02);
            fx::dust_points(cx.host, cx.level, rgb, 1.2, &outer);
            let inner = fx::ring(lift(self.center, 0.14), self.inner, 22, -self.tick as f64 * 0.03);
            fx::dust_points(cx.host, cx.level, WARN, 1.0, &inner);
        }
        let mid = (self.inner + self.tuning.radius) * 0.5;
        let height = 0.4 + 2.8 * close;
        for (index, id) in self.bars.iter().enumerate() {
            let angle = index as f64 / 8.0 * std::f64::consts::TAU + self.tick as f64 * 0.04;
            let at = [
                self.center[0] + angle.cos() * mid,
                self.center[1] + height,
                self.center[2] + angle.sin() * mid,
            ];
            glide(cx, *id, at, 1.0);
        }
        if self.tick >= windup {
            hurt_annulus(
                cx,
                self.center,
                self.inner,
                self.tuning.radius,
                3.0,
                self.tuning.kind,
                self.tuning.damage,
            );
            impact(cx, self.center, self.tuning.radius, self.rgb, self.ability.sound);
            discard(cx, &mut self.helpers);
            self.bars.clear();
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        discard_on(host, &mut self.helpers);
    }
}

// Cross: twin crossing rift slashes centred on the mark (a short combo).

struct Cross {
    cue: Playing,
    tuning: Tuning,
    rgb: [f32; 3],
    ability: &'static Ability,
    tick: i32,
    blow: i32,
    left: i32,
    aim_at: [f64; 3],
    eye: Option<u32>,
    helpers: Vec<u32>,
}

const CROSS_HALF_WIDTH: f64 = 0.9;

impl Cross {
    fn start(cx: &mut Ctx<'_>, ability: &'static Ability, tuning: Tuning) -> Self {
        let aim_at = cx
            .target_position(crate::bosses::neutrals::REACH)
            .map(|at| ground(cx, at))
            .or_else(|| cx.position().map(|at| ground(cx, at)))
            .unwrap_or([0.0; 3]);
        let mut cross = Self {
            cue: Playing::new(ability.cue),
            tuning,
            rgb: ability.color,
            ability,
            tick: 0,
            blow: 0,
            left: tuning.count.max(1),
            aim_at,
            eye: None,
            helpers: Vec::new(),
        };
        if let Some(id) = mark(cx, aim_at, ability.item, ability.color, 0.9) {
            cross.eye = Some(id);
            cross.helpers.push(id);
        }
        cross
    }

    fn window(&self) -> i32 {
        if self.left == self.tuning.count.max(1) {
            self.tuning.windup
        } else {
            ((self.tuning.windup as f64 * 0.6) as i32).max(8)
        }
    }
}

impl Attack for Cross {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        let Some(from) = cx.position() else {
            discard(cx, &mut self.helpers);
            return Progress::Done;
        };
        let window = self.window();
        if self.blow + 8 < window
            && let Some(at) = cx.target_position(crate::bosses::neutrals::REACH)
        {
            self.aim_at = ground(cx, at);
        }
        self.aim_at = ground(cx, self.aim_at);
        if let Some(id) = self.eye
            && self.tick % 2 == 0
        {
            glide(cx, id, lift(self.aim_at, 0.45), 2.0);
        }
        let dx = self.aim_at[0] - from[0];
        let dz = self.aim_at[2] - from[2];
        let len = (dx * dx + dz * dz).sqrt().max(0.3);
        let dir = [dx / len, dz / len];
        let side = [-dir[1], dir[0]];
        let rgb = if window - self.blow <= 8 { WARN } else { self.rgb };
        if self.tick % 2 == 0 {
            for axis in 0..2 {
                let a = if axis == 0 { dir } else { side };
                let n = if axis == 0 { side } else { dir };
                for sign in [-1.0_f64, 1.0] {
                    let p0 = [
                        self.aim_at[0] - a[0] * self.tuning.radius + n[0] * CROSS_HALF_WIDTH * sign,
                        self.aim_at[1] + 0.12,
                        self.aim_at[2] - a[1] * self.tuning.radius + n[1] * CROSS_HALF_WIDTH * sign,
                    ];
                    let p1 = [
                        self.aim_at[0] + a[0] * self.tuning.radius + n[0] * CROSS_HALF_WIDTH * sign,
                        self.aim_at[1] + 0.12,
                        self.aim_at[2] + a[1] * self.tuning.radius + n[1] * CROSS_HALF_WIDTH * sign,
                    ];
                    let pts = fx::line(p0, p1, 8);
                    fx::dust_points(cx.host, cx.level, rgb, 0.9, &pts);
                }
            }
        }
        self.blow += 1;
        if self.blow >= window {
            let mut hit = false;
            for (entity, at) in victims_near(cx, self.aim_at, self.tuning.radius + 1.0) {
                let vx = at[0] - self.aim_at[0];
                let vz = at[2] - self.aim_at[2];
                let along = vx * dir[0] + vz * dir[1];
                let across = vx * side[0] + vz * side[1];
                let in_cross = (along.abs() <= self.tuning.radius
                    && across.abs() <= CROSS_HALF_WIDTH)
                    || (across.abs() <= self.tuning.radius
                        && along.abs() <= CROSS_HALF_WIDTH);
                if !in_cross {
                    continue;
                }
                if self.ability.blockable
                    && let Some(slot) =
                        guarding_against(&*cx.host, entity, from, self.tuning.kind)
                {
                    block(cx.host, cx.level, entity, slot, self.tuning.damage);
                    continue;
                }
                if self.tuning.kind.hurt(
                    cx.host,
                    entity,
                    self.tuning.damage,
                    Some(cx.entity),
                    Some(cx.entity),
                ) && let Some(effect) = self.ability.effect
                {
                    lay_effect(cx, entity, effect, 5, 0);
                }
                push(cx, entity, self.aim_at, 0.5);
                hit = true;
            }
            if hit {
                fx::sound(
                    cx.host,
                    cx.level,
                    "minecraft:entity.player.attack.sweep",
                    lift(self.aim_at, 0.5),
                    2.2,
                    0.7,
                );
            }
            fx::sound(
                cx.host,
                cx.level,
                self.ability.sound,
                lift(self.aim_at, 0.5),
                2.2,
                0.75,
            );
            cx.entity.set_rotation(cx.host, yaw(from, self.aim_at), 0.0);
            self.blow = 0;
            self.left -= 1;
            if self.left <= 0 {
                discard(cx, &mut self.helpers);
                self.eye = None;
                return Progress::Done;
            }
            let near = victims_near(cx, from, self.tuning.radius + 6.0);
            if let Some((_, at)) = near.into_iter().min_by(|a, b| {
                boss::distance(a.1, from).total_cmp(&boss::distance(b.1, from))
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

// Blink: the enderman waits, then teleports to the rim of the locked circle and strikes.

struct Blink {
    cue: Playing,
    tuning: Tuning,
    rgb: [f32; 3],
    ability: &'static Ability,
    center: [f64; 3],
    tick: i32,
    helpers: Vec<u32>,
}

impl Blink {
    fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        ability: &'static Ability,
        tuning: Tuning,
        last: Option<u32>,
    ) -> Option<Self> {
        let (center, _) = aim(cx, rng, crate::bosses::neutrals::REACH, last)?;
        let mut blink = Self {
            cue: Playing::new(ability.cue),
            tuning,
            rgb: ability.color,
            ability,
            center,
            tick: 0,
            helpers: Vec::new(),
        };
        if let Some(id) = mark(cx, center, ability.item, ability.color, 1.0) {
            blink.helpers.push(id);
        }
        Some(blink)
    }
}

impl Attack for Blink {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        let windup = self.tuning.windup.max(1);
        if self.tick + 8 < windup
            && let Some(at) = cx.target_position(crate::bosses::neutrals::REACH)
        {
            self.center = ground(cx, at);
        }
        self.center = ground(cx, self.center);
        let close = 1.0 - (self.tick as f64 / windup as f64).min(1.0);
        ring_tell(cx, self.center, self.tuning.radius, close, self.rgb, self.tick);
        if self.tick % 2 == 0 {
            let column = fx::line(lift(self.center, 0.2), lift(self.center, 2.8), 10);
            fx::dust_points(cx.host, cx.level, self.rgb, 1.1, &column);
        }
        if self.tick >= windup {
            if let Some(from) = cx.position() {
                let dx = from[0] - self.center[0];
                let dz = from[2] - self.center[2];
                let len = (dx * dx + dz * dz).sqrt();
                let (ux, uz) = if len > 0.2 {
                    (dx / len, dz / len)
                } else {
                    (1.0, 0.0)
                };
                let rim = ground(
                    cx,
                    [
                        self.center[0] + ux * (self.tuning.radius + 0.6),
                        self.center[1],
                        self.center[2] + uz * (self.tuning.radius + 0.6),
                    ],
                );
                cx.entity.teleport_to(cx.host, rim, None);
                if let Some(particles) = fx::particles() {
                    fx::burst(
                        cx.host,
                        cx.level,
                        particles.reverse_portal,
                        lift(self.center, 0.9),
                        [1.2, 0.8, 1.2],
                        0.15,
                        28,
                    );
                    fx::burst(
                        cx.host,
                        cx.level,
                        particles.witch,
                        lift(self.center, 0.6),
                        [0.8, 0.4, 0.8],
                        0.2,
                        12,
                    );
                }
                let caught = zone_caught(cx, self.center, 0.0, self.tuning.radius, 3.0);
                let mut hit = false;
                for (entity, _) in caught {
                    if self.ability.blockable
                        && let Some(slot) =
                            guarding_against(&*cx.host, entity, rim, self.tuning.kind)
                    {
                        block(cx.host, cx.level, entity, slot, self.tuning.damage);
                        continue;
                    }
                    if self.tuning.kind.hurt(
                        cx.host,
                        entity,
                        self.tuning.damage,
                        Some(cx.entity),
                        Some(cx.entity),
                    ) && let Some(effect) = self.ability.effect
                    {
                        lay_effect(cx, entity, effect, 5, 0);
                    }
                    push(cx, entity, self.center, 0.5);
                    hit = true;
                }
                if hit {
                    fx::sound(
                        cx.host,
                        cx.level,
                        "minecraft:entity.player.attack.strong",
                        lift(self.center, 0.6),
                        2.0,
                        0.8,
                    );
                }
                fx::sound(
                    cx.host,
                    cx.level,
                    self.ability.sound,
                    lift(self.center, 0.6),
                    2.2,
                    0.9,
                );
            }
            discard(cx, &mut self.helpers);
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        discard_on(host, &mut self.helpers);
    }
}

// Gaze: a giant eye tethers the mark, then bursts it.

struct Gaze {
    cue: Playing,
    tuning: Tuning,
    rgb: [f32; 3],
    ability: &'static Ability,
    center: [f64; 3],
    tick: i32,
    eye: Option<u32>,
    helpers: Vec<u32>,
}

impl Gaze {
    fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        ability: &'static Ability,
        tuning: Tuning,
        last: Option<u32>,
    ) -> Option<Self> {
        let (center, _) = aim(cx, rng, crate::bosses::neutrals::REACH, last)?;
        let mut gaze = Self {
            cue: Playing::new(ability.cue),
            tuning,
            rgb: ability.color,
            ability,
            center,
            tick: 0,
            eye: None,
            helpers: Vec::new(),
        };
        if let Some(id) = spawn_item(cx, lift(center, 2.2), ability.item, ability.color, 2.2) {
            gaze.eye = Some(id);
            gaze.helpers.push(id);
        }
        Some(gaze)
    }
}

impl Attack for Gaze {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        let windup = self.tuning.windup.max(1);
        if self.tick + 8 < windup
            && let Some(at) = cx.target_position(crate::bosses::neutrals::REACH)
        {
            self.center = ground(cx, at);
        }
        self.center = ground(cx, self.center);
        let close = 1.0 - (self.tick as f64 / windup as f64).min(1.0);
        let bob = 2.1 + (self.tick as f64 * 0.18).sin() * 0.25;
        let eye_at = lift(self.center, bob);
        if let Some(id) = self.eye {
            glide(cx, id, eye_at, 2.0);
        }
        ring_tell(cx, self.center, self.tuning.radius, close, self.rgb, self.tick);
        if self.tick % 2 == 0
            && let Some(eyes) = cx.eyes()
        {
            let tether = fx::line(eyes, eye_at, 14);
            fx::dust_points(cx.host, cx.level, self.rgb, 1.2, &tether);
        }
        if self.tick >= windup {
            if let Some(eyes) = cx.eyes() {
                let beam = fx::line(eyes, lift(self.center, 0.3), 22);
                fx::dust_points(cx.host, cx.level, self.rgb, 1.6, &beam);
            }
            let pillar = fx::line(eye_at, lift(self.center, 0.2), 12);
            fx::dust_points(cx.host, cx.level, self.rgb, 1.4, &pillar);
            if let Some(particles) = fx::particles() {
                fx::burst(
                    cx.host,
                    cx.level,
                    particles.reverse_portal,
                    lift(self.center, 0.8),
                    [1.0, 0.7, 1.0],
                    0.16,
                    28,
                );
                fx::burst(
                    cx.host,
                    cx.level,
                    particles.witch,
                    lift(self.center, 0.5),
                    [0.7, 0.4, 0.7],
                    0.22,
                    16,
                );
            }
            hurt_zone(
                cx,
                self.center,
                self.tuning.radius,
                3.0,
                self.tuning.kind,
                self.tuning.damage,
            );
            fx::sound(
                cx.host,
                cx.level,
                self.ability.sound,
                lift(self.center, 0.6),
                2.4,
                0.8,
            );
            discard(cx, &mut self.helpers);
            self.eye = None;
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        discard_on(host, &mut self.helpers);
    }
}

// Bloom: a ring of eye-petals around the boss; the gaps and the centre are safe.

struct Bloom {
    cue: Playing,
    tuning: Tuning,
    rgb: [f32; 3],
    ability: &'static Ability,
    center: [f64; 3],
    tick: i32,
    fired: bool,
    burst: i32,
    helpers: Vec<u32>,
    eyes: Vec<u32>,
    petals: Vec<[f64; 3]>,
    petal_r: f64,
}

impl Bloom {
    fn start(cx: &mut Ctx<'_>, ability: &'static Ability, tuning: Tuning) -> Option<Self> {
        let pos = cx.position()?;
        let center = ground(cx, pos);
        let count = tuning.count.max(1) as usize;
        let ring_r = tuning.radius * 0.68;
        let petal_r = tuning.radius * 0.30;
        let petals: Vec<[f64; 3]> = (0..count)
            .map(|index| {
                let angle = index as f64 / count as f64 * std::f64::consts::TAU;
                [
                    center[0] + angle.cos() * ring_r,
                    center[1],
                    center[2] + angle.sin() * ring_r,
                ]
            })
            .collect();
        let mut bloom = Self {
            cue: Playing::new(ability.cue),
            tuning,
            rgb: ability.color,
            ability,
            center,
            tick: 0,
            fired: false,
            burst: 0,
            helpers: Vec::new(),
            eyes: Vec::new(),
            petals,
            petal_r,
        };
        for index in 0..count {
            let angle = index as f64 / count as f64 * std::f64::consts::TAU;
            let at = [
                center[0] + angle.cos() * ring_r,
                center[1] + 2.2,
                center[2] + angle.sin() * ring_r,
            ];
            if let Some(id) = spawn_item(cx, at, ability.item, ability.color, 1.3) {
                bloom.eyes.push(id);
                bloom.helpers.push(id);
            }
        }
        Some(bloom)
    }
}

impl Attack for Bloom {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        let windup = self.tuning.windup.max(1);
        if !self.fired {
            let close = 1.0 - (self.tick as f64 / windup as f64).min(1.0);
            if self.tick % 2 == 0 {
                let count = self.eyes.len().max(1) as f64;
                for (index, id) in self.eyes.iter().enumerate() {
                    let angle = index as f64 / count * std::f64::consts::TAU
                        + self.tick as f64 * 0.03;
                    let radius = self.tuning.radius * 0.68;
                    let at = [
                        self.center[0] + angle.cos() * radius,
                        self.center[1] + 2.2 + (self.tick as f64 * 0.15 + index as f64).sin() * 0.3,
                        self.center[2] + angle.sin() * radius,
                    ];
                    glide(cx, *id, at, 2.0);
                }
            }
            let rgb = if close <= 0.3 { WARN } else { self.rgb };
            for (index, petal) in self.petals.iter().enumerate() {
                if (self.tick + index as i32).rem_euclid(2) == 0 {
                    let ring = fx::ring(lift(*petal, 0.1), self.petal_r, 22, 0.0);
                    fx::dust_points(cx.host, cx.level, rgb, 1.1, &ring);
                }
            }
            if self.tick >= windup {
                self.fired = true;
                self.burst = 0;
                let caught = zone_caught(
                    cx,
                    self.center,
                    0.0,
                    self.tuning.radius * 1.05 + self.petal_r,
                    3.0,
                );
                for (entity, at) in caught {
                    let in_petal = self
                        .petals
                        .iter()
                        .any(|petal| flat(at, *petal) <= self.petal_r);
                    if in_petal {
                        self.tuning.kind.hurt(
                            cx.host,
                            entity,
                            self.tuning.damage,
                            Some(cx.entity),
                            Some(cx.entity),
                        );
                    }
                }
                for petal in &self.petals {
                    let ring = fx::ring(lift(*petal, 0.15), self.petal_r, 22, 0.0);
                    fx::dust_points(cx.host, cx.level, self.rgb, 1.5, &ring);
                    if let Some(particles) = fx::particles() {
                        fx::burst(
                            cx.host,
                            cx.level,
                            particles.reverse_portal,
                            lift(*petal, 0.8),
                            [0.8, 0.5, 0.8],
                            0.14,
                            10,
                        );
                    }
                }
                fx::sound(
                    cx.host,
                    cx.level,
                    self.ability.sound,
                    lift(self.center, 0.8),
                    2.4,
                    0.8,
                );
                discard(cx, &mut self.helpers);
                self.eyes.clear();
            }
            return Progress::Running;
        }
        self.burst += 1;
        if self.burst >= 6 {
            return Progress::Done;
        }
        if self.burst % 2 == 0 {
            for petal in &self.petals {
                let ring = fx::ring(lift(*petal, 0.12), self.petal_r, 16, 0.0);
                fx::dust_points(cx.host, cx.level, self.rgb, 1.0, &ring);
            }
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        discard_on(host, &mut self.helpers);
    }
}

// Patch: cobwebs burst at marked spots, then linger as a slowing web.

struct PatchSpot {
    at: [f64; 3],
    burst_at: i32,
    display: Option<u32>,
    burst: bool,
}

struct Patch {
    cue: Playing,
    tuning: Tuning,
    rgb: [f32; 3],
    ability: &'static Ability,
    tick: i32,
    spots: Vec<PatchSpot>,
    helpers: Vec<u32>,
}

const WEB_LINGER: i32 = 80;

impl Patch {
    fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        ability: &'static Ability,
        tuning: Tuning,
    ) -> Option<Self> {
        let fighters = cx.fighters(crate::bosses::neutrals::REACH);
        if fighters.is_empty() && cx.target_position(crate::bosses::neutrals::REACH).is_none() {
            return None;
        }
        let mut patch = Self {
            cue: Playing::new(ability.cue),
            tuning,
            rgb: ability.color,
            ability,
            tick: 0,
            spots: Vec::new(),
            helpers: Vec::new(),
        };
        let count = tuning.count.max(1);
        for index in 0..count {
            let around = fighters
                .get(index as usize % fighters.len().max(1))
                .copied()
                .or_else(|| cx.target_position(crate::bosses::neutrals::REACH))
                .unwrap_or_else(|| cx.position().unwrap_or([0.0; 3]));
            let at = spot(cx, rng, ground(cx, around), 3.0);
            let display = mark(cx, at, ability.item, ability.color, 1.3);
            if let Some(id) = display {
                patch.helpers.push(id);
            }
            patch.spots.push(PatchSpot {
                at,
                burst_at: tuning.windup + index * 6,
                display,
                burst: false,
            });
        }
        Some(patch)
    }
}

impl Attack for Patch {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        let mut alive = false;
        for index in 0..self.spots.len() {
            let at = self.spots[index].at;
            let burst_at = self.spots[index].burst_at;
            let burst = self.spots[index].burst;
            if self.tick < burst_at {
                alive = true;
                let close = 1.0 - self.tick as f64 / burst_at.max(1) as f64;
                ring_tell(cx, at, self.tuning.radius, close, self.rgb, self.tick + index as i32);
            } else if self.tick == burst_at && !burst {
                alive = true;
                self.spots[index].burst = true;
                hurt_zone_fx(
                    cx,
                    at,
                    self.tuning.radius,
                    3.0,
                    self.tuning.kind,
                    self.tuning.damage,
                    None,
                );
                let ring = fx::ring(lift(at, 0.15), self.tuning.radius, 26, 0.0);
                fx::dust_points(cx.host, cx.level, self.rgb, 1.4, &ring);
                if let Some(particles) = fx::particles() {
                    fx::burst(
                        cx.host,
                        cx.level,
                        particles.smoke,
                        lift(at, 0.4),
                        [self.tuning.radius * 0.35; 3],
                        0.05,
                        16,
                    );
                }
                fx::sound(cx.host, cx.level, self.ability.sound, lift(at, 0.4), 2.2, 0.8);
            } else if self.tick <= burst_at + WEB_LINGER {
                alive = true;
                if (self.tick + index as i32) % 5 == 0 {
                    let effect = self.ability.effect.unwrap_or("minecraft:slowness");
                    for (entity, _) in victims_near(cx, at, self.tuning.radius) {
                        lay_effect(cx, entity, effect, 2, 0);
                    }
                }
                if (self.tick + index as i32) % 8 == 0 {
                    let ring = fx::ring(lift(at, 0.12), self.tuning.radius, 18, 0.0);
                    fx::dust_points(cx.host, cx.level, self.rgb, 0.8, &ring);
                }
            } else if let Some(id) = self.spots[index].display.take() {
                fx::discard_helper(cx.host, id);
            }
        }
        if !alive {
            discard(cx, &mut self.helpers);
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        discard_on(host, &mut self.helpers);
    }
}

// Swarm: glowing spiderlings of light that chase the fighters and burst.

struct Bug {
    id: Option<u32>,
    at: [f64; 3],
    fuse: i32,
    gone: bool,
}

struct Swarm {
    cue: Playing,
    tuning: Tuning,
    rgb: [f32; 3],
    ability: &'static Ability,
    tick: i32,
    spawned: bool,
    born: i32,
    hunt: Vec<[f64; 3]>,
    bugs: Vec<Bug>,
    helpers: Vec<u32>,
}

const BUG_SPEED: f64 = 0.19;
const BUG_FUSE: i32 = 10;
const BUG_LIFE: i32 = 70;

impl Swarm {
    fn start(_cx: &mut Ctx<'_>, ability: &'static Ability, tuning: Tuning) -> Self {
        Self {
            cue: Playing::new(ability.cue),
            tuning,
            rgb: ability.color,
            ability,
            tick: 0,
            spawned: false,
            born: 0,
            hunt: Vec::new(),
            bugs: Vec::new(),
            helpers: Vec::new(),
        }
    }
}

impl Attack for Swarm {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        let Some(from) = cx.position() else {
            discard(cx, &mut self.helpers);
            return Progress::Done;
        };
        if !self.spawned {
            let windup = self.tuning.windup.max(1);
            if self.tick % 3 == 0 {
                let ring = fx::ring(lift(ground(cx, from), 0.2), 1.6, 16, self.tick as f64 * 0.2);
                fx::dust_points(cx.host, cx.level, self.rgb, 1.0, &ring);
            }
            if self.tick >= windup {
                self.spawned = true;
                self.born = self.tick;
                let count = self.tuning.count.max(1);
                for index in 0..count {
                    let angle = index as f64 / count as f64 * std::f64::consts::TAU
                        + self.tick as f64 * 0.05;
                    let mut at = ground(
                        cx,
                        [
                            from[0] + angle.cos() * 2.0,
                            from[1],
                            from[2] + angle.sin() * 2.0,
                        ],
                    );
                    at[1] += 0.45;
                    let id = spawn_item(cx, at, self.ability.item, self.rgb, 0.6);
                    if let Some(id) = id {
                        self.helpers.push(id);
                    }
                    self.bugs.push(Bug {
                        id,
                        at,
                        fuse: 0,
                        gone: false,
                    });
                }
                if let Some(particles) = fx::particles() {
                    fx::burst(
                        cx.host,
                        cx.level,
                        particles.large_smoke,
                        lift(from, 0.3),
                        [1.0; 3],
                        0.06,
                        16,
                    );
                }
                fx::sound(cx.host, cx.level, self.ability.sound, lift(from, 0.4), 2.0, 0.8);
                self.hunt = cx.fighters(14.0);
            }
            return Progress::Running;
        }
        if self.tick % 4 == 0 {
            let fresh = cx.fighters(16.0);
            if !fresh.is_empty() {
                self.hunt = fresh;
            }
        }
        let mut any = false;
        for index in 0..self.bugs.len() {
            if self.bugs[index].gone {
                continue;
            }
            any = true;
            let at = self.bugs[index].at;
            let fuse = self.bugs[index].fuse;
            if fuse > 0 {
                if let Some(id) = self.bugs[index].id {
                    glide(cx, id, at, 1.0);
                }
                if fuse <= BUG_FUSE && (self.tick + index as i32).rem_euclid(2) == 0 {
                    let rgb = if fuse <= 4 { WARN } else { self.rgb };
                    let ring = fx::ring(lift(at, 0.08), self.tuning.radius, 18, 0.0);
                    fx::dust_points(cx.host, cx.level, rgb, 1.1, &ring);
                }
                let next = fuse - 1;
                self.bugs[index].fuse = next;
                if next == 0 {
                    self.bugs[index].gone = true;
                    let ground_at = [at[0], at[1] - 0.45, at[2]];
                    hurt_zone_fx(
                        cx,
                        ground_at,
                        self.tuning.radius,
                        3.0,
                        self.tuning.kind,
                        self.tuning.damage,
                        self.ability.effect,
                    );
                    let ring = fx::ring(lift(ground_at, 0.15), self.tuning.radius, 22, 0.0);
                    fx::dust_points(cx.host, cx.level, self.rgb, 1.3, &ring);
                    if let Some(particles) = fx::particles() {
                        fx::burst(
                            cx.host,
                            cx.level,
                            particles.large_smoke,
                            lift(ground_at, 0.4),
                            [0.7; 3],
                            0.05,
                            12,
                        );
                        fx::burst(
                            cx.host,
                            cx.level,
                            particles.crit,
                            lift(ground_at, 0.5),
                            [0.8; 3],
                            0.2,
                            10,
                        );
                    }
                    fx::sound(
                        cx.host,
                        cx.level,
                        self.ability.sound,
                        lift(ground_at, 0.4),
                        1.8,
                        1.1,
                    );
                    if let Some(id) = self.bugs[index].id.take() {
                        fx::discard_helper(cx.host, id);
                    }
                }
                continue;
            }
            if self.tick - self.born > BUG_LIFE {
                self.bugs[index].gone = true;
                if let Some(id) = self.bugs[index].id.take() {
                    fx::discard_helper(cx.host, id);
                }
                if let Some(particles) = fx::particles() {
                    fx::burst(cx.host, cx.level, particles.smoke, at, [0.4; 3], 0.04, 8);
                }
                continue;
            }
            let goal = self
                .hunt
                .iter()
                .copied()
                .min_by(|a, b| flat(*a, at).total_cmp(&flat(*b, at)));
            if let Some(goal) = goal {
                let d = flat(goal, at);
                if d <= 1.6 {
                    self.bugs[index].fuse = BUG_FUSE;
                    continue;
                }
                let step = BUG_SPEED.min(d);
                let next = [
                    at[0] + (goal[0] - at[0]) / d * step,
                    at[1],
                    at[2] + (goal[2] - at[2]) / d * step,
                ];
                self.bugs[index].at = next;
                if let Some(id) = self.bugs[index].id {
                    glide(cx, id, next, 1.0);
                }
                if self.tick % 3 == 0 {
                    fx::dust(
                        cx.host,
                        cx.level,
                        self.rgb,
                        0.8,
                        lift(next, -0.2),
                        [0.1; 3],
                        0.02,
                        2,
                    );
                }
            }
        }
        if !any {
            discard(cx, &mut self.helpers);
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        discard_on(host, &mut self.helpers);
    }
}

// Spokes: thin web strands radiate from the boss; the wedges between them are safe.

const SPOKE_HALF_WIDTH: f64 = 0.85;

struct Spokes {
    cue: Playing,
    tuning: Tuning,
    rgb: [f32; 3],
    ability: &'static Ability,
    tick: i32,
}

impl Spokes {
    fn start(_cx: &mut Ctx<'_>, ability: &'static Ability, tuning: Tuning) -> Self {
        Self {
            cue: Playing::new(ability.cue),
            tuning,
            rgb: ability.color,
            ability,
            tick: 0,
        }
    }
}

impl Attack for Spokes {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        let Some(from) = cx.position() else {
            return Progress::Done;
        };
        let center = ground(cx, from);
        let windup = self.tuning.windup.max(1);
        let n = self.tuning.count.max(1) as usize;
        if self.tick % 2 == 0 && self.tick < windup {
            let rgb = if windup - self.tick <= 8 { WARN } else { self.rgb };
            for index in 0..n {
                let angle = index as f64 / n as f64 * std::f64::consts::TAU + 0.3;
                let (sin, cos) = angle.sin_cos();
                for side in [-1.0_f64, 1.0] {
                    let a = [
                        center[0] - sin * SPOKE_HALF_WIDTH * side,
                        center[1] + 0.12,
                        center[2] + cos * SPOKE_HALF_WIDTH * side,
                    ];
                    let b = [
                        center[0] + cos * self.tuning.radius - sin * SPOKE_HALF_WIDTH * side,
                        center[1] + 0.12,
                        center[2] + sin * self.tuning.radius + cos * SPOKE_HALF_WIDTH * side,
                    ];
                    let pts = fx::line(a, b, 8);
                    fx::dust_points(cx.host, cx.level, rgb, 0.9, &pts);
                }
            }
        }
        if self.tick >= windup {
            let caught = zone_caught(cx, center, 0.0, self.tuning.radius, 3.0);
            for (entity, at) in caught {
                let dx = at[0] - center[0];
                let dz = at[2] - center[2];
                let d = (dx * dx + dz * dz).sqrt();
                let in_spoke = if d < 0.4 {
                    true
                } else {
                    (0..n).any(|index| {
                        let angle = index as f64 / n as f64 * std::f64::consts::TAU + 0.3;
                        let (sin, cos) = angle.sin_cos();
                        let along = dx * cos + dz * sin;
                        let across = -dx * sin + dz * cos;
                        along >= 0.0
                            && along <= self.tuning.radius
                            && across.abs() <= SPOKE_HALF_WIDTH
                    })
                };
                if in_spoke {
                    self.tuning.kind.hurt(
                        cx.host,
                        entity,
                        self.tuning.damage,
                        Some(cx.entity),
                        Some(cx.entity),
                    );
                }
            }
            for index in 0..n {
                let angle = index as f64 / n as f64 * std::f64::consts::TAU + 0.3;
                let (sin, cos) = angle.sin_cos();
                let pts = fx::line(
                    lift(center, 0.15),
                    [
                        center[0] + cos * self.tuning.radius,
                        center[1] + 0.15,
                        center[2] + sin * self.tuning.radius,
                    ],
                    14,
                );
                fx::dust_points(cx.host, cx.level, self.rgb, 1.5, &pts);
            }
            if let Some(particles) = fx::particles() {
                fx::burst(
                    cx.host,
                    cx.level,
                    particles.large_smoke,
                    lift(center, 0.4),
                    [1.2; 3],
                    0.05,
                    18,
                );
            }
            fx::sound(cx.host, cx.level, self.ability.sound, lift(center, 0.5), 2.2, 0.8);
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}

// Cone: a spray of venom in a cone in front of the boss.

const CONE_HALF_ANGLE: f64 = 0.48;

struct Cone {
    cue: Playing,
    tuning: Tuning,
    rgb: [f32; 3],
    ability: &'static Ability,
    tick: i32,
    aim_at: [f64; 3],
}

impl Cone {
    fn start(cx: &mut Ctx<'_>, ability: &'static Ability, tuning: Tuning) -> Self {
        let aim_at = cx
            .target_position(crate::bosses::neutrals::REACH)
            .map(|at| ground(cx, at))
            .or_else(|| cx.position().map(|at| ground(cx, at)))
            .unwrap_or([0.0; 3]);
        Self {
            cue: Playing::new(ability.cue),
            tuning,
            rgb: ability.color,
            ability,
            tick: 0,
            aim_at,
        }
    }
}

impl Attack for Cone {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        let Some(from) = cx.position() else {
            return Progress::Done;
        };
        let base = ground(cx, from);
        let windup = self.tuning.windup.max(1);
        if self.tick + 8 < windup
            && let Some(at) = cx.target_position(crate::bosses::neutrals::REACH)
        {
            self.aim_at = ground(cx, at);
        }
        self.aim_at = ground(cx, self.aim_at);
        let dx = self.aim_at[0] - base[0];
        let dz = self.aim_at[2] - base[2];
        let len = (dx * dx + dz * dz).sqrt().max(0.3);
        let dir = [dx / len, dz / len];
        let rgb = if self.tick + 8 >= windup { WARN } else { self.rgb };
        for side in [-1.0_f64, 1.0] {
            let a = side * CONE_HALF_ANGLE;
            let (sin, cos) = a.sin_cos();
            let ex = dir[0] * cos - dir[1] * sin;
            let ez = dir[0] * sin + dir[1] * cos;
            let end = [
                base[0] + ex * self.tuning.radius,
                base[1] + 0.15,
                base[2] + ez * self.tuning.radius,
            ];
            let pts = fx::line(lift(base, 0.15), end, 12);
            fx::dust_points(cx.host, cx.level, rgb, 1.0, &pts);
        }
        let mut arc = Vec::new();
        for k in 0..=8 {
            let a = -CONE_HALF_ANGLE + 2.0 * CONE_HALF_ANGLE * k as f64 / 8.0;
            let (sin, cos) = a.sin_cos();
            let ex = dir[0] * cos - dir[1] * sin;
            let ez = dir[0] * sin + dir[1] * cos;
            arc.push([
                base[0] + ex * self.tuning.radius,
                base[1] + 0.15,
                base[2] + ez * self.tuning.radius,
            ]);
        }
        fx::dust_points(cx.host, cx.level, rgb, 1.0, &arc);
        if self.tick % 4 == 0 {
            fx::dust(
                cx.host,
                cx.level,
                self.rgb,
                1.1,
                lift(
                    [
                        base[0] + dir[0] * self.tuning.radius * 0.55,
                        base[1],
                        base[2] + dir[1] * self.tuning.radius * 0.55,
                    ],
                    0.7,
                ),
                [0.6, 0.4, 0.6],
                0.04,
                4,
            );
        }
        if self.tick >= windup {
            let caught = zone_caught(cx, base, 0.0, self.tuning.radius, 3.0);
            for (entity, at) in caught {
                let vx = at[0] - base[0];
                let vz = at[2] - base[2];
                let d = (vx * vx + vz * vz).sqrt();
                if d > self.tuning.radius {
                    continue;
                }
                let dot = if d < 0.01 {
                    1.0
                } else {
                    (vx * dir[0] + vz * dir[1]) / d
                };
                if dot < CONE_HALF_ANGLE.cos() {
                    continue;
                }
                if self.tuning.kind.hurt(
                    cx.host,
                    entity,
                    self.tuning.damage,
                    Some(cx.entity),
                    Some(cx.entity),
                ) && let Some(effect) = self.ability.effect
                {
                    lay_effect(cx, entity, effect, 5, 0);
                }
                push(cx, entity, base, 0.35);
            }
            if let Some(particles) = fx::particles() {
                fx::burst(
                    cx.host,
                    cx.level,
                    particles.witch,
                    lift(base, 0.8),
                    [0.9, 0.5, 0.9],
                    0.25,
                    26,
                );
            }
            fx::dust(
                cx.host,
                cx.level,
                self.rgb,
                1.6,
                [
                    base[0] + dir[0] * self.tuning.radius * 0.6,
                    base[1] + 0.8,
                    base[2] + dir[1] * self.tuning.radius * 0.6,
                ],
                [1.4, 0.5, 1.4],
                0.15,
                30,
            );
            fx::sound(cx.host, cx.level, self.ability.sound, lift(base, 0.6), 2.2, 0.85);
            cx.entity.set_rotation(cx.host, yaw(base, self.aim_at), 0.0);
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}

// Collapse: the annulus bursts, then the safe centre core follows a beat later.

const CORE_TICKS: i32 = 12;

struct Collapse {
    cue: Playing,
    tuning: Tuning,
    rgb: [f32; 3],
    ability: &'static Ability,
    center: [f64; 3],
    tick: i32,
    stage: i32,
    stage_tick: i32,
    helpers: Vec<u32>,
}

impl Collapse {
    fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        ability: &'static Ability,
        tuning: Tuning,
        last: Option<u32>,
    ) -> Option<Self> {
        let (center, _) = aim(cx, rng, crate::bosses::neutrals::REACH, last)?;
        let mut collapse = Self {
            cue: Playing::new(ability.cue),
            tuning,
            rgb: ability.color,
            ability,
            center,
            tick: 0,
            stage: 0,
            stage_tick: 0,
            helpers: Vec::new(),
        };
        if let Some(id) = mark(cx, center, ability.item, ability.color, 1.0) {
            collapse.helpers.push(id);
        }
        Some(collapse)
    }
}

impl Attack for Collapse {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        let outer = self.tuning.radius.max(2.5);
        let inner = outer * 0.34;
        if self.stage == 0 {
            let windup = self.tuning.windup.max(1);
            if self.tick % 2 == 0 {
                let rgb = if windup - self.tick <= 8 { WARN } else { self.rgb };
                let ring = fx::ring(lift(self.center, 0.08), outer, 36, self.tick as f64 * 0.03);
                fx::dust_points(cx.host, cx.level, rgb, 1.2, &ring);
                let core = fx::ring(lift(self.center, 0.14), inner, 20, -self.tick as f64 * 0.05);
                fx::dust_points(cx.host, cx.level, WARN, 1.0, &core);
            }
            if self.tick >= windup {
                hurt_annulus(
                    cx,
                    self.center,
                    inner,
                    outer,
                    3.0,
                    self.tuning.kind,
                    self.tuning.damage,
                );
                let ring = fx::ring(lift(self.center, 0.2), (inner + outer) * 0.5, 36, 0.0);
                fx::dust_points(cx.host, cx.level, self.rgb, 1.5, &ring);
                if let Some(particles) = fx::particles() {
                    fx::burst(
                        cx.host,
                        cx.level,
                        particles.large_smoke,
                        lift(self.center, 0.3),
                        [outer * 0.3; 3],
                        0.06,
                        22,
                    );
                }
                fx::sound(cx.host, cx.level, self.ability.sound, lift(self.center, 0.5), 2.2, 0.85);
                self.stage = 1;
                self.stage_tick = 0;
            }
            return Progress::Running;
        }
        self.stage_tick += 1;
        let close = 1.0 - self.stage_tick as f64 / CORE_TICKS as f64;
        ring_tell(cx, self.center, inner, close, self.rgb, self.stage_tick);
        if self.stage_tick % 2 == 0 {
            let column = fx::line(lift(self.center, 0.2), lift(self.center, 2.4), 8);
            fx::dust_points(cx.host, cx.level, WARN, 1.0, &column);
        }
        if self.stage_tick >= CORE_TICKS {
            hurt_zone_fx(
                cx,
                self.center,
                inner,
                3.0,
                self.tuning.kind,
                self.tuning.damage,
                None,
            );
            let ring = fx::ring(lift(self.center, 0.15), inner, 22, 0.0);
            fx::dust_points(cx.host, cx.level, self.rgb, 1.5, &ring);
            if let Some(particles) = fx::particles() {
                fx::burst(
                    cx.host,
                    cx.level,
                    particles.large_smoke,
                    lift(self.center, 0.4),
                    [inner * 0.5; 3],
                    0.06,
                    16,
                );
            }
            fx::sound(cx.host, cx.level, self.ability.sound, lift(self.center, 0.5), 2.2, 0.95);
            discard(cx, &mut self.helpers);
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        discard_on(host, &mut self.helpers);
    }
}

// Drop: pointed stalactites fall from the roof onto marked spots in turn.

struct DropOne {
    spot: [f64; 3],
    land: i32,
    display: Option<u32>,
    mark: Option<u32>,
    fallen: bool,
}

struct Fall {
    cue: Playing,
    tuning: Tuning,
    rgb: [f32; 3],
    ability: &'static Ability,
    tick: i32,
    drops: Vec<DropOne>,
    helpers: Vec<u32>,
}

impl Fall {
    fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        ability: &'static Ability,
        tuning: Tuning,
    ) -> Option<Self> {
        let fighters = cx.fighters(crate::bosses::neutrals::REACH);
        if fighters.is_empty() && cx.target_position(crate::bosses::neutrals::REACH).is_none() {
            return None;
        }
        let mut fall = Self {
            cue: Playing::new(ability.cue),
            tuning,
            rgb: ability.color,
            ability,
            tick: 0,
            drops: Vec::new(),
            helpers: Vec::new(),
        };
        let count = tuning.count.max(1);
        for index in 0..count {
            let around = fighters
                .get(index as usize % fighters.len().max(1))
                .copied()
                .or_else(|| cx.target_position(crate::bosses::neutrals::REACH))
                .unwrap_or_else(|| cx.position().unwrap_or([0.0; 3]));
            let at = spot(cx, rng, ground(cx, around), 3.2);
            let mark_id = mark(cx, at, ability.item, ability.color, 0.8);
            let display = spawn_item(cx, lift(at, 9.5), ability.item, ability.color, 1.5);
            if let Some(id) = mark_id {
                fall.helpers.push(id);
            }
            if let Some(id) = display {
                fall.helpers.push(id);
            }
            fall.drops.push(DropOne {
                spot: at,
                land: tuning.windup + index * 5,
                display,
                mark: mark_id,
                fallen: false,
            });
        }
        Some(fall)
    }
}

impl Attack for Fall {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        let mut flying = false;
        for index in 0..self.drops.len() {
            if self.drops[index].fallen {
                continue;
            }
            flying = true;
            let spot = self.drops[index].spot;
            let land = self.drops[index].land;
            if let Some(id) = self.drops[index].display {
                let remaining = (land - self.tick).max(0) as f64;
                let height = (remaining * 0.5).min(9.0);
                glide(cx, id, lift(spot, height + 0.5), 1.5);
            }
            if self.tick < land {
                continue;
            }
            self.drops[index].fallen = true;
            hurt_zone_fx(
                cx,
                spot,
                self.tuning.radius,
                3.0,
                self.tuning.kind,
                self.tuning.damage,
                self.ability.effect,
            );
            let column = fx::line(lift(spot, 3.0), lift(spot, 0.1), 10);
            fx::dust_points(cx.host, cx.level, self.rgb, 1.3, &column);
            if let Some(particles) = fx::particles() {
                fx::burst(
                    cx.host,
                    cx.level,
                    particles.large_smoke,
                    lift(spot, 0.3),
                    [self.tuning.radius * 0.3; 3],
                    0.05,
                    16,
                );
            }
            fx::sound(cx.host, cx.level, self.ability.sound, lift(spot, 0.4), 2.2, 0.8);
            if let Some(id) = self.drops[index].display.take() {
                fx::discard_helper(cx.host, id);
            }
            if let Some(id) = self.drops[index].mark.take() {
                fx::discard_helper(cx.host, id);
            }
        }
        if !flying {
            discard(cx, &mut self.helpers);
            return Progress::Done;
        }
        if self.tick % 2 == 0 {
            for drop in &self.drops {
                if !drop.fallen {
                    let ring = fx::ring(lift(drop.spot, 0.1), self.tuning.radius, 20, 0.0);
                    fx::dust_points(cx.host, cx.level, WARN, 0.9, &ring);
                }
            }
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        discard_on(host, &mut self.helpers);
    }
}

// Anchor: an anchor falls on the mark, then is dragged back down a locked lane.

struct Anchor {
    cue: Playing,
    tuning: Tuning,
    rgb: [f32; 3],
    ability: &'static Ability,
    center: [f64; 3],
    origin: [f64; 3],
    tick: i32,
    stage: i32,
    stage_tick: i32,
    helpers: Vec<u32>,
    anchor: Option<u32>,
}

const RETURN_TICKS: i32 = 18;
const LANE_HALF_WIDTH: f64 = 1.3;

impl Anchor {
    fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        ability: &'static Ability,
        tuning: Tuning,
        last: Option<u32>,
    ) -> Option<Self> {
        let origin = cx.position()?;
        let (center, _) = aim(cx, rng, crate::bosses::neutrals::REACH, last)?;
        let mut anchor = Self {
            cue: Playing::new(ability.cue),
            tuning,
            rgb: ability.color,
            ability,
            center,
            origin,
            tick: 0,
            stage: 0,
            stage_tick: 0,
            helpers: Vec::new(),
            anchor: None,
        };
        if let Some(id) = spawn_item(cx, lift(origin, 1.5), ability.item, ability.color, 1.8) {
            anchor.anchor = Some(id);
            anchor.helpers.push(id);
        }
        Some(anchor)
    }
}

impl Attack for Anchor {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        if self.stage == 0 {
            let windup = self.tuning.windup.max(1);
            let close = 1.0 - (self.tick as f64 / windup as f64).min(1.0);
            ring_tell(cx, self.center, self.tuning.radius, close, self.rgb, self.tick);
            if let Some(id) = self.anchor {
                let p = (self.tick as f64 / windup as f64).min(1.0);
                let arc = (p * std::f64::consts::PI).sin() * 2.0;
                let hover = 1.2 + (windup - self.tick).max(0) as f64 * 0.18;
                let at = [
                    self.origin[0] + (self.center[0] - self.origin[0]) * p,
                    self.origin[1] + 1.5 + (hover - 1.5) * p + arc,
                    self.origin[2] + (self.center[2] - self.origin[2]) * p,
                ];
                glide(cx, id, at, 1.5);
            }
            if self.tick >= windup {
                hurt_zone_fx(
                    cx,
                    self.center,
                    self.tuning.radius,
                    3.0,
                    self.tuning.kind,
                    self.tuning.damage,
                    self.ability.effect,
                );
                impact(cx, self.center, self.tuning.radius, self.rgb, self.ability.sound);
                if let Some(id) = self.anchor {
                    glide(cx, id, lift(self.center, 0.7), 1.0);
                }
                self.stage = 1;
                self.stage_tick = 0;
            }
            return Progress::Running;
        }
        self.stage_tick += 1;
        let boss = cx.position().map(|at| ground(cx, at)).unwrap_or(self.origin);
        let dx = boss[0] - self.center[0];
        let dz = boss[2] - self.center[2];
        let len = (dx * dx + dz * dz).sqrt().max(0.3);
        let dir = [dx / len, dz / len];
        let side = [-dir[1], dir[0]];
        if self.stage_tick % 2 == 0 {
            let rgb = if self.stage_tick + 4 >= RETURN_TICKS { WARN } else { self.rgb };
            for sign in [-1.0_f64, 1.0] {
                let a = [
                    self.center[0] + side[0] * LANE_HALF_WIDTH * sign,
                    self.center[1] + 0.12,
                    self.center[2] + side[1] * LANE_HALF_WIDTH * sign,
                ];
                let bx = self.center[0] + dx + side[0] * LANE_HALF_WIDTH * sign;
                let bz = self.center[2] + dz + side[1] * LANE_HALF_WIDTH * sign;
                let pts = fx::line(a, [bx, self.center[1] + 0.12, bz], 16);
                fx::dust_points(cx.host, cx.level, rgb, 0.9, &pts);
            }
        }
        let p = (self.stage_tick as f64 / RETURN_TICKS as f64).min(1.0);
        if let Some(id) = self.anchor {
            let arc = (p * std::f64::consts::PI).sin() * 1.0;
            let at = [
                self.center[0] + dx * p,
                self.center[1] + 0.6 + arc,
                self.center[2] + dz * p,
            ];
            glide(cx, id, at, 1.0);
        }
        if self.stage_tick >= RETURN_TICKS {
            let caught = zone_caught(cx, self.center, 0.0, len + 1.0, 3.0);
            for (entity, at) in caught {
                let vx = at[0] - self.center[0];
                let vz = at[2] - self.center[2];
                let along = vx * dir[0] + vz * dir[1];
                if along < -0.3 || along > len + 0.5 {
                    continue;
                }
                let across = (-vx * dir[1] + vz * dir[0]).abs();
                if across > LANE_HALF_WIDTH {
                    continue;
                }
                self.tuning.kind.hurt(
                    cx.host,
                    entity,
                    self.tuning.damage * 0.6,
                    Some(cx.entity),
                    Some(cx.entity),
                );
                push(cx, entity, self.center, 0.5);
            }
            fx::sound(cx.host, cx.level, self.ability.sound, lift(boss, 0.5), 2.2, 0.8);
            discard(cx, &mut self.helpers);
            self.anchor = None;
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        discard_on(host, &mut self.helpers);
    }
}

// Wave: a wide wall of tide rolls out from the boss; step aside.

const WAVE_TICKS: i32 = 18;

struct Wave {
    cue: Playing,
    tuning: Tuning,
    rgb: [f32; 3],
    ability: &'static Ability,
    tick: i32,
    origin: [f64; 3],
    dir: [f64; 2],
    length: f64,
    offsets: Vec<f64>,
    released: bool,
    travel: i32,
    hit: Vec<u32>,
    helpers: Vec<u32>,
    wall: Vec<u32>,
}

impl Wave {
    fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        ability: &'static Ability,
        tuning: Tuning,
        last: Option<u32>,
    ) -> Option<Self> {
        let from = cx.position()?;
        let origin = ground(cx, from);
        let (target, _) = aim(cx, rng, crate::bosses::neutrals::REACH, last)?;
        let dx = target[0] - origin[0];
        let dz = target[2] - origin[2];
        let len = (dx * dx + dz * dz).sqrt().max(0.3);
        let dir = [dx / len, dz / len];
        let length = (len + 5.0).clamp(10.0, 20.0);
        let n = tuning.count.max(1);
        let offsets: Vec<f64> = (0..n)
            .map(|index| {
                if n == 1 {
                    0.0
                } else {
                    (index as f64 / (n - 1) as f64 - 0.5) * 2.0 * tuning.radius
                }
            })
            .collect();
        Some(Self {
            cue: Playing::new(ability.cue),
            tuning,
            rgb: ability.color,
            ability,
            tick: 0,
            origin,
            dir,
            length,
            offsets,
            released: false,
            travel: 0,
            hit: Vec::new(),
            helpers: Vec::new(),
            wall: Vec::new(),
        })
    }
}

impl Attack for Wave {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        if !self.released {
            let windup = self.tuning.windup.max(1);
            if self.tick + 8 < windup
                && let Some(at) = cx.target_position(crate::bosses::neutrals::REACH)
            {
                let at = ground(cx, at);
                let dx = at[0] - self.origin[0];
                let dz = at[2] - self.origin[2];
                let len = (dx * dx + dz * dz).sqrt().max(0.3);
                self.dir = [dx / len, dz / len];
                self.length = (len + 5.0).clamp(10.0, 20.0);
            }
            let rgb = if self.tick + 8 >= windup { WARN } else { self.rgb };
            if self.tick % 2 == 0 {
                let end = [
                    self.origin[0] + self.dir[0] * self.length,
                    self.origin[1] + 0.12,
                    self.origin[2] + self.dir[1] * self.length,
                ];
                let normal = [-self.dir[1], self.dir[0]];
                for sign in [-1.0_f64, 1.0] {
                    let a = [
                        self.origin[0] + normal[0] * self.tuning.radius * sign,
                        self.origin[1] + 0.12,
                        self.origin[2] + normal[1] * self.tuning.radius * sign,
                    ];
                    let b = [
                        end[0] + normal[0] * self.tuning.radius * sign,
                        end[1],
                        end[2] + normal[1] * self.tuning.radius * sign,
                    ];
                    let pts = fx::line(a, b, 22);
                    fx::dust_points(cx.host, cx.level, rgb, 0.9, &pts);
                }
                let f0 = [
                    end[0] + normal[0] * self.tuning.radius,
                    end[1],
                    end[2] + normal[1] * self.tuning.radius,
                ];
                let f1 = [
                    end[0] - normal[0] * self.tuning.radius,
                    end[1],
                    end[2] - normal[1] * self.tuning.radius,
                ];
                let pts = fx::line(f0, f1, 12);
                fx::dust_points(cx.host, cx.level, rgb, 0.9, &pts);
            }
            if self.tick % 3 == 0 {
                let close = 1.0 - (self.tick as f64 / windup as f64).min(1.0);
                let ring = fx::ring(
                    lift(self.origin, 0.3),
                    1.4 + close * 1.2,
                    16,
                    self.tick as f64 * 0.2,
                );
                fx::dust_points(cx.host, cx.level, self.rgb, 1.0, &ring);
            }
            if self.tick >= windup {
                self.released = true;
                self.travel = 0;
                let normal = [-self.dir[1], self.dir[0]];
                for offset in &self.offsets {
                    let at = [
                        self.origin[0] + normal[0] * offset,
                        self.origin[1] + 0.7,
                        self.origin[2] + normal[1] * offset,
                    ];
                    if let Some(id) = spawn_item(cx, at, self.ability.item, self.rgb, 1.2) {
                        self.wall.push(id);
                        self.helpers.push(id);
                    }
                }
                if let Some(particles) = fx::particles() {
                    fx::burst(
                        cx.host,
                        cx.level,
                        particles.large_smoke,
                        lift(self.origin, 0.4),
                        [self.tuning.radius * 0.4, 0.4, self.tuning.radius * 0.4],
                        0.08,
                        24,
                    );
                }
                fx::sound(cx.host, cx.level, self.ability.sound, lift(self.origin, 0.4), 2.6, 0.7);
            }
            return Progress::Running;
        }
        self.travel += 1;
        let front = self.length * (self.travel as f64 / WAVE_TICKS as f64).min(1.0);
        let normal = [-self.dir[1], self.dir[0]];
        let end = [
            self.origin[0] + self.dir[0] * self.length,
            self.origin[1],
            self.origin[2] + self.dir[1] * self.length,
        ];
        if self.travel % 2 == 0 {
            let f0 = [
                self.origin[0] + self.dir[0] * front + normal[0] * self.tuning.radius,
                self.origin[1] + 0.5,
                self.origin[2] + self.dir[1] * front + normal[1] * self.tuning.radius,
            ];
            let f1 = [
                self.origin[0] + self.dir[0] * front - normal[0] * self.tuning.radius,
                self.origin[1] + 0.5,
                self.origin[2] + self.dir[1] * front - normal[1] * self.tuning.radius,
            ];
            let pts = fx::line(f0, f1, 14);
            fx::dust_points(cx.host, cx.level, self.rgb, 1.3, &pts);
        }
        for (index, id) in self.wall.iter().enumerate() {
            let offset = self.offsets[index];
            glide(
                cx,
                *id,
                [
                    self.origin[0] + self.dir[0] * front + normal[0] * offset,
                    self.origin[1] + 0.7,
                    self.origin[2] + self.dir[1] * front + normal[1] * offset,
                ],
                1.0,
            );
        }
        let min = [
            self.origin[0].min(end[0]) - self.tuning.radius,
            self.origin[1] - 3.0,
            self.origin[2].min(end[2]) - self.tuning.radius,
        ];
        let max = [
            self.origin[0].max(end[0]) + self.tuning.radius,
            self.origin[1] + 3.0,
            self.origin[2].max(end[2]) + self.tuning.radius,
        ];
        let entities = cx
            .level
            .entities_in(&*cx.host, min, max)
            .unwrap_or_default();
        for entity in entities {
            if self.hit.contains(&entity.id()) || !cx.hits(entity) {
                continue;
            }
            let Some(at) = entity.position(&*cx.host) else {
                continue;
            };
            if (at[1] - self.origin[1]).abs() > 3.0 {
                continue;
            }
            let vx = at[0] - self.origin[0];
            let vz = at[2] - self.origin[2];
            let along = vx * self.dir[0] + vz * self.dir[1];
            let across = vx * normal[0] + vz * normal[1];
            if across.abs() > self.tuning.radius {
                continue;
            }
            if along < front - 1.6 || along > front + 0.2 {
                continue;
            }
            self.hit.push(entity.id());
            if self.tuning.kind.hurt(
                cx.host,
                entity,
                self.tuning.damage,
                Some(cx.entity),
                Some(cx.entity),
            ) && let Some(effect) = self.ability.effect
            {
                lay_effect(cx, entity, effect, 5, 0);
            }
            entity.set_velocity(cx.host, [self.dir[0] * 0.9, 0.35, self.dir[1] * 0.9]);
        }
        if self.travel >= WAVE_TICKS {
            discard(cx, &mut self.helpers);
            self.wall.clear();
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        discard_on(host, &mut self.helpers);
    }
}

// Geysers: brine erupts along a line from the boss toward the target, in turn.

struct GeyserSpot {
    at: [f64; 3],
    land: i32,
    mark: Option<u32>,
    done: bool,
}

struct Geysers {
    cue: Playing,
    tuning: Tuning,
    rgb: [f32; 3],
    ability: &'static Ability,
    tick: i32,
    spots: Vec<GeyserSpot>,
    helpers: Vec<u32>,
}

impl Geysers {
    fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        ability: &'static Ability,
        tuning: Tuning,
        last: Option<u32>,
    ) -> Option<Self> {
        let from = cx.position()?;
        let base = ground(cx, from);
        let (target, _) = aim(cx, rng, crate::bosses::neutrals::REACH, last)?;
        let dx = target[0] - base[0];
        let dz = target[2] - base[2];
        let len = (dx * dx + dz * dz).sqrt().max(0.5);
        let dir = [dx / len, dz / len];
        let count = tuning.count.max(1);
        let mut geysers = Self {
            cue: Playing::new(ability.cue),
            tuning,
            rgb: ability.color,
            ability,
            tick: 0,
            spots: Vec::new(),
            helpers: Vec::new(),
        };
        for index in 0..count {
            let dist = (3.0 + index as f64 * 3.4).min(len + 1.5);
            let at = ground(
                cx,
                [base[0] + dir[0] * dist, base[1], base[2] + dir[1] * dist],
            );
            let mark_id = mark(cx, at, ability.item, ability.color, 1.1);
            if let Some(id) = mark_id {
                geysers.helpers.push(id);
            }
            geysers.spots.push(GeyserSpot {
                at,
                land: tuning.windup + index * 6,
                mark: mark_id,
                done: false,
            });
        }
        Some(geysers)
    }
}

impl Attack for Geysers {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        let mut waiting = false;
        for index in 0..self.spots.len() {
            if self.spots[index].done {
                continue;
            }
            waiting = true;
            let at = self.spots[index].at;
            let land = self.spots[index].land;
            if self.tick < land {
                let close = 1.0 - self.tick as f64 / land.max(1) as f64;
                ring_tell(
                    cx,
                    at,
                    self.tuning.radius,
                    close,
                    self.rgb,
                    self.tick + index as i32,
                );
                if (self.tick + index as i32) % 4 == 0 {
                    let column = fx::line(lift(at, 0.2), lift(at, 2.0 + close * 1.5), 8);
                    fx::dust_points(cx.host, cx.level, self.rgb, 1.0, &column);
                }
            } else {
                self.spots[index].done = true;
                let column = fx::line(lift(at, 9.0), lift(at, 0.1), 22);
                fx::dust_points(cx.host, cx.level, self.rgb, 1.5, &column);
                let ring = fx::ring(lift(at, 0.2), self.tuning.radius * 0.8, 24, 0.0);
                fx::dust_points(cx.host, cx.level, self.rgb, 1.3, &ring);
                if let Some(particles) = fx::particles() {
                    fx::burst(
                        cx.host,
                        cx.level,
                        particles.reverse_portal,
                        lift(at, 0.7),
                        [0.6, 0.5, 0.6],
                        0.25,
                        22,
                    );
                    fx::burst(
                        cx.host,
                        cx.level,
                        particles.large_smoke,
                        lift(at, 0.3),
                        [self.tuning.radius * 0.3; 3],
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
                fx::sound(cx.host, cx.level, self.ability.sound, lift(at, 0.5), 2.2, 0.8);
                if let Some(id) = self.spots[index].mark.take() {
                    fx::discard_helper(cx.host, id);
                }
            }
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

// Whirlpool: a placed vortex drags everything in, then bursts its core.

struct Whirlpool {
    cue: Playing,
    tuning: Tuning,
    rgb: [f32; 3],
    ability: &'static Ability,
    center: [f64; 3],
    tick: i32,
    fired: bool,
    burst: i32,
    orbit: Vec<u32>,
    helpers: Vec<u32>,
}

const PULL_TICKS: i32 = 24;

impl Whirlpool {
    fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        ability: &'static Ability,
        tuning: Tuning,
        last: Option<u32>,
    ) -> Option<Self> {
        let (center, _) = aim(cx, rng, crate::bosses::neutrals::REACH, last)?;
        let mut pool = Self {
            cue: Playing::new(ability.cue),
            tuning,
            rgb: ability.color,
            ability,
            center,
            tick: 0,
            fired: false,
            burst: 0,
            orbit: Vec::new(),
            helpers: Vec::new(),
        };
        if let Some(id) = mark(cx, center, ability.item, ability.color, 1.4) {
            pool.helpers.push(id);
        }
        for index in 0..3 {
            let angle = index as f64 / 3.0 * std::f64::consts::TAU;
            let at = [
                center[0] + angle.cos() * tuning.radius * 0.7,
                center[1] + 1.1,
                center[2] + angle.sin() * tuning.radius * 0.7,
            ];
            if let Some(id) = spawn_item(cx, at, ability.item, ability.color, 1.0) {
                pool.orbit.push(id);
                pool.helpers.push(id);
            }
        }
        Some(pool)
    }
}

impl Attack for Whirlpool {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        let outer = self.tuning.radius * 1.65;
        if !self.fired {
            let windup = self.tuning.windup.max(1);
            if self.tick % 2 == 0 {
                let rgb = if self.tick + 8 >= windup { WARN } else { self.rgb };
                let inner_ring = fx::ring(
                    lift(self.center, 0.08),
                    self.tuning.radius,
                    32,
                    self.tick as f64 * 0.03,
                );
                fx::dust_points(cx.host, cx.level, rgb, 1.2, &inner_ring);
                let faint = [self.rgb[0] * 0.6, self.rgb[1] * 0.7, self.rgb[2] * 0.7];
                let outer_ring = fx::ring(
                    lift(self.center, 0.12),
                    outer,
                    34,
                    -self.tick as f64 * 0.05,
                );
                fx::dust_points(cx.host, cx.level, faint, 1.0, &outer_ring);
            }
            if self.tick % 4 == 0 {
                let t = self.tick as f64 * 0.12;
                let spiral: Vec<[f64; 3]> = (0..18)
                    .map(|k| {
                        let r = self.tuning.radius * (0.2 + k as f64 / 18.0 * 0.8);
                        let a = t + k as f64 * 0.35;
                        [
                            self.center[0] + a.cos() * r,
                            self.center[1] + 0.3,
                            self.center[2] + a.sin() * r,
                        ]
                    })
                    .collect();
                fx::dust_points(cx.host, cx.level, self.rgb, 1.0, &spiral);
            }
            if self.tick % 2 == 0 {
                let n = self.orbit.len().max(1) as f64;
                let shrink = 1.0 - (self.tick as f64 / windup as f64).min(1.0) * 0.55;
                for (index, id) in self.orbit.iter().enumerate() {
                    let angle =
                        index as f64 / n * std::f64::consts::TAU - self.tick as f64 * 0.15;
                    let at = [
                        self.center[0] + angle.cos() * self.tuning.radius * 0.7 * shrink,
                        self.center[1] + 1.1 + (self.tick as f64 * 0.2 + index as f64).sin() * 0.2,
                        self.center[2] + angle.sin() * self.tuning.radius * 0.7 * shrink,
                    ];
                    glide(cx, *id, at, 2.0);
                }
            }
            if self.tick >= windup - PULL_TICKS && self.tick % 2 == 0 {
                for (entity, at) in victims_near(cx, self.center, outer) {
                    let dx = self.center[0] - at[0];
                    let dz = self.center[2] - at[2];
                    let len = (dx * dx + dz * dz).sqrt();
                    if len > 0.6 {
                        let k = 0.34_f64.min(len * 0.5);
                        entity.set_velocity(cx.host, [dx / len * k, 0.02, dz / len * k]);
                    }
                }
            }
            if self.tick >= windup {
                self.fired = true;
                self.burst = 0;
                hurt_zone_fx(
                    cx,
                    self.center,
                    self.tuning.radius,
                    3.0,
                    self.tuning.kind,
                    self.tuning.damage,
                    self.ability.effect,
                );
                let ring = fx::ring(lift(self.center, 0.15), self.tuning.radius, 32, 0.0);
                fx::dust_points(cx.host, cx.level, self.rgb, 1.5, &ring);
                if let Some(particles) = fx::particles() {
                    fx::burst(
                        cx.host,
                        cx.level,
                        particles.large_smoke,
                        lift(self.center, 0.4),
                        [self.tuning.radius * 0.35; 3],
                        0.06,
                        20,
                    );
                    fx::burst(
                        cx.host,
                        cx.level,
                        particles.reverse_portal,
                        lift(self.center, 0.6),
                        [0.7, 0.6, 0.7],
                        0.2,
                        16,
                    );
                }
                fx::sound(cx.host, cx.level, self.ability.sound, lift(self.center, 0.5), 2.4, 0.75);
                discard(cx, &mut self.helpers);
                self.orbit.clear();
            }
            return Progress::Running;
        }
        self.burst += 1;
        let p = (self.burst as f64 / 10.0).min(1.0);
        let rr = self.tuning.radius + (outer - self.tuning.radius) * p;
        let ring = fx::ring(lift(self.center, 0.1), rr, 26, self.burst as f64 * 0.2);
        fx::dust_points(cx.host, cx.level, self.rgb, 0.9, &ring);
        if self.burst >= 10 {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        discard_on(host, &mut self.helpers);
    }
}

// Pursuit: the wolf bounds after a fighter across the ground; its body is the danger.

const RUN_TICKS: i32 = 24;
const RUN_SPEED: f64 = 0.20;

struct Pursuit {
    cue: Playing,
    tuning: Tuning,
    rgb: [f32; 3],
    ability: &'static Ability,
    tick: i32,
    running: bool,
    run: i32,
    at: [f64; 3],
    last_at: [f64; 3],
    goal: [f64; 3],
}

impl Pursuit {
    fn start(cx: &mut Ctx<'_>, ability: &'static Ability, tuning: Tuning) -> Self {
        let at = cx.position().map(|at| ground(cx, at)).unwrap_or([0.0; 3]);
        Self {
            cue: Playing::new(ability.cue),
            tuning,
            rgb: ability.color,
            ability,
            tick: 0,
            running: false,
            run: 0,
            at,
            last_at: at,
            goal: at,
        }
    }
}

impl Attack for Pursuit {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        let Some(from) = cx.position() else {
            return Progress::Done;
        };
        let center = ground(cx, from);
        let windup = self.tuning.windup.max(1);
        if !self.running {
            let close = 1.0 - (self.tick as f64 / windup as f64).min(1.0);
            ring_tell(cx, center, self.tuning.radius, close, self.rgb, self.tick);
            if self.tick % 4 == 0
                && let Some(particles) = fx::particles()
            {
                fx::burst(
                    cx.host,
                    cx.level,
                    particles.smoke,
                    lift(center, 0.2),
                    [0.5; 3],
                    0.03,
                    4,
                );
            }
            if self.tick >= windup {
                self.running = true;
                self.run = 0;
                self.at = center;
                self.last_at = center;
                if let Some(target) = cx.target_position(crate::bosses::neutrals::REACH) {
                    self.goal = ground(cx, target);
                }
                fx::sound(cx.host, cx.level, self.ability.sound, lift(center, 0.5), 2.2, 0.85);
                if let Some(particles) = fx::particles() {
                    fx::burst(
                        cx.host,
                        cx.level,
                        particles.large_smoke,
                        lift(center, 0.18),
                        [0.7, 0.2, 0.7],
                        0.05,
                        12,
                    );
                }
            }
            return Progress::Running;
        }
        self.run += 1;
        if self.run % 2 == 0 {
            let fresh = cx.fighters(16.0);
            if let Some(goal) = fresh
                .into_iter()
                .min_by(|a, b| flat(*a, self.at).total_cmp(&flat(*b, self.at)))
            {
                self.goal = goal;
            }
        }
        let d = flat(self.goal, self.at);
        if d > 0.1 {
            let step = RUN_SPEED.min(d);
            let next = [
                self.at[0] + (self.goal[0] - self.at[0]) / d * step,
                self.at[1],
                self.at[2] + (self.goal[2] - self.at[2]) / d * step,
            ];
            self.at = next;
            cx.entity.teleport_to(cx.host, next, None);
        }
        if self.run % 2 == 0 {
            let ring = fx::ring(lift(self.at, 0.1), self.tuning.radius, 20, 0.0);
            fx::dust_points(cx.host, cx.level, WARN, 1.0, &ring);
        }
        let trail = fx::line(lift(self.last_at, 0.25), lift(self.at, 0.25), 4);
        fx::dust_points(cx.host, cx.level, self.rgb, 1.0, &trail);
        self.last_at = self.at;
        let caught = zone_caught(cx, self.at, 0.0, self.tuning.radius, 2.5);
        let mut hit = false;
        for (entity, _) in caught {
            if self.tuning.kind.hurt(
                cx.host,
                entity,
                self.tuning.damage,
                Some(cx.entity),
                Some(cx.entity),
            ) && let Some(effect) = self.ability.effect
            {
                lay_effect(cx, entity, effect, 5, 0);
            }
            push(cx, entity, self.at, 0.7);
            hit = true;
        }
        if hit {
            fx::sound(cx.host, cx.level, self.ability.sound, lift(self.at, 0.5), 2.2, 0.9);
            return Progress::Done;
        }
        if self.run >= RUN_TICKS {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
