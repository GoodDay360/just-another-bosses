//! the common::mob brain's distinctive attack shapes: orbiting props, closing cages, ground pillars,
//! sweeping rays, marching walls, lingering pools and chained detonations. Every shape draws
//! its exact danger on the ground and cleans up the display entities it summons.
use mod_api::{ActiveEffect, EntityRef, ServerHost};

use crate::common::boss::{Attack, Ctx, Progress, lift};
use crate::common::cue::Playing;
use crate::common::damage::Kind;
use crate::common::fx;
use crate::common::rng::Rng;

use super::attacks::{
    burst, horizontal, hurt, normalize, play_cue, points, ring, segment_distance, sound,
    spawn_display, teleport, victims_near,
};
use super::profile::{
    CageSpec, ChainSpec, OrbitSpec, P, PillarSpec, PoolSpec, SweepSpec, WallSpec,
};

fn ground_of(cx: &Ctx<'_>, entity: EntityRef) -> Option<[f64; 3]> {
    let at = entity.position(&*cx.host)?;
    Some(cx.ground_below(at, 4.0, 14.0).unwrap_or(at))
}

/// Projects a point to the ground under it (a flying boss's rings and walls belong on the
/// ground where the player has to read and dodge them).
fn ground_center(cx: &Ctx<'_>, at: [f64; 3]) -> [f64; 3] {
    cx.ground_below(at, 6.0, 32.0).unwrap_or(at)
}

fn discard_all(cx: &mut Ctx<'_>, ids: &mut Vec<u32>) {
    for id in ids.drain(..) {
        fx::discard_helper(cx.host, id);
    }
}

// ---------------------------------------------------------------------------------------------
// Orbit: props circle the boss; the band at `radius` hurts while they spin.

pub struct OrbitAttack {
    spec: OrbitSpec,
    cue: Playing,
    center: [f64; 3],
    tick: i32,
    spin_t: i32,
    displays: Vec<u32>,
    hit: Vec<(u32, i32)>,
}

impl OrbitAttack {
    pub fn start(cx: &mut Ctx<'_>, spec: OrbitSpec, cue: Playing) -> Self {
        let center = ground_center(cx, cx.position().unwrap_or([0.0; 3]));
        let mut displays = Vec::new();
        if let Some(display) = spec.display {
            for i in 0..spec.blades.max(1) as usize {
                let angle = i as f64 / spec.blades.max(1) as f64 * std::f64::consts::TAU;
                let at = [
                    center[0] + angle.cos() * spec.radius,
                    center[1] + spec.orbit_y,
                    center[2] + angle.sin() * spec.radius,
                ];
                if let Some(id) =
                    spawn_display(cx, at, display, spec.display_scale, spec.glow, 2)
                {
                    displays.push(id);
                }
            }
        }
        Self {
            spec,
            cue,
            center,
            tick: 0,
            spin_t: 0,
            displays,
            hit: Vec::new(),
        }
    }

    fn turn(&self) -> f64 {
        if self.spin_t > 0 {
            let p = self.spin_t as f64 / self.spec.spin_ticks.max(1) as f64;
            self.spec.windup as f64 * 0.07 + p * std::f64::consts::TAU * 2.0
        } else {
            self.tick as f64 * 0.07
        }
    }

    fn draw(&mut self, cx: &mut Ctx<'_>, locked: bool) {
        let particle = if locked { P::Flame } else { self.spec.particle };
        let turn = self.turn();
        let r = self.spec.radius;
        let w = self.spec.width;
        ring(cx, particle, lift(self.center, 0.1), (r - w).max(0.2), 36, turn);
        ring(cx, particle, lift(self.center, 0.1), r + w, 36, turn);
        for (i, id) in self.displays.iter().enumerate() {
            let angle = turn + i as f64 / self.spec.blades.max(1) as f64 * std::f64::consts::TAU;
            let at = [
                self.center[0] + angle.cos() * r,
                self.center[1] + self.spec.orbit_y,
                self.center[2] + angle.sin() * r,
            ];
            teleport(cx, *id, at, (angle * 180.0 / std::f64::consts::PI) as f32);
        }
    }
}

