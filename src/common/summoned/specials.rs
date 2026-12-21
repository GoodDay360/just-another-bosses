#![allow(dead_code)]
//! the common::summoned brain's bespoke move shapes: a telegraphed lane shot, a sequence of falling marks, a
//! lingering zone, and orbiting props that fire one by one. Each takes its look (prop display,
//! particles, glow, cue, impact sound) from the boss's [`Style`], so every boss's version reads
//! and sounds like its own.
use mod_api::{EntityRef, ParticleKey, ServerHost};

use crate::common::boss::{Attack, Ctx, Progress, block, guarding_against};
use crate::common::config;
use crate::common::cue::Playing;
use crate::common::damage::Kind;
use crate::common::fx;
use crate::common::rng::Rng;

use super::moves::{Style, paint};

const HIT_HEIGHT: f64 = 2.5;

fn spawn_prop(cx: &mut Ctx<'_>, item: &str, scale: f32, glow: i32, at: [f64; 3]) -> Option<u32> {
    if item.is_empty() {
        return None;
    }
    let nbt = fx::item_display(item, scale, glow, 1);
    fx::summon_helper(cx.host, cx.dimension, "minecraft:item_display", at, nbt)
}

fn move_prop(cx: &mut Ctx<'_>, id: u32, at: [f64; 3], yaw: f32) {
    if let Some(entity) = cx.host.entity(id) {
        entity.teleport_to(cx.host, at, Some([yaw, 0.0]));
    }
}

fn drop_prop(cx: &mut Ctx<'_>, id: &mut Option<u32>) {
    if let Some(id) = id.take() {
        fx::discard_helper(cx.host, id);
    }
}

fn flat_distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// The shield source for a lane hit: the lane's start, or a point behind the victim along the
/// lane when the victim stands right on that start (so a lane loosed at point-blank range does
/// not auto-block).
fn lane_source(origin: [f64; 3], direction: [f64; 3], victim: [f64; 3]) -> [f64; 3] {
    if flat_distance(origin, victim) < 0.5 {
        [
            origin[0] - direction[0] * 2.0,
            origin[1],
            origin[2] - direction[2] * 2.0,
        ]
    } else {
        origin
    }
}

/// The shield source for a falling shot: the launch point, unless the victim stands on it.
fn launch_source(from: [f64; 3], victim: [f64; 3]) -> Option<[f64; 3]> {
    (flat_distance(from, victim) >= 0.5).then_some(from)
}

fn segment_distance(a: [f64; 3], b: [f64; 3], p: [f64; 3]) -> f64 {
    let abx = b[0] - a[0];
    let abz = b[2] - a[2];
    let len2 = abx * abx + abz * abz;
    if len2 <= 1e-9 {
        return flat_distance(a, p);
    }
    let t = (((p[0] - a[0]) * abx + (p[2] - a[2]) * abz) / len2).clamp(0.0, 1.0);
    let x = a[0] + abx * t;
    let z = a[2] + abz * t;
    ((p[0] - x).powi(2) + (p[2] - z).powi(2)).sqrt()
}

fn hit(cx: &mut Ctx<'_>, entity: EntityRef, damage: f32, kind: Kind, from: Option<[f64; 3]>) {
    if let Some(from) = from
        && let Some(slot) = guarding_against(&*cx.host, entity, from, kind)
    {
        block(cx.host, cx.level, entity, slot, damage);
        return;
    }
    kind.hurt(cx.host, entity, damage, Some(cx.entity), Some(cx.entity));
}

fn seconds(values: &config::Values, section: &str, key: &str, default: f64, lo: f64, hi: f64) -> i32 {
    (values.ranged(&format!("{section}.{key}"), default, lo, hi) * 20.0).round() as i32
}

// ---------------------------------------------------------------------------------------------
// Line: a lane from the boss toward its mark, locked and orange, then a prop flung down it.

pub struct LineDefaults {
    pub wind_up: f64,
    pub jitter: f64,
    pub lock: f64,
    pub width: f64,
    pub range: f64,
    pub damage: f64,
    pub travel: f64,
    pub scale: f32,
    /// Whether a raised shield facing the lane's start stops it.
    pub blocks: bool,
}

impl Default for LineDefaults {
    fn default() -> Self {
        Self {
            wind_up: 1.1,
            jitter: 0.4,
            lock: 0.4,
            width: 1.5,
            range: 32.0,
            damage: 12.0,
            travel: 0.25,
            scale: 2.6,
            blocks: true,
        }
    }
}

