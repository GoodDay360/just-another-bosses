//! the common::mob brain's reusable attack shapes. Each boss picks the shapes that fit it and gives them
//! its own numbers, display, particles and sound cue; every shape is readable, dodgeable and
//! cleans up everything it summons.
use mod_api::{ActiveEffect, EntityRef, HostBlockStates, ServerHost};

use crate::common::boss::{
    Attack, Ctx, Progress, block, distance, guarding_against, lift,
};
use crate::common::cue::{Cue, Playing};
use crate::common::damage::Kind;
use crate::common::fx;
use crate::common::rng::Rng;

use super::profile::{
    Ability, BladesSpec, BurrowSpec, CageSpec, ClockSpec, ConeSpec, ConstructSpec, DebuffSpec,
    Display, FissureSpec, LeapSpec, LineSpec, MarkSpec, NovaSpec, Pattern, PodSpec, PullSpec,
    RollSpec, SpokesSpec, SummonSpec, SweepSpec, TetherSpec, VolleySpec, WallSpec, WaveSpec,
    display_id, is_block,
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
        Pattern::Cage(spec) => Box::new(CageAttack::start(cx, spec, cue, rng, last)?),
        Pattern::Spokes(spec) => Box::new(SpokesAttack::start(cx, spec, cue)?),
        Pattern::Tether(spec) => Box::new(TetherAttack::start(cx, spec, cue, rng, last)?),
        Pattern::Blades(spec) => Box::new(BladesAttack::start(cx, spec, cue, rng, last)?),
        Pattern::Leap(spec) => Box::new(LeapAttack::start(cx, spec, cue, rng, last)?),
        Pattern::Cone(spec) => Box::new(ConeAttack::start(cx, spec, cue, rng, last)?),
        Pattern::Wall(spec) => Box::new(WallAttack::start(cx, spec, cue, rng, last)?),
        Pattern::Sweep(spec) => Box::new(SweepAttack::start(cx, spec, cue, rng, last)?),
        Pattern::Clock(spec) => Box::new(ClockAttack::start(cx, spec, cue, rng)?),
        Pattern::Construct(spec) => Box::new(ConstructAttack::start(cx, spec, cue)?),
        Pattern::Roll(spec) => Box::new(RollAttack::start(cx, spec, cue, rng, last)?),
        Pattern::Pod(spec) => Box::new(PodAttack::start(cx, spec, cue, rng, last)?),
        Pattern::Fissure(spec) => Box::new(FissureAttack::start(cx, spec, cue, rng, last)?),
        Pattern::Burrow(spec) => Box::new(BurrowAttack::start(cx, spec, cue, rng, last)?),
    };
    Some(attack)
}

fn play_cue(cue: &mut Playing, cx: &mut Ctx<'_>) {
    if let Some(at) = cx.eyes().or_else(|| cx.position()) {
        cue.tick(cx.host, cx.level, at);
    }
}

fn sound(cx: &mut Ctx<'_>, at: [f64; 3], sound: &str, volume: f32, pitch: f32) {
    fx::sound(cx.host, cx.level, sound, at, volume, pitch);
}

fn burst(cx: &mut Ctx<'_>, at: [f64; 3], particle: super::profile::P, count: i32, spread: f64) {
    if let Some(key) = particle.key() {
        fx::burst(cx.host, cx.level, key, at, [spread; 3], 0.04, count);
    }
}

fn points(cx: &mut Ctx<'_>, particle: super::profile::P, at: &[[f64; 3]]) {
    if let Some(key) = particle.key() {
        super::fx::points(cx.host, cx.level, key, at);
    }
}

fn ring(cx: &mut Ctx<'_>, particle: super::profile::P, center: [f64; 3], radius: f64, n: usize, turn: f64) {
    let at = fx::ring(center, radius, n, turn);
    points(cx, particle, &at);
}

fn horizontal(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

fn flat_dir(from: [f64; 3], to: [f64; 3]) -> [f64; 3] {
    normalize([to[0] - from[0], 0.0, to[2] - from[2]])
}

/// Whether `pos` lies in a lane from `center` along `dir` (unit, flat): `half_width` to either
/// side, from `center` out to `length`.
fn in_lane(center: [f64; 3], dir: [f64; 3], half_width: f64, length: f64, pos: [f64; 3]) -> bool {
    let dx = pos[0] - center[0];
    let dz = pos[2] - center[2];
    let along = dx * dir[0] + dz * dir[2];
    let lateral = (dx * dir[2] - dz * dir[0]).abs();
    along >= 0.0 && along <= length && lateral <= half_width
}

/// Whether `pos` lies in an aimed fan from `center` along `dir` (unit, flat), within `radius`
/// and `half_angle` (degrees) either side.
fn in_fan(center: [f64; 3], dir: [f64; 3], half_angle: f64, radius: f64, pos: [f64; 3]) -> bool {
    let dx = pos[0] - center[0];
    let dz = pos[2] - center[2];
    let d = (dx * dx + dz * dz).sqrt();
    if d > radius {
        return false;
    }
    if d < 0.05 {
        return true;
    }
    let cos = (dx * dir[0] + dz * dir[2]) / d;
    cos >= half_angle.to_radians().cos()
}

fn dir_at(angle: f64) -> [f64; 3] {
    [angle.cos(), 0.0, angle.sin()]
}

/// Hits every victim inside a circle around `center` once, with its impact particle.
fn hit_circle(
    cx: &mut Ctx<'_>,
    center: [f64; 3],
    radius: f64,
    from: Option<[f64; 3]>,
    kind: Kind,
    damage: f32,
    particle: super::profile::P,
) {
    for entity in victims_near(cx, center, radius, 3.0) {
        let Some(pos) = entity.position(&*cx.host) else { continue };
        if horizontal(pos, center) > radius {
            continue;
        }
        hurt(cx, entity, from, kind, damage, particle);
    }
}


/// The living things in the attack's zone that it may hurt: the players in the fight and the
/// mob the boss is after, never the boss's allies or nearby bystanders. Built from the player
/// list instead of every entity in the box, so a crowded area costs no more than a few players.
fn victims_near(cx: &Ctx<'_>, center: [f64; 3], radius: f64, height: f64) -> Vec<EntityRef> {
    let host = &*cx.host;
    let in_zone = |pos: [f64; 3]| {
        horizontal(pos, center) <= radius && (pos[1] - center[1]).abs() <= height
    };
    let mut victims: Vec<EntityRef> = cx
        .fighter_entities(64.0)
        .into_iter()
        .filter(|entity| entity.position(host).is_some_and(in_zone))
        .collect();
    if let Some(target) = cx.target().map(|living| living.entity())
        && !victims.contains(&target)
        && cx.hits(target)
        && target.position(host).is_some_and(in_zone)
    {
        victims.push(target);
    }
    victims
}

/// Applies `kind`'s harm to `entity` and a small impact. When `from` is given, a raised shield
/// facing that point blocks the blow (`Kind::Soul` is never blockable); area, falling and pull
/// blows pass `None`.
fn hurt(
    cx: &mut Ctx<'_>,
    entity: EntityRef,
    from: Option<[f64; 3]>,
    kind: Kind,
    damage: f32,
    particle: super::profile::P,
) {
    if damage <= 0.0 {
        return;
    }
    let Some(pos) = entity.position(&*cx.host) else {
        return;
    };
    if let Some(from) = from
        && let Some(slot) = guarding_against(&*cx.host, entity, from, kind)
    {
        block(cx.host, cx.level, entity, slot, damage);
        return;
    }
    if kind.hurt(cx.host, entity, damage, Some(cx.entity), Some(cx.entity)) {
        burst(cx, lift(pos, 1.0), particle, 10, 0.5);
        sound(cx, pos, "minecraft:entity.player.hurt", 0.7, 1.4);
    }
}

/// A display helper at `at`; `scale` only matters for item displays.
fn spawn_display(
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

fn discard(cx: &mut Ctx<'_>, displays: &mut Vec<u32>) {
    for id in displays.drain(..) {
        fx::discard_helper(cx.host, id);
    }
}

fn teleport(cx: &mut Ctx<'_>, id: u32, at: [f64; 3], spin: f32) {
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
            16,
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
            hurt(cx, entity, None, self.spec.kind, self.spec.damage, self.spec.particle);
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
        let edge = fx::ring(lift(center, 0.15), radius, 48, 0.0);
        points(cx, self.spec.particle, &edge);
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
                if aim_left > 0 && self.tick % 2 == 0 {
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
                    56,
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
                    32,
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
            hurt(cx, entity, None, self.spec.kind, self.spec.damage, self.spec.particle);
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
        points(cx, super::profile::P::LargeSmoke, &fx::ring(lift(center, 0.15), self.spec.radius, 40, 0.0));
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
    /// Where the lane began (the boss's place at release); the shield turns to block toward it.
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
            points(cx, particle, &fx::line(a, b, 16));
        }
        ring(cx, particle, lift(end, 0.12), self.spec.radius_for_end(), 16, 0.0);
    }

    fn release(&mut self, cx: &mut Ctx<'_>) {
        self.released = true;
        self.origin = self.from;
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
            let guard_from = self.spec.blockable.then_some(self.origin);
            hurt(cx, entity, guard_from, self.spec.kind, self.spec.damage, self.spec.particle);
        }
    }
}

impl LineSpec {
    fn radius_for_end(&self) -> f64 {
        self.crash_radius.max(self.width)
    }
}

