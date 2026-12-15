//! the common::mob brain's reusable attack shapes. Each boss picks the shapes that fit it and gives them
//! its own numbers, display, particles and sound cue; every shape is readable, dodgeable and
//! cleans up everything it summons.
use mod_api::{ActiveEffect, EntityRef, ServerHost};

use crate::common::boss::{
    Attack, Ctx, Progress, block, distance, guarding_against, lift,
};
use crate::common::cue::Playing;
use crate::common::damage::Kind;
use crate::common::fx;
use crate::common::rng::Rng;

use super::profile::{
    Ability, DebuffSpec, Display, LineSpec, MarkSpec, NovaSpec, Pattern, PullSpec, SummonSpec,
    VolleySpec, WaveSpec, display_id, is_block,
};

/// Start `ability`, reading its section from `values`.
pub fn start_with(
    ability: &Ability,
    cx: &mut Ctx<'_>,
    rng: &mut Rng,
    values: &crate::common::config::Values,
    last: Option<u32>,
) -> Option<Box<dyn Attack>> {
    let pattern = ability.pattern.load(values, ability.name);
    let cue = Playing::new(ability.cue);
    let attack: Box<dyn Attack> = match pattern {
        Pattern::Nova(spec) => Box::new(NovaAttack::start(cx, spec, cue)),
        Pattern::Mark(spec) => Box::new(MarkAttack::start(cx, spec, cue, rng, last)?),
        Pattern::Line(spec) => Box::new(LineAttack::start(cx, spec, cue, rng, last)?),
        Pattern::Wave(spec) => Box::new(WaveAttack::start(cx, spec, cue)?),
        Pattern::Volley(spec) => Box::new(VolleyAttack::start(cx, spec, cue, rng)?),
        Pattern::Summon(spec) => Box::new(SummonAttack::start(cx, spec, cue)?),
        Pattern::Debuff(spec) => Box::new(DebuffAttack::start(cx, spec, cue)),
        Pattern::Pull(spec) => Box::new(PullAttack::start(cx, spec, cue)?),
        Pattern::Orbit(spec) => Box::new(super::specials::OrbitAttack::start(cx, spec, cue)),
        Pattern::Cage(spec) => Box::new(super::specials::CageAttack::start(cx, spec, cue)),
        Pattern::Pillar(spec) => Box::new(super::specials::PillarAttack::start(
            cx, spec, cue, rng, last,
        )?),
        Pattern::Sweep(spec) => Box::new(super::specials::SweepAttack::start(
            cx, spec, cue, rng, last,
        )?),
        Pattern::Wall(spec) => Box::new(super::specials::WallAttack::start(
            cx, spec, cue, rng, last,
        )?),
        Pattern::Pool(spec) => Box::new(super::specials::PoolAttack::start(
            cx, spec, cue, rng, last,
        )),
        Pattern::Chain(spec) => Box::new(super::specials::ChainAttack::start(cx, spec, cue, rng)),
    };
    Some(attack)
}

pub(super) fn play_cue(cue: &mut Playing, cx: &mut Ctx<'_>) {
    if let Some(at) = cx.eyes().or_else(|| cx.position()) {
        cue.tick(cx.host, cx.level, at);
    }
}

pub(super) fn sound(cx: &mut Ctx<'_>, at: [f64; 3], sound: &str, volume: f32, pitch: f32) {
    fx::sound(cx.host, cx.level, sound, at, volume, pitch);
}

pub(super) fn burst(cx: &mut Ctx<'_>, at: [f64; 3], particle: super::profile::P, count: i32, spread: f64) {
    if let Some(key) = particle.key() {
        fx::burst(cx.host, cx.level, key, at, [spread; 3], 0.04, count);
    }
}

pub(super) fn points(cx: &mut Ctx<'_>, particle: super::profile::P, at: &[[f64; 3]]) {
    if let Some(key) = particle.key() {
        fx::points(cx.host, cx.level, key, at);
    }
}

/// Draws a ring in clustered bursts: half as many host calls as one particle per point, with
/// two particles per call so the line stays dense.
pub(super) fn ring(cx: &mut Ctx<'_>, particle: super::profile::P, center: [f64; 3], radius: f64, n: usize, turn: f64) {
    let Some(key) = particle.key() else {
        return;
    };
    let count = (n / 2).max(8);
    for at in fx::ring(center, radius, count, turn) {
        fx::burst(cx.host, cx.level, key, at, [0.12; 3], 0.0, 2);
    }
}