pub fn line_config(section: &str, d: &LineDefaults) -> String {
    format!(
        "\n[{section}]\n\
         # Seconds it aims (and its upper jitter); the lane turns orange for the lock.\n\
         wind_up_seconds = {}\n\
         jitter_seconds = {}\n\
         lock_seconds = {}\n\
         # Half the lane's width: exactly the strip that hurts.\n\
         width = {}\n\
         # How far it reaches, the shot's damage, and how long the prop flies.\n\
         range = {}\n\
         damage = {}\n\
         travel_seconds = {}\n\
         scale = {}\n",
        d.wind_up, d.jitter, d.lock, d.width, d.range, d.damage, d.travel, d.scale
    )
}

struct LineSettings {
    wind_up: i32,
    jitter: i32,
    lock: i32,
    width: f64,
    range: f64,
    damage: f32,
    travel: i32,
    scale: f32,
    blocks: bool,
}

impl LineSettings {
    fn load(name: &str, section: &str, d: &LineDefaults) -> Self {
        let values = config::current(name);
        Self {
            wind_up: seconds(&values, section, "wind_up_seconds", d.wind_up, 0.1, 20.0).max(1),
            jitter: seconds(&values, section, "jitter_seconds", d.jitter, 0.0, 10.0),
            lock: seconds(&values, section, "lock_seconds", d.lock, 0.0, 10.0),
            width: values.ranged(&format!("{section}.width"), d.width, 0.3, 8.0),
            range: values.ranged(&format!("{section}.range"), d.range, 2.0, 100.0),
            damage: values.ranged(&format!("{section}.damage"), d.damage, 0.0, 200.0) as f32,
            travel: seconds(&values, section, "travel_seconds", d.travel, 0.05, 5.0).max(1),
            scale: values.ranged(&format!("{section}.scale"), d.scale as f64, 0.2, 10.0) as f32,
            blocks: d.blocks,
        }
    }
}

pub struct Line {
    from: [f64; 3],
    to: [f64; 3],
    target: u32,
    left: i32,
    tick: i32,
    flight: i32,
    prop: Option<u32>,
    hit: Vec<u32>,
    settings: LineSettings,
    style: Style,
    cue: Playing,
}

impl Line {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        target: u32,
        name: &str,
        section: &str,
        defaults: &LineDefaults,
        style: Style,
    ) -> Option<Self> {
        let settings = LineSettings::load(name, section, defaults);
        let from = cx.position()?;
        let aim = cx.aim_at(Some(target), settings.range)?;
        let to = [aim[0], from[1], aim[2]];
        if flat_distance(from, to) < 0.5 {
            return None;
        }
        let total = settings.wind_up + (rng.unit() * settings.jitter as f64).round() as i32;
        if let Some(eyes) = cx.eyes() {
            fx::sound(cx.host, cx.level, style.impact_sound, eyes, 2.5, 0.6);
        }
        Some(Self {
            from,
            to,
            target,
            left: total.max(1),
            tick: 0,
            flight: 0,
            prop: None,
            hit: Vec::new(),
            settings,
            style,
            cue: Playing::new(style.cue),
        })
    }

    fn draw(&self, cx: &mut Ctx<'_>, warning: bool) {
        let dx = self.to[0] - self.from[0];
        let dz = self.to[2] - self.from[2];
        let len = (dx * dx + dz * dz).sqrt().max(0.001);
        let nx = -dz / len * self.settings.width;
        let nz = dx / len * self.settings.width;
        let a = [self.from[0], self.from[1] + 0.08, self.from[2]];
        let b = [self.to[0], self.to[1] + 0.08, self.to[2]];
        let left = fx::line([a[0] + nx, a[1], a[2] + nz], [b[0] + nx, b[1], b[2] + nz], 14);
        let right = fx::line([a[0] - nx, a[1], a[2] - nz], [b[0] - nx, b[1], b[2] - nz], 14);
        let kind = if warning {
            self.style.warn
        } else {
            self.style.ground
        };
        paint(cx.host, cx.level, kind, &left, 8, self.tick);
        paint(cx.host, cx.level, kind, &right, 8, self.tick);
    }

    fn release(&mut self, cx: &mut Ctx<'_>) {
        let dx = self.to[0] - self.from[0];
        let dz = self.to[2] - self.from[2];
        let len = (dx * dx + dz * dz).sqrt().max(0.001);
        let dir = [dx / len, 0.0, dz / len];
        for entity in cx.victims(self.settings.range + 2.0) {
            let id = entity.id();
            if self.hit.contains(&id) {
                continue;
            }
            let Some(pos) = entity.position(&*cx.host) else {
                continue;
            };
            if segment_distance(self.from, self.to, pos) > self.settings.width
                || pos[1] > self.from[1] + HIT_HEIGHT
                || pos[1] < self.from[1] - 1.0
            {
                continue;
            }
            let source = if self.settings.blocks {
                Some(lane_source(self.from, dir, pos))
            } else {
                None
            };
            hit(cx, entity, self.settings.damage, self.style.kind, source);
            self.hit.push(id);
        }
        fx::burst(cx.host, cx.level, self.style.air, self.from, [0.8; 3], 0.05, 20);
        if let Some(particles) = fx::particles() {
            fx::burst(cx.host, cx.level, particles.large_smoke, self.to, [1.2; 3], 0.08, 30);
        }
        fx::sound(cx.host, cx.level, self.style.impact_sound, self.to, 4.0, 0.6);
        self.prop = spawn_prop(
            cx,
            self.style.icon,
            self.settings.scale,
            self.style.glow,
            [self.from[0], self.from[1] + 1.4, self.from[2]],
        );
        self.flight = self.settings.travel;
    }
}