/// Clears a narrow tunnel for a charging boss. The whole hitbox of the largest bosses (the
/// Sniffer, the Polar Bear) is over a hundred block reads a tick; a centerline column is enough
/// to keep the charge moving.
fn clear_dash_path(cx: &mut Ctx<'_>, at: [f64; 3]) {
    let (x0, x1) = ((at[0] - 0.7).floor() as i32, (at[0] + 0.7).floor() as i32);
    let (y0, y1) = ((at[1] + 0.1).floor() as i32, (at[1] + 2.6).floor() as i32);
    let (z0, z1) = ((at[2] - 0.7).floor() as i32, (at[2] + 0.7).floor() as i32);
    for x in x0..=x1 {
        for y in y0..=y1 {
            for z in z0..=z1 {
                let Some(state) = cx.level.block_state(&*cx.host, [x, y, z]) else {
                    continue;
                };
                let states = cx.host.block_states();
                if states.replaceable(state) != Some(false) {
                    continue;
                }
                if states.destroy_speed(state).is_some_and(|speed| speed < 0.0) {
                    continue;
                }
                if crate::common::boss::keeps_items(cx, state) {
                    continue;
                }
                let _ = cx
                    .level
                    .destroy_block(cx.host, [x, y, z], false, None, false);
            }
        }
    }
}

