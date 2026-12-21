#![allow(dead_code)]
//! The the `common::summoned` brain move kit: six telegraphed, configurable attacks that the hostile-mob bosses
//! compose into their own kits. Every move declares its damage kind, marks exactly the zone it
//! hurts, and plays a [`Style`] (its own cue, particles and impact sound), so two bosses using
//! the same move shape still read and sound like different abilities.
//!
//! Every number comes from the boss's own config section (`[slam]`, `[charge]`, ...), with the
//! defaults the boss passes in. The boss only picks a move and a target.
use mod_api::{Compound, LevelRef, ParticleKey, ServerHost, Tag};

use crate::common::boss::{Attack, Ctx, Progress, block, break_path, guarding_against, lift};
use crate::common::config;
use crate::common::cue::{Cue, Playing};
use crate::common::damage::Kind;
use crate::common::fx;
use crate::common::rng::Rng;

/// How one ability looks, sounds and hurts.
#[derive(Clone, Copy)]
pub struct Style {
    pub cue: Cue,
    pub ground: ParticleKey,
    pub warn: ParticleKey,
    pub air: ParticleKey,
    pub impact_sound: &'static str,
    pub kind: Kind,
    /// The item the move throws or drops in its display, or "" for none.
    pub icon: &'static str,
    /// Its glow colour (0xRRGGBB), for the display.
    pub glow: i32,
}

/// Paints at most `budget` of `points` this tick, stepping to the next slice on the following
/// tick. `fx::points` is one host call per point, so painting a sixty-point ring whole every tick
/// is sixty host calls inside one server tick; cycling keeps a moving mark visible while bounding
/// an attack's work per tick.
pub fn paint(
    host: &mut dyn ServerHost,
    level: LevelRef,
    kind: ParticleKey,
    points: &[[f64; 3]],
    budget: usize,
    tick: i32,
) {
    const MAX_BUDGET: usize = 16;
    let n = points.len();
    if n == 0 {
        return;
    }
    let take = budget.max(1).min(MAX_BUDGET).min(n);
    if take == n {
        fx::points(host, level, kind, points);
        return;
    }
    let slices = (n + take - 1) / take;
    let start = (tick.rem_euclid(slices as i32) as usize) * take;
    let mut run = [[0.0; 3]; MAX_BUDGET];
    for (i, slot) in run.iter_mut().enumerate().take(take) {
        *slot = points[(start + i) % n];
    }
    fx::points(host, level, kind, &run[..take]);
}

// ---------------------------------------------------------------------------------------------
// Ring: a marked circle on the ground, then a falling impact (a slam, a thrown axe, a hex).

pub struct RingDefaults {
    pub wind_up: f64,
    pub jitter: f64,
    pub warn: f64,
    pub radius: f64,
    pub damage: f64,
    pub ground: f64,
    pub height: f64,
    pub scale: f32,
}

impl Default for RingDefaults {
    fn default() -> Self {
        Self {
            wind_up: 1.5,
            jitter: 0.5,
            warn: 0.5,
            radius: 4.0,
            damage: 10.0,
            ground: 1.5,
            height: 18.0,
            scale: 1.2,
        }
    }
}

pub fn ring_config(section: &str, d: &RingDefaults) -> String {
    format!(
        "\n[{section}]\n\
         # Seconds the ring is drawn before the impact (and its upper jitter).\n\
         wind_up_seconds = {}\n\
         jitter_seconds = {}\n\
         # Seconds before impact the ring turns orange.\n\
         warn_seconds = {}\n\
         # The ring's radius, exactly the impact zone.\n\
         radius = {}\n\
         # Damage at the impact (armor and a shield apply when the ability is Physical).\n\
         damage = {}\n\
         # How far above the marked ground a target is still hit (a jump clears the lowest).\n\
         ground_height = {}\n\
         # How high the display starts and how big it is.\n\
         drop_height = {}\n\
         scale = {}\n",
        d.wind_up, d.jitter, d.warn, d.radius, d.damage, d.ground, d.height, d.scale
    )
}

struct RingSettings {
    wind_up: i32,
    jitter: i32,
    warn: i32,
    radius: f64,
    damage: f32,
    ground: f64,
    height: f64,
    scale: f32,
}

impl RingSettings {
    fn load(name: &str, section: &str, d: &RingDefaults) -> Self {
        let values = config::current(name);
        let ticks = |key: &str, default: f64, lo: f64, hi: f64| {
            (values.ranged(&format!("{section}.{key}"), default, lo, hi) * 20.0).round() as i32
        };
        Self {
            wind_up: ticks("wind_up_seconds", d.wind_up, 0.0, 20.0).max(1),
            jitter: ticks("jitter_seconds", d.jitter, 0.0, 10.0),
            warn: ticks("warn_seconds", d.warn, 0.0, 10.0),
            radius: values.ranged(&format!("{section}.radius"), d.radius, 0.5, 40.0),
            damage: values.ranged(&format!("{section}.damage"), d.damage, 0.0, 200.0) as f32,
            ground: values.ranged(&format!("{section}.ground_height"), d.ground, 0.0, 10.0),
            height: values.ranged(&format!("{section}.drop_height"), d.height, 0.0, 120.0),
            scale: values.ranged(&format!("{section}.scale"), d.scale as f64, 0.1, 20.0) as f32,
        }
    }
}

pub struct Ring {
    spot: [f64; 3],
    left: i32,
    total: i32,
    tick: i32,
    settings: RingSettings,
    style: Style,
    cue: Playing,
    display: Option<u32>,
}