pub(super) fn horizontal(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// The living things near `center` that this attack may hurt: the players in this level and
/// the boss's current target, never an `entities_in` scan over every mob and display around.
pub(super) fn victims_near(cx: &Ctx<'_>, center: [f64; 3], radius: f64, height: f64) -> Vec<EntityRef> {
    let host = &*cx.host;
    let in_box = |pos: [f64; 3]| {
        (pos[0] - center[0]).abs() <= radius + 0.5
            && (pos[2] - center[2]).abs() <= radius + 0.5
            && pos[1] >= center[1] - height
            && pos[1] <= center[1] + height
    };
    let mut out = Vec::new();
    for player in cx.level.online_players(host).unwrap_or_default() {
        let entity = player.entity();
        if player.is_creative(host) == Some(true) || player.is_spectator(host) == Some(true) {
            continue;
        }
        let Some(pos) = entity.position(host) else {
            continue;
        };
        if !in_box(pos) {
            continue;
        }
        if host
            .living(entity)
            .and_then(|living| living.health(host))
            .is_some_and(|health| health > 0.0)
        {
            out.push(entity);
        }
    }
    if let Some(target) = cx.target().map(|target| target.entity())
        && !out.contains(&target)
        && cx.hits(target)
        && let Some(pos) = target.position(host)
        && in_box(pos)
    {
        out.push(target);
    }
    out
}

/// Applies `kind`'s harm to `entity`, with a small impact. Callers decide whether a raised
/// shield can stop it: see [`hurt_blockable`].
pub(super) fn hurt(cx: &mut Ctx<'_>, entity: EntityRef, kind: Kind, damage: f32, particle: super::profile::P) {
    if damage <= 0.0 {
        return;
    }
    let Some(pos) = entity.position(&*cx.host) else {
        return;
    };
    if kind.hurt(cx.host, entity, damage, Some(cx.entity), Some(cx.entity)) {
        burst(cx, lift(pos, 1.0), particle, 10, 0.5);
        sound(cx, pos, "minecraft:entity.player.hurt", 0.7, 1.4);
    }
}

/// [`hurt`] for a direct physical blow that a shield can stop when it faces `from` (the boss,
/// a projectile's launch point, or the lane start). A blocked blow deals no damage; the block
/// wears the shield and plays its clang. Soul hits are never blocked (`guarding_against`).
pub(super) fn hurt_blockable(
    cx: &mut Ctx<'_>,
    entity: EntityRef,
    from: [f64; 3],
    kind: Kind,
    damage: f32,
    particle: super::profile::P,
) {
    if damage <= 0.0 {
        return;
    }
    if let Some(slot) = guarding_against(&*cx.host, entity, from, kind) {
        block(cx.host, cx.level, entity, slot, damage);
        return;
    }
    hurt(cx, entity, kind, damage, particle);
}

/// The shield source for a lane hit. A source within half a block of the victim would count
/// as facing automatically, so when the victim stands on the lane start the source is put
/// behind it along the lane: the shield still has to face the incoming attack.
fn lane_source(origin: [f64; 3], direction: [f64; 3], victim: [f64; 3]) -> [f64; 3] {
    let dx = origin[0] - victim[0];
    let dz = origin[2] - victim[2];
    if dx * dx + dz * dz < 0.25 {
        [
            origin[0] - direction[0] * 2.0,
            origin[1],
            origin[2] - direction[2] * 2.0,
        ]
    } else {
        origin
    }
}

/// The shield source for a projectile hit: the launch point, unless the victim is directly
/// under it (within half a block horizontally), where a shield cannot be said to face a
/// falling shot; None leaves that point-blank hit unblocked.
fn launch_source(from: [f64; 3], victim: [f64; 3]) -> Option<[f64; 3]> {
    let dx = from[0] - victim[0];
    let dz = from[2] - victim[2];
    (dx * dx + dz * dz >= 0.25).then_some(from)
}

/// A display helper at `at`; `scale` only matters for item displays.
pub(super) fn spawn_display(
    cx: &mut Ctx<'_>,
    at: [f64; 3],
    display: Display,
    scale: f32,
    glow: i32,
    teleport: i32,
) -> Option<u32> {
    let mut nbt = if is_block(display) {
        let mut nbt = fx::block_display(display_id(display), glow, teleport);
        fx::set_transformation(&mut nbt, [0.0, 0.0, 0.0, 1.0], [0.0, 0.0, 0.0], scale);
        nbt
    } else {
        fx::item_display(display_id(display), scale, glow, teleport)
    };
    nbt.insert("Glowing".into(), mod_api::Tag::Byte(1));
    fx::summon_helper(
        cx.host,
        cx.dimension,
        if is_block(display) {
            "minecraft:block_display"
        } else {
            "minecraft:item_display"
        },
        at,
        nbt,
    )
}

pub(super) fn teleport(cx: &mut Ctx<'_>, id: u32, at: [f64; 3], spin: f32) {
    if let Some(entity) = cx.host.entity(id) {
        entity.teleport_to(cx.host, at, Some([spin, 0.0]));
    }
}

// ---------------------------------------------------------------------------------------------
// Nova: a ring of ruin around the boss.

pub struct NovaAttack {
    spec: NovaSpec,
    cue: Playing,
    center: [f64; 3],
    tick: i32,
    pulse: i32,
    next_pulse: i32,
    display: Option<u32>,
    hit: Vec<u32>,
    done: bool,
}

impl NovaAttack {
    fn start(cx: &mut Ctx<'_>, spec: NovaSpec, cue: Playing) -> Self {
        let center = cx.position().unwrap_or([0.0; 3]);
        let display = spec.display.and_then(|display| {
            spawn_display(cx, lift(center, 3.0), display, spec.display_scale, spec.glow, 2)
        });
        Self {
            spec,
            cue,
            center,
            tick: 0,
            pulse: 0,
            next_pulse: spec.windup,
            display,
            hit: Vec::new(),
            done: false,
        }
    }

    fn telegraph(&mut self, cx: &mut Ctx<'_>) {
        let t = self.tick as f64;
        let warn = self.tick + self.spec.warn >= self.next_pulse;
        let particle = if warn { super::profile::P::Flame } else { self.spec.particle };
        ring(
            cx,
            particle,
            lift(self.center, 0.08),
            self.spec.radius,
            48,
            t * 0.03,
        );
        ring(
            cx,
            self.spec.particle,
            lift(self.center, 0.35),
            self.spec.radius * 0.55,
            24,
            -t * 0.12,
        );
        if let Some(display) = self.display {
            let angle = t * 0.12;
            let at = [
                self.center[0] + angle.cos() * 1.8,
                self.center[1] + 3.0 + (t * 0.1).sin() * 0.35,
                self.center[2] + angle.sin() * 1.8,
            ];
            teleport(cx, display, at, t as f32 * 12.0);
        }
    }

    fn blast(&mut self, cx: &mut Ctx<'_>) {
        self.hit.clear();
        let center = self.center;
        let radius = self.spec.radius;
        for entity in victims_near(cx, center, radius, 3.0) {
            let Some(pos) = entity.position(&*cx.host) else { continue };
            if horizontal(pos, center) > radius {
                continue;
            }
            self.hit.push(entity.id());
            hurt(cx, entity, self.spec.kind, self.spec.damage, self.spec.particle);
        }
        if let Some(key) = self.spec.particle.key() {
            fx::burst(
                cx.host,
                cx.level,
                key,
                lift(center, 0.6),
                [radius * 0.5, 1.0, radius * 0.5],
                0.12,
                (radius * 8.0) as i32,
            );
        }
        ring(
            cx,
            self.spec.particle,
            lift(center, 0.15),
            radius,
            48,
            0.0,
        );
        sound(cx, center, "minecraft:entity.generic.explode", 4.0, 0.6);
        sound(cx, center, "minecraft:block.deepslate.break", 2.0, 0.5);
        if let Some(display) = self.display {
            teleport(cx, display, lift(center, 5.5), 0.0);
        }
    }
}

impl Attack for NovaAttack {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        play_cue(&mut self.cue, cx);
        self.tick += 1;
        if self.tick < self.next_pulse {
            self.telegraph(cx);
            return Progress::Running;
        }
        self.blast(cx);
        self.pulse += 1;
        if self.pulse >= self.spec.pulses {
            if let Some(id) = self.display.take() {
                fx::discard_helper(cx.host, id);
            }
            self.done = true;
            return Progress::Done;
        }
        self.next_pulse = self.tick + self.spec.pulse_every.max(4);
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(id) = self.display.take() {
            fx::discard_helper(host, id);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Mark: a display falls onto marked ground.

struct Shot {
    display: u32,
    from: [f64; 3],
    to: [f64; 3],
    t: i32,
    total: i32,
}

pub struct MarkAttack {
    spec: MarkSpec,
    cue: Playing,
    focus: Option<u32>,
    mark: [f64; 3],
    tick: i32,
    fired: i32,
    state: MarkState,
    shots: Vec<Shot>,
    hit: Vec<u32>,
}

enum MarkState {
    Aim,
    Fall,
    Wait { left: i32 },
    Done,
}

impl MarkAttack {
    fn start(cx: &mut Ctx<'_>, spec: MarkSpec, cue: Playing, rng: &mut Rng, last: Option<u32>) -> Option<Self> {
        let focus = cx.pick_target(rng, 48.0, last)?;
        let mark = target_ground(cx, focus)?;
        Some(Self {
            spec,
            cue,
            focus: Some(focus.id()),
            mark,
            tick: 0,
            fired: 0,
            state: MarkState::Aim,
            shots: Vec::new(),
            hit: Vec::new(),
        })
    }
}

fn target_ground(cx: &Ctx<'_>, entity: EntityRef) -> Option<[f64; 3]> {
    let at = entity.position(&*cx.host)?;
    Some(cx.ground_below(at, 4.0, 14.0).unwrap_or(at))
}

impl Attack for MarkAttack {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        play_cue(&mut self.cue, cx);
        self.tick += 1;
        let state = std::mem::replace(&mut self.state, MarkState::Done);
        self.state = match state {
            MarkState::Aim => {
                let aim_left = self.spec.aim - self.tick;
                if aim_left > 0 && self.tick % 4 == 0 {
                    if let Some(id) = self.focus
                        && let Some(entity) = cx.host.entity(id)
                        && let Some(ground) = target_ground(cx, entity)
                    {
                        self.mark = ground;
                    }
                }
                let warn = aim_left <= self.spec.lock;
                ring(
                    cx,
                    if warn { super::profile::P::Flame } else { self.spec.particle },
                    lift(self.mark, 0.06),
                    self.spec.radius,
                    40,
                    self.tick as f64 * 0.05,
                );
                if aim_left <= 0 {
                    let display = self.spec.display.and_then(|display| {
                        spawn_display(
                            cx,
                            lift(self.mark, self.spec.height),
                            display,
                            self.spec.display_scale,
                            self.spec.glow,
                            2,
                        )
                    });
                    if let Some(display) = display {
                        let from = lift(self.mark, self.spec.height);
                        self.shots.push(Shot {
                            display,
                            from,
                            to: self.mark,
                            t: 0,
                            total: self.spec.fall.max(1),
                        });
                    } else {
                        self.impact(cx);
                        self.fired += 1;
                        if self.fired >= self.spec.count {
                            return Progress::Done;
                        }
                        self.tick = 0;
                        return Progress::Running;
                    }
                    MarkState::Fall
                } else {
                    MarkState::Aim
                }
            }
            MarkState::Fall => {
                let mut arrived = false;
                for shot in &mut self.shots {
                    shot.t += 1;
                    let p = (shot.t as f64 / shot.total as f64).min(1.0);
                    let at = [
                        shot.from[0] + (shot.to[0] - shot.from[0]) * p,
                        shot.from[1] + (shot.to[1] - shot.from[1]) * p,
                        shot.from[2] + (shot.to[2] - shot.from[2]) * p,
                    ];
                    teleport(cx, shot.display, at, shot.t as f32 * 35.0);
                    if shot.t >= shot.total {
                        arrived = true;
                    }
                }
                if arrived {
                    for shot in self.shots.drain(..) {
                        fx::discard_helper(cx.host, shot.display);
                    }
                    self.impact(cx);
                    self.fired += 1;
                    if self.fired >= self.spec.count {
                        MarkState::Done
                    } else {
                        MarkState::Wait {
                            left: self.spec.spacing,
                        }
                    }
                } else {
                    MarkState::Fall
                }
            }
            MarkState::Wait { left } => {
                ring(
                    cx,
                    super::profile::P::Smoke,
                    lift(self.mark, 0.1),
                    self.spec.radius * 0.7,
                    24,
                    self.tick as f64 * 0.1,
                );
                if left <= 1 {
                    self.tick = 0;
                    if let Some(id) = self.focus
                        && let Some(entity) = cx.host.entity(id)
                        && let Some(ground) = target_ground(cx, entity)
                    {
                        self.mark = ground;
                    }
                    MarkState::Aim
                } else {
                    MarkState::Wait { left: left - 1 }
                }
            }
            MarkState::Done => MarkState::Done,
        };
        if matches!(self.state, MarkState::Done) {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for shot in self.shots.drain(..) {
            fx::discard_helper(host, shot.display);
        }
    }
}

impl MarkAttack {
    fn impact(&mut self, cx: &mut Ctx<'_>) {
        let center = self.mark;
        for entity in victims_near(cx, center, self.spec.radius, 3.0) {
            let Some(pos) = entity.position(&*cx.host) else { continue };
            if horizontal(pos, center) > self.spec.radius {
                continue;
            }
            self.hit.push(entity.id());
            hurt(cx, entity, self.spec.kind, self.spec.damage, self.spec.particle);
        }
        if let Some(key) = self.spec.particle.key() {
            fx::burst(
                cx.host,
                cx.level,
                key,
                lift(center, 0.6),
                [self.spec.radius * 0.5, 1.2, self.spec.radius * 0.5],
                0.1,
                40,
            );
        }
        ring(
            cx,
            super::profile::P::LargeSmoke,
            lift(center, 0.15),
            self.spec.radius,
            32,
            0.0,
        );
        sound(cx, center, "minecraft:entity.generic.explode", 3.0, 0.7);
        sound(cx, center, "minecraft:block.anvil.land", 2.0, 0.6);
    }
}

// ---------------------------------------------------------------------------------------------
// Line: a locked strip that cuts, or that the boss dashes along.

pub struct LineAttack {
    spec: LineSpec,
    cue: Playing,
    from: [f64; 3],
    /// Where the lane started (the shield source for a blockable lane).
    origin: [f64; 3],
    target: Option<u32>,
    direction: [f64; 3],
    end: [f64; 3],
    tick: i32,
    released: bool,
    dash_t: i32,
    travelled: f64,
    hit: Vec<u32>,
    display: Option<u32>,
}

impl LineAttack {
    fn start(cx: &mut Ctx<'_>, spec: LineSpec, cue: Playing, rng: &mut Rng, last: Option<u32>) -> Option<Self> {
        let from = cx.position()?;
        let target = cx.pick_target(rng, 48.0, last)?;
        let at = target.position(&*cx.host)?;
        let direction = normalize([at[0] - from[0], 0.0, at[2] - from[2]]);
        let end = [
            from[0] + direction[0] * spec.length,
            from[1],
            from[2] + direction[2] * spec.length,
        ];
        Some(Self {
            spec,
            cue,
            from,
            origin: from,
            target: Some(target.id()),
            direction,
            end,
            tick: 0,
            released: false,
            dash_t: 0,
            travelled: 0.0,
            hit: Vec::new(),
            display: None,
        })
    }

    fn end_of_line(&self) -> [f64; 3] {
        self.end
    }

    fn telegraph(&mut self, cx: &mut Ctx<'_>) {
        let end = self.end_of_line();
        let warn = self.tick + self.spec.lock >= self.spec.windup;
        let particle = if warn { super::profile::P::Flame } else { self.spec.particle };
        for side in [-self.spec.width, 0.0, self.spec.width] {
            let offset = [self.direction[2] * side, 0.0, -self.direction[0] * side];
            let a = [self.from[0] + offset[0], self.from[1] + 0.12, self.from[2] + offset[2]];
            let b = [end[0] + offset[0], end[1] + 0.12, end[2] + offset[2]];
            points(cx, particle, &fx::line(a, b, 10));
        }
        ring(cx, particle, lift(end, 0.12), self.spec.radius_for_end(), 24, 0.0);
    }

    fn release(&mut self, cx: &mut Ctx<'_>) {
        self.released = true;
        let end = self.end_of_line();
        if let Some(display) = self.spec.display {
            let start = [
                end[0] - self.direction[0] * 2.0,
                self.from[1] + 2.0,
                end[2] - self.direction[2] * 2.0,
            ];
            self.display = spawn_display(
                cx,
                start,
                display,
                self.spec.display_scale,
                self.spec.glow,
                2,
            );
        }
        if !self.spec.dash {
            self.cut(cx, self.from, end);
            sound(cx, end, "minecraft:entity.player.attack.sweep", 2.0, 0.6);
        } else {
            sound(cx, self.from, "minecraft:entity.hoglin.attack", 3.0, 0.6);
        }
    }

    fn cut(&mut self, cx: &mut Ctx<'_>, from: [f64; 3], to: [f64; 3]) {
        for entity in victims_near(cx, from, self.spec.length, 4.0) {
            let Some(pos) = entity.position(&*cx.host) else { continue };
            if segment_distance(pos, from, to) > self.spec.width {
                continue;
            }
            if self.hit.contains(&entity.id()) {
                continue;
            }
            self.hit.push(entity.id());
            if self.spec.blockable {
                let source = lane_source(self.origin, self.direction, pos);
                hurt_blockable(
                    cx,
                    entity,
                    source,
                    self.spec.kind,
                    self.spec.damage,
                    self.spec.particle,
                );
            } else {
                hurt(cx, entity, self.spec.kind, self.spec.damage, self.spec.particle);
            }
        }
    }
}

impl LineSpec {
    fn radius_for_end(&self) -> f64 {
        self.crash_radius.max(self.width)
    }
}

pub(super) fn segment_distance(p: [f64; 3], a: [f64; 3], b: [f64; 3]) -> f64 {
    let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let ap = [p[0] - a[0], p[1] - a[1], p[2] - a[2]];
    let len = ab[0] * ab[0] + ab[1] * ab[1] + ab[2] * ab[2];
    let t = if len <= 0.0 {
        0.0
    } else {
        ((ap[0] * ab[0] + ap[1] * ab[1] + ap[2] * ab[2]) / len).clamp(0.0, 1.0)
    };
    let closest = [a[0] + ab[0] * t, a[1] + ab[1] * t, a[2] + ab[2] * t];
    distance(p, closest)
}

pub(super) fn normalize(v: [f64; 3]) -> [f64; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len <= 1e-6 {
        [0.0, 0.0, 1.0]
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
}

impl Attack for LineAttack {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        play_cue(&mut self.cue, cx);
        self.tick += 1;
        if !self.released {
            if let Some(id) = self.target
                && let Some(entity) = cx.host.entity(id)
                && let Some(pos) = entity.position(&*cx.host)
                && self.tick + self.spec.lock < self.spec.windup
            {
                self.direction = normalize([pos[0] - self.from[0], 0.0, pos[2] - self.from[2]]);
            }
            self.telegraph(cx);
            if self.tick >= self.spec.windup {
                if let Some(pos) = cx.position() {
                    self.from = pos;
                }
                self.origin = self.from;
                self.end = [
                    self.from[0] + self.direction[0] * self.spec.length,
                    self.from[1],
                    self.from[2] + self.direction[2] * self.spec.length,
                ];
                self.release(cx);
            }
            return Progress::Running;
        }
        let end = self.end_of_line();
        if let Some(display) = self.display {
            let at = [end[0], end[1] + 2.0 + (self.dash_t as f64 * 0.2).sin() * 0.5, end[2]];
            teleport(cx, display, at, self.dash_t as f32 * 40.0);
        }
        if self.spec.dash {
            let old = self.from;
            self.from = [
                self.from[0] + self.direction[0] * self.spec.dash_speed,
                self.from[1],
                self.from[2] + self.direction[2] * self.spec.dash_speed,
            ];
            self.travelled += self.spec.dash_speed;
            cx.entity.teleport_to(cx.host, self.from, None);
            self.cut(cx, old, self.from);
            if self.travelled >= self.spec.length {
                self.from = end;
                cx.entity.teleport_to(cx.host, end, None);
                self.crash(cx);
                self.finish(cx);
                return Progress::Done;
            }
        }
        self.dash_t += 1;
        if !self.spec.dash && self.dash_t > 8 {
            self.finish(cx);
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(id) = self.display.take() {
            fx::discard_helper(host, id);
        }
    }
}

impl LineAttack {
    fn crash(&mut self, cx: &mut Ctx<'_>) {
        let end = self.end_of_line();
        for entity in victims_near(cx, end, self.spec.radius_for_end(), 3.0) {
            let Some(pos) = entity.position(&*cx.host) else { continue };
            if horizontal(pos, end) > self.spec.radius_for_end() {
                continue;
            }
            hurt(cx, entity, self.spec.kind, self.spec.crash_damage, self.spec.particle);
        }
        if let Some(key) = self.spec.particle.key() {
            fx::burst(
                cx.host,
                cx.level,
                key,
                lift(end, 0.7),
                [self.spec.radius_for_end(); 3],
                0.12,
                50,
            );
        }
        sound(cx, end, "minecraft:entity.generic.explode", 3.5, 0.6);
    }

    fn finish(&mut self, cx: &mut Ctx<'_>) {
        if let Some(id) = self.display.take() {
            fx::discard_helper(cx.host, id);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Wave: an expanding edge.

pub struct WaveAttack {
    spec: WaveSpec,
    cue: Playing,
    center: [f64; 3],
    tick: i32,
    hit: Vec<u32>,
    released: bool,
}

impl WaveAttack {
    fn start(cx: &mut Ctx<'_>, spec: WaveSpec, cue: Playing) -> Option<Self> {
        Some(Self {
            spec,
            cue,
            center: cx.position()?,
            tick: 0,
            hit: Vec::new(),
            released: false,
        })
    }
}

impl Attack for WaveAttack {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        play_cue(&mut self.cue, cx);
        self.tick += 1;
        if !self.released {
            let warn = self.tick + self.spec.lock >= self.spec.charge;
            let particle = if warn { super::profile::P::Flame } else { self.spec.particle };
            ring(cx, particle, lift(self.center, 0.1), self.spec.radius, 48, self.tick as f64 * 0.03);
            let left = 1.0 - self.tick as f64 / self.spec.charge.max(1) as f64;
            if self.spec.radius * left > 0.6 {
                ring(
                    cx,
                    self.spec.inner_particle,
                    lift(self.center, 0.4),
                    self.spec.radius * left,
                    24,
                    -self.tick as f64 * 0.12,
                );
            }
            if self.tick >= self.spec.charge {
                self.released = true;
                sound(cx, self.center, "minecraft:entity.warden.sonic_boom", 4.0, 0.6);
                sound(cx, self.center, "minecraft:entity.warden.roar", 3.0, 0.7);
            }
            return Progress::Running;
        }
        let step = self.tick - self.spec.charge;
        let radius = step as f64 * self.spec.speed;
        if radius > self.spec.radius {
            return Progress::Done;
        }
        if step > 0 {
            let n = ((radius * 3.0) as usize).clamp(12, 64);
            for height in [0.25, 1.0] {
                ring(
                    cx,
                    if height < 0.5 { self.spec.particle } else { self.spec.inner_particle },
                    lift(self.center, height),
                    radius,
                    n,
                    step as f64 * 0.15,
                );
            }
        }
        for entity in victims_near(
            cx,
            self.center,
            self.spec.radius + self.spec.band,
            self.spec.height + 1.0,
        ) {
            let id = entity.id();
            if self.hit.contains(&id) {
                continue;
            }
            let Some(pos) = entity.position(&*cx.host) else { continue };
            if (horizontal(pos, self.center) - radius).abs() > self.spec.band
                || pos[1] > self.center[1] + self.spec.height
                || pos[1] < self.center[1] - 1.0
            {
                continue;
            }
            self.hit.push(id);
            hurt(cx, entity, self.spec.kind, self.spec.damage, self.spec.particle);
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}

// ---------------------------------------------------------------------------------------------
// Volley: displays thrown from the boss to marked spots.

pub struct VolleyAttack {
    spec: VolleySpec,
    cue: Playing,
    source: [f64; 3],
    targets: Vec<[f64; 3]>,
    next: i32,
    timer: i32,
    shots: Vec<Shot>,
}

impl VolleyAttack {
    fn start(
        cx: &mut Ctx<'_>,
        spec: VolleySpec,
        cue: Playing,
        rng: &mut Rng,
    ) -> Option<Self> {
        let source = cx.eyes()?;
        let mut targets = Vec::new();
        let fighters = cx.fighters(48.0);
        for _ in 0..spec.count {
            let at = if fighters.is_empty() {
                let p = cx.position()?;
                [p[0] + 2.0, p[1], p[2] + 2.0]
            } else {
                let pick = &fighters[(rng.unit() * fighters.len() as f64)
                    .min((fighters.len() - 1) as f64) as usize];
                let jitter = [
                    (rng.unit() - 0.5) * 2.0,
                    0.0,
                    (rng.unit() - 0.5) * 2.0,
                ];
                [pick[0] + jitter[0], pick[1], pick[2] + jitter[2]]
            };
            targets.push(at);
        }
        Some(Self {
            spec,
            cue,
            source,
            targets,
            next: 0,
            timer: 0,
            shots: Vec::new(),
        })
    }

    fn fire(&mut self, cx: &mut Ctx<'_>) {
        let Some(target) = self.targets.get(self.next as usize).copied() else {
            return;
        };
        let display = self.spec.display.and_then(|display| {
            spawn_display(
                cx,
                self.source,
                display,
                self.spec.display_scale,
                self.spec.glow,
                2,
            )
        });
        if let Some(display) = display {
            let dist = distance(self.source, target).max(1.0);
            self.shots.push(Shot {
                display,
                from: self.source,
                to: target,
                t: 0,
                total: (dist / self.spec.speed.max(0.05)).ceil() as i32,
            });
        } else {
            self.impact(cx, target, self.source);
        }
        self.next += 1;
        sound(cx, self.source, "minecraft:entity.blaze.shoot", 2.0, 0.8);
    }

    fn impact(&mut self, cx: &mut Ctx<'_>, at: [f64; 3], from: [f64; 3]) {
        for entity in victims_near(cx, at, self.spec.radius, 3.0) {
            let Some(pos) = entity.position(&*cx.host) else { continue };
            if horizontal(pos, at) > self.spec.radius {
                continue;
            }
            let source = self
                .spec
                .blockable
                .then(|| launch_source(from, pos))
                .flatten();
            if let Some(source) = source {
                hurt_blockable(
                    cx,
                    entity,
                    source,
                    self.spec.kind,
                    self.spec.damage,
                    self.spec.particle,
                );
            } else {
                hurt(cx, entity, self.spec.kind, self.spec.damage, self.spec.particle);
            }
        }
        if let Some(key) = self.spec.particle.key() {
            fx::burst(
                cx.host,
                cx.level,
                key,
                lift(at, 0.5),
                [self.spec.radius * 0.5, 0.8, self.spec.radius * 0.5],
                0.08,
                24,
            );
        }
        sound(cx, at, "minecraft:entity.generic.explode", 2.0, 1.0);
    }
}

impl Attack for VolleyAttack {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        play_cue(&mut self.cue, cx);
        if self.next < self.spec.count {
            if self.timer <= 0 {
                self.fire(cx);
                self.timer = self.spec.interval.max(1);
            }
            self.timer -= 1;
        }
        let mut arrived = Vec::new();
        for (index, shot) in self.shots.iter_mut().enumerate() {
            shot.t += 1;
            let p = (shot.t as f64 / shot.total.max(1) as f64).min(1.0);
            let arc = (p * std::f64::consts::PI).sin() * 1.5;
            let at = [
                shot.from[0] + (shot.to[0] - shot.from[0]) * p,
                shot.from[1] + (shot.to[1] - shot.from[1]) * p + arc,
                shot.from[2] + (shot.to[2] - shot.from[2]) * p,
            ];
            teleport(cx, shot.display, at, shot.t as f32 * 30.0);
            if shot.t >= shot.total {
                arrived.push(index);
            }
        }
        for index in arrived.into_iter().rev() {
            let shot = self.shots.swap_remove(index);
            fx::discard_helper(cx.host, shot.display);
            self.impact(cx, shot.to, shot.from);
        }
        if self.next >= self.spec.count && self.shots.is_empty() {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for shot in self.shots.drain(..) {
            fx::discard_helper(host, shot.display);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Summon: helpers for a while.

pub struct SummonAttack {
    spec: SummonSpec,
    cue: Playing,
    helpers: Vec<u32>,
    tick: i32,
    done: bool,
}

impl SummonAttack {
    fn start(cx: &mut Ctx<'_>, spec: SummonSpec, cue: Playing) -> Option<Self> {
        let at = cx.position()?;
        let mut helpers = Vec::new();
        for i in 0..spec.count {
            let angle = i as f64 / spec.count.max(1) as f64 * std::f64::consts::TAU;
            let spot = [
                at[0] + angle.cos() * spec.ring,
                at[1],
                at[2] + angle.sin() * spec.ring,
            ];
            let nbt = helper_nbt(spec.kind);
            let Some(id) = fx::summon_helper(cx.host, cx.dimension, spec.kind, spot, nbt) else {
                continue;
            };
            crate::common::minis::note(id);
            helpers.push(id);
            if let Some(key) = super::profile::P::Soul.key() {
                fx::burst(cx.host, cx.level, key, lift(spot, 1.0), [0.6; 3], 0.05, 20);
            }
            sound(cx, spot, "minecraft:entity.evoker.prepare_summon", 2.0, 0.7);
        }
        if helpers.is_empty() {
            return None;
        }
        Some(Self {
            spec,
            cue,
            helpers,
            tick: 0,
            done: false,
        })
    }
}

fn helper_nbt(kind: &str) -> mod_api::Compound {
    let tags = vec![
        fx::string(crate::FX_TAG),
        fx::string("just_another_bosses.session_a_helper"),
    ];
    let mut entries: Vec<(&str, mod_api::Tag)> = vec![
        ("PersistenceRequired", mod_api::Tag::Byte(1)),
        ("Tags", mod_api::Tag::List(tags)),
    ];
    match kind {
        "minecraft:magma_cube" => entries.push(("Size", mod_api::Tag::Int(1))),
        "minecraft:phantom" => entries.push(("Size", mod_api::Tag::Int(1))),
        _ => {}
    }
    let mod_api::Tag::Compound(nbt) = fx::compound(entries) else {
        unreachable!()
    };
    nbt
}

impl Attack for SummonAttack {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        play_cue(&mut self.cue, cx);
        self.tick += 1;
        if self.tick >= self.spec.lifetime {
            self.clean_up(cx.host);
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for id in self.helpers.drain(..) {
            crate::common::minis::forget(id);
            fx::discard_helper(host, id);
        }
        self.done = true;
    }
}

// ---------------------------------------------------------------------------------------------
// Debuff: a marked area that leaves a vanilla effect.

pub struct DebuffAttack {
    spec: DebuffSpec,
    cue: Playing,
    center: [f64; 3],
    tick: i32,
    done: bool,
}

impl DebuffAttack {
    fn start(cx: &mut Ctx<'_>, spec: DebuffSpec, cue: Playing) -> Self {
        Self {
            spec,
            cue,
            center: cx.position().unwrap_or([0.0; 3]),
            tick: 0,
            done: false,
        }
    }
}

impl Attack for DebuffAttack {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        play_cue(&mut self.cue, cx);
        self.tick += 1;
        if self.tick < self.spec.windup {
            let warn = self.tick + 10 >= self.spec.windup;
            ring(
                cx,
                if warn { super::profile::P::Flame } else { self.spec.particle },
                lift(self.center, 0.08),
                self.spec.radius,
                40,
                self.tick as f64 * 0.04,
            );
            return Progress::Running;
        }
        if let Some(effect) = cx.host.effect_key(self.spec.effect) {
            let active = ActiveEffect::new(
                effect,
                self.spec.duration,
                self.spec.amplifier,
                false,
                true,
                true,
            );
            for entity in victims_near(cx, self.center, self.spec.radius, 3.0) {
                let Some(pos) = entity.position(&*cx.host) else { continue };
                if horizontal(pos, self.center) > self.spec.radius {
                    continue;
                }
                if let Some(living) = cx.host.living(entity) {
                    living.add_effect(cx.host, &active);
                }
                hurt(
                    cx,
                    entity,
                    self.spec.kind,
                    self.spec.damage,
                    self.spec.particle,
                );
            }
        }
        if let Some(key) = self.spec.particle.key() {
            fx::burst(
                cx.host,
                cx.level,
                key,
                lift(self.center, 0.8),
                [self.spec.radius * 0.6; 3],
                0.1,
                40,
            );
        }
        self.done = true;
        Progress::Done
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}

// ---------------------------------------------------------------------------------------------
// Pull: drag victims in or throw them out.

pub struct PullAttack {
    spec: PullSpec,
    cue: Playing,
    center: [f64; 3],
    tick: i32,
}

impl PullAttack {
    fn start(cx: &mut Ctx<'_>, spec: PullSpec, cue: Playing) -> Option<Self> {
        Some(Self {
            spec,
            cue,
            center: cx.position()?,
            tick: 0,
        })
    }
}

impl Attack for PullAttack {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        play_cue(&mut self.cue, cx);
        self.tick += 1;
        if self.tick < self.spec.windup {
            let warn = self.tick + 10 >= self.spec.windup;
            ring(
                cx,
                if warn { super::profile::P::Flame } else { self.spec.particle },
                lift(self.center, 0.1),
                self.spec.radius,
                40,
                self.tick as f64 * 0.05,
            );
            return Progress::Running;
        }
        let players = cx.host.players().server_players();
        for entity in victims_near(cx, self.center, self.spec.radius, 4.0) {
            let Some(pos) = entity.position(&*cx.host) else { continue };
            if horizontal(pos, self.center) > self.spec.radius {
                continue;
            }
            let mut dir = normalize([self.center[0] - pos[0], 0.0, self.center[2] - pos[2]]);
            if !self.spec.toward {
                dir = [-dir[0], 0.0, -dir[2]];
            }
            let velocity = [
                dir[0] * self.spec.strength,
                self.spec.upward,
                dir[2] * self.spec.strength,
            ];
            if let Some(player) = players.iter().find(|p| p.entity().id() == entity.id()) {
                player.set_velocity(cx.host, velocity);
            } else {
                entity.set_velocity(cx.host, velocity);
            }
            hurt(
                cx,
                entity,
                self.spec.kind,
                self.spec.damage,
                self.spec.particle,
            );
        }
        if let Some(key) = self.spec.particle.key() {
            fx::burst(
                cx.host,
                cx.level,
                key,
                lift(self.center, 0.8),
                [self.spec.radius; 3],
                0.1,
                50,
            );
        }
        Progress::Done
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