fn segment_distance(p: [f64; 3], a: [f64; 3], b: [f64; 3]) -> f64 {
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

fn normalize(v: [f64; 3]) -> [f64; 3] {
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
            // A charging boss tears through what is in its way, never through bedrock or a
            // container's contents.
            clear_dash_path(cx, self.from);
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
            let guard_from = self.spec.blockable.then_some(self.origin);
            hurt(cx, entity, guard_from, self.spec.kind, self.spec.crash_damage, self.spec.particle);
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
                    16,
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
            let n = ((radius * 6.0) as usize).clamp(12, 32);
            for height in [0.2, 0.9] {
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
            hurt(cx, entity, None, self.spec.kind, self.spec.damage, self.spec.particle);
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
            self.impact(cx, target);
        }
        self.next += 1;
        sound(cx, self.source, "minecraft:entity.blaze.shoot", 2.0, 0.8);
    }

    fn impact(&mut self, cx: &mut Ctx<'_>, at: [f64; 3]) {
        for entity in victims_near(cx, at, self.spec.radius, 3.0) {
            let Some(pos) = entity.position(&*cx.host) else { continue };
            if horizontal(pos, at) > self.spec.radius {
                continue;
            }
            hurt(cx, entity, Some(self.source), self.spec.kind, self.spec.damage, self.spec.particle);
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
            self.impact(cx, shot.to);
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
                56,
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
                    None,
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
                64,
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
                None,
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


// ---------------------------------------------------------------------------------------------
// Cage: gold bars close around marked ground.

pub struct CageAttack {
    spec: CageSpec,
    cue: Playing,
    focus: Option<u32>,
    mark: [f64; 3],
    tick: i32,
    bars: Vec<u32>,
}

impl CageAttack {
    fn start(
        cx: &mut Ctx<'_>,
        spec: CageSpec,
        cue: Playing,
        rng: &mut Rng,
        last: Option<u32>,
    ) -> Option<Self> {
        let focus = cx.pick_target(rng, 48.0, last)?;
        let mark = target_ground(cx, focus)?;
        let mut bars = Vec::new();
        let n = spec.bars.max(1);
        for i in 0..n {
            let a = i as f64 / n as f64 * std::f64::consts::TAU;
            let at = [
                mark[0] + a.cos() * spec.radius,
                mark[1] + 0.3,
                mark[2] + a.sin() * spec.radius,
            ];
            if let Some(id) = spawn_display(cx, at, spec.display, 1.5, spec.glow, 2) {
                bars.push(id);
            }
        }
        Some(Self {
            spec,
            cue,
            focus: Some(focus.id()),
            mark,
            tick: 0,
            bars,
        })
    }

    fn paint(&self, cx: &mut Ctx<'_>, particle: super::profile::P) {
        let t = self.tick as f64;
        ring(
            cx,
            particle,
            lift(self.mark, 0.08),
            self.spec.radius,
            28,
            t * 0.04,
        );
        ring(
            cx,
            self.spec.particle,
            lift(self.mark, 0.3),
            self.spec.radius * 0.55,
            12,
            -t * 0.08,
        );
    }
}

impl Attack for CageAttack {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        play_cue(&mut self.cue, cx);
        self.tick += 1;
        let t = self.tick;
        let windup = self.spec.windup.max(1);
        let warn = t + self.spec.lock >= windup;
        let particle = if warn { super::profile::P::Flame } else { self.spec.particle };
        if t < windup {
            if t + self.spec.lock < windup
                && let Some(id) = self.focus
                && let Some(entity) = cx.host.entity(id)
                && let Some(ground) = target_ground(cx, entity)
            {
                self.mark = ground;
            }
            self.paint(cx, particle);
            let rise = (t as f64 / windup as f64).min(1.0);
            let radius = self.spec.radius * (1.12 - 0.12 * rise);
            let y = self.mark[1] + 0.25 + rise * 2.2;
            let n = self.bars.len().max(1);
            for (i, id) in self.bars.iter().enumerate() {
                let a = i as f64 / n as f64 * std::f64::consts::TAU + t as f64 * 0.025;
                teleport(
                    cx,
                    *id,
                    [
                        self.mark[0] + a.cos() * radius,
                        y,
                        self.mark[2] + a.sin() * radius,
                    ],
                    t as f32 * 14.0,
                );
            }
            return Progress::Running;
        }
        self.paint(cx, super::profile::P::Flame);
        let n = self.bars.len().max(1);
        for (i, id) in self.bars.iter().enumerate() {
            let a = i as f64 / n as f64 * std::f64::consts::TAU;
            teleport(
                cx,
                *id,
                [
                    self.mark[0] + a.cos() * 0.3,
                    self.mark[1] + 0.4,
                    self.mark[2] + a.sin() * 0.3,
                ],
                0.0,
            );
        }
        hit_circle(
            cx,
            self.mark,
            self.spec.radius,
            None,
            self.spec.kind,
            self.spec.damage,
            self.spec.particle,
        );
        burst(cx, lift(self.mark, 0.8), self.spec.particle, 40, 1.6);
        sound(cx, self.mark, "minecraft:block.anvil.land", 3.0, 0.7);
        sound(cx, self.mark, "minecraft:entity.generic.explode", 2.5, 0.8);
        discard(cx, &mut self.bars);
        Progress::Done
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for id in self.bars.drain(..) {
            fx::discard_helper(host, id);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Spokes: radial lanes from the boss, with safe wedges between them.

pub struct SpokesAttack {
    spec: SpokesSpec,
    cue: Playing,
    center: [f64; 3],
    phase: f64,
    tick: i32,
    bell: Option<u32>,
}

impl SpokesAttack {
    fn start(cx: &mut Ctx<'_>, spec: SpokesSpec, cue: Playing) -> Option<Self> {
        let center = cx.position()?;
        let phase = cx
            .target()
            .and_then(|target| target.entity().position(&*cx.host))
            .map(|pos| (pos[2] - center[2]).atan2(pos[0] - center[0]))
            .unwrap_or(0.0);
        let bell = spec.display.and_then(|display| {
            spawn_display(
                cx,
                lift(center, 4.2),
                display,
                spec.display_scale,
                spec.glow,
                2,
            )
        });
        Some(Self {
            spec,
            cue,
            center,
            phase,
            tick: 0,
            bell,
        })
    }

    fn paint(&self, cx: &mut Ctx<'_>, particle: super::profile::P) {
        let n = self.spec.spokes.max(1);
        let mut at = Vec::new();
        for i in 0..n {
            let angle = self.phase + i as f64 / n as f64 * std::f64::consts::TAU;
            let dir = dir_at(angle);
            let lateral = [dir[2], 0.0, -dir[0]];
            for sign in [-1.0, 1.0] {
                let off = self.spec.width * sign;
                let a = [
                    self.center[0] + lateral[0] * off,
                    self.center[1] + 0.1,
                    self.center[2] + lateral[2] * off,
                ];
                let b = [
                    self.center[0] + dir[0] * self.spec.radius + lateral[0] * off,
                    self.center[1] + 0.1,
                    self.center[2] + dir[2] * self.spec.radius + lateral[2] * off,
                ];
                at.extend(fx::line(a, b, 4));
            }
        }
        points(cx, particle, &at);
    }
}

impl Attack for SpokesAttack {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        play_cue(&mut self.cue, cx);
        self.tick += 1;
        let t = self.tick;
        let warn = t + self.spec.lock >= self.spec.windup;
        let particle = if warn { super::profile::P::Flame } else { self.spec.particle };
        self.paint(cx, particle);
        if let Some(id) = self.bell {
            let swing = (t as f64 * 0.25).sin() * 0.5;
            teleport(
                cx,
                id,
                [
                    self.center[0] + swing,
                    self.center[1] + 4.2 + (t as f64 * 0.4).cos() * 0.2,
                    self.center[2],
                ],
                (t as f32 * 0.25).sin() * 25.0,
            );
        }
        if t < self.spec.windup {
            return Progress::Running;
        }
        let n = self.spec.spokes.max(1);
        for i in 0..n {
            let angle = self.phase + i as f64 / n as f64 * std::f64::consts::TAU;
            let dir = dir_at(angle);
            let end = [
                self.center[0] + dir[0] * self.spec.radius,
                self.center[1] + 0.5,
                self.center[2] + dir[2] * self.spec.radius,
            ];
            burst(cx, end, self.spec.particle, 8, 0.6);
        }
        for entity in victims_near(cx, self.center, self.spec.radius, 3.0) {
            let Some(pos) = entity.position(&*cx.host) else { continue };
            let mut caught = false;
            for i in 0..n {
                let angle = self.phase + i as f64 / n as f64 * std::f64::consts::TAU;
                if in_lane(self.center, dir_at(angle), self.spec.width, self.spec.radius, pos) {
                    caught = true;
                    break;
                }
            }
            if caught {
                hurt(
                    cx,
                    entity,
                    None,
                    self.spec.kind,
                    self.spec.damage,
                    self.spec.particle,
                );
            }
        }
        sound(cx, self.center, "minecraft:block.bell.resonate", 4.0, 0.6);
        sound(cx, self.center, "minecraft:entity.generic.explode", 3.0, 0.7);
        if let Some(id) = self.bell.take() {
            fx::discard_helper(cx.host, id);
        }
        Progress::Done
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(id) = self.bell.take() {
            fx::discard_helper(host, id);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Tether: a visible chain to one target, then a haul.

pub struct TetherAttack {
    spec: TetherSpec,
    cue: Playing,
    target: Option<u32>,
    tick: i32,
    links: Vec<u32>,
}

impl TetherAttack {
    fn start(
        cx: &mut Ctx<'_>,
        spec: TetherSpec,
        cue: Playing,
        rng: &mut Rng,
        last: Option<u32>,
    ) -> Option<Self> {
        let focus = cx.pick_target(rng, spec.range.max(8.0), last)?;
        let from = cx.eyes().or_else(|| cx.position())?;
        let mut links = Vec::new();
        for _ in 0..spec.links.max(1) {
            if let Some(id) = spawn_display(cx, from, spec.display, 0.9, spec.glow, 2) {
                links.push(id);
            }
        }
        Some(Self {
            spec,
            cue,
            target: Some(focus.id()),
            tick: 0,
            links,
        })
    }
}

impl Attack for TetherAttack {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        play_cue(&mut self.cue, cx);
        self.tick += 1;
        let Some(id) = self.target else { return Progress::Done };
        let Some(target) = cx.host.entity(id) else {
            discard(cx, &mut self.links);
            return Progress::Done;
        };
        let Some(tpos) = target.position(&*cx.host) else {
            discard(cx, &mut self.links);
            return Progress::Done;
        };
        let Some(from) = cx.eyes().or_else(|| cx.position()) else {
            discard(cx, &mut self.links);
            return Progress::Done;
        };
        if distance(from, tpos) > self.spec.range + 0.5 {
            sound(cx, from, "minecraft:block.chain.break", 2.0, 0.9);
            discard(cx, &mut self.links);
            return Progress::Done;
        }
        let t = self.tick;
        let windup = self.spec.windup.max(1);
        let warn = t + self.spec.lock >= windup;
        let particle = if warn { super::profile::P::Flame } else { self.spec.particle };
        let a = lift(from, -0.4);
        let b = lift(tpos, 1.0);
        let line = fx::line(a, b, 10);
        points(cx, particle, &line);
        let p = (t as f64 / windup as f64).min(1.0);
        let n = self.links.len().max(1);
        for (i, link) in self.links.iter().enumerate() {
            let f = (i as f64 + 0.5) / n as f64 * p;
            let sag = (f * std::f64::consts::PI).sin() * 0.35;
            let at = [
                a[0] + (b[0] - a[0]) * f,
                a[1] + (b[1] - a[1]) * f - sag,
                a[2] + (b[2] - a[2]) * f,
            ];
            teleport(cx, *link, at, t as f32 * 24.0 + i as f32 * 31.0);
        }
        if t < windup {
            return Progress::Running;
        }
        let dir = flat_dir(tpos, from);
        let velocity = [
            dir[0] * self.spec.strength,
            self.spec.upward,
            dir[2] * self.spec.strength,
        ];
        let players = cx.host.players().server_players();
        if let Some(player) = players.iter().find(|player| player.entity().id() == id) {
            player.set_velocity(cx.host, velocity);
        } else {
            target.set_velocity(cx.host, velocity);
        }
        hurt(
            cx,
            target,
            None,
            self.spec.kind,
            self.spec.damage,
            self.spec.particle,
        );
        sound(cx, from, "minecraft:block.chain.break", 3.0, 0.8);
        sound(cx, tpos, "minecraft:entity.iron_golem.attack", 2.5, 0.7);
        discard(cx, &mut self.links);
        Progress::Done
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for id in self.links.drain(..) {
            fx::discard_helper(host, id);
        }
    }
}


// ---------------------------------------------------------------------------------------------
// Blades: spectral swords orbit the boss, then dive at marked ground in turn.

enum BladeState {
    Aim { left: i32 },
    Fall { left: i32 },
    Wait { left: i32 },
}

pub struct BladesAttack {
    spec: BladesSpec,
    cue: Playing,
    center: [f64; 3],
    tick: i32,
    index: i32,
    focus: Option<u32>,
    mark: [f64; 3],
    swords: Vec<Option<u32>>,
    state: BladeState,
}

impl BladesAttack {
    fn start(
        cx: &mut Ctx<'_>,
        spec: BladesSpec,
        cue: Playing,
        rng: &mut Rng,
        last: Option<u32>,
    ) -> Option<Self> {
        let center = cx.position()?;
        let focus = cx.pick_target(rng, 48.0, last)?;
        let mark = target_ground(cx, focus)?;
        let n = spec.count.max(1) as usize;
        let mut swords = Vec::new();
        for i in 0..n {
            let a = i as f64 / n as f64 * std::f64::consts::TAU;
            let at = [
                center[0] + a.cos() * 2.4,
                center[1] + 2.2 + (i % 3) as f64 * 0.5,
                center[2] + a.sin() * 2.4,
            ];
            swords.push(spawn_display(
                cx,
                at,
                spec.display,
                spec.display_scale,
                spec.glow,
                2,
            ));
        }
        Some(Self {
            spec,
            cue,
            center,
            tick: 0,
            index: 0,
            focus: Some(focus.id()),
            mark,
            swords,
            state: BladeState::Aim { left: spec.aim.max(1) },
        })
    }

    fn discard_blades(&mut self, cx: &mut Ctx<'_>) {
        for slot in &mut self.swords {
            if let Some(id) = slot.take() {
                fx::discard_helper(cx.host, id);
            }
        }
    }

    fn discard_one(&mut self, cx: &mut Ctx<'_>) {
        if let Some(slot) = self.swords.get_mut(self.index as usize)
            && let Some(id) = slot.take()
        {
            fx::discard_helper(cx.host, id);
        }
    }

    fn orbit(&self, cx: &mut Ctx<'_>, skip_active: bool) {
        let n = self.swords.len().max(1);
        for (i, slot) in self.swords.iter().enumerate() {
            let Some(id) = slot else { continue };
            if skip_active && i as i32 == self.index {
                continue;
            }
            let angle = i as f64 / n as f64 * std::f64::consts::TAU + self.tick as f64 * 0.11;
            let radius = if i as i32 == self.index { 1.8 } else { 2.5 };
            let at = [
                self.center[0] + angle.cos() * radius,
                self.center[1] + 2.2 + (i % 3) as f64 * 0.5
                    + (self.tick as f64 * 0.16 + i as f64).sin() * 0.25,
                self.center[2] + angle.sin() * radius,
            ];
            teleport(cx, *id, at, self.tick as f32 * 22.0 + i as f32 * 25.0);
        }
    }
}

impl Attack for BladesAttack {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        play_cue(&mut self.cue, cx);
        self.tick += 1;
        let diving = matches!(self.state, BladeState::Fall { .. });
        self.orbit(cx, diving);
        let state = std::mem::replace(&mut self.state, BladeState::Wait { left: 0 });
        self.state = match state {
            BladeState::Aim { left } => {
                let mut left = left - 1;
                if left > self.spec.lock
                    && let Some(id) = self.focus
                    && let Some(entity) = cx.host.entity(id)
                    && let Some(ground) = target_ground(cx, entity)
                {
                    self.mark = ground;
                }
                let particle = if left <= self.spec.lock {
                    super::profile::P::Flame
                } else {
                    self.spec.particle
                };
                ring(
                    cx,
                    particle,
                    lift(self.mark, 0.08),
                    self.spec.radius,
                    20,
                    self.tick as f64 * 0.05,
                );
                if left <= 0 {
                    left = self.spec.fall.max(1);
                    BladeState::Fall { left }
                } else {
                    BladeState::Aim { left }
                }
            }
            BladeState::Fall { left } => {
                let left = left - 1;
                let fall = self.spec.fall.max(1);
                let p = 1.0 - (left as f64 / fall as f64).clamp(0.0, 1.0);
                let at = [
                    self.mark[0],
                    self.mark[1] + 3.8 * (1.0 - p) + 0.4,
                    self.mark[2],
                ];
                if let Some(Some(id)) = self.swords.get(self.index as usize) {
                    teleport(cx, *id, at, self.tick as f32 * 55.0);
                }
                ring(
                    cx,
                    super::profile::P::Flame,
                    lift(self.mark, 0.08),
                    self.spec.radius,
                    20,
                    self.tick as f64 * 0.05,
                );
                if left <= 0 {
                    hit_circle(
                        cx,
                        self.mark,
                        self.spec.radius,
                        None,
                        self.spec.kind,
                        self.spec.damage,
                        self.spec.particle,
                    );
                    burst(cx, lift(self.mark, 0.6), self.spec.particle, 22, 1.0);
                    sound(cx, self.mark, "minecraft:entity.player.attack.sweep", 2.5, 0.5);
                    self.discard_one(cx);
                    self.index += 1;
                    if self.index >= self.spec.count {
                        self.discard_blades(cx);
                        return Progress::Done;
                    }
                    let previous = self.focus;
                    if let Some(next) = cx.pick_target(rng, 48.0, previous)
                        && let Some(ground) = target_ground(cx, next)
                    {
                        self.focus = Some(next.id());
                        self.mark = ground;
                        BladeState::Wait { left: self.spec.spacing.max(1) }
                    } else {
                        self.discard_blades(cx);
                        return Progress::Done;
                    }
                } else {
                    BladeState::Fall { left }
                }
            }
            BladeState::Wait { left } => {
                let left = left - 1;
                if left <= 0 {
                    let previous = self.focus;
                    if let Some(next) = cx.pick_target(rng, 48.0, previous)
                        && let Some(ground) = target_ground(cx, next)
                    {
                        self.focus = Some(next.id());
                        self.mark = ground;
                        BladeState::Aim { left: self.spec.aim.max(1) }
                    } else {
                        self.discard_blades(cx);
                        return Progress::Done;
                    }
                } else {
                    BladeState::Wait { left }
                }
            }
        };
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for slot in &mut self.swords {
            if let Some(id) = slot.take() {
                fx::discard_helper(host, id);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Leap: the boss arcs onto marked ground.

enum LeapState {
    Aim,
    Flight { elapsed: i32 },
}

pub struct LeapAttack {
    spec: LeapSpec,
    cue: Playing,
    start: [f64; 3],
    focus: Option<u32>,
    mark: [f64; 3],
    tick: i32,
    state: LeapState,
}

impl LeapAttack {
    fn start(
        cx: &mut Ctx<'_>,
        spec: LeapSpec,
        cue: Playing,
        rng: &mut Rng,
        last: Option<u32>,
    ) -> Option<Self> {
        let start = cx.position()?;
        let focus = cx.pick_target(rng, 48.0, last)?;
        let mark = target_ground(cx, focus)?;
        Some(Self {
            spec,
            cue,
            start,
            focus: Some(focus.id()),
            mark,
            tick: 0,
            state: LeapState::Aim,
        })
    }
}

impl Attack for LeapAttack {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        play_cue(&mut self.cue, cx);
        self.tick += 1;
        let state = std::mem::replace(&mut self.state, LeapState::Aim);
        self.state = match state {
            LeapState::Aim => {
                let windup = self.spec.windup.max(1);
                if self.tick + self.spec.lock < windup
                    && let Some(id) = self.focus
                    && let Some(entity) = cx.host.entity(id)
                    && let Some(ground) = target_ground(cx, entity)
                {
                    self.mark = ground;
                }
                let warn = self.tick + self.spec.lock >= windup;
                let particle = if warn {
                    super::profile::P::Flame
                } else {
                    self.spec.particle
                };
                ring(
                    cx,
                    particle,
                    lift(self.mark, 0.08),
                    self.spec.radius,
                    26,
                    self.tick as f64 * 0.04,
                );
                if self.tick >= windup {
                    LeapState::Flight { elapsed: 0 }
                } else {
                    LeapState::Aim
                }
            }
            LeapState::Flight { elapsed } => {
                let elapsed = elapsed + 1;
                let flight = self.spec.flight.max(1);
                let p = (elapsed as f64 / flight as f64).min(1.0);
                let at = [
                    self.start[0] + (self.mark[0] - self.start[0]) * p,
                    self.start[1]
                        + (self.mark[1] - self.start[1]) * p
                        + (p * std::f64::consts::PI).sin() * self.spec.height,
                    self.start[2] + (self.mark[2] - self.start[2]) * p,
                ];
                cx.entity.teleport_to(cx.host, at, None);
                ring(
                    cx,
                    super::profile::P::Flame,
                    lift(self.mark, 0.08),
                    self.spec.radius,
                    26,
                    0.0,
                );
                if elapsed >= flight {
                    hit_circle(
                        cx,
                        self.mark,
                        self.spec.radius,
                        None,
                        self.spec.kind,
                        self.spec.damage,
                        self.spec.particle,
                    );
                    burst(cx, lift(self.mark, 0.6), self.spec.particle, 36, 1.4);
                    sound(cx, self.mark, "minecraft:entity.generic.explode", 3.0, 0.8);
                    sound(cx, self.mark, "minecraft:entity.iron_golem.attack", 2.0, 0.6);
                    return Progress::Done;
                }
                LeapState::Flight { elapsed }
            }
        };
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}

// ---------------------------------------------------------------------------------------------
// Cone: an aimed fan in front of the boss.

pub struct ConeAttack {
    spec: ConeSpec,
    cue: Playing,
    center: [f64; 3],
    focus: Option<u32>,
    direction: [f64; 3],
    tick: i32,
}

impl ConeAttack {
    fn start(
        cx: &mut Ctx<'_>,
        spec: ConeSpec,
        cue: Playing,
        rng: &mut Rng,
        last: Option<u32>,
    ) -> Option<Self> {
        let center = cx.position()?;
        let focus = cx.pick_target(rng, 48.0, last)?;
        let at = focus.position(&*cx.host)?;
        let direction = flat_dir(center, at);
        Some(Self {
            spec,
            cue,
            center,
            focus: Some(focus.id()),
            direction,
            tick: 0,
        })
    }

    fn paint(&self, cx: &mut Ctx<'_>, particle: super::profile::P) {
        let base = self.direction[2].atan2(self.direction[0]);
        let half = self.spec.half_angle.to_radians();
        let a = lift(self.center, 0.1);
        let mut at = Vec::new();
        for sign in [-1.0, 1.0] {
            let dir = dir_at(base + half * sign);
            let b = [
                self.center[0] + dir[0] * self.spec.radius,
                self.center[1] + 0.1,
                self.center[2] + dir[2] * self.spec.radius,
            ];
            at.extend(fx::line(a, b, 8));
        }
        for k in 0..=12 {
            let angle = base - half + 2.0 * half * k as f64 / 12.0;
            let dir = dir_at(angle);
            at.push([
                self.center[0] + dir[0] * self.spec.radius,
                self.center[1] + 0.1,
                self.center[2] + dir[2] * self.spec.radius,
            ]);
        }
        points(cx, particle, &at);
    }
}

impl Attack for ConeAttack {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        play_cue(&mut self.cue, cx);
        self.tick += 1;
        let windup = self.spec.windup.max(1);
        let warn = self.tick + self.spec.lock >= windup;
        if self.tick + self.spec.lock < windup
            && let Some(id) = self.focus
            && let Some(entity) = cx.host.entity(id)
            && let Some(pos) = entity.position(&*cx.host)
        {
            self.direction = flat_dir(self.center, pos);
        }
        let particle = if warn { super::profile::P::Flame } else { self.spec.particle };
        self.paint(cx, particle);
        if self.tick < windup {
            return Progress::Running;
        }
        let from = self.spec.blockable.then_some(self.center);
        for entity in victims_near(cx, self.center, self.spec.radius, 3.0) {
            let Some(pos) = entity.position(&*cx.host) else { continue };
            if in_fan(self.center, self.direction, self.spec.half_angle, self.spec.radius, pos) {
                hurt(cx, entity, from, self.spec.kind, self.spec.damage, self.spec.particle);
            }
        }
        burst(cx, lift(self.center, 1.0), self.spec.particle, 30, self.spec.radius * 0.35);
        if self.spec.kind.blockable() {
            sound(cx, self.center, "minecraft:entity.player.attack.sweep", 3.0, 0.7);
        } else {
            sound(cx, self.center, "minecraft:entity.warden.sonic_boom", 2.5, 0.8);
        }
        Progress::Done
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}

// ---------------------------------------------------------------------------------------------
// Wall: a wide snow wall rolls outward from the boss.

const WALL_RUSH_TICKS: i32 = 8;

pub struct WallAttack {
    spec: WallSpec,
    cue: Playing,
    center: [f64; 3],
    focus: Option<u32>,
    direction: [f64; 3],
    tick: i32,
    released: bool,
    elapsed: i32,
    front: f64,
    hit: Vec<u32>,
    blocks: Vec<u32>,
}

impl WallAttack {
    fn start(
        cx: &mut Ctx<'_>,
        spec: WallSpec,
        cue: Playing,
        rng: &mut Rng,
        last: Option<u32>,
    ) -> Option<Self> {
        let center = cx.position()?;
        let focus = cx.pick_target(rng, 48.0, last)?;
        let at = focus.position(&*cx.host)?;
        let direction = flat_dir(center, at);
        Some(Self {
            spec,
            cue,
            center,
            focus: Some(focus.id()),
            direction,
            tick: 0,
            released: false,
            elapsed: 0,
            front: 0.0,
            hit: Vec::new(),
            blocks: Vec::new(),
        })
    }

    fn paint(&self, cx: &mut Ctx<'_>, particle: super::profile::P) {
        let lateral = [self.direction[2], 0.0, -self.direction[0]];
        let mut at = Vec::new();
        for sign in [-1.0, 1.0] {
            let a = [
                self.center[0] + lateral[0] * self.spec.width * sign,
                self.center[1] + 0.1,
                self.center[2] + lateral[2] * self.spec.width * sign,
            ];
            let b = [
                self.center[0] + self.direction[0] * self.spec.length
                    + lateral[0] * self.spec.width * sign,
                self.center[1] + 0.1,
                self.center[2] + self.direction[2] * self.spec.length
                    + lateral[2] * self.spec.width * sign,
            ];
            at.extend(fx::line(a, b, 8));
        }
        let edge_a = [
            self.center[0] + self.direction[0] * self.spec.length - lateral[0] * self.spec.width,
            self.center[1] + 0.1,
            self.center[2] + self.direction[2] * self.spec.length - lateral[2] * self.spec.width,
        ];
        let edge_b = [
            self.center[0] + self.direction[0] * self.spec.length + lateral[0] * self.spec.width,
            self.center[1] + 0.1,
            self.center[2] + self.direction[2] * self.spec.length + lateral[2] * self.spec.width,
        ];
        at.extend(fx::line(edge_a, edge_b, 6));
        points(cx, particle, &at);
    }
}

impl Attack for WallAttack {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        play_cue(&mut self.cue, cx);
        self.tick += 1;
        let windup = self.spec.windup.max(1);
        if !self.released {
            if self.tick + self.spec.lock < windup
                && let Some(id) = self.focus
                && let Some(entity) = cx.host.entity(id)
                && let Some(pos) = entity.position(&*cx.host)
            {
                self.direction = flat_dir(self.center, pos);
            }
            let warn = self.tick + self.spec.lock >= windup;
            let particle = if warn { super::profile::P::Flame } else { self.spec.particle };
            self.paint(cx, particle);
            if self.tick < windup {
                return Progress::Running;
            }
            self.released = true;
            self.elapsed = 0;
            self.front = 0.0;
            let lateral = [self.direction[2], 0.0, -self.direction[0]];
            let n = ((self.spec.width * 2.0) / 1.0).ceil().clamp(5.0, 12.0) as usize;
            for i in 0..n {
                let off = -self.spec.width + (i as f64 + 0.5) / n as f64 * self.spec.width * 2.0;
                let at = [
                    self.center[0] + self.direction[0] * 0.8 + lateral[0] * off,
                    self.center[1] + 0.5,
                    self.center[2] + self.direction[2] * 0.8 + lateral[2] * off,
                ];
                if let Some(id) = spawn_display(
                    cx,
                    at,
                    self.spec.display,
                    self.spec.display_scale,
                    self.spec.glow,
                    2,
                ) {
                    self.blocks.push(id);
                }
            }
            sound(cx, self.center, "minecraft:entity.ravager.roar", 3.5, 0.6);
            return Progress::Running;
        }
        self.elapsed += 1;
        let rush = WALL_RUSH_TICKS.max(1);
        self.front = ((self.elapsed as f64 / rush as f64) * self.spec.length).min(self.spec.length);
        let from = self.front;
        let lateral = [self.direction[2], 0.0, -self.direction[0]];
        let n = self.blocks.len().max(1);
        for (i, id) in self.blocks.iter().enumerate() {
            let off = -self.spec.width + (i as f64 + 0.5) / n as f64 * self.spec.width * 2.0;
            let bob = (self.tick as f64 * 0.5 + i as f64).sin() * 0.2;
            teleport(
                cx,
                *id,
                [
                    self.center[0] + self.direction[0] * from + lateral[0] * off,
                    self.center[1] + 0.5 + bob,
                    self.center[2] + self.direction[2] * from + lateral[2] * off,
                ],
                self.tick as f32 * 18.0 + i as f32 * 12.0,
            );
        }
        let particle = self.spec.particle;
        burst(
            cx,
            [
                self.center[0] + self.direction[0] * from,
                self.center[1] + 0.5,
                self.center[2] + self.direction[2] * from,
            ],
            particle,
            10,
            self.spec.width * 0.5,
        );
        for entity in victims_near(cx, self.center, self.spec.length + 0.5, 3.0) {
            let id = entity.id();
            if self.hit.contains(&id) {
                continue;
            }
            let Some(pos) = entity.position(&*cx.host) else { continue };
            let dx = pos[0] - self.center[0];
            let dz = pos[2] - self.center[2];
            let along = dx * self.direction[0] + dz * self.direction[2];
            let side = (dx * self.direction[2] - dz * self.direction[0]).abs();
            if along < 0.0 || along > self.front + 0.4 || side > self.spec.width {
                continue;
            }
            self.hit.push(id);
            hurt(cx, entity, None, self.spec.kind, self.spec.damage, particle);
        }
        if self.front >= self.spec.length {
            burst(
                cx,
                [
                    self.center[0] + self.direction[0] * self.spec.length,
                    self.center[1] + 0.6,
                    self.center[2] + self.direction[2] * self.spec.length,
                ],
                particle,
                30,
                1.5,
            );
            sound(cx, self.center, "minecraft:entity.generic.explode", 3.0, 0.7);
            discard(cx, &mut self.blocks);
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for id in self.blocks.drain(..) {
            fx::discard_helper(host, id);
        }
    }
}


// ---------------------------------------------------------------------------------------------
// Sweep: a clock hand sweeps an arc around the boss.

pub struct SweepAttack {
    spec: SweepSpec,
    cue: Playing,
    center: [f64; 3],
    start_angle: f64,
    angle: f64,
    tick: i32,
    sweeping: bool,
    elapsed: i32,
    face: Vec<u32>,
    hand: Vec<u32>,
    hit: Vec<u32>,
}

impl SweepAttack {
    fn start(
        cx: &mut Ctx<'_>,
        spec: SweepSpec,
        cue: Playing,
        rng: &mut Rng,
        last: Option<u32>,
    ) -> Option<Self> {
        let center = cx.position()?;
        let focus = cx.pick_target(rng, 48.0, last)?;
        let at = focus.position(&*cx.host)?;
        let angle = (at[2] - center[2]).atan2(at[0] - center[0]);
        let mut face = Vec::new();
        for i in 0..8 {
            let a = i as f64 / 8.0 * std::f64::consts::TAU;
            let here = [
                center[0] + a.cos() * 1.4,
                center[1] + 0.25,
                center[2] + a.sin() * 1.4,
            ];
            if let Some(id) = spawn_display(
                cx,
                here,
                "block:minecraft:cut_copper",
                0.22,
                0xffaa55,
                2,
            ) {
                face.push(id);
            }
        }
        let mut hand = Vec::new();
        for _ in 0..4 {
            if let Some(id) = spawn_display(
                cx,
                lift(center, 0.5),
                "block:minecraft:cut_copper",
                0.4,
                0xffdd77,
                2,
            ) {
                hand.push(id);
            }
        }
        Some(Self {
            spec,
            cue,
            center,
            start_angle: angle,
            angle,
            tick: 0,
            sweeping: false,
            elapsed: 0,
            face,
            hand,
            hit: Vec::new(),
        })
    }

    fn place_hand(&self, cx: &mut Ctx<'_>, angle: f64, spin: f32) {
        let dir = dir_at(angle);
        let n = self.hand.len().max(1);
        for (i, id) in self.hand.iter().enumerate() {
            let r = self.spec.radius * (i as f64 + 1.0) / n as f64;
            teleport(
                cx,
                *id,
                [
                    self.center[0] + dir[0] * r,
                    self.center[1] + 0.6,
                    self.center[2] + dir[2] * r,
                ],
                spin,
            );
        }
    }

    fn paint_arc(&self, cx: &mut Ctx<'_>, particle: super::profile::P) {
        let arc = self.spec.arc.to_radians();
        let mut at = Vec::new();
        for k in 0..=12 {
            let angle = self.start_angle + arc * k as f64 / 12.0;
            let dir = dir_at(angle);
            at.push([
                self.center[0] + dir[0] * self.spec.radius,
                self.center[1] + 0.1,
                self.center[2] + dir[2] * self.spec.radius,
            ]);
        }
        points(cx, particle, &at);
    }

    fn paint_line(&self, cx: &mut Ctx<'_>, angle: f64, particle: super::profile::P) {
        let dir = dir_at(angle);
        let lateral = [dir[2], 0.0, -dir[0]];
        let mut at = Vec::new();
        for sign in [-1.0, 1.0] {
            let off = self.spec.width * sign;
            let a = [
                self.center[0] + lateral[0] * off,
                self.center[1] + 0.1,
                self.center[2] + lateral[2] * off,
            ];
            let b = [
                self.center[0] + dir[0] * self.spec.radius + lateral[0] * off,
                self.center[1] + 0.1,
                self.center[2] + dir[2] * self.spec.radius + lateral[2] * off,
            ];
            at.extend(fx::line(a, b, 6));
        }
        points(cx, particle, &at);
    }
}

impl Attack for SweepAttack {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        play_cue(&mut self.cue, cx);
        self.tick += 1;
        let windup = self.spec.windup.max(1);
        if !self.sweeping {
            let warn = self.tick + self.spec.lock >= windup;
            let particle = if warn { super::profile::P::Flame } else { self.spec.particle };
            self.paint_arc(cx, particle);
            self.paint_line(cx, self.start_angle, particle);
            self.place_hand(cx, self.start_angle, 0.0);
            if self.tick >= windup {
                self.sweeping = true;
                self.elapsed = 0;
                self.angle = self.start_angle;
            }
            return Progress::Running;
        }
        self.elapsed += 1;
        let sweep = self.spec.sweep.max(1);
        let p = (self.elapsed as f64 / sweep as f64).min(1.0);
        self.angle = self.start_angle + self.spec.arc.to_radians() * p;
        self.paint_arc(cx, super::profile::P::Smoke);
        self.paint_line(cx, self.angle, super::profile::P::Flame);
        self.place_hand(
            cx,
            self.angle,
            self.angle.to_degrees() as f32,
        );
        let dir = dir_at(self.angle);
        for entity in victims_near(cx, self.center, self.spec.radius, 3.0) {
            let id = entity.id();
            if self.hit.contains(&id) {
                continue;
            }
            let Some(pos) = entity.position(&*cx.host) else { continue };
            if !in_lane(self.center, dir, self.spec.width, self.spec.radius, pos) {
                continue;
            }
            self.hit.push(id);
            let from = self.spec.blockable.then_some(self.center);
            hurt(cx, entity, from, self.spec.kind, self.spec.damage, self.spec.particle);
        }
        if self.elapsed >= sweep {
            sound(cx, self.center, "minecraft:block.bell.use", 3.0, 0.5);
            for id in self.face.drain(..) {
                fx::discard_helper(cx.host, id);
            }
            for id in self.hand.drain(..) {
                fx::discard_helper(cx.host, id);
            }
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for id in self.face.drain(..) {
            fx::discard_helper(host, id);
        }
        for id in self.hand.drain(..) {
            fx::discard_helper(host, id);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Clock: marked zones strike one after another.

struct ClockZone {
    at: [f64; 3],
    hit: bool,
    display: Option<u32>,
}

pub struct ClockAttack {
    spec: ClockSpec,
    cue: Playing,
    tick: i32,
    zones: Vec<ClockZone>,
}

impl ClockAttack {
    fn start(cx: &mut Ctx<'_>, spec: ClockSpec, cue: Playing, rng: &mut Rng) -> Option<Self> {
        let fighters = cx.fighters(48.0);
        let count = spec.count.max(1) as usize;
        let mut zones = Vec::new();
        for i in 0..count {
            let base = fighters.get(i % fighters.len().max(1)).copied().unwrap_or(cx.position()?);
            let jitter = [
                (rng.unit() - 0.5) * 2.4,
                0.0,
                (rng.unit() - 0.5) * 2.4,
            ];
            let at = cx
                .ground_below([base[0] + jitter[0], base[1], base[2] + jitter[2]], 4.0, 14.0)
                .unwrap_or(base);
            let display = spawn_display(
                cx,
                lift(at, 0.35),
                spec.display,
                spec.display_scale,
                spec.glow,
                2,
            );
            zones.push(ClockZone { at, hit: false, display });
        }
        if zones.is_empty() {
            return None;
        }
        Some(Self {
            spec,
            cue,
            tick: 0,
            zones,
        })
    }
}

impl Attack for ClockAttack {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        play_cue(&mut self.cue, cx);
        self.tick += 1;
        let windup = self.spec.windup.max(1);
        let interval = self.spec.interval.max(1);
        let mut remaining = false;
        let count = self.zones.len();
        for i in 0..count {
            if self.zones[i].hit {
                continue;
            }
            remaining = true;
            let strike = windup + i as i32 * interval;
            let warn = self.tick + self.spec.lock >= strike;
            let particle = if warn { super::profile::P::Flame } else { self.spec.particle };
            let at = self.zones[i].at;
            ring(
                cx,
                particle,
                lift(at, 0.08),
                self.spec.radius,
                14,
                self.tick as f64 * 0.04 + i as f64,
            );
            if self.tick >= strike {
                self.zones[i].hit = true;
                hit_circle(cx, at, self.spec.radius, None, self.spec.kind, self.spec.damage, self.spec.particle);
                burst(cx, lift(at, 0.6), self.spec.particle, 24, 1.0);
                sound(cx, at, "minecraft:entity.lightning_bolt.impact", 2.5, 0.8 + i as f32 * 0.05);
                if let Some(id) = self.zones[i].display.take() {
                    fx::discard_helper(cx.host, id);
                }
            }
        }
        if !remaining {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for zone in &mut self.zones {
            if let Some(id) = zone.display.take() {
                fx::discard_helper(host, id);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Construct: props rise at marked spots around the boss, then burst.

pub struct ConstructAttack {
    spec: ConstructSpec,
    cue: Playing,
    tick: i32,
    spots: Vec<[f64; 3]>,
    displays: Vec<u32>,
}

impl ConstructAttack {
    fn start(cx: &mut Ctx<'_>, spec: ConstructSpec, cue: Playing) -> Option<Self> {
        let center = cx.position()?;
        let base = cx
            .target()
            .and_then(|target| target.entity().position(&*cx.host))
            .map(|pos| (pos[2] - center[2]).atan2(pos[0] - center[0]))
            .unwrap_or(0.0);
        let count = spec.count.max(1);
        let per = spec.pieces.max(1);
        let mut spots = Vec::new();
        let mut displays = Vec::new();
        for i in 0..count {
            let angle = base + i as f64 / count as f64 * std::f64::consts::TAU;
            let spot = [
                center[0] + angle.cos() * spec.ring,
                center[1],
                center[2] + angle.sin() * spec.ring,
            ];
            spots.push(spot);
            for p in 0..per {
                let display = if p == per - 1 && spec.top.is_some() {
                    spec.top.unwrap_or(spec.display)
                } else {
                    spec.display
                };
                let at = [
                    spot[0],
                    spot[1] + 0.45 + p as f64 * spec.stack,
                    spot[2],
                ];
                if let Some(id) = spawn_display(
                    cx,
                    at,
                    display,
                    spec.display_scale,
                    spec.glow,
                    2,
                ) {
                    displays.push(id);
                }
            }
        }
        Some(Self {
            spec,
            cue,
            tick: 0,
            spots,
            displays,
        })
    }
}

impl Attack for ConstructAttack {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        play_cue(&mut self.cue, cx);
        self.tick += 1;
        let windup = self.spec.windup.max(1);
        let warn = self.tick + self.spec.lock >= windup;
        let particle = if warn { super::profile::P::Flame } else { self.spec.particle };
        for (i, spot) in self.spots.iter().enumerate() {
            ring(
                cx,
                particle,
                lift(*spot, 0.08),
                self.spec.radius,
                16,
                self.tick as f64 * 0.03 + i as f64,
            );
        }
        let per = self.spec.pieces.max(1);
        let rise = (self.tick as f64 / windup as f64).min(1.0);
        for (i, id) in self.displays.iter().enumerate() {
            let spot_i = i / per as usize;
            let piece = i % per as usize;
            let Some(spot) = self.spots.get(spot_i) else { continue };
            let y = spot[1] + (0.45 + piece as f64 * self.spec.stack) * rise - (1.0 - rise) * 0.6;
            teleport(cx, *id, [spot[0], y, spot[2]], self.tick as f32 * 16.0 + piece as f32 * 30.0);
        }
        if self.tick < windup {
            return Progress::Running;
        }
        let mut hit: Vec<u32> = Vec::new();
        for spot in &self.spots {
            for entity in victims_near(cx, *spot, self.spec.radius, 3.0) {
                let id = entity.id();
                if hit.contains(&id) {
                    continue;
                }
                let Some(pos) = entity.position(&*cx.host) else { continue };
                if horizontal(pos, *spot) > self.spec.radius {
                    continue;
                }
                hit.push(id);
                hurt(
                    cx,
                    entity,
                    None,
                    self.spec.kind,
                    self.spec.damage,
                    self.spec.particle,
                );
            }
            burst(cx, lift(*spot, 0.6), self.spec.particle, 26, 1.0);
        }
        sound(cx, self.spots.first().copied().unwrap_or([0.0; 3]), "minecraft:entity.generic.explode", 3.0, 0.7);
        discard(cx, &mut self.displays);
        Progress::Done
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for id in self.displays.drain(..) {
            fx::discard_helper(host, id);
        }
    }
}


// ---------------------------------------------------------------------------------------------
// Roll: a rolling construct travels down a lane.

pub struct RollAttack {
    spec: RollSpec,
    cue: Playing,
    center: [f64; 3],
    focus: Option<u32>,
    direction: [f64; 3],
    tick: i32,
    released: bool,
    dist: f64,
    hit: Vec<u32>,
    balls: Vec<u32>,
}

impl RollAttack {
    fn start(
        cx: &mut Ctx<'_>,
        spec: RollSpec,
        cue: Playing,
        rng: &mut Rng,
        last: Option<u32>,
    ) -> Option<Self> {
        let center = cx.position()?;
        let focus = cx.pick_target(rng, 48.0, last)?;
        let at = focus.position(&*cx.host)?;
        let direction = flat_dir(center, at);
        Some(Self {
            spec,
            cue,
            center,
            focus: Some(focus.id()),
            direction,
            tick: 0,
            released: false,
            dist: 0.0,
            hit: Vec::new(),
            balls: Vec::new(),
        })
    }

    fn paint(&self, cx: &mut Ctx<'_>, particle: super::profile::P) {
        let lateral = [self.direction[2], 0.0, -self.direction[0]];
        let mut at = Vec::new();
        for sign in [-1.0, 1.0] {
            let a = [
                self.center[0] + lateral[0] * self.spec.width * sign,
                self.center[1] + 0.1,
                self.center[2] + lateral[2] * self.spec.width * sign,
            ];
            let b = [
                self.center[0] + self.direction[0] * self.spec.length + lateral[0] * self.spec.width * sign,
                self.center[1] + 0.1,
                self.center[2] + self.direction[2] * self.spec.length + lateral[2] * self.spec.width * sign,
            ];
            at.extend(fx::line(a, b, 8));
        }
        let end = [
            self.center[0] + self.direction[0] * self.spec.length,
            self.center[1],
            self.center[2] + self.direction[2] * self.spec.length,
        ];
        at.extend(fx::ring(lift(end, 0.1), self.spec.radius, 16, 0.0));
        points(cx, particle, &at);
    }
}

impl Attack for RollAttack {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        play_cue(&mut self.cue, cx);
        self.tick += 1;
        let windup = self.spec.windup.max(1);
        if !self.released {
            if self.tick + self.spec.lock < windup
                && let Some(id) = self.focus
                && let Some(entity) = cx.host.entity(id)
                && let Some(pos) = entity.position(&*cx.host)
            {
                self.direction = flat_dir(self.center, pos);
            }
            let warn = self.tick + self.spec.lock >= windup;
            let particle = if warn { super::profile::P::Flame } else { self.spec.particle };
            self.paint(cx, particle);
            if self.tick < windup {
                return Progress::Running;
            }
            self.released = true;
            self.dist = 0.0;
            for i in 0..3 {
                let lateral = [self.direction[2], 0.0, -self.direction[0]];
                let at = [
                    self.center[0] + self.direction[0] * 0.5 + lateral[0] * ((i as f64 - 1.0) * 0.4),
                    self.center[1] + 0.55,
                    self.center[2] + self.direction[2] * 0.5 + lateral[2] * ((i as f64 - 1.0) * 0.4),
                ];
                if let Some(id) = spawn_display(
                    cx,
                    at,
                    self.spec.display,
                    self.spec.display_scale,
                    self.spec.glow,
                    2,
                ) {
                    self.balls.push(id);
                }
            }
            sound(cx, self.center, "minecraft:entity.snow_golem.shoot", 3.0, 0.6);
            return Progress::Running;
        }
        self.dist = (self.dist + self.spec.speed).min(self.spec.length);
        let lateral = [self.direction[2], 0.0, -self.direction[0]];
        let pos = [
            self.center[0] + self.direction[0] * self.dist,
            self.center[1] + 0.55,
            self.center[2] + self.direction[2] * self.dist,
        ];
        let n = self.balls.len().max(1);
        for (i, id) in self.balls.iter().enumerate() {
            let lat = if n > 1 {
                (i as f64 / (n - 1) as f64 - 0.5) * 1.0
            } else {
                0.0
            };
            let y = pos[1] + (i % 2) as f64 * 0.35;
            teleport(
                cx,
                *id,
                [pos[0] + lateral[0] * lat, y, pos[2] + lateral[2] * lat],
                self.tick as f32 * 36.0 + i as f32 * 45.0,
            );
        }
        burst(cx, lift(pos, -0.2), self.spec.particle, 8, 0.5);
        for entity in victims_near(cx, self.center, self.spec.length + self.spec.radius + 1.0, 3.0) {
            let id = entity.id();
            if self.hit.contains(&id) {
                continue;
            }
            let Some(epos) = entity.position(&*cx.host) else { continue };
            let dx = epos[0] - self.center[0];
            let dz = epos[2] - self.center[2];
            let along = dx * self.direction[0] + dz * self.direction[2];
            let side = (dx * self.direction[2] - dz * self.direction[0]).abs();
            if along < 0.0 || along > self.dist + 0.4 || side > self.spec.width {
                continue;
            }
            self.hit.push(id);
            let from = self.spec.blockable.then_some(self.center);
            hurt(cx, entity, from, self.spec.kind, self.spec.damage, self.spec.particle);
        }
        if self.dist >= self.spec.length {
            let end = [
                self.center[0] + self.direction[0] * self.spec.length,
                self.center[1],
                self.center[2] + self.direction[2] * self.spec.length,
            ];
            let from = self.spec.blockable.then_some(self.center);
            hit_circle(cx, end, self.spec.radius, from, self.spec.kind, self.spec.crash_damage, self.spec.particle);
            burst(cx, lift(end, 0.6), self.spec.particle, 32, 1.4);
            sound(cx, end, "minecraft:entity.snow_golem.death", 2.5, 0.7);
            sound(cx, end, "minecraft:entity.generic.explode", 2.5, 0.8);
            discard(cx, &mut self.balls);
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for id in self.balls.drain(..) {
            fx::discard_helper(host, id);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Pod: lobbed seeds sprout and burst on marked ground.

enum PodState {
    Aim { left: i32 },
    Travel { left: i32 },
    Grow { left: i32 },
    Wait { left: i32 },
}

pub struct PodAttack {
    spec: PodSpec,
    cue: Playing,
    tick: i32,
    fired: i32,
    focus: Option<u32>,
    from: [f64; 3],
    mark: [f64; 3],
    display: Option<u32>,
    state: PodState,
}

impl PodAttack {
    fn start(
        cx: &mut Ctx<'_>,
        spec: PodSpec,
        cue: Playing,
        rng: &mut Rng,
        last: Option<u32>,
    ) -> Option<Self> {
        let focus = cx.pick_target(rng, 48.0, last)?;
        let mark = target_ground(cx, focus)?;
        let from = cx.eyes().or_else(|| cx.position()).unwrap_or(mark);
        Some(Self {
            spec,
            cue,
            tick: 0,
            fired: 0,
            focus: Some(focus.id()),
            from,
            mark,
            display: None,
            state: PodState::Aim { left: spec.aim.max(1) },
        })
    }
}

impl Attack for PodAttack {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        play_cue(&mut self.cue, cx);
        self.tick += 1;
        let state = std::mem::replace(&mut self.state, PodState::Wait { left: 0 });
        self.state = match state {
            PodState::Aim { left } => {
                let mut left = left - 1;
                if left > self.spec.lock
                    && let Some(id) = self.focus
                    && let Some(entity) = cx.host.entity(id)
                    && let Some(ground) = target_ground(cx, entity)
                {
                    self.mark = ground;
                }
                let particle = if left <= self.spec.lock {
                    super::profile::P::Flame
                } else {
                    self.spec.particle
                };
                ring(cx, particle, lift(self.mark, 0.08), self.spec.radius, 22, self.tick as f64 * 0.04);
                if left <= 0 {
                    self.from = cx.eyes().or_else(|| cx.position()).unwrap_or(self.mark);
                    self.display = spawn_display(
                        cx,
                        self.from,
                        self.spec.display,
                        self.spec.display_scale,
                        self.spec.glow,
                        2,
                    );
                    left = self.spec.travel.max(1);
                    PodState::Travel { left }
                } else {
                    PodState::Aim { left }
                }
            }
            PodState::Travel { left } => {
                let left = left - 1;
                let travel = self.spec.travel.max(1);
                let p = 1.0 - (left as f64 / travel as f64).clamp(0.0, 1.0);
                let target = lift(self.mark, 0.5);
                let at = [
                    self.from[0] + (target[0] - self.from[0]) * p,
                    self.from[1] + (target[1] - self.from[1]) * p
                        + (p * std::f64::consts::PI).sin() * 2.4,
                    self.from[2] + (target[2] - self.from[2]) * p,
                ];
                if let Some(id) = self.display {
                    teleport(cx, id, at, self.tick as f32 * 40.0);
                }
                ring(cx, super::profile::P::Flame, lift(self.mark, 0.08), self.spec.radius, 22, self.tick as f64 * 0.04);
                if left <= 0 {
                    PodState::Grow { left: self.spec.grow.max(1) }
                } else {
                    PodState::Travel { left }
                }
            }
            PodState::Grow { left } => {
                let left = left - 1;
                let bob = (self.tick as f64 * 0.4).sin() * 0.15;
                if let Some(id) = self.display {
                    teleport(cx, id, lift(self.mark, 0.4 + bob), self.tick as f32 * 15.0);
                }
                ring(cx, super::profile::P::Flame, lift(self.mark, 0.08), self.spec.radius, 22, -self.tick as f64 * 0.08);
                if left <= 0 {
                    hit_circle(cx, self.mark, self.spec.radius, None, self.spec.kind, self.spec.damage, self.spec.particle);
                    burst(cx, lift(self.mark, 0.6), self.spec.particle, 26, 1.0);
                    sound(cx, self.mark, "minecraft:block.mud.break", 2.5, 0.7);
                    if let Some(id) = self.display.take() {
                        fx::discard_helper(cx.host, id);
                    }
                    self.fired += 1;
                    if self.fired >= self.spec.count {
                        return Progress::Done;
                    }
                    PodState::Wait { left: self.spec.spacing.max(1) }
                } else {
                    PodState::Grow { left }
                }
            }
            PodState::Wait { left } => {
                let left = left - 1;
                if left <= 0 {
                    let previous = self.focus;
                    if let Some(next) = cx.pick_target(rng, 48.0, previous)
                        && let Some(ground) = target_ground(cx, next)
                    {
                        self.focus = Some(next.id());
                        self.mark = ground;
                        PodState::Aim { left: self.spec.aim.max(1) }
                    } else {
                        return Progress::Done;
                    }
                } else {
                    PodState::Wait { left }
                }
            }
        };
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(id) = self.display.take() {
            fx::discard_helper(host, id);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Fissure: a crack races down a lane from the boss.

pub struct FissureAttack {
    spec: FissureSpec,
    cue: Playing,
    center: [f64; 3],
    focus: Option<u32>,
    direction: [f64; 3],
    tick: i32,
    released: bool,
    elapsed: i32,
    front: f64,
    hit: Vec<u32>,
    display: Option<u32>,
}

impl FissureAttack {
    fn start(
        cx: &mut Ctx<'_>,
        spec: FissureSpec,
        cue: Playing,
        rng: &mut Rng,
        last: Option<u32>,
    ) -> Option<Self> {
        let center = cx.position()?;
        let focus = cx.pick_target(rng, 48.0, last)?;
        let at = focus.position(&*cx.host)?;
        let direction = flat_dir(center, at);
        Some(Self {
            spec,
            cue,
            center,
            focus: Some(focus.id()),
            direction,
            tick: 0,
            released: false,
            elapsed: 0,
            front: 0.0,
            hit: Vec::new(),
            display: None,
        })
    }

    fn paint(&self, cx: &mut Ctx<'_>, particle: super::profile::P) {
        let lateral = [self.direction[2], 0.0, -self.direction[0]];
        let mut at = Vec::new();
        for sign in [-1.0, 1.0] {
            let a = [
                self.center[0] + lateral[0] * self.spec.width * sign,
                self.center[1] + 0.1,
                self.center[2] + lateral[2] * self.spec.width * sign,
            ];
            let b = [
                self.center[0] + self.direction[0] * self.spec.length + lateral[0] * self.spec.width * sign,
                self.center[1] + 0.1,
                self.center[2] + self.direction[2] * self.spec.length + lateral[2] * self.spec.width * sign,
            ];
            at.extend(fx::line(a, b, 8));
        }
        points(cx, particle, &at);
    }
}

impl Attack for FissureAttack {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        play_cue(&mut self.cue, cx);
        self.tick += 1;
        let windup = self.spec.windup.max(1);
        if !self.released {
            if self.tick + self.spec.lock < windup
                && let Some(id) = self.focus
                && let Some(entity) = cx.host.entity(id)
                && let Some(pos) = entity.position(&*cx.host)
            {
                self.direction = flat_dir(self.center, pos);
            }
            let warn = self.tick + self.spec.lock >= windup;
            let particle = if warn { super::profile::P::Flame } else { self.spec.particle };
            self.paint(cx, particle);
            if self.tick < windup {
                return Progress::Running;
            }
            self.released = true;
            self.elapsed = 0;
            self.front = 0.0;
            self.display = self.spec.display.and_then(|display| {
                spawn_display(
                    cx,
                    lift(self.center, 0.4),
                    display,
                    self.spec.display_scale,
                    self.spec.glow,
                    2,
                )
            });
            sound(cx, self.center, "minecraft:entity.ravager.step", 3.0, 0.6);
            return Progress::Running;
        }
        self.elapsed += 1;
        let travel = self.spec.travel.max(1);
        let previous = self.front;
        self.front = ((self.elapsed as f64 / travel as f64) * self.spec.length).min(self.spec.length);
        let front_pos = [
            self.center[0] + self.direction[0] * self.front,
            self.center[1],
            self.center[2] + self.direction[2] * self.front,
        ];
        let prev_pos = [
            self.center[0] + self.direction[0] * previous,
            self.center[1] + 0.1,
            self.center[2] + self.direction[2] * previous,
        ];
        points(cx, super::profile::P::Flame, &fx::line(prev_pos, lift(front_pos, 0.1), 4));
        burst(cx, lift(front_pos, 0.4), self.spec.particle, 8, 0.5);
        if let Some(id) = self.display {
            teleport(cx, id, lift(front_pos, 0.45), self.tick as f32 * 24.0);
        }
        for entity in victims_near(cx, self.center, self.spec.length + 1.0, 3.0) {
            let id = entity.id();
            if self.hit.contains(&id) {
                continue;
            }
            let Some(pos) = entity.position(&*cx.host) else { continue };
            let dx = pos[0] - self.center[0];
            let dz = pos[2] - self.center[2];
            let along = dx * self.direction[0] + dz * self.direction[2];
            let side = (dx * self.direction[2] - dz * self.direction[0]).abs();
            if along < previous - 0.5 || along > self.front + 0.5 || side > self.spec.width || along < 0.0 {
                continue;
            }
            self.hit.push(id);
            hurt(cx, entity, None, self.spec.kind, self.spec.damage, self.spec.particle);
        }
        if self.front >= self.spec.length {
            burst(cx, lift(front_pos, 0.5), self.spec.particle, 28, 1.2);
            sound(cx, front_pos, "minecraft:entity.generic.explode", 2.5, 0.7);
            if let Some(id) = self.display.take() {
                fx::discard_helper(cx.host, id);
            }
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

// ---------------------------------------------------------------------------------------------
// Burrow: a mound races down a lane, then the boss erupts at the end.

pub struct BurrowAttack {
    spec: BurrowSpec,
    cue: Playing,
    center: [f64; 3],
    focus: Option<u32>,
    direction: [f64; 3],
    tick: i32,
    released: bool,
    elapsed: i32,
    front: f64,
    hit: Vec<u32>,
    displays: Vec<u32>,
}

impl BurrowAttack {
    fn start(
        cx: &mut Ctx<'_>,
        spec: BurrowSpec,
        cue: Playing,
        rng: &mut Rng,
        last: Option<u32>,
    ) -> Option<Self> {
        let center = cx.position()?;
        let focus = cx.pick_target(rng, 48.0, last)?;
        let at = focus.position(&*cx.host)?;
        let direction = flat_dir(center, at);
        Some(Self {
            spec,
            cue,
            center,
            focus: Some(focus.id()),
            direction,
            tick: 0,
            released: false,
            elapsed: 0,
            front: 0.0,
            hit: Vec::new(),
            displays: Vec::new(),
        })
    }

    fn paint(&self, cx: &mut Ctx<'_>, particle: super::profile::P) {
        let lateral = [self.direction[2], 0.0, -self.direction[0]];
        let mut at = Vec::new();
        for sign in [-1.0, 1.0] {
            let a = [
                self.center[0] + lateral[0] * self.spec.width * sign,
                self.center[1] + 0.1,
                self.center[2] + lateral[2] * self.spec.width * sign,
            ];
            let b = [
                self.center[0] + self.direction[0] * self.spec.length + lateral[0] * self.spec.width * sign,
                self.center[1] + 0.1,
                self.center[2] + self.direction[2] * self.spec.length + lateral[2] * self.spec.width * sign,
            ];
            at.extend(fx::line(a, b, 8));
        }
        let end = [
            self.center[0] + self.direction[0] * self.spec.length,
            self.center[1],
            self.center[2] + self.direction[2] * self.spec.length,
        ];
        at.extend(fx::ring(lift(end, 0.1), self.spec.radius, 16, 0.0));
        points(cx, particle, &at);
    }
}

impl Attack for BurrowAttack {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        play_cue(&mut self.cue, cx);
        self.tick += 1;
        let windup = self.spec.windup.max(1);
        if !self.released {
            if self.tick + self.spec.lock < windup
                && let Some(id) = self.focus
                && let Some(entity) = cx.host.entity(id)
                && let Some(pos) = entity.position(&*cx.host)
            {
                self.direction = flat_dir(self.center, pos);
            }
            let warn = self.tick + self.spec.lock >= windup;
            let particle = if warn { super::profile::P::Flame } else { self.spec.particle };
            self.paint(cx, particle);
            if self.tick < windup {
                return Progress::Running;
            }
            self.released = true;
            self.elapsed = 0;
            self.front = 0.0;
            for _ in 0..3 {
                if let Some(id) = spawn_display(
                    cx,
                    lift(self.center, 0.45),
                    self.spec.display,
                    self.spec.display_scale,
                    self.spec.glow,
                    2,
                ) {
                    self.displays.push(id);
                }
            }
            sound(cx, self.center, "minecraft:entity.ravager.step", 3.5, 0.5);
            return Progress::Running;
        }
        self.elapsed += 1;
        let travel = self.spec.travel.max(1);
        let previous = self.front;
        self.front = ((self.elapsed as f64 / travel as f64) * self.spec.length).min(self.spec.length);
        let lateral = [self.direction[2], 0.0, -self.direction[0]];
        for (i, id) in self.displays.iter().enumerate() {
            let back = i as f64 * 0.55;
            let along = (self.front - back).max(0.0);
            let side = if i == 0 {
                0.0
            } else if i % 2 == 1 {
                0.35
            } else {
                -0.35
            };
            let at = [
                self.center[0] + self.direction[0] * along + lateral[0] * side,
                self.center[1] + 0.45 + (self.tick as f64 * 0.5 + i as f64).sin() * 0.12,
                self.center[2] + self.direction[2] * along + lateral[2] * side,
            ];
            teleport(cx, *id, at, self.tick as f32 * 26.0 + i as f32 * 40.0);
        }
        let front_pos = [
            self.center[0] + self.direction[0] * self.front,
            self.center[1] + 0.45,
            self.center[2] + self.direction[2] * self.front,
        ];
        burst(cx, front_pos, self.spec.particle, 8, 0.6);
        for entity in victims_near(cx, self.center, self.spec.length + 1.0, 3.0) {
            let id = entity.id();
            if self.hit.contains(&id) {
                continue;
            }
            let Some(pos) = entity.position(&*cx.host) else { continue };
            let dx = pos[0] - self.center[0];
            let dz = pos[2] - self.center[2];
            let along = dx * self.direction[0] + dz * self.direction[2];
            let side = (dx * self.direction[2] - dz * self.direction[0]).abs();
            if along < previous - 0.5 || along > self.front + 0.5 || side > self.spec.width || along < 0.0 {
                continue;
            }
            self.hit.push(id);
            let from = self.spec.blockable.then_some(self.center);
            hurt(cx, entity, from, self.spec.kind, self.spec.damage, self.spec.particle);
        }
        if self.front >= self.spec.length {
            let end = [
                self.center[0] + self.direction[0] * self.spec.length,
                self.center[1],
                self.center[2] + self.direction[2] * self.spec.length,
            ];
            cx.entity.teleport_to(cx.host, end, None);
            let from = self.spec.blockable.then_some(self.center);
            hit_circle(cx, end, self.spec.radius, from, self.spec.kind, self.spec.crash_damage, self.spec.particle);
            burst(cx, lift(end, 0.6), self.spec.particle, 34, 1.6);
            sound(cx, end, "minecraft:entity.generic.explode", 3.5, 0.6);
            sound(cx, end, "minecraft:block.deepslate.break", 3.0, 0.5);
            for id in self.displays.drain(..) {
                fx::discard_helper(cx.host, id);
            }
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for id in self.displays.drain(..) {
            fx::discard_helper(host, id);
        }
    }
}

/// The cue of an ability, for a boss that wants to play it itself.
pub fn cue_of(ability: &Ability) -> Cue {
    ability.cue
}