impl Ring {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        aim: [f64; 3],
        name: &str,
        section: &str,
        defaults: &RingDefaults,
        style: Style,
    ) -> Option<Self> {
        let settings = RingSettings::load(name, section, defaults);
        let spot = cx.ground_below(aim, 3.0, 12.0).unwrap_or(aim);
        let total = settings.wind_up
            + (rng.unit() * settings.jitter as f64).round() as i32;
        let display = if style.icon.is_empty() {
            None
        } else {
            let nbt = fx::item_display(style.icon, settings.scale, style.glow, 2);
            fx::summon_helper(
                cx.host,
                cx.dimension,
                "minecraft:item_display",
                [spot[0], spot[1] + settings.height, spot[2]],
                nbt,
            )
        };
        if let Some(eyes) = cx.eyes() {
            fx::sound(
                cx.host,
                cx.level,
                style.impact_sound,
                eyes,
                2.0,
                0.6,
            );
        }
        Some(Self {
            spot,
            left: total,
            total: total.max(1),
            tick: 0,
            settings,
            style,
            cue: Playing::new(style.cue),
            display,
        })
    }

    fn draw(&mut self, cx: &mut Ctx<'_>, warning: bool) {
        let Some(particles) = fx::particles() else {
            return;
        };
        let center = [self.spot[0], self.spot[1] + 0.05, self.spot[2]];
        let ring = fx::ring(
            center,
            self.settings.radius,
            ((self.settings.radius * 4.0) as usize).clamp(12, 28),
            self.tick as f64 * 0.03,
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
            14,
            self.tick,
        );
        let left = (self.left as f64 / self.total as f64).max(0.0);
        if left > 0.15 {
            let inner = fx::ring(
                lift(center, 0.3),
                self.settings.radius * left,
                10,
                -self.tick as f64 * 0.1,
            );
            paint(cx.host, cx.level, particles.soul_fire_flame, &inner, 6, self.tick);
        }
        if self.display.is_some() {
            let column = fx::line(
                lift(center, 0.3),
                lift(center, self.settings.height * left),
                8,
            );
            paint(cx.host, cx.level, particles.smoke, &column, 4, self.tick);
        }
    }

    fn impact(&mut self, cx: &mut Ctx<'_>) {
        for entity in cx.victims(self.settings.radius + 2.0) {
            let Some(pos) = entity.position(&*cx.host) else {
                continue;
            };
            let horizontal = ((pos[0] - self.spot[0]).powi(2) + (pos[2] - self.spot[2]).powi(2)).sqrt();
            if horizontal > self.settings.radius
                || pos[1] > self.spot[1] + self.settings.ground
                || pos[1] < self.spot[1] - 1.0
            {
                continue;
            }
            self.style.kind.hurt(
                cx.host,
                entity,
                self.settings.damage,
                Some(cx.entity),
                Some(cx.entity),
            );
        }
        if let Some(particles) = fx::particles() {
            fx::burst(
                cx.host,
                cx.level,
                self.style.air,
                self.spot,
                [1.4; 3],
                0.08,
                50,
            );
            fx::burst(
                cx.host,
                cx.level,
                particles.large_smoke,
                self.spot,
                [1.8; 3],
                0.08,
                40,
            );
            fx::burst(cx.host, cx.level, particles.explosion, self.spot, [1.0; 3], 0.0, 2);
        }
        fx::sound(
            cx.host,
            cx.level,
            self.style.impact_sound,
            self.spot,
            4.0,
            0.6,
        );
    }
}