impl Attack for Line {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        if self.left > 0 {
            if self.left > self.settings.lock {
                if let Some(aim) = cx.aim_at(Some(self.target), self.settings.range) {
                    let to = [aim[0], self.from[1], aim[2]];
                    if flat_distance(self.from, to) >= 0.5 {
                        self.to = to;
                    }
                }
            }
            let warning = self.left <= self.settings.lock;
            self.draw(cx, warning);
            self.left -= 1;
            if self.left <= 0 {
                self.release(cx);
            }
            return Progress::Running;
        }
        if self.flight > 0 {
            if let Some(id) = self.prop {
                let done = 1.0 - self.flight as f64 / self.settings.travel as f64;
                let spot = [
                    self.from[0] + (self.to[0] - self.from[0]) * done,
                    self.from[1] + 1.4 - done * 0.9,
                    self.from[2] + (self.to[2] - self.from[2]) * done,
                ];
                move_prop(cx, id, spot, self.tick as f32 * 40.0);
                fx::burst(cx.host, cx.level, self.style.air, spot, [0.3; 3], 0.02, 4);
            }
            self.flight -= 1;
            if self.flight <= 0 {
                drop_prop(cx, &mut self.prop);
                if let Some(particles) = fx::particles() {
                    fx::burst(cx.host, cx.level, particles.explosion, self.to, [0.7; 3], 0.0, 2);
                }
                fx::burst(cx.host, cx.level, self.style.air, self.to, [1.0; 3], 0.08, 30);
                return Progress::Done;
            }
            return Progress::Running;
        }
        Progress::Done
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(id) = self.prop.take() {
            fx::discard_helper(host, id);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Steps: a sequence of marked spots, each hit by a prop dropped from above.

pub struct StepsDefaults {
    pub count: f64,
    pub interval: f64,
    pub wind_up: f64,
    pub jitter: f64,
    pub warn: f64,
    pub radius: f64,
    pub damage: f64,
    pub drop_height: f64,
    pub scale: f32,
}

impl Default for StepsDefaults {
    fn default() -> Self {
        Self {
            count: 4.0,
            interval: 0.6,
            wind_up: 0.9,
            jitter: 0.3,
            warn: 0.4,
            radius: 2.6,
            damage: 10.0,
            drop_height: 14.0,
            scale: 1.4,
        }
    }
}

pub fn steps_config(section: &str, d: &StepsDefaults) -> String {
    format!(
        "\n[{section}]\n\
         # How many falls, seconds between them, and each fall's wind-up and upper jitter.\n\
         count = {}\n\
         interval_seconds = {}\n\
         wind_up_seconds = {}\n\
         jitter_seconds = {}\n\
         # How long before impact the ring turns orange.\n\
         warn_seconds = {}\n\
         # Each fall's radius, exactly its zone, and its damage.\n\
         radius = {}\n\
         damage = {}\n\
         drop_height = {}\n\
         scale = {}\n",
        d.count,
        d.interval,
        d.wind_up,
        d.jitter,
        d.warn,
        d.radius,
        d.damage,
        d.drop_height,
        d.scale
    )
}

struct StepsSettings {
    count: i32,
    interval: i32,
    wind_up: i32,
    jitter: i32,
    warn: i32,
    radius: f64,
    damage: f32,
    drop_height: f64,
    scale: f32,
}

impl StepsSettings {
    fn load(name: &str, section: &str, d: &StepsDefaults) -> Self {
        let values = config::current(name);
        Self {
            count: values.count(&format!("{section}.count"), d.count as usize, 1, 12) as i32,
            interval: seconds(&values, section, "interval_seconds", d.interval, 0.1, 10.0).max(1),
            wind_up: seconds(&values, section, "wind_up_seconds", d.wind_up, 0.1, 10.0).max(1),
            jitter: seconds(&values, section, "jitter_seconds", d.jitter, 0.0, 10.0),
            warn: seconds(&values, section, "warn_seconds", d.warn, 0.0, 10.0),
            radius: values.ranged(&format!("{section}.radius"), d.radius, 0.5, 20.0),
            damage: values.ranged(&format!("{section}.damage"), d.damage, 0.0, 200.0) as f32,
            drop_height: values.ranged(&format!("{section}.drop_height"), d.drop_height, 1.0, 60.0),
            scale: values.ranged(&format!("{section}.scale"), d.scale as f64, 0.2, 10.0) as f32,
        }
    }
}

struct Drop {
    spot: [f64; 3],
    left: i32,
    total: i32,
    tick: i32,
    prop: Option<u32>,
}

pub struct Steps {
    target: u32,
    to_schedule: i32,
    next: i32,
    drops: Vec<Drop>,
    settings: StepsSettings,
    style: Style,
    cue: Playing,
}

impl Steps {
    pub fn start(
        cx: &mut Ctx<'_>,
        _rng: &mut Rng,
        target: u32,
        name: &str,
        section: &str,
        defaults: &StepsDefaults,
        style: Style,
    ) -> Option<Self> {
        let settings = StepsSettings::load(name, section, defaults);
        cx.aim_at(Some(target), 48.0)?;
        if let Some(eyes) = cx.eyes() {
            fx::sound(cx.host, cx.level, style.impact_sound, eyes, 2.5, 0.6);
        }
        let mut steps = Self {
            target,
            to_schedule: settings.count,
            next: 0,
            drops: Vec::new(),
            settings,
            style,
            cue: Playing::new(style.cue),
        };
        steps.schedule(cx, 0);
        Some(steps)
    }

    fn schedule(&mut self, cx: &mut Ctx<'_>, jitter: i32) {
        let Some(aim) = cx.aim_at(Some(self.target), 48.0) else {
            // Its mark is gone; let the drops already in the air finish the move.
            self.to_schedule = 0;
            return;
        };
        let spot = cx.ground_below(aim, 2.0, 6.0).unwrap_or(aim);
        let total = (self.settings.wind_up + jitter).max(1);
        let prop = spawn_prop(
            cx,
            self.style.icon,
            self.settings.scale,
            self.style.glow,
            [spot[0], spot[1] + self.settings.drop_height, spot[2]],
        );
        self.drops.push(Drop {
            spot,
            left: total,
            total,
            tick: 0,
            prop,
        });
        self.to_schedule -= 1;
        self.next = self.settings.interval;
    }

    fn paint_marks(&self, cx: &mut Ctx<'_>) {
        let count = self.drops.len().max(1) as usize;
        let budget = (20 / count).max(4);
        for (index, drop) in self.drops.iter().enumerate() {
            let warning = drop.left <= self.settings.warn;
            let ring = fx::ring(
                [drop.spot[0], drop.spot[1] + 0.05, drop.spot[2]],
                self.settings.radius,
                ((self.settings.radius * 4.0) as usize).clamp(10, 22),
                drop.tick as f64 * 0.05 + index as f64,
            );
            paint(
                cx.host,
                cx.level,
                if warning {
                    self.style.warn
                } else {
                    self.style.ground
                },
                &ring,
                budget,
                drop.tick + index as i32 * 3,
            );
        }
    }

    fn land(&self, cx: &mut Ctx<'_>, index: usize) {
        let Some(drop) = self.drops.get(index) else {
            return;
        };
        let spot = drop.spot;
        for entity in cx.victims(self.settings.radius + 2.0) {
            let Some(pos) = entity.position(&*cx.host) else {
                continue;
            };
            if flat_distance(pos, spot) > self.settings.radius
                || pos[1] > spot[1] + 1.5
                || pos[1] < spot[1] - 1.0
            {
                continue;
            }
            hit(cx, entity, self.settings.damage, self.style.kind, None);
        }
        fx::burst(cx.host, cx.level, self.style.air, spot, [1.0; 3], 0.08, 30);
        if let Some(particles) = fx::particles() {
            fx::burst(cx.host, cx.level, particles.large_smoke, spot, [1.1; 3], 0.08, 24);
        }
        fx::sound(cx.host, cx.level, self.style.impact_sound, spot, 3.5, 0.6);
    }
}

impl Attack for Steps {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        if self.to_schedule > 0 {
            self.next -= 1;
            if self.next <= 0 {
                let jitter = (rng.unit() * self.settings.jitter as f64).round() as i32;
                self.schedule(cx, jitter);
            }
        }
        self.paint_marks(cx);
        let mut landed = Vec::new();
        for (index, drop) in self.drops.iter_mut().enumerate() {
            drop.tick += 1;
            drop.left -= 1;
            if let Some(id) = drop.prop {
                let p = (drop.left.max(0) as f64 / drop.total as f64).clamp(0.0, 1.0);
                let at = [
                    drop.spot[0],
                    drop.spot[1] + 0.2 + self.settings.drop_height * p,
                    drop.spot[2],
                ];
                move_prop(cx, id, at, drop.tick as f32 * 28.0);
            }
            if drop.left <= 0 {
                landed.push(index);
            }
        }
        for index in landed.into_iter().rev() {
            self.land(cx, index);
            let mut drop = self.drops.remove(index);
            drop_prop(cx, &mut drop.prop);
        }
        if self.to_schedule <= 0 && self.drops.is_empty() {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for drop in self.drops.drain(..) {
            if let Some(id) = drop.prop {
                fx::discard_helper(host, id);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Zone: a marked circle that then lingers, pulsing on everything inside it.

pub struct ZoneDefaults {
    pub wind_up: f64,
    pub jitter: f64,
    pub warn: f64,
    pub radius: f64,
    pub duration: f64,
    pub pulse: f64,
    pub damage: f64,
    pub scale: f32,
}

impl Default for ZoneDefaults {
    fn default() -> Self {
        Self {
            wind_up: 1.2,
            jitter: 0.4,
            warn: 0.5,
            radius: 4.5,
            duration: 4.5,
            pulse: 0.9,
            damage: 5.0,
            scale: 1.3,
        }
    }
}

pub fn zone_config(section: &str, d: &ZoneDefaults) -> String {
    format!(
        "\n[{section}]\n\
         # Seconds of wind-up (and its upper jitter), and how long the ring is orange.\n\
         wind_up_seconds = {}\n\
         jitter_seconds = {}\n\
         warn_seconds = {}\n\
         # The zone's radius, exactly its reach.\n\
         radius = {}\n\
         # How long it lingers, seconds between pulses, and each pulse's damage.\n\
         duration_seconds = {}\n\
         pulse_seconds = {}\n\
         damage = {}\n\
         scale = {}\n",
        d.wind_up, d.jitter, d.warn, d.radius, d.duration, d.pulse, d.damage, d.scale
    )
}

struct ZoneSettings {
    wind_up: i32,
    jitter: i32,
    warn: i32,
    radius: f64,
    duration: i32,
    pulse: i32,
    damage: f32,
    scale: f32,
}

impl ZoneSettings {
    fn load(name: &str, section: &str, d: &ZoneDefaults) -> Self {
        let values = config::current(name);
        Self {
            wind_up: seconds(&values, section, "wind_up_seconds", d.wind_up, 0.2, 20.0).max(1),
            jitter: seconds(&values, section, "jitter_seconds", d.jitter, 0.0, 10.0),
            warn: seconds(&values, section, "warn_seconds", d.warn, 0.0, 10.0),
            radius: values.ranged(&format!("{section}.radius"), d.radius, 0.5, 20.0),
            duration: seconds(&values, section, "duration_seconds", d.duration, 0.2, 30.0).max(1),
            pulse: seconds(&values, section, "pulse_seconds", d.pulse, 0.1, 10.0).max(1),
            damage: values.ranged(&format!("{section}.damage"), d.damage, 0.0, 200.0) as f32,
            scale: values.ranged(&format!("{section}.scale"), d.scale as f64, 0.2, 10.0) as f32,
        }
    }
}

pub struct Zone {
    spot: [f64; 3],
    left: i32,
    total: i32,
    active: i32,
    pulse_in: i32,
    tick: i32,
    prop: Option<u32>,
    settings: ZoneSettings,
    style: Style,
    cue: Playing,
}

impl Zone {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        aim: [f64; 3],
        name: &str,
        section: &str,
        defaults: &ZoneDefaults,
        style: Style,
    ) -> Option<Self> {
        let settings = ZoneSettings::load(name, section, defaults);
        let spot = cx.ground_below(aim, 3.0, 12.0).unwrap_or(aim);
        let total = settings.wind_up + (rng.unit() * settings.jitter as f64).round() as i32;
        let prop = spawn_prop(
            cx,
            style.icon,
            settings.scale,
            style.glow,
            [spot[0], spot[1] + 0.6, spot[2]],
        );
        if let Some(eyes) = cx.eyes() {
            fx::sound(cx.host, cx.level, style.impact_sound, eyes, 2.5, 0.6);
        }
        Some(Self {
            spot,
            left: total.max(1),
            total: total.max(1),
            active: 0,
            pulse_in: 0,
            tick: 0,
            prop,
            settings,
            style,
            cue: Playing::new(style.cue),
        })
    }

    fn draw_ring(&self, cx: &mut Ctx<'_>, kind: ParticleKey, air: ParticleKey, phase: f64) {
        let ring = fx::ring(
            [self.spot[0], self.spot[1] + 0.05, self.spot[2]],
            self.settings.radius,
            ((self.settings.radius * 4.0) as usize).clamp(12, 26),
            phase,
        );
        paint(cx.host, cx.level, kind, &ring, 14, self.tick);
        let inner = fx::ring(
            [self.spot[0], self.spot[1] + 0.2, self.spot[2]],
            self.settings.radius * 0.6,
            10,
            -phase,
        );
        paint(cx.host, cx.level, air, &inner, 6, self.tick);
    }

    fn pulse(&self, cx: &mut Ctx<'_>) {
        for entity in cx.victims(self.settings.radius + 2.0) {
            let Some(pos) = entity.position(&*cx.host) else {
                continue;
            };
            if flat_distance(pos, self.spot) > self.settings.radius
                || pos[1] > self.spot[1] + 1.8
                || pos[1] < self.spot[1] - 1.0
            {
                continue;
            }
            hit(cx, entity, self.settings.damage, self.style.kind, None);
        }
        fx::burst(cx.host, cx.level, self.style.air, self.spot, [1.0; 3], 0.05, 20);
        fx::sound(cx.host, cx.level, self.style.impact_sound, self.spot, 2.5, 0.7);
    }
}

impl Attack for Zone {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        if self.left > 0 {
            let warning = self.left <= self.settings.warn;
            let kind = if warning {
                self.style.warn
            } else {
                self.style.ground
            };
            self.draw_ring(cx, kind, self.style.air, self.tick as f64 * 0.05);
            if let Some(id) = self.prop {
                let p = 1.0 - self.left as f64 / self.total as f64;
                move_prop(
                    cx,
                    id,
                    [self.spot[0], self.spot[1] + 0.6 + p * 0.8, self.spot[2]],
                    self.tick as f32 * 30.0,
                );
            }
            self.left -= 1;
            if self.left <= 0 {
                self.active = self.settings.duration;
                self.pulse_in = 1;
                fx::sound(cx.host, cx.level, self.style.impact_sound, self.spot, 4.0, 0.5);
                fx::burst(cx.host, cx.level, self.style.air, self.spot, [1.2; 3], 0.08, 40);
            }
            return Progress::Running;
        }
        if self.active > 0 {
            self.draw_ring(cx, self.style.ground, self.style.air, self.tick as f64 * 0.12);
            if let Some(id) = self.prop {
                let bob = (self.tick as f64 * 0.06).sin() * 0.2;
                move_prop(
                    cx,
                    id,
                    [self.spot[0], self.spot[1] + 0.6 + bob, self.spot[2]],
                    self.tick as f32 * 18.0,
                );
            }
            self.pulse_in -= 1;
            if self.pulse_in <= 0 {
                self.pulse(cx);
                self.pulse_in = self.settings.pulse;
            }
            self.active -= 1;
            if self.active <= 0 {
                drop_prop(cx, &mut self.prop);
                return Progress::Done;
            }
            return Progress::Running;
        }
        drop_prop(cx, &mut self.prop);
        Progress::Done
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(id) = self.prop.take() {
            fx::discard_helper(host, id);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Orbit: props circle the boss, then one by one fly to marked spots.

pub struct OrbitDefaults {
    pub shots: f64,
    pub wind_up: f64,
    pub interval: f64,
    pub fall: f64,
    pub warn: f64,
    pub radius: f64,
    pub damage: f64,
    pub scale: f32,
    pub range: f64,
    /// Whether a raised shield facing the boss (the launch point) stops a shot.
    pub blocks: bool,
}

impl Default for OrbitDefaults {
    fn default() -> Self {
        Self {
            shots: 4.0,
            wind_up: 0.6,
            interval: 0.55,
            fall: 0.65,
            warn: 0.35,
            radius: 2.2,
            damage: 6.0,
            scale: 1.2,
            range: 36.0,
            blocks: false,
        }
    }
}

pub fn orbit_config(section: &str, d: &OrbitDefaults) -> String {
    format!(
        "\n[{section}]\n\
         # How many props orbit, and the seconds before the first one is loosed.\n\
         shots = {}\n\
         wind_up_seconds = {}\n\
         # Seconds between launches, and how long each flight takes (the telegraph).\n\
         interval_seconds = {}\n\
         fall_seconds = {}\n\
         warn_seconds = {}\n\
         # Each impact's radius, exactly its zone, and its damage.\n\
         radius = {}\n\
         damage = {}\n\
         scale = {}\n\
         range = {}\n",
        d.shots,
        d.wind_up,
        d.interval,
        d.fall,
        d.warn,
        d.radius,
        d.damage,
        d.scale,
        d.range
    )
}

struct OrbitSettings {
    shots: i32,
    wind_up: i32,
    interval: i32,
    fall: i32,
    warn: i32,
    radius: f64,
    damage: f32,
    scale: f32,
    range: f64,
    blocks: bool,
}

impl OrbitSettings {
    fn load(name: &str, section: &str, d: &OrbitDefaults) -> Self {
        let values = config::current(name);
        Self {
            shots: values.count(&format!("{section}.shots"), d.shots as usize, 1, 8) as i32,
            wind_up: seconds(&values, section, "wind_up_seconds", d.wind_up, 0.0, 10.0),
            interval: seconds(&values, section, "interval_seconds", d.interval, 0.1, 10.0).max(1),
            fall: seconds(&values, section, "fall_seconds", d.fall, 0.1, 10.0).max(1),
            warn: seconds(&values, section, "warn_seconds", d.warn, 0.0, 10.0),
            radius: values.ranged(&format!("{section}.radius"), d.radius, 0.5, 20.0),
            damage: values.ranged(&format!("{section}.damage"), d.damage, 0.0, 200.0) as f32,
            scale: values.ranged(&format!("{section}.scale"), d.scale as f64, 0.2, 10.0) as f32,
            range: values.ranged(&format!("{section}.range"), d.range, 2.0, 100.0),
            blocks: d.blocks,
        }
    }
}

fn orbit_at(center: [f64; 3], angle: f64, height: f64) -> [f64; 3] {
    [
        center[0] + angle.cos() * 1.6,
        center[1] + 1.6 + height,
        center[2] + angle.sin() * 1.6,
    ]
}

struct Launch {
    spot: [f64; 3],
    from: [f64; 3],
    origin: [f64; 3],
    left: i32,
    total: i32,
    tick: i32,
    prop: Option<u32>,
}

pub struct Orbit {
    target: u32,
    props: Vec<Option<u32>>,
    launches: Vec<Launch>,
    shots_left: i32,
    next: i32,
    tick: i32,
    settings: OrbitSettings,
    style: Style,
    cue: Playing,
}

impl Orbit {
    pub fn start(
        cx: &mut Ctx<'_>,
        _rng: &mut Rng,
        target: u32,
        name: &str,
        section: &str,
        defaults: &OrbitDefaults,
        style: Style,
    ) -> Option<Self> {
        let settings = OrbitSettings::load(name, section, defaults);
        let center = cx.position()?;
        cx.aim_at(Some(target), settings.range)?;
        let mut props = Vec::new();
        for index in 0..settings.shots {
            let angle = index as f64 / settings.shots.max(1) as f64 * std::f64::consts::TAU;
            let at = orbit_at(center, angle, 0.0);
            props.push(spawn_prop(cx, style.icon, settings.scale, style.glow, at));
        }
        if let Some(eyes) = cx.eyes() {
            fx::sound(cx.host, cx.level, style.impact_sound, eyes, 2.5, 0.6);
        }
        let shots_left = if props.iter().any(|p| p.is_some()) {
            settings.shots
        } else {
            0
        };
        Some(Self {
            target,
            props,
            launches: Vec::new(),
            shots_left,
            next: settings.wind_up + 1,
            tick: 0,
            settings,
            style,
            cue: Playing::new(style.cue),
        })
    }

    fn launch(&mut self, cx: &mut Ctx<'_>) {
        let Some(shared) = self.props.iter_mut().find(|p| p.is_some()) else {
            self.shots_left = 0;
            return;
        };
        let prop = shared.take();
        if prop.is_none() {
            self.shots_left = 0;
            return;
        }
        let Some(origin) = cx.position() else {
            self.shots_left -= 1;
            self.next = self.settings.interval;
            if let Some(id) = prop {
                fx::discard_helper(cx.host, id);
            }
            return;
        };
        let Some(aim) = cx.aim_at(Some(self.target), self.settings.range) else {
            self.shots_left -= 1;
            self.next = self.settings.interval;
            if let Some(id) = prop {
                fx::discard_helper(cx.host, id);
            }
            return;
        };
        let spot = cx.ground_below(aim, 2.0, 6.0).unwrap_or(aim);
        let from = prop
            .and_then(|id| cx.host.entity(id))
            .and_then(|entity| entity.position(&*cx.host))
            .unwrap_or([origin[0], origin[1] + 1.6, origin[2]]);
        if prop.is_some() {
            fx::sound(cx.host, cx.level, self.style.impact_sound, from, 2.5, 0.8);
        }
        self.launches.push(Launch {
            spot,
            from,
            origin,
            left: self.settings.fall.max(1),
            total: self.settings.fall.max(1),
            tick: 0,
            prop,
        });
        self.shots_left -= 1;
        self.next = self.settings.interval;
    }

    fn paint_marks(&self, cx: &mut Ctx<'_>) {
        let count = self.launches.len().max(1) as usize;
        let budget = (20 / count).max(4);
        for (index, shot) in self.launches.iter().enumerate() {
            let warning = shot.left <= self.settings.warn;
            let ring = fx::ring(
                [shot.spot[0], shot.spot[1] + 0.05, shot.spot[2]],
                self.settings.radius,
                ((self.settings.radius * 4.0) as usize).clamp(10, 22),
                shot.tick as f64 * 0.06 + index as f64,
            );
            paint(
                cx.host,
                cx.level,
                if warning {
                    self.style.warn
                } else {
                    self.style.ground
                },
                &ring,
                budget,
                shot.tick + index as i32 * 3,
            );
        }
    }

    fn land(&self, cx: &mut Ctx<'_>, index: usize) {
        let Some(shot) = self.launches.get(index) else {
            return;
        };
        let spot = shot.spot;
        let origin = shot.origin;
        for entity in cx.victims(self.settings.radius + 2.0) {
            let Some(pos) = entity.position(&*cx.host) else {
                continue;
            };
            if flat_distance(pos, spot) > self.settings.radius
                || pos[1] > spot[1] + 1.5
                || pos[1] < spot[1] - 1.0
            {
                continue;
            }
            let source = if self.settings.blocks {
                launch_source(origin, pos)
            } else {
                None
            };
            hit(cx, entity, self.settings.damage, self.style.kind, source);
        }
        fx::burst(cx.host, cx.level, self.style.air, spot, [0.9; 3], 0.08, 24);
        if let Some(particles) = fx::particles() {
            fx::burst(cx.host, cx.level, particles.large_smoke, spot, [0.8; 3], 0.06, 16);
        }
        fx::sound(cx.host, cx.level, self.style.impact_sound, spot, 3.0, 0.7);
    }
}

impl Attack for Orbit {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        let center = cx.position().unwrap_or([0.0; 3]);
        for (index, slot) in self.props.iter().enumerate() {
            if let Some(id) = *slot {
                let count = self.props.len().max(1) as f64;
                let angle = index as f64 / count * std::f64::consts::TAU
                    + self.tick as f64 * 0.12;
                let bob = (self.tick as f64 * 0.15 + index as f64).sin() * 0.25;
                move_prop(cx, id, orbit_at(center, angle, bob), self.tick as f32 * 20.0);
            }
        }
        if self.shots_left > 0 {
            self.next -= 1;
            if self.next <= 0 {
                self.launch(cx);
            }
        }
        self.paint_marks(cx);
        let mut landed = Vec::new();
        for (index, shot) in self.launches.iter_mut().enumerate() {
            shot.tick += 1;
            shot.left -= 1;
            if let Some(id) = shot.prop {
                let p = 1.0 - shot.left.max(0) as f64 / shot.total as f64;
                let at = [
                    shot.from[0] + (shot.spot[0] - shot.from[0]) * p,
                    shot.from[1]
                        + (shot.spot[1] + 0.3 - shot.from[1]) * p
                        + (p * std::f64::consts::PI).sin() * 1.2,
                    shot.from[2] + (shot.spot[2] - shot.from[2]) * p,
                ];
                move_prop(cx, id, at, shot.tick as f32 * 45.0);
            }
            if shot.left <= 0 {
                landed.push(index);
            }
        }
        for index in landed.into_iter().rev() {
            self.land(cx, index);
            let mut shot = self.launches.remove(index);
            drop_prop(cx, &mut shot.prop);
        }
        if self.shots_left <= 0 && self.launches.is_empty() {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for slot in self.props.iter_mut() {
            if let Some(id) = slot.take() {
                fx::discard_helper(host, id);
            }
        }
        for shot in self.launches.drain(..) {
            if let Some(id) = shot.prop {
                fx::discard_helper(host, id);
            }
        }
    }
}