impl Attack for OrbitAttack {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        play_cue(&mut self.cue, cx);
        self.tick += 1;
        if self.spin_t == 0 && self.tick < self.spec.windup {
            let locked = self.tick + self.spec.lock >= self.spec.windup;
            self.draw(cx, locked);
            return Progress::Running;
        }
        if self.spin_t == 0 {
            self.spin_t = 1;
            sound(cx, self.center, "minecraft:entity.generic.explode", 3.0, 0.7);
        }
        if self.spin_t > self.spec.spin_ticks {
            discard_all(cx, &mut self.displays);
            return Progress::Done;
        }
        self.draw(cx, true);
        let reach = self.spec.radius + self.spec.width + 1.5;
        self.hit.retain(|(_, at)| self.tick - *at < 40);
        for entity in victims_near(cx, self.center, reach, 3.0) {
            let Some(pos) = entity.position(&*cx.host) else { continue };
            let d = horizontal(pos, self.center);
            if (d - self.spec.radius).abs() > self.spec.width {
                continue;
            }
            if self
                .hit
                .iter()
                .any(|(id, at)| *id == entity.id() && self.tick - *at < 20)
            {
                continue;
            }
            self.hit.push((entity.id(), self.tick));
            hurt(cx, entity, self.spec.kind, self.spec.damage, self.spec.particle);
        }
        self.spin_t += 1;
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for id in self.displays.drain(..) {
            fx::discard_helper(host, id);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Cage: a ring of pillars closes from the outer radius to the inner one; the moving ring hurts.

pub struct CageAttack {
    spec: CageSpec,
    cue: Playing,
    center: [f64; 3],
    tick: i32,
    displays: Vec<u32>,
    hit: Vec<u32>,
}

impl CageAttack {
    pub fn start(cx: &mut Ctx<'_>, spec: CageSpec, cue: Playing) -> Self {
        let center = ground_center(cx, cx.position().unwrap_or([0.0; 3]));
        let mut displays = Vec::new();
        if let Some(display) = spec.display {
            for i in 0..spec.pillars.max(1) as usize {
                let angle = i as f64 / spec.pillars.max(1) as f64 * std::f64::consts::TAU;
                let at = [
                    center[0] + angle.cos() * spec.radius,
                    center[1] + 0.2,
                    center[2] + angle.sin() * spec.radius,
                ];
                if let Some(id) =
                    spawn_display(cx, at, display, spec.display_scale, spec.glow, 2)
                {
                    displays.push(id);
                }
            }
        }
        Self {
            spec,
            cue,
            center,
            tick: 0,
            displays,
            hit: Vec::new(),
        }
    }

    fn current_radius(&self) -> (f64, bool) {
        if self.tick < self.spec.windup {
            (self.spec.radius, false)
        } else {
            let p = ((self.tick - self.spec.windup) as f64
                / self.spec.shrink_ticks.max(1) as f64)
                .min(1.0);
            (
                self.spec.radius + (self.spec.inner - self.spec.radius) * p,
                true,
            )
        }
    }

    fn draw(&mut self, cx: &mut Ctx<'_>, radius: f64, active: bool, locked: bool) {
        let particle = if active || locked { P::Flame } else { self.spec.particle };
        let turn = self.tick as f64 * 0.04;
        if active {
            ring(cx, self.spec.particle, lift(self.center, 0.1), self.spec.radius, 40, 0.0);
            ring(cx, particle, lift(self.center, 0.1), radius, 40, turn);
        } else {
            ring(cx, particle, lift(self.center, 0.1), radius, 40, turn);
            ring(
                cx,
                self.spec.particle,
                lift(self.center, 0.1),
                self.spec.inner,
                24,
                -turn,
            );
        }
        for (i, id) in self.displays.iter().enumerate() {
            let angle = i as f64 / self.spec.pillars.max(1) as f64 * std::f64::consts::TAU
                + turn;
            let at = [
                self.center[0] + angle.cos() * radius,
                self.center[1] + 0.2,
                self.center[2] + angle.sin() * radius,
            ];
            teleport(cx, *id, at, self.tick as f32 * 8.0);
        }
    }
}

impl Attack for CageAttack {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        play_cue(&mut self.cue, cx);
        self.tick += 1;
        if self.tick > self.spec.windup + self.spec.shrink_ticks {
            discard_all(cx, &mut self.displays);
            return Progress::Done;
        }
        let (radius, active) = self.current_radius();
        let locked = self.tick + self.spec.lock >= self.spec.windup;
        self.draw(cx, radius, active, locked);
        if active {
            for entity in victims_near(
                cx,
                self.center,
                self.spec.radius + self.spec.width + 1.0,
                self.spec.height.max(1.0),
            ) {
                let Some(pos) = entity.position(&*cx.host) else { continue };
                if pos[1] < self.center[1] - 1.0 || pos[1] > self.center[1] + self.spec.height {
                    continue;
                }
                if self.hit.contains(&entity.id()) {
                    continue;
                }
                if (horizontal(pos, self.center) - radius).abs() > self.spec.width {
                    continue;
                }
                self.hit.push(entity.id());
                hurt(cx, entity, self.spec.kind, self.spec.damage, self.spec.particle);
            }
        }
        if self.tick == self.spec.windup {
            sound(cx, self.center, "minecraft:entity.generic.explode", 2.5, 0.8);
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for id in self.displays.drain(..) {
            fx::discard_helper(host, id);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Pillar: ground pillars rise at marked spots, then erupt.

enum PillarState {
    Aim,
    Rise { left: i32 },
    Wait { left: i32 },
    Done,
}

pub struct PillarAttack {
    spec: PillarSpec,
    cue: Playing,
    focus: Option<u32>,
    mark: [f64; 3],
    tick: i32,
    fired: i32,
    state: PillarState,
    display: Option<u32>,
}

impl PillarAttack {
    pub fn start(
        cx: &mut Ctx<'_>,
        spec: PillarSpec,
        cue: Playing,
        rng: &mut Rng,
        last: Option<u32>,
    ) -> Option<Self> {
        let focus = cx.pick_target(rng, 48.0, last)?;
        let mark = ground_of(cx, focus)?;
        Some(Self {
            spec,
            cue,
            focus: Some(focus.id()),
            mark,
            tick: 0,
            fired: 0,
            state: PillarState::Aim,
            display: None,
        })
    }

    fn erupt(&mut self, cx: &mut Ctx<'_>) {
        let mark = self.mark;
        for entity in victims_near(cx, mark, self.spec.radius, self.spec.height.max(2.0)) {
            let Some(pos) = entity.position(&*cx.host) else { continue };
            if horizontal(pos, mark) > self.spec.radius {
                continue;
            }
            if pos[1] < mark[1] - 1.0 || pos[1] > mark[1] + self.spec.height {
                continue;
            }
            hurt(cx, entity, self.spec.kind, self.spec.damage, self.spec.particle);
        }
        if let Some(key) = self.spec.particle.key() {
            fx::burst(
                cx.host,
                cx.level,
                key,
                lift(mark, self.spec.height * 0.5),
                [self.spec.radius * 0.5, self.spec.height * 0.5, self.spec.radius * 0.5],
                0.08,
                28,
            );
        }
        sound(cx, mark, "minecraft:entity.generic.explode", 2.5, 0.8);
        if let Some(id) = self.display.take() {
            fx::discard_helper(cx.host, id);
        }
    }
}

impl Attack for PillarAttack {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        play_cue(&mut self.cue, cx);
        self.tick += 1;
        let state = std::mem::replace(&mut self.state, PillarState::Done);
        self.state = match state {
            PillarState::Aim => {
                let aim_left = self.spec.aim - self.tick;
                if aim_left > 0
                    && self.tick % 4 == 0
                    && let Some(id) = self.focus
                    && let Some(entity) = cx.host.entity(id)
                    && let Some(ground) = ground_of(cx, entity)
                {
                    self.mark = ground;
                }
                let warn = aim_left <= self.spec.lock;
                ring(
                    cx,
                    if warn { P::Flame } else { self.spec.particle },
                    lift(self.mark, 0.06),
                    self.spec.radius,
                    36,
                    self.tick as f64 * 0.05,
                );
                if aim_left <= 0 {
                    if let Some(display) = self.spec.display {
                        self.display = spawn_display(
                            cx,
                            lift(self.mark, 0.2),
                            display,
                            self.spec.display_scale,
                            self.spec.glow,
                            2,
                        );
                    }
                    PillarState::Rise { left: self.spec.rise_ticks }
                } else {
                    PillarState::Aim
                }
            }
            PillarState::Rise { left } => {
                let total = self.spec.rise_ticks.max(1) as f64;
                let p = 1.0 - (left as f64 / total);
                if let Some(id) = self.display {
                    teleport(
                        cx,
                        id,
                        lift(self.mark, 0.2 + self.spec.rise * p),
                        left as f32 * 12.0,
                    );
                }
                ring(
                    cx,
                    P::Flame,
                    lift(self.mark, 0.06),
                    self.spec.radius,
                    32,
                    self.tick as f64 * 0.08,
                );
                if left % 2 == 0 {
                    burst(
                        cx,
                        lift(self.mark, 0.6 + self.spec.rise * p),
                        self.spec.particle,
                        4,
                        0.5,
                    );
                }
                if left <= 1 {
                    self.erupt(cx);
                    self.fired += 1;
                    if self.fired >= self.spec.count {
                        PillarState::Done
                    } else {
                        PillarState::Wait { left: self.spec.spacing }
                    }
                } else {
                    PillarState::Rise { left: left - 1 }
                }
            }
            PillarState::Wait { left } => {
                ring(
                    cx,
                    P::Smoke,
                    lift(self.mark, 0.1),
                    self.spec.radius * 0.7,
                    16,
                    self.tick as f64 * 0.1,
                );
                if left <= 1 {
                    self.tick = 0;
                    if let Some(target) = cx.pick_target(rng, 48.0, self.focus) {
                        self.focus = Some(target.id());
                        if let Some(ground) = ground_of(cx, target) {
                            self.mark = ground;
                        }
                    }
                    PillarState::Aim
                } else {
                    PillarState::Wait { left: left - 1 }
                }
            }
            PillarState::Done => PillarState::Done,
        };
        if matches!(self.state, PillarState::Done) {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(id) = self.display.take() {
            fx::discard_helper(host, id);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Sweep: a ray from the boss rotates through a sector.

pub struct SweepAttack {
    spec: SweepSpec,
    cue: Playing,
    origin: [f64; 3],
    start_angle: f64,
    arc: f64,
    tick: i32,
    hit: Vec<u32>,
    display: Option<u32>,
}

impl SweepAttack {
    pub fn start(
        cx: &mut Ctx<'_>,
        spec: SweepSpec,
        cue: Playing,
        rng: &mut Rng,
        last: Option<u32>,
    ) -> Option<Self> {
        let origin = ground_center(cx, cx.position()?);
        let target = cx.pick_target(rng, 48.0, last)?;
        let at = target.position(&*cx.host)?;
        let to = (at[2] - origin[2]).atan2(at[0] - origin[0]);
        let arc = spec.arc_degrees.to_radians();
        let sign = if rng.unit() < 0.5 { 1.0 } else { -1.0 };
        let start_angle = to - sign * arc / 2.0;
        let mut attack = Self {
            spec,
            cue,
            origin,
            start_angle,
            arc: sign * arc,
            tick: 0,
            hit: Vec::new(),
            display: None,
        };
        if let Some(display) = attack.spec.display {
            let angle = attack.start_angle;
            let at = [
                origin[0] + angle.cos() * attack.spec.length,
                origin[1] + 1.0,
                origin[2] + angle.sin() * attack.spec.length,
            ];
            attack.display = spawn_display(
                cx,
                at,
                display,
                attack.spec.display_scale,
                attack.spec.glow,
                2,
            );
        }
        Some(attack)
    }

    fn ray(&self, angle: f64) -> [f64; 3] {
        [
            self.origin[0] + angle.cos() * self.spec.length,
            self.origin[1],
            self.origin[2] + angle.sin() * self.spec.length,
        ]
    }
}

impl Attack for SweepAttack {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        play_cue(&mut self.cue, cx);
        self.tick += 1;
        let total = self.spec.windup + self.spec.sweep_ticks;
        if self.tick > total {
            if let Some(id) = self.display.take() {
                fx::discard_helper(cx.host, id);
            }
            return Progress::Done;
        }
        let base = lift(self.origin, 0.2);
        let active = self.tick > self.spec.windup;
        let p = if active {
            ((self.tick - self.spec.windup) as f64 / self.spec.sweep_ticks.max(1) as f64)
                .clamp(0.0, 1.0)
        } else {
            0.0
        };
        let angle = self.start_angle + self.arc * p;
        let particle = if active || self.tick + self.spec.lock >= self.spec.windup {
            P::Flame
        } else {
            self.spec.particle
        };
        if !active {
            // Both edges of the coming sector, plus the far arc, are drawn during the wind-up.
            let end = self.ray(self.start_angle + self.arc);
            points(cx, self.spec.particle, &fx::line(base, lift(self.ray(self.start_angle), 0.2), 8));
            points(cx, self.spec.particle, &fx::line(base, lift(end, 0.2), 8));
            let arc_points: Vec<[f64; 3]> = (0..=12)
                .map(|i| {
                    let a = self.start_angle + self.arc * i as f64 / 12.0;
                    lift(self.ray(a), 0.2)
                })
                .collect();
            points(cx, self.spec.particle, &arc_points);
        }
        let tip = self.ray(angle);
        points(cx, particle, &fx::line(base, lift(tip, 0.2), 10));
        if let Some(id) = self.display {
            teleport(cx, id, lift(tip, 1.0), (angle * 180.0 / std::f64::consts::PI) as f32);
        }
        if active {
            if self.tick == self.spec.windup + 1 {
                let impact = match self.spec.kind {
                    Kind::Physical => "minecraft:entity.player.attack.sweep",
                    Kind::Soul => "minecraft:entity.guardian.attack",
                };
                sound(cx, self.origin, impact, 2.5, 0.7);
            }
            let segment_end = tip;
            for entity in victims_near(
                cx,
                self.origin,
                self.spec.length + 2.0,
                self.spec.height.max(2.0),
            ) {
                let Some(pos) = entity.position(&*cx.host) else { continue };
                if pos[1] < self.origin[1] - 1.0 || pos[1] > self.origin[1] + self.spec.height {
                    continue;
                }
                if self.hit.contains(&entity.id()) {
                    continue;
                }
                let flat = [pos[0], self.origin[1], pos[2]];
                if segment_distance(flat, self.origin, segment_end) > self.spec.width {
                    continue;
                }
                self.hit.push(entity.id());
                hurt(cx, entity, self.spec.kind, self.spec.damage, self.spec.particle);
            }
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
// Wall: a wall of props marches forward along the lane.

pub struct WallAttack {
    spec: WallSpec,
    cue: Playing,
    origin: [f64; 3],
    direction: [f64; 3],
    lateral: [f64; 3],
    tick: i32,
    hit: Vec<u32>,
    displays: Vec<u32>,
}

impl WallAttack {
    pub fn start(
        cx: &mut Ctx<'_>,
        spec: WallSpec,
        cue: Playing,
        rng: &mut Rng,
        last: Option<u32>,
    ) -> Option<Self> {
        let origin = ground_center(cx, cx.position()?);
        let target = cx.pick_target(rng, 48.0, last)?;
        let at = target.position(&*cx.host)?;
        let direction = normalize([at[0] - origin[0], 0.0, at[2] - origin[2]]);
        let lateral = [-direction[2], 0.0, direction[0]];
        let mut displays = Vec::new();
        if let Some(display) = spec.display {
            for i in 0..spec.columns.max(1) {
                let off = offset(spec.columns, i as usize, spec.width);
                let here = [
                    origin[0] + lateral[0] * off,
                    origin[1] + 0.25,
                    origin[2] + lateral[2] * off,
                ];
                if let Some(id) =
                    spawn_display(cx, here, display, spec.display_scale, spec.glow, 2)
                {
                    displays.push(id);
                }
            }
        }
        Some(Self {
            spec,
            cue,
            origin,
            direction,
            lateral,
            tick: 0,
            hit: Vec::new(),
            displays,
        })
    }

    fn front(&self, distance: f64) -> [f64; 3] {
        [
            self.origin[0] + self.direction[0] * distance,
            self.origin[1],
            self.origin[2] + self.direction[2] * distance,
        ]
    }

    fn draw(&mut self, cx: &mut Ctx<'_>, distance: f64, particle: P) {
        let front = self.front(distance);
        let a = [
            front[0] + self.lateral[0] * self.spec.width,
            front[1] + 0.2,
            front[2] + self.lateral[2] * self.spec.width,
        ];
        let b = [
            front[0] - self.lateral[0] * self.spec.width,
            front[1] + 0.2,
            front[2] - self.lateral[2] * self.spec.width,
        ];
        points(cx, particle, &fx::line(a, b, 12));
        for (i, id) in self.displays.iter().enumerate() {
            let off = offset(self.spec.columns, i, self.spec.width);
            let at = [
                front[0] + self.lateral[0] * off,
                front[1] + 0.25,
                front[2] + self.lateral[2] * off,
            ];
            teleport(cx, *id, at, self.tick as f32 * 10.0);
        }
    }
}

fn offset(columns: i32, i: usize, width: f64) -> f64 {
    let n = columns.max(1) as usize;
    if n <= 1 {
        0.0
    } else {
        -width + 2.0 * width * i as f64 / (n - 1) as f64
    }
}

impl Attack for WallAttack {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        play_cue(&mut self.cue, cx);
        self.tick += 1;
        if self.tick > self.spec.windup + self.spec.travel_ticks {
            discard_all(cx, &mut self.displays);
            return Progress::Done;
        }
        let active = self.tick > self.spec.windup;
        let particle = if active || self.tick + self.spec.lock >= self.spec.windup {
            P::Flame
        } else {
            self.spec.particle
        };
        if !active {
            // The lane's sides and the starting front line.
            let start = self.origin;
            let end = self.front(self.spec.length);
            for side in [self.spec.width, -self.spec.width] {
                let a = [
                    start[0] + self.lateral[0] * side,
                    start[1] + 0.2,
                    start[2] + self.lateral[2] * side,
                ];
                let b = [
                    end[0] + self.lateral[0] * side,
                    end[1] + 0.2,
                    end[2] + self.lateral[2] * side,
                ];
                points(cx, self.spec.particle, &fx::line(a, b, 8));
            }
            self.draw(cx, 0.0, particle);
            return Progress::Running;
        }
        let p = ((self.tick - self.spec.windup) as f64 / self.spec.travel_ticks.max(1) as f64)
            .clamp(0.0, 1.0);
        let distance = self.spec.length * p;
        self.draw(cx, distance, particle);
        if self.tick == self.spec.windup + 1 {
            sound(cx, self.origin, "minecraft:entity.generic.explode", 3.0, 0.6);
        }
        let mid = self.front(self.spec.length / 2.0);
        let reach = self.spec.length / 2.0 + self.spec.width + 2.0;
        for entity in victims_near(
            cx,
            [mid[0], self.origin[1], mid[2]],
            reach,
            self.spec.height.max(2.0),
        ) {
            let Some(pos) = entity.position(&*cx.host) else { continue };
            if pos[1] < self.origin[1] - 1.0 || pos[1] > self.origin[1] + self.spec.height {
                continue;
            }
            if self.hit.contains(&entity.id()) {
                continue;
            }
            let rel = [pos[0] - self.origin[0], pos[2] - self.origin[2]];
            let along = rel[0] * self.direction[0] + rel[1] * self.direction[2];
            let across = rel[0] * self.lateral[0] + rel[1] * self.lateral[2];
            if (along - distance).abs() > 1.0 || across.abs() > self.spec.width {
                continue;
            }
            self.hit.push(entity.id());
            hurt(cx, entity, self.spec.kind, self.spec.damage, self.spec.particle);
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for id in self.displays.drain(..) {
            fx::discard_helper(host, id);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Pool: a lingering pool on the ground.

pub struct PoolAttack {
    spec: PoolSpec,
    cue: Playing,
    center: [f64; 3],
    tick: i32,
    next_pulse: i32,
    display: Option<u32>,
}

impl PoolAttack {
    pub fn start(
        cx: &mut Ctx<'_>,
        spec: PoolSpec,
        cue: Playing,
        rng: &mut Rng,
        last: Option<u32>,
    ) -> Self {
        let boss = ground_center(cx, cx.position().unwrap_or([0.0; 3]));
        let center = if spec.at_target
            && let Some(target) = cx.pick_target(rng, 48.0, last)
            && let Some(ground) = ground_of(cx, target)
        {
            ground
        } else {
            boss
        };
        let display = spec.display.and_then(|display| {
            spawn_display(
                cx,
                lift(center, 0.9),
                display,
                spec.display_scale,
                spec.glow,
                2,
            )
        });
        Self {
            spec,
            cue,
            center,
            tick: 0,
            next_pulse: spec.windup + spec.interval.max(1),
            display,
        }
    }

    fn pulse(&mut self, cx: &mut Ctx<'_>) {
        let active = if self.spec.effect.is_empty() {
            None
        } else {
            cx.host.effect_key(self.spec.effect).map(|key| {
                ActiveEffect::new(
                    key,
                    self.spec.effect_duration,
                    self.spec.effect_amplifier,
                    false,
                    true,
                    true,
                )
            })
        };
        for entity in victims_near(cx, self.center, self.spec.radius, 3.0) {
            let Some(pos) = entity.position(&*cx.host) else { continue };
            if horizontal(pos, self.center) > self.spec.radius {
                continue;
            }
            if let Some(active) = &active
                && let Some(living) = cx.host.living(entity)
            {
                living.add_effect(cx.host, active);
            }
            hurt(cx, entity, self.spec.kind, self.spec.damage, self.spec.particle);
        }
        if let Some(key) = self.spec.particle.key() {
            fx::burst(
                cx.host,
                cx.level,
                key,
                lift(self.center, 0.6),
                [self.spec.radius * 0.6, 0.6, self.spec.radius * 0.6],
                0.06,
                30,
            );
        }
        sound(cx, self.center, "minecraft:block.lava.pop", 2.0, 0.8);
    }
}

impl Attack for PoolAttack {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        play_cue(&mut self.cue, cx);
        self.tick += 1;
        if self.tick <= self.spec.windup {
            let locked = self.tick + 10 >= self.spec.windup;
            ring(
                cx,
                if locked { P::Flame } else { self.spec.particle },
                lift(self.center, 0.08),
                self.spec.radius,
                36,
                self.tick as f64 * 0.04,
            );
            if let Some(id) = self.display {
                teleport(cx, id, lift(self.center, 0.9), self.tick as f32 * 12.0);
            }
            if self.tick == self.spec.windup {
                sound(cx, self.center, "minecraft:block.brewing_stand.brew", 2.0, 0.6);
            }
            return Progress::Running;
        }
        let active_t = self.tick - self.spec.windup;
        if active_t > self.spec.duration {
            if let Some(id) = self.display.take() {
                fx::discard_helper(cx.host, id);
            }
            return Progress::Done;
        }
        if active_t % 2 == 0 {
            ring(
                cx,
                self.spec.particle,
                lift(self.center, 0.12),
                self.spec.radius,
                28,
                active_t as f64 * 0.05,
            );
        }
        if let Some(id) = self.display {
            teleport(
                cx,
                id,
                lift(self.center, 0.9 + (active_t as f64 * 0.1).sin() * 0.15),
                active_t as f32 * 6.0,
            );
        }
        if self.tick >= self.next_pulse {
            self.next_pulse += self.spec.interval.max(1);
            self.pulse(cx);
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
// Chain: ground bursts detonate one after another.

pub struct ChainAttack {
    spec: ChainSpec,
    cue: Playing,
    spots: Vec<[f64; 3]>,
    displays: Vec<Option<u32>>,
    tick: i32,
    next: i32,
}

impl ChainAttack {
    pub fn start(cx: &mut Ctx<'_>, spec: ChainSpec, cue: Playing, rng: &mut Rng) -> Self {
        let boss = ground_center(cx, cx.position().unwrap_or([0.0; 3]));
        let fighters = cx.fighters(48.0);
        let mut spots = Vec::new();
        for i in 0..spec.count.max(1) {
            let base = if fighters.is_empty() {
                let angle = i as f64 / spec.count.max(1) as f64 * std::f64::consts::TAU;
                [
                    boss[0] + angle.cos() * 5.0,
                    boss[1],
                    boss[2] + angle.sin() * 5.0,
                ]
            } else {
                let pick = &fighters[(rng.unit() * fighters.len() as f64)
                    .min((fighters.len() - 1) as f64) as usize];
                [
                    pick[0] + (rng.unit() - 0.5) * 4.0,
                    pick[1],
                    pick[2] + (rng.unit() - 0.5) * 4.0,
                ]
            };
            spots.push(cx.ground_below(base, 4.0, 14.0).unwrap_or(base));
        }
        let displays: Vec<Option<u32>> = spots
            .iter()
            .map(|spot| {
                spec.display.and_then(|display| {
                    spawn_display(
                        cx,
                        lift(*spot, 1.0),
                        display,
                        spec.display_scale,
                        spec.glow,
                        2,
                    )
                })
            })
            .collect();
        Self {
            spec,
            cue,
            spots,
            displays,
            tick: 0,
            next: 0,
        }
    }

    fn detonate(&mut self, cx: &mut Ctx<'_>) {
        let index = self.next as usize;
        let Some(spot) = self.spots.get(index).copied() else {
            return;
        };
        if index > 0 {
            let prev = self.spots[index - 1];
            points(
                cx,
                self.spec.particle,
                &fx::line(lift(prev, 0.4), lift(spot, 0.4), 12),
            );
        }
        for entity in victims_near(cx, spot, self.spec.radius, 3.0) {
            let Some(pos) = entity.position(&*cx.host) else { continue };
            if horizontal(pos, spot) > self.spec.radius {
                continue;
            }
            hurt(cx, entity, self.spec.kind, self.spec.damage, self.spec.particle);
        }
        if let Some(key) = self.spec.particle.key() {
            fx::burst(
                cx.host,
                cx.level,
                key,
                lift(spot, 0.5),
                [self.spec.radius * 0.5, 0.8, self.spec.radius * 0.5],
                0.08,
                24,
            );
        }
        sound(cx, spot, "minecraft:entity.generic.explode", 2.5, 0.8);
        if let Some(slot) = self.displays.get_mut(index)
            && let Some(id) = slot.take()
        {
            fx::discard_helper(cx.host, id);
        }
        self.next += 1;
    }
}

impl Attack for ChainAttack {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        play_cue(&mut self.cue, cx);
        self.tick += 1;
        let total = self.spec.step_ticks * self.spec.count.max(1);
        if self.next >= self.spec.count && self.tick > total {
            for slot in &mut self.displays {
                if let Some(id) = slot.take() {
                    fx::discard_helper(cx.host, id);
                }
            }
            return Progress::Done;
        }
        for (i, spot) in self.spots.iter().enumerate() {
            if i as i32 >= self.next {
                let detonate_at = self.spec.step_ticks * (i as i32 + 1);
                let warn = detonate_at - self.tick <= self.spec.warn;
                ring(
                    cx,
                    if warn { P::Flame } else { self.spec.particle },
                    lift(*spot, 0.06),
                    self.spec.radius,
                    16,
                    self.tick as f64 * 0.05,
                );
            }
            if self.tick % 2 == 0
                && let Some(Some(id)) = self.displays.get(i)
            {
                teleport(
                    cx,
                    *id,
                    lift(*spot, 1.0 + (self.tick as f64 * 0.1).sin() * 0.15),
                    self.tick as f32 * 8.0,
                );
            }
        }
        let due = self.spec.step_ticks * (self.next + 1);
        if self.next < self.spec.count && self.tick >= due {
            self.detonate(cx);
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for slot in self.displays.iter_mut() {
            if let Some(id) = slot.take() {
                fx::discard_helper(host, id);
            }
        }
    }
}