impl Attack for Ring {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        let warning = self.left <= self.settings.warn;
        self.draw(cx, warning);
        if let Some(id) = self.display {
            let left = (self.left as f64 / self.total as f64).max(0.0);
            let at = [
                self.spot[0],
                self.spot[1] + self.settings.height * left,
                self.spot[2],
            ];
            if let Some(display) = cx.host.entity(id) {
                display.teleport_to(cx.host, at, Some([self.tick as f32 * 10.0, 0.0]));
            }
        }
        self.left -= 1;
        if self.left <= 0 {
            self.impact(cx);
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
// Charge: a path drawn to the target, locked, then a dash along it and a crash at the end.

pub struct ChargeDefaults {
    pub wind_up: f64,
    pub jitter: f64,
    pub lock: f64,
    pub lunge: f64,
    pub path_half: f64,
    pub crash_radius: f64,
    pub damage: f64,
    pub crash_damage: f64,
    pub crash_edge_damage: f64,
    pub max_lunge: f64,
    pub range: f64,
}

impl Default for ChargeDefaults {
    fn default() -> Self {
        Self {
            wind_up: 1.4,
            jitter: 0.6,
            lock: 0.4,
            lunge: 0.45,
            path_half: 1.6,
            crash_radius: 3.5,
            damage: 12.0,
            crash_damage: 12.0,
            crash_edge_damage: 6.0,
            max_lunge: 18.0,
            range: 32.0,
        }
    }
}

pub fn charge_config(section: &str, d: &ChargeDefaults) -> String {
    format!(
        "\n[{section}]\n\
         # Seconds it rears back and draws the path (and its upper jitter).\n\
         wind_up_seconds = {}\n\
         jitter_seconds = {}\n\
         # Seconds before the dash the path turns orange and locks.\n\
         lock_seconds = {}\n\
         # The dash's length, in seconds.\n\
         lunge_seconds = {}\n\
         # Half the width of the path that hurts (jumping out of it is safe).\n\
         path_half_width = {}\n\
         # The crash ring at the end, and how high off the ground it still hits.\n\
         crash_radius = {}\n\
         crash_height = 2.0\n\
         # Damage on the path, and at the crash: its centre and its edge.\n\
         damage = {}\n\
         crash_damage = {}\n\
         crash_edge_damage = {}\n\
         # The longest lunge and how far away a target may be picked.\n\
         max_lunge = {}\n\
         range = {}\n",
        d.wind_up,
        d.jitter,
        d.lock,
        d.lunge,
        d.path_half,
        d.crash_radius,
        d.damage,
        d.crash_damage,
        d.crash_edge_damage,
        d.max_lunge,
        d.range
    )
}

struct ChargeSettings {
    wind_up: i32,
    jitter: i32,
    lock: i32,
    lunge: i32,
    path_half: f64,
    crash_radius: f64,
    crash_height: f64,
    damage: f32,
    crash_damage: f32,
    crash_edge_damage: f32,
    max_lunge: f64,
    range: f64,
}

impl ChargeSettings {
    fn load(name: &str, section: &str, d: &ChargeDefaults) -> Self {
        let values = config::current(name);
        let ticks = |key: &str, default: f64, lo: f64, hi: f64| {
            (values.ranged(&format!("{section}.{key}"), default, lo, hi) * 20.0).round() as i32
        };
        Self {
            wind_up: ticks("wind_up_seconds", d.wind_up, 0.0, 20.0).max(1),
            jitter: ticks("jitter_seconds", d.jitter, 0.0, 10.0),
            lock: ticks("lock_seconds", d.lock, 0.0, 10.0),
            lunge: ticks("lunge_seconds", d.lunge, 0.05, 10.0).max(1),
            path_half: values.ranged(&format!("{section}.path_half_width"), d.path_half, 0.1, 10.0),
            crash_radius: values.ranged(&format!("{section}.crash_radius"), d.crash_radius, 0.5, 20.0),
            crash_height: values.ranged(&format!("{section}.crash_height"), 2.0, 0.0, 10.0),
            damage: values.ranged(&format!("{section}.damage"), d.damage, 0.0, 200.0) as f32,
            crash_damage: values.ranged(&format!("{section}.crash_damage"), d.crash_damage, 0.0, 200.0)
                as f32,
            crash_edge_damage: values.ranged(
                &format!("{section}.crash_edge_damage"),
                d.crash_edge_damage,
                0.0,
                200.0,
            ) as f32,
            max_lunge: values.ranged(&format!("{section}.max_lunge"), d.max_lunge, 1.0, 60.0),
            range: values.ranged(&format!("{section}.range"), d.range, 1.0, 100.0),
        }
    }
}

pub struct Charge {
    from: [f64; 3],
    to: [f64; 3],
    target: u32,
    left: i32,
    step: i32,
    tick: i32,
    settings: ChargeSettings,
    style: Style,
    cue: Playing,
    hit: Vec<u32>,
}

impl Charge {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        target: u32,
        name: &str,
        section: &str,
        defaults: &ChargeDefaults,
        style: Style,
    ) -> Option<Self> {
        let settings = ChargeSettings::load(name, section, defaults);
        let from = cx.position()?;
        let aim = cx.aim_at(Some(target), settings.range)?;
        let to = lunge_spot(cx, from, aim, &settings)?;
        let total = settings.wind_up + (rng.unit() * settings.jitter as f64).round() as i32;
        if let Some(eyes) = cx.eyes() {
            fx::sound(cx.host, cx.level, style.impact_sound, eyes, 2.5, 0.6);
        }
        Some(Self {
            from,
            to,
            target,
            left: total,
            step: 0,
            tick: 0,
            settings,
            style,
            cue: Playing::new(style.cue),
            hit: Vec::new(),
        })
    }

    /// A line on the ground along the path, red at the crash ring when locked.
    fn draw(&mut self, cx: &mut Ctx<'_>, warning: bool) {
        let Some(particles) = fx::particles() else {
            return;
        };
        let color = if warning {
            self.style.warn
        } else {
            self.style.ground
        };
        let ground = [
            self.from[0],
            self.from[1] + 0.1,
            self.from[2],
        ];
        let end = [self.to[0], self.to[1] + 0.1, self.to[2]];
        let path = fx::line(ground, end, 16);
        paint(cx.host, cx.level, color, &path, 10, self.tick);
        let crash = fx::ring(
            end,
            self.settings.crash_radius,
            ((self.settings.crash_radius * 4.0) as usize).clamp(14, 28),
            self.tick as f64 * 0.05,
        );
        paint(cx.host, cx.level, color, &crash, 12, self.tick);
        let inner = fx::ring(end, self.settings.crash_radius * 0.5, 12, -self.tick as f64 * 0.08);
        paint(cx.host, cx.level, particles.soul_fire_flame, &inner, 6, self.tick);
    }

    fn aim(&mut self, cx: &mut Ctx<'_>) {
        if let Some(aim) = cx.aim_at(Some(self.target), self.settings.range)
            && let Some(to) = lunge_spot(cx, self.from, aim, &self.settings)
        {
            self.to = to;
        }
    }

    fn dash(&mut self, cx: &mut Ctx<'_>) {
        let p = (self.step + 1) as f64 / self.settings.lunge as f64;
        let at = [
            self.from[0] + (self.to[0] - self.from[0]) * p,
            self.from[1] + (self.to[1] - self.from[1]) * p,
            self.from[2] + (self.to[2] - self.from[2]) * p,
        ];
        cx.entity.teleport_to(cx.host, at, None);
        break_path(cx, at);
        if let Some(particles) = fx::particles() {
            fx::burst(cx.host, cx.level, particles.large_smoke, at, [0.7; 3], 0.05, 8);
            let trail = fx::line(self.from, at, 8);
            fx::points(cx.host, cx.level, self.style.ground, &trail);
        }
        for entity in cx.victims(self.settings.path_half + 2.0) {
            let id = entity.id();
            if self.hit.contains(&id) {
                continue;
            }
            let Some(pos) = entity.position(&*cx.host) else {
                continue;
            };
            if segment_distance(self.from, self.to, pos) > self.settings.path_half
                || pos[1] > self.to[1] + 2.5
                || pos[1] < self.to[1] - 1.0
            {
                continue;
            }
            if let Some(slot) = guarding_against(&*cx.host, entity, self.from, self.style.kind) {
                block(cx.host, cx.level, entity, slot, self.settings.damage);
                self.hit.push(id);
                continue;
            }
            if self.style.kind.hurt(
                cx.host,
                entity,
                self.settings.damage,
                Some(cx.entity),
                Some(cx.entity),
            ) {
                self.hit.push(id);
            }
        }
        if self.step + 1 >= self.settings.lunge {
            cx.entity.teleport_to(cx.host, self.to, None);
            self.crash(cx);
        } else {
            self.step += 1;
        }
    }

    fn crash(&mut self, cx: &mut Ctx<'_>) {
        for entity in cx.victims(self.settings.crash_radius + 2.0) {
            let Some(pos) = entity.position(&*cx.host) else {
                continue;
            };
            let horizontal =
                ((pos[0] - self.to[0]).powi(2) + (pos[2] - self.to[2]).powi(2)).sqrt();
            if horizontal > self.settings.crash_radius
                || pos[1] > self.to[1] + self.settings.crash_height
                || pos[1] < self.to[1] - 1.0
            {
                continue;
            }
            let t = (horizontal / self.settings.crash_radius).clamp(0.0, 1.0);
            let damage = self.settings.crash_damage as f64
                * (1.0 - t)
                + self.settings.crash_edge_damage as f64 * t;
            if let Some(slot) = guarding_against(&*cx.host, entity, self.to, self.style.kind) {
                block(cx.host, cx.level, entity, slot, damage as f32);
                continue;
            }
            self.style.kind.hurt(
                cx.host,
                entity,
                damage as f32,
                Some(cx.entity),
                Some(cx.entity),
            );
        }
        if let Some(particles) = fx::particles() {
            fx::burst(cx.host, cx.level, self.style.air, self.to, [1.4; 3], 0.08, 45);
            fx::burst(cx.host, cx.level, particles.large_smoke, self.to, [1.6; 3], 0.08, 40);
            fx::burst(cx.host, cx.level, particles.explosion, self.to, [1.0; 3], 0.0, 2);
        }
        fx::sound(
            cx.host,
            cx.level,
            self.style.impact_sound,
            self.to,
            4.0,
            0.6,
        );
    }
}

impl Attack for Charge {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        if self.left > 0 {
            if self.left > self.settings.lock {
                self.aim(cx);
            }
            self.draw(cx, self.left <= self.settings.lock);
            self.left -= 1;
            if self.left == self.settings.lock {
                if let Some(at) = cx.eyes() {
                    fx::sound(cx.host, cx.level, self.style.impact_sound, at, 3.0, 0.5);
                }
            }
            return Progress::Running;
        }
        self.dash(cx);
        if self.step + 1 >= self.settings.lunge {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}

/// Where a lunge ends: at the target, a little past it, never farther than `max_lunge`.
fn lunge_spot(
    cx: &Ctx<'_>,
    from: [f64; 3],
    aim: [f64; 3],
    settings: &ChargeSettings,
) -> Option<[f64; 3]> {
    let dx = aim[0] - from[0];
    let dz = aim[2] - from[2];
    let len = (dx * dx + dz * dz).sqrt();
    if len < 0.5 {
        return None;
    }
    let reach = (len + 3.0).min(settings.max_lunge);
    let at = [from[0] + dx / len * reach, from[1], from[2] + dz / len * reach];
    Some(cx.ground_below(at, 3.0, 12.0).unwrap_or(at))
}

/// Ground distance from `p` to the segment `a`-`b` (the charge path's half width).
fn segment_distance(a: [f64; 3], b: [f64; 3], p: [f64; 3]) -> f64 {
    let abx = b[0] - a[0];
    let abz = b[2] - a[2];
    let len2 = abx * abx + abz * abz;
    if len2 <= 1e-9 {
        return ((p[0] - a[0]).powi(2) + (p[2] - a[2]).powi(2)).sqrt();
    }
    let t = (((p[0] - a[0]) * abx + (p[2] - a[2]) * abz) / len2).clamp(0.0, 1.0);
    let x = a[0] + abx * t;
    let z = a[2] + abz * t;
    ((p[0] - x).powi(2) + (p[2] - z).powi(2)).sqrt()
}

// ---------------------------------------------------------------------------------------------
// Burst: a ring charged around the boss, then an edge that expands outward (jump over it).

pub struct BurstDefaults {
    pub charge: f64,
    pub radius: f64,
    pub speed: f64,
    pub band: f64,
    pub height: f64,
    pub damage: f64,
}

impl Default for BurstDefaults {
    fn default() -> Self {
        Self {
            charge: 1.4,
            radius: 12.0,
            speed: 0.7,
            band: 0.75,
            height: 1.2,
            damage: 8.0,
        }
    }
}

pub fn burst_config(section: &str, d: &BurstDefaults) -> String {
    format!(
        "\n[{section}]\n\
         # Seconds it charges; the ring turns orange for the last half second.\n\
         charge_seconds = {}\n\
         # The edge's reach, its speed in blocks per tick, and the band that hurts.\n\
         radius = {}\n\
         speed = {}\n\
         band = {}\n\
         # How high above the ground the edge still hits: jump over it.\n\
         height = {}\n\
         # Damage each target the edge passes takes once.\n\
         damage = {}\n",
        d.charge, d.radius, d.speed, d.band, d.height, d.damage
    )
}

struct BurstSettings {
    charge: i32,
    radius: f64,
    speed: f64,
    band: f64,
    height: f64,
    damage: f32,
}

impl BurstSettings {
    fn load(name: &str, section: &str, d: &BurstDefaults) -> Self {
        let values = config::current(name);
        Self {
            charge: ((values.ranged(
                &format!("{section}.charge_seconds"),
                d.charge,
                0.0,
                20.0,
            ) * 20.0)
                .round() as i32)
                .max(1),
            radius: values.ranged(&format!("{section}.radius"), d.radius, 1.0, 64.0),
            speed: values.ranged(&format!("{section}.speed"), d.speed, 0.05, 10.0),
            band: values.ranged(&format!("{section}.band"), d.band, 0.0, 8.0),
            height: values.ranged(&format!("{section}.height"), d.height, 0.0, 8.0),
            damage: values.ranged(&format!("{section}.damage"), d.damage, 0.0, 200.0) as f32,
        }
    }
}

pub struct Burst {
    at: [f64; 3],
    tick: i32,
    settings: BurstSettings,
    style: Style,
    cue: Playing,
    hit: Vec<u32>,
    /// Its hovering display prop (the boss's icon), if the style carries one.
    prop: Option<u32>,
}

const BURST_LOCK: i32 = 10;

impl Burst {
    pub fn start(
        cx: &mut Ctx<'_>,
        name: &str,
        section: &str,
        defaults: &BurstDefaults,
        style: Style,
    ) -> Option<Self> {
        let at = cx.position()?;
        let prop = if style.icon.is_empty() {
            None
        } else {
            let nbt = fx::item_display(style.icon, 1.8, style.glow, 1);
            fx::summon_helper(
                cx.host,
                cx.dimension,
                "minecraft:item_display",
                [at[0], at[1] + 2.4, at[2]],
                nbt,
            )
        };
        if let Some(eyes) = cx.eyes() {
            fx::sound(cx.host, cx.level, style.impact_sound, eyes, 3.0, 0.6);
        }
        Some(Self {
            at,
            tick: 0,
            settings: BurstSettings::load(name, section, defaults),
            style,
            cue: Playing::new(style.cue),
            hit: Vec::new(),
            prop,
        })
    }

    fn charge(&mut self, cx: &mut Ctx<'_>) {
        let Some(particles) = fx::particles() else {
            return;
        };
        let at = self.at;
        let locked = self.tick + BURST_LOCK >= self.settings.charge;
        let ring = fx::ring(
            lift(at, 0.1),
            self.settings.radius,
            ((self.settings.radius * 4.0) as usize).clamp(16, 28),
            self.tick as f64 * 0.03,
        );
        paint(
            cx.host,
            cx.level,
            if locked {
                self.style.warn
            } else {
                self.style.ground
            },
            &ring,
            14,
            self.tick,
        );
        let left = 1.0 - self.tick as f64 / self.settings.charge as f64;
        if left > 0.2 {
            let inner = fx::ring(lift(at, 0.4), self.settings.radius * left, 12, -self.tick as f64 * 0.1);
            paint(cx.host, cx.level, particles.soul_fire_flame, &inner, 6, self.tick);
        }
    }

    fn edge(&mut self, cx: &mut Ctx<'_>) -> Progress {
        let Some(particles) = fx::particles() else {
            return Progress::Done;
        };
        let step = self.tick - self.settings.charge;
        let radius = step as f64 * self.settings.speed;
        if radius > self.settings.radius {
            return Progress::Done;
        }
        if step > 0 {
            let n = ((radius * 3.0) as usize).clamp(10, 24);
            for (layer, height) in [0.2, 0.7, 1.2].into_iter().enumerate() {
                let ring = fx::ring(lift(self.at, height), radius, n, step as f64 * 0.15);
                paint(
                    cx.host,
                    cx.level,
                    if height < 0.5 {
                        self.style.ground
                    } else {
                        particles.soul
                    },
                    &ring,
                    8,
                    step + layer as i32 * 5,
                );
            }
        }
        for entity in cx.victims(self.settings.radius + self.settings.band + 2.0) {
            let id = entity.id();
            if self.hit.contains(&id) {
                continue;
            }
            let Some(pos) = entity.position(&*cx.host) else {
                continue;
            };
            let horizontal =
                ((pos[0] - self.at[0]).powi(2) + (pos[2] - self.at[2]).powi(2)).sqrt();
            if (horizontal - radius).abs() > self.settings.band
                || pos[1] > self.at[1] + self.settings.height
                || pos[1] < self.at[1] - 1.0
            {
                continue;
            }
            if self.style.kind.hurt(
                cx.host,
                entity,
                self.settings.damage,
                Some(cx.entity),
                Some(cx.entity),
            ) {
                self.hit.push(id);
                fx::burst(cx.host, cx.level, self.style.air, pos, [0.4; 3], 0.05, 8);
            }
        }
        self.tick += 1;
        Progress::Running
    }
}

impl Attack for Burst {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        if self.tick < self.settings.charge {
            self.charge(cx);
            if let Some(id) = self.prop {
                let lift = (self.tick as f64 / self.settings.charge.max(1) as f64).min(1.0) * 1.2;
                let at = [self.at[0], self.at[1] + 2.4 + lift, self.at[2]];
                if let Some(display) = cx.host.entity(id) {
                    display.teleport_to(cx.host, at, Some([self.tick as f32 * 36.0, 0.0]));
                }
            }
            return Progress::Running;
        }
        if self.tick == self.settings.charge {
            if let Some(id) = self.prop.take() {
                fx::discard_helper(cx.host, id);
                fx::burst(cx.host, cx.level, self.style.air, self.at, [1.2; 3], 0.1, 30);
            }
            if let Some(eyes) = cx.eyes() {
                fx::sound(cx.host, cx.level, self.style.impact_sound, eyes, 4.0, 0.6);
            }
        }
        self.edge(cx)
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(id) = self.prop.take() {
            fx::discard_helper(host, id);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Rain: marked spots, a fall, an impact; several waves that re-aim at the target.

pub struct RainDefaults {
    pub waves: f64,
    pub per_wave: f64,
    pub spread: f64,
    pub interval: f64,
    pub fall: f64,
    pub warn: f64,
    pub radius: f64,
    pub damage: f64,
    pub height: f64,
    pub scale: f32,
    pub range: f64,
}

impl Default for RainDefaults {
    fn default() -> Self {
        Self {
            waves: 3.0,
            per_wave: 1.0,
            spread: 5.0,
            interval: 1.0,
            fall: 1.2,
            warn: 0.5,
            radius: 2.0,
            damage: 6.0,
            height: 24.0,
            scale: 1.0,
            range: 40.0,
        }
    }
}

pub fn rain_config(section: &str, d: &RainDefaults) -> String {
    format!(
        "\n[{section}]\n\
         # How many waves, and spots marked around the target in each.\n\
         waves = {}\n\
         per_wave = {}\n\
         # How far around the target the spots may land, in blocks.\n\
         spread = {}\n\
         # Seconds between waves.\n\
         interval_seconds = {}\n\
         # Seconds each projectile takes to fall (the telegraph), and how long before impact\n\
         # its ring turns orange.\n\
         fall_seconds = {}\n\
         warn_seconds = {}\n\
         # Each impact's radius, exactly its zone, and its damage.\n\
         radius = {}\n\
         damage = {}\n\
         drop_height = {}\n\
         scale = {}\n\
         range = {}\n",
        d.waves,
        d.per_wave,
        d.spread,
        d.interval,
        d.fall,
        d.warn,
        d.radius,
        d.damage,
        d.height,
        d.scale,
        d.range
    )
}

struct RainSettings {
    waves: i32,
    per_wave: i32,
    spread: f64,
    interval: i32,
    fall: i32,
    warn: i32,
    radius: f64,
    damage: f32,
    height: f64,
    scale: f32,
    range: f64,
}

impl RainSettings {
    fn load(name: &str, section: &str, d: &RainDefaults) -> Self {
        let values = config::current(name);
        let ticks = |key: &str, default: f64, lo: f64, hi: f64| {
            (values.ranged(&format!("{section}.{key}"), default, lo, hi) * 20.0).round() as i32
        };
        Self {
            waves: values.count(&format!("{section}.waves"), d.waves as usize, 1, 40) as i32,
            per_wave: values.count(&format!("{section}.per_wave"), d.per_wave as usize, 1, 20) as i32,
            spread: values.ranged(&format!("{section}.spread"), d.spread, 0.5, 40.0),
            interval: ticks("interval_seconds", d.interval, 0.05, 20.0).max(1),
            fall: ticks("fall_seconds", d.fall, 0.05, 20.0).max(1),
            warn: ticks("warn_seconds", d.warn, 0.0, 10.0),
            radius: values.ranged(&format!("{section}.radius"), d.radius, 0.5, 20.0),
            damage: values.ranged(&format!("{section}.damage"), d.damage, 0.0, 200.0) as f32,
            height: values.ranged(&format!("{section}.drop_height"), d.height, 1.0, 120.0),
            scale: values.ranged(&format!("{section}.scale"), d.scale as f64, 0.1, 20.0) as f32,
            range: values.ranged(&format!("{section}.range"), d.range, 1.0, 100.0),
        }
    }
}

struct Shot {
    spot: [f64; 3],
    left: i32,
    display: Option<u32>,
}

pub struct Rain {
    target: u32,
    waves: i32,
    next: i32,
    shots: Vec<Shot>,
    settings: RainSettings,
    style: Style,
    cue: Playing,
    tick: i32,
    /// Where a blockable volley was loosed from (the boss's position at the start); None for
    /// falling or area rain, which a shield cannot stop.
    shield: Option<[f64; 3]>,
}

impl Rain {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        target: u32,
        name: &str,
        section: &str,
        defaults: &RainDefaults,
        style: Style,
    ) -> Option<Self> {
        let settings = RainSettings::load(name, section, defaults);
        let _ = cx.aim_at(Some(target), settings.range)?;
        if let Some(eyes) = cx.eyes() {
            fx::sound(cx.host, cx.level, style.impact_sound, eyes, 2.5, 0.6);
        }
        let mut rain = Self {
            target,
            waves: settings.waves,
            next: 0,
            shots: Vec::new(),
            settings,
            style,
            cue: Playing::new(style.cue),
            tick: 0,
            shield: None,
        };
        rain.wave(cx, rng);
        Some(rain)
    }

    /// A volley loosed from the boss's bow or crossbow: a raised shield facing the launch
    /// point stops it.
    pub fn start_shielded(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        target: u32,
        name: &str,
        section: &str,
        defaults: &RainDefaults,
        style: Style,
    ) -> Option<Self> {
        let launch = cx.position();
        let mut rain = Self::start(cx, rng, target, name, section, defaults, style)?;
        rain.shield = launch;
        Some(rain)
    }

    fn wave(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let Some(aim) = cx.aim_at(Some(self.target), self.settings.range) else {
            return;
        };
        for _ in 0..self.settings.per_wave {
            let angle = rng.unit() * std::f64::consts::TAU;
            let distance = rng.unit() * self.settings.spread;
            let spot = [
                aim[0] + angle.cos() * distance,
                aim[1],
                aim[2] + angle.sin() * distance,
            ];
            let spot = cx.ground_below(spot, 2.0, 6.0).unwrap_or(spot);
            let display = if self.style.icon.is_empty() {
                None
            } else {
                let nbt = fx::item_display(self.style.icon, self.settings.scale, self.style.glow, 2);
                fx::summon_helper(
                    cx.host,
                    cx.dimension,
                    "minecraft:item_display",
                    [spot[0], spot[1] + self.settings.height, spot[2]],
                    nbt,
                )
            };
            self.shots.push(Shot {
                spot,
                left: self.settings.fall,
                display,
            });
        }
        if let Some(eyes) = cx.eyes() {
            fx::sound(cx.host, cx.level, self.style.impact_sound, eyes, 2.0, 0.7);
        }
        self.waves -= 1;
        self.next = self.settings.interval;
    }

    fn draw(&self, cx: &mut Ctx<'_>) {
        let Some(particles) = fx::particles() else {
            return;
        };
        let count = self.shots.len().max(1) as usize;
        // A shared budget across every shot in the air keeps a wave from multiplying host calls.
        let ring_budget = (18 / count).max(2);
        let column_budget = (6 / count).max(1);
        for (index, shot) in self.shots.iter().enumerate() {
            let warning = shot.left <= self.settings.warn;
            let ring = fx::ring(
                [shot.spot[0], shot.spot[1] + 0.05, shot.spot[2]],
                self.settings.radius,
                ((self.settings.radius * 4.0) as usize).clamp(8, 14),
                self.tick as f64 * 0.04,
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
                ring_budget,
                self.tick + index as i32 * 3,
            );
            let column = fx::line(
                [shot.spot[0], shot.spot[1] + 0.2, shot.spot[2]],
                [
                    shot.spot[0],
                    shot.spot[1] + self.settings.height,
                    shot.spot[2],
                ],
                4,
            );
            paint(
                cx.host,
                cx.level,
                particles.smoke,
                &column,
                column_budget,
                self.tick + index as i32 * 2,
            );
        }
    }

    fn land(&mut self, cx: &mut Ctx<'_>, index: usize) {
        let Some(shot) = self.shots.get(index) else {
            return;
        };
        let spot = shot.spot;
        for entity in cx.victims(self.settings.radius + 2.0) {
            let Some(pos) = entity.position(&*cx.host) else {
                continue;
            };
            let horizontal = ((pos[0] - spot[0]).powi(2) + (pos[2] - spot[2]).powi(2)).sqrt();
            if horizontal > self.settings.radius
                || pos[1] > spot[1] + 1.5
                || pos[1] < spot[1] - 1.0
            {
                continue;
            }
            if let Some(from) = self.shield
                && let Some(slot) = guarding_against(&*cx.host, entity, from, self.style.kind)
            {
                block(cx.host, cx.level, entity, slot, self.settings.damage);
                continue;
            }
            self.style.kind.hurt(
                cx.host,
                entity,
                self.settings.damage,
                Some(cx.entity),
                Some(cx.entity),
            );
        }
        if let Some(particles) = fx::particles() {
            fx::burst(cx.host, cx.level, self.style.air, spot, [0.8; 3], 0.08, 25);
            fx::burst(cx.host, cx.level, particles.large_smoke, spot, [0.8; 3], 0.08, 20);
        }
        fx::sound(
            cx.host,
            cx.level,
            self.style.impact_sound,
            spot,
            2.5,
            0.8,
        );
    }
}

impl Attack for Rain {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        if self.waves > 0 {
            self.next -= 1;
            if self.next <= 0 {
                self.wave(cx, rng);
            }
        }
        self.draw(cx);
        let mut landed = Vec::new();
        for (index, shot) in self.shots.iter_mut().enumerate() {
            shot.left -= 1;
            if let Some(id) = shot.display {
                let left = (shot.left as f64 / self.settings.fall as f64).max(0.0);
                let at = [
                    shot.spot[0],
                    shot.spot[1] + self.settings.height * left,
                    shot.spot[2],
                ];
                if let Some(display) = cx.host.entity(id) {
                    display.teleport_to(cx.host, at, Some([self.tick as f32 * 8.0, 0.0]));
                }
            }
            if shot.left <= 0 {
                landed.push(index);
            }
        }
        for index in landed.into_iter().rev() {
            self.land(cx, index);
            let shot = self.shots.remove(index);
            if let Some(id) = shot.display {
                fx::discard_helper(cx.host, id);
            }
        }
        if self.waves <= 0 && self.shots.is_empty() {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for shot in self.shots.drain(..) {
            if let Some(id) = shot.display {
                fx::discard_helper(host, id);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Sweep: a telegraphed ring, then a full circle of blows; a short combo.

pub struct SweepDefaults {
    pub hits: f64,
    pub radius: f64,
    pub damage: f64,
    pub ground: f64,
    pub wind_up: f64,
    pub gap: f64,
    pub warn: f64,
}

impl Default for SweepDefaults {
    fn default() -> Self {
        Self {
            hits: 2.0,
            radius: 4.5,
            damage: 10.0,
            ground: 2.0,
            wind_up: 0.8,
            gap: 0.5,
            warn: 0.35,
        }
    }
}

pub fn sweep_config(section: &str, d: &SweepDefaults) -> String {
    format!(
        "\n[{section}]\n\
         # How many blows in the combo.\n\
         hits = {}\n\
         # Each blow's radius and damage.\n\
         radius = {}\n\
         damage = {}\n\
         # How high above the ground it still hits.\n\
         ground_height = {}\n\
         # Seconds of wind-up per blow, the gap between blows, and how long the ring is orange\n\
         # before a blow.\n\
         wind_up_seconds = {}\n\
         gap_seconds = {}\n\
         warn_seconds = {}\n",
        d.hits, d.radius, d.damage, d.ground, d.wind_up, d.gap, d.warn
    )
}

struct SweepSettings {
    hits: i32,
    radius: f64,
    damage: f32,
    ground: f64,
    wind_up: i32,
    gap: i32,
    warn: i32,
}

impl SweepSettings {
    fn load(name: &str, section: &str, d: &SweepDefaults) -> Self {
        let values = config::current(name);
        let ticks = |key: &str, default: f64, lo: f64, hi: f64| {
            (values.ranged(&format!("{section}.{key}"), default, lo, hi) * 20.0).round() as i32
        };
        Self {
            hits: values.count(&format!("{section}.hits"), d.hits as usize, 1, 10) as i32,
            radius: values.ranged(&format!("{section}.radius"), d.radius, 0.5, 20.0),
            damage: values.ranged(&format!("{section}.damage"), d.damage, 0.0, 200.0) as f32,
            ground: values.ranged(&format!("{section}.ground_height"), d.ground, 0.0, 10.0),
            wind_up: ticks("wind_up_seconds", d.wind_up, 0.0, 10.0).max(1),
            gap: ticks("gap_seconds", d.gap, 0.0, 10.0),
            warn: ticks("warn_seconds", d.warn, 0.0, 10.0),
        }
    }
}

pub struct Sweep {
    left: i32,
    hits_left: i32,
    gap: i32,
    tick: i32,
    settings: SweepSettings,
    style: Style,
    cue: Playing,
}

impl Sweep {
    pub fn start(
        cx: &mut Ctx<'_>,
        name: &str,
        section: &str,
        defaults: &SweepDefaults,
        style: Style,
    ) -> Option<Self> {
        let settings = SweepSettings::load(name, section, defaults);
        if let Some(eyes) = cx.eyes() {
            fx::sound(cx.host, cx.level, style.impact_sound, eyes, 2.5, 0.6);
        }
        Some(Self {
            left: settings.wind_up,
            hits_left: settings.hits,
            gap: 0,
            tick: 0,
            settings,
            style,
            cue: Playing::new(style.cue),
        })
    }

    fn draw(&self, cx: &mut Ctx<'_>) {
        let Some(particles) = fx::particles() else {
            return;
        };
        let Some(at) = cx.position() else {
            return;
        };
        let warning = self.left <= self.settings.warn;
        let ring = fx::ring(
            [at[0], at[1] + 0.1, at[2]],
            self.settings.radius,
            ((self.settings.radius * 4.0) as usize).clamp(12, 24),
            self.tick as f64 * 0.05,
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
            14,
            self.tick,
        );
        let inner = fx::ring(
            [at[0], at[1] + 0.4, at[2]],
            self.settings.radius * 0.6,
            8,
            -self.tick as f64 * 0.1,
        );
        paint(cx.host, cx.level, particles.soul_fire_flame, &inner, 6, self.tick);
    }

    fn blow(&self, cx: &mut Ctx<'_>) {
        let Some(at) = cx.position() else {
            return;
        };
        for entity in cx.victims(self.settings.radius + 2.0) {
            let Some(pos) = entity.position(&*cx.host) else {
                continue;
            };
            let horizontal = ((pos[0] - at[0]).powi(2) + (pos[2] - at[2]).powi(2)).sqrt();
            if horizontal > self.settings.radius
                || pos[1] > at[1] + self.settings.ground
                || pos[1] < at[1] - 1.0
            {
                continue;
            }
            if let Some(slot) = guarding_against(&*cx.host, entity, at, self.style.kind) {
                block(cx.host, cx.level, entity, slot, self.settings.damage);
                continue;
            }
            self.style.kind.hurt(
                cx.host,
                entity,
                self.settings.damage,
                Some(cx.entity),
                Some(cx.entity),
            );
        }
        if let Some(particles) = fx::particles() {
            let ring = fx::ring([at[0], at[1] + 0.4, at[2]], self.settings.radius, 24, 0.0);
            fx::points(cx.host, cx.level, self.style.air, &ring);
            fx::burst(cx.host, cx.level, particles.soul, at, [1.0; 3], 0.05, 20);
        }
        fx::sound(cx.host, cx.level, self.style.impact_sound, at, 3.0, 0.7);
    }
}

impl Attack for Sweep {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        if self.hits_left <= 0 {
            return Progress::Done;
        }
        self.draw(cx);
        if self.gap > 0 {
            self.gap -= 1;
            return Progress::Running;
        }
        self.left -= 1;
        if self.left <= 0 {
            self.blow(cx);
            self.hits_left -= 1;
            self.left = self.settings.wind_up;
            self.gap = self.settings.gap;
            if self.hits_left <= 0 {
                return Progress::Done;
            }
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}

// ---------------------------------------------------------------------------------------------
// Leap: a marked landing spot, a jump, a slam.

pub struct LeapDefaults {
    pub wind_up: f64,
    pub jitter: f64,
    pub jump: f64,
    pub height: f64,
    pub radius: f64,
    pub damage: f64,
    pub ground: f64,
    pub range: f64,
}

impl Default for LeapDefaults {
    fn default() -> Self {
        Self {
            wind_up: 1.0,
            jitter: 0.4,
            jump: 0.6,
            height: 6.0,
            radius: 5.0,
            damage: 12.0,
            ground: 1.5,
            range: 24.0,
        }
    }
}

pub fn leap_config(section: &str, d: &LeapDefaults) -> String {
    format!(
        "\n[{section}]\n\
         # Seconds it crouches (and its upper jitter), before the leap.\n\
         wind_up_seconds = {}\n\
         jitter_seconds = {}\n\
         # Seconds in the air, and how high it goes.\n\
         jump_seconds = {}\n\
         jump_height = {}\n\
         # The landing ring, exactly its zone, and its damage.\n\
         radius = {}\n\
         damage = {}\n\
         ground_height = {}\n\
         range = {}\n",
        d.wind_up, d.jitter, d.jump, d.height, d.radius, d.damage, d.ground, d.range
    )
}

struct LeapSettings {
    wind_up: i32,
    jitter: i32,
    jump: i32,
    height: f64,
    radius: f64,
    damage: f32,
    ground: f64,
    range: f64,
}

impl LeapSettings {
    fn load(name: &str, section: &str, d: &LeapDefaults) -> Self {
        let values = config::current(name);
        let ticks = |key: &str, default: f64, lo: f64, hi: f64| {
            (values.ranged(&format!("{section}.{key}"), default, lo, hi) * 20.0).round() as i32
        };
        Self {
            wind_up: ticks("wind_up_seconds", d.wind_up, 0.0, 20.0).max(1),
            jitter: ticks("jitter_seconds", d.jitter, 0.0, 10.0),
            jump: ticks("jump_seconds", d.jump, 0.05, 10.0).max(1),
            height: values.ranged(&format!("{section}.jump_height"), d.height, 0.5, 30.0),
            radius: values.ranged(&format!("{section}.radius"), d.radius, 0.5, 20.0),
            damage: values.ranged(&format!("{section}.damage"), d.damage, 0.0, 200.0) as f32,
            ground: values.ranged(&format!("{section}.ground_height"), d.ground, 0.0, 10.0),
            range: values.ranged(&format!("{section}.range"), d.range, 1.0, 100.0),
        }
    }
}

pub struct Leap {
    from: [f64; 3],
    spot: [f64; 3],
    left: i32,
    step: i32,
    tick: i32,
    settings: LeapSettings,
    style: Style,
    cue: Playing,
}

impl Leap {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        target: u32,
        name: &str,
        section: &str,
        defaults: &LeapDefaults,
        style: Style,
    ) -> Option<Self> {
        let settings = LeapSettings::load(name, section, defaults);
        let from = cx.position()?;
        let aim = cx.aim_at(Some(target), settings.range)?;
        let spot = cx.ground_below(aim, 3.0, 14.0).unwrap_or(aim);
        let left = settings.wind_up + (rng.unit() * settings.jitter as f64).round() as i32;
        if let Some(eyes) = cx.eyes() {
            fx::sound(cx.host, cx.level, style.impact_sound, eyes, 2.5, 0.6);
        }
        Some(Self {
            from,
            spot,
            left,
            step: 0,
            tick: 0,
            settings,
            style,
            cue: Playing::new(style.cue),
        })
    }

    fn mark(&self, cx: &mut Ctx<'_>, warning: bool) {
        let Some(particles) = fx::particles() else {
            return;
        };
        let ring = fx::ring(
            [self.spot[0], self.spot[1] + 0.05, self.spot[2]],
            self.settings.radius,
            ((self.settings.radius * 4.0) as usize).clamp(12, 28),
            self.tick as f64 * 0.05,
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
            14,
            self.tick,
        );
        let inner = fx::ring(
            [self.spot[0], self.spot[1] + 0.3, self.spot[2]],
            self.settings.radius * 0.5,
            10,
            -self.tick as f64 * 0.1,
        );
        paint(cx.host, cx.level, particles.soul_fire_flame, &inner, 6, self.tick);
    }

    fn land(&self, cx: &mut Ctx<'_>) {
        for entity in cx.victims(self.settings.radius + 2.0) {
            let Some(pos) = entity.position(&*cx.host) else {
                continue;
            };
            let horizontal = ((pos[0] - self.spot[0]).powi(2) + (pos[2] - self.spot[2]).powi(2)).sqrt();
            if horizontal > self.settings.radius
                || pos[1] > self.spot[1] + self.settings.ground
                || pos[1] < self.spot[1] - 1.0
            {
                continue;
            }
            self.style.kind.hurt(
                cx.host,
                entity,
                self.settings.damage,
                Some(cx.entity),
                Some(cx.entity),
            );
        }
        if let Some(particles) = fx::particles() {
            fx::burst(cx.host, cx.level, self.style.air, self.spot, [1.5; 3], 0.08, 50);
            fx::burst(cx.host, cx.level, particles.large_smoke, self.spot, [1.8; 3], 0.08, 45);
            fx::burst(cx.host, cx.level, particles.explosion, self.spot, [1.0; 3], 0.0, 2);
        }
        fx::sound(
            cx.host,
            cx.level,
            self.style.impact_sound,
            self.spot,
            4.0,
            0.6,
        );
    }
}

impl Attack for Leap {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if let Some(eyes) = cx.eyes() {
            self.cue.tick(cx.host, cx.level, eyes);
        }
        if self.left > 0 {
            self.mark(cx, self.left <= 8);
            self.left -= 1;
            return Progress::Running;
        }
        let p = (self.step + 1) as f64 / self.settings.jump as f64;
        let at = [
            self.from[0] + (self.spot[0] - self.from[0]) * p,
            self.from[1]
                + (self.spot[1] - self.from[1]) * p
                + self.settings.height * (std::f64::consts::PI * p).sin(),
            self.from[2] + (self.spot[2] - self.from[2]) * p,
        ];
        cx.entity.teleport_to(cx.host, at, None);
        if let Some(particles) = fx::particles() {
            fx::burst(cx.host, cx.level, particles.smoke, at, [0.6; 3], 0.03, 6);
            let trail = fx::line(self.from, at, 12);
            fx::points(cx.host, cx.level, self.style.ground, &trail);
        }
        if self.step + 1 >= self.settings.jump {
            cx.entity.teleport_to(cx.host, self.spot, None);
            self.land(cx);
            return Progress::Done;
        }
        self.step += 1;
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}

// ---------------------------------------------------------------------------------------------
// Helpers for summoned adds.

/// The NBT of a summoned add: persistent and tagged as the mod's helper (an ally, never a boss,
/// and carrying no loot).
pub fn add_nbt() -> Compound {
    let Tag::Compound(nbt) = fx::compound(vec![
        ("PersistenceRequired", Tag::Byte(1)),
        ("Tags", Tag::List(vec![fx::string(crate::FX_TAG)])),
    ]) else {
        unreachable!()
    };
    nbt
}

/// Summons `count` helpers of `kind` in a ring around the boss, on the ground. Returns their ids.
pub fn summon_adds(cx: &mut Ctx<'_>, kind: &str, count: usize, radius: f64) -> Vec<u32> {
    let Some(at) = cx.position() else {
        return Vec::new();
    };
    let mut ids = Vec::new();
    for index in 0..count {
        let angle = index as f64 / count.max(1) as f64 * std::f64::consts::TAU;
        let spot = [
            at[0] + angle.cos() * radius,
            at[1],
            at[2] + angle.sin() * radius,
        ];
        let spot = cx.ground_below(spot, 4.0, 10.0).unwrap_or(spot);
        if let Some(id) = fx::summon_helper(cx.host, cx.dimension, kind, spot, add_nbt()) {
            ids.push(id);
        }
    }
    ids
}

/// Removes summoned adds.
pub fn discard(host: &mut dyn ServerHost, ids: &mut Vec<u32>) {
    for id in ids.drain(..) {
        fx::discard_helper(host, id);
    }
}
