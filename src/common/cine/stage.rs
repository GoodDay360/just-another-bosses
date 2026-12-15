//! The stage: effects that play out on their own over several ticks once a boss sets them off
//! (a shockwave rolling out, a fissure tearing open, rubble flung and falling, a vortex, a
//! column of light), so an attack fires its show and gets on with its fight.
//!
//! Every effect is cosmetic: an attack's hits are its own, never the stage's. Effects are ticked
//! once per server tick from `server_tick` after the bosses, within the tick's budget, and
//! capped in number; the oldest give way when a crowd of bosses floods it. Props they spawn are
//! helpers, removed when they end, by [`clear`] when the server stops, or by `fx::sweep`.
//!
//! Never hold [`STAGE`] across a host call: effects are taken out, ticked, and put back.
use std::sync::Mutex;

use mod_api::{LevelRef, ServerHost};

use super::budget::Tier;
use super::look::{self, Look};
use super::prop::{Body, Pose, Prop, Style};
use super::shape::{self, P};
use super::sound::{self, Playing, Score};
use crate::common::rng::Rng;

/// A running effect.
pub trait Effect: Send {
    /// One tick; false once it's over.
    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, dimension: &str, rng: &mut Rng)
    -> bool;
    /// It's cut short (the server stopping, the stage full): remove what it spawned.
    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}

struct Running {
    dimension: String,
    effect: Box<dyn Effect>,
}

static STAGE: Mutex<Vec<Running>> = Mutex::new(Vec::new());
static SEED: Mutex<u64> = Mutex::new(0x5EED);

/// How many effects may run at once, and how many of them may carry props (rubble).
const MAX_EFFECTS: usize = 220;
const MAX_DEBRIS: usize = 64;
/// Spike props (rising rock, ice, bone) on stage at once.
const MAX_SPIKES: usize = 64;

fn stage() -> std::sync::MutexGuard<'static, Vec<Running>> {
    STAGE.lock().unwrap_or_else(|p| p.into_inner())
}

/// Sets `effect` off in `dimension`. When the stage is full the oldest gives way.
pub fn play(host: &mut dyn ServerHost, dimension: &str, effect: impl Effect + 'static) {
    let evicted = {
        let mut stage = stage();
        let out = if stage.len() >= MAX_EFFECTS {
            Some(stage.remove(0))
        } else {
            None
        };
        stage.push(Running {
            dimension: dimension.to_owned(),
            effect: Box::new(effect),
        });
        out
    };
    if let Some(mut old) = evicted {
        old.effect.clean_up(host);
    }
}

/// [`play`], `delay` ticks from now.
pub fn later(host: &mut dyn ServerHost, dimension: &str, delay: i32, effect: impl Effect + 'static) {
    play(
        host,
        dimension,
        Delayed {
            left: delay,
            effect: Box::new(effect),
        },
    );
}

/// How many are running.
pub fn len() -> usize {
    stage().len()
}

/// One server tick of every effect.
pub fn tick(host: &mut dyn ServerHost) {
    let mut running = std::mem::take(&mut *stage());
    if running.is_empty() {
        return;
    }
    let mut rng = {
        let mut seed = SEED.lock().unwrap_or_else(|p| p.into_inner());
        *seed = seed.wrapping_add(0x9E37_79B9);
        Rng::new(*seed)
    };
    running.retain_mut(|r| {
        let Some(level) = host.level(&r.dimension) else {
            r.effect.clean_up(host);
            return false;
        };
        let more = r.effect.tick(host, level, &r.dimension, &mut rng);
        if !more {
            r.effect.clean_up(host);
        }
        more
    });
    let mut stage = stage();
    // Effects set off during the tick (an effect's own follow-ups) go after the old ones.
    let added = std::mem::take(&mut *stage);
    running.extend(added);
    *stage = running;
}

/// The server is stopping: every effect ends now and removes its props.
pub fn clear(host: &mut dyn ServerHost) {
    let running = std::mem::take(&mut *stage());
    for mut r in running {
        r.effect.clean_up(host);
    }
}

// --- The stock effects ---------------------------------------------------------------------

/// `effect`, after `left` ticks.
pub struct Delayed {
    pub left: i32,
    pub effect: Box<dyn Effect>,
}

impl Effect for Delayed {
    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, dimension: &str, rng: &mut Rng) -> bool {
        if self.left > 0 {
            self.left -= 1;
            return true;
        }
        self.effect.tick(host, level, dimension, rng)
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        self.effect.clean_up(host);
    }
}

/// A [`Score`] played at a fixed spot.
pub struct Sound {
    pub at: P,
    pub playing: Playing,
}

impl Sound {
    pub fn new(at: P, score: Score) -> Self {
        Self {
            at,
            playing: Playing::new(score),
        }
    }
}

impl Effect for Sound {
    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, _: &str, _: &mut Rng) -> bool {
        self.playing.tick(host, level, self.at)
    }
}

/// A ring rolling outward along the ground from `center`, from `from` to `to` blocks over
/// `ticks`, fast then slowing; drawn in `look`, with `trail` (dust, rubble bits) kicked up
/// behind its edge.
pub struct Shockwave {
    pub center: P,
    pub from: f64,
    pub to: f64,
    pub ticks: i32,
    pub look: Look,
    pub trail: Option<Look>,
    /// Ring points per block of radius.
    pub density: f64,
    pub t: i32,
}

impl Shockwave {
    pub fn new(center: P, to: f64, ticks: i32, look: Look) -> Self {
        Self {
            center,
            from: 0.5,
            to,
            ticks: ticks.max(1),
            look,
            trail: None,
            density: 3.0,
            t: 0,
        }
    }

    pub fn trail(self, trail: Look) -> Self {
        Self {
            trail: Some(trail),
            ..self
        }
    }
}

impl Effect for Shockwave {
    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, _: &str, rng: &mut Rng) -> bool {
        let k = shape::ease_out((self.t + 1) as f64 / self.ticks as f64);
        let r = self.from + (self.to - self.from) * k;
        let n = super::budget::points(Tier::Show, (r * std::f64::consts::TAU * self.density / 3.0) as usize + 8, 8);
        let ring = shape::ring(shape::up(self.center, 0.15), r, n, rng.unit());
        look::draw(host, level, &self.look, &ring, Tier::Show);
        if let Some(trail) = &self.trail {
            let back = shape::ring(shape::up(self.center, 0.2), (r - 0.6).max(0.2), (n / 3).max(4), rng.unit());
            look::draw(host, level, trail, &back, Tier::Ambient);
        }
        self.t += 1;
        self.t < self.ticks
    }
}

/// A column rising from `base` to `height` over `ticks`, then holding for `hold`: light from
/// the sky, a geyser of fire, a pillar of ash. Drawn as a stack of thin rings of `radius`.
pub struct Column {
    pub base: P,
    pub height: f64,
    pub radius: f64,
    pub ticks: i32,
    pub hold: i32,
    pub look: Look,
    pub t: i32,
}

impl Column {
    pub fn new(base: P, height: f64, radius: f64, ticks: i32, hold: i32, look: Look) -> Self {
        Self {
            base,
            height,
            radius,
            ticks: ticks.max(1),
            hold,
            look,
            t: 0,
        }
    }
}

impl Effect for Column {
    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, _: &str, rng: &mut Rng) -> bool {
        let k = shape::ease_out(((self.t + 1) as f64 / self.ticks as f64).min(1.0));
        let top = self.height * k;
        let rings = super::budget::points(Tier::Show, (top / 1.5) as usize + 1, 1);
        let per = ((self.radius * 5.0) as usize).clamp(3, 10);
        let mut points = Vec::with_capacity(rings * per);
        for i in 0..rings {
            let y = top * (i as f64 + rng.unit()) / rings as f64;
            points.extend(shape::ring(shape::up(self.base, y), self.radius, per, rng.unit() * 6.3));
        }
        look::draw(host, level, &self.look, &points, Tier::Show);
        self.t += 1;
        self.t < self.ticks + self.hold
    }
}

/// A crack tearing along `path` over `ticks` (its head drawn in `look`, the open crack behind it
/// in `glow` every other tick), then lingering `linger` ticks.
pub struct Fissure {
    pub path: Vec<P>,
    pub ticks: i32,
    pub linger: i32,
    pub look: Look,
    pub glow: Look,
    pub t: i32,
}

impl Effect for Fissure {
    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, _: &str, _: &mut Rng) -> bool {
        let n = self.path.len();
        if n == 0 {
            return false;
        }
        let k = ((self.t + 1) as f64 / self.ticks.max(1) as f64).min(1.0);
        let head = ((n as f64 * k).ceil() as usize).clamp(1, n);
        if self.t < self.ticks {
            let from = head.saturating_sub(2);
            look::draw(host, level, &self.look, &self.path[from..head], Tier::Show);
        }
        if self.t % 2 == 0 {
            look::draw(host, level, &self.glow, &self.path[..head], Tier::Ambient);
        }
        self.t += 1;
        self.t < self.ticks + self.linger
    }
}

/// Motes spiralling into (or out of) `center` over `ticks`: a gathering of power.
pub struct Vortex {
    pub center: P,
    pub radius: f64,
    pub height: f64,
    pub ticks: i32,
    pub arms: usize,
    pub inward: bool,
    pub look: Look,
    pub t: i32,
}

impl Effect for Vortex {
    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, _: &str, _: &mut Rng) -> bool {
        let k = (self.t as f64 / self.ticks.max(1) as f64).min(1.0);
        let reach = if self.inward { 1.0 - k } else { k };
        let r = (self.radius * reach).max(0.2);
        let spin = self.t as f64 * 0.45;
        let arms = super::budget::points(Tier::Show, self.arms, 2);
        let mut points = Vec::with_capacity(arms * 3);
        for a in 0..arms {
            let base = spin + a as f64 / arms as f64 * std::f64::consts::TAU;
            for j in 0..3 {
                let rr = r * (1.0 - j as f64 * 0.18);
                let ang = base - j as f64 * 0.35;
                let y = self.height * (1.0 - reach) + j as f64 * 0.15;
                points.push([
                    self.center[0] + rr * ang.cos(),
                    self.center[1] + y,
                    self.center[2] + rr * ang.sin(),
                ]);
            }
        }
        look::draw(host, level, &self.look, &points, Tier::Show);
        self.t += 1;
        self.t < self.ticks
    }
}

/// `look` falling from `height` over a disc of `radius` around `center`, `rate` spots a tick,
/// for `ticks`: ash, embers, snow, ink, sparks.
pub struct Rain {
    pub center: P,
    pub radius: f64,
    pub height: f64,
    pub rate: usize,
    pub ticks: i32,
    pub look: Look,
    pub t: i32,
}

impl Effect for Rain {
    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, _: &str, rng: &mut Rng) -> bool {
        let n = super::budget::points(Tier::Ambient, self.rate, 1);
        let points: Vec<P> = (0..n)
            .map(|_| shape::up(shape::in_disc(self.center, self.radius, rng), self.height * rng.unit()))
            .collect();
        look::draw(host, level, &self.look, &points, Tier::Ambient);
        self.t += 1;
        self.t < self.ticks
    }
}

/// A chunk of `block` flung from `from` with `velocity` (blocks a tick), tumbling under gravity
/// until it reaches `floor` (or `life` ticks pass), then breaking apart. A block display: the
/// client eases it between glides.
pub struct Debris {
    block: &'static str,
    prop: Option<Prop>,
    at: P,
    velocity: P,
    floor: f64,
    life: i32,
    size: f32,
    spin_axis: [f32; 3],
    angle: f32,
    t: i32,
}

/// Rubble falls by this much a tick, each tick.
const GRAVITY: f64 = 0.08;

impl Debris {
    /// Flings a chunk of `block` (`size` blocks across). Spawns nothing when the stage already
    /// carries its share of rubble.
    #[allow(clippy::too_many_arguments)]
    pub fn fling(
        host: &mut dyn ServerHost,
        dimension: &str,
        block: &'static str,
        from: P,
        velocity: P,
        floor: f64,
        size: f32,
        rng: &mut Rng,
    ) {
        let carried = DEBRIS_COUNT.load(std::sync::atomic::Ordering::Relaxed);
        if carried >= MAX_DEBRIS || !super::budget::spend(Tier::Show, 0) {
            return;
        }
        let axis = shape::norm([rng.range(-1.0, 1.0), rng.range(-0.3, 0.3), rng.range(-1.0, 1.0)]);
        let spin_axis = [axis[0] as f32, axis[1] as f32, axis[2] as f32];
        let pose = Pose::block_centred([size; 3]);
        let Some(prop) = Prop::spawn(host, dimension, Body::Block(block), from, [0.0, 0.0], pose, Style::plain().glide(3)) else {
            return;
        };
        DEBRIS_COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        play(
            host,
            dimension,
            Debris {
                block,
                prop: Some(prop),
                at: from,
                velocity,
                floor,
                life: 60,
                size,
                spin_axis,
                angle: 0.0,
                t: 0,
            },
        );
    }

    /// A burst of `n` chunks thrown up and out from `center`, landing back on `floor`.
    #[allow(clippy::too_many_arguments)]
    pub fn burst(
        host: &mut dyn ServerHost,
        dimension: &str,
        block: &'static str,
        center: P,
        n: usize,
        power: f64,
        size: f32,
        rng: &mut Rng,
    ) {
        let n = super::budget::points(Tier::Show, n, 1);
        for _ in 0..n {
            let a = rng.unit() * std::f64::consts::TAU;
            let out = power * rng.range(0.25, 0.6);
            let v = [a.cos() * out, power * rng.range(0.6, 1.1), a.sin() * out];
            let s = size * rng.range(0.6, 1.2) as f32;
            Self::fling(host, dimension, block, shape::up(center, 0.4), v, center[1], s, rng);
        }
    }
}

static DEBRIS_COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

impl Effect for Debris {
    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, _: &str, _: &mut Rng) -> bool {
        // Moves every other tick; the client eases between.
        self.t += 1;
        if self.t % 2 == 0 {
            for _ in 0..2 {
                self.at = shape::add(self.at, self.velocity);
                self.velocity[1] -= GRAVITY;
            }
            if let Some(prop) = &self.prop {
                prop.glide(host, self.at, None);
            }
        }
        if self.t % 6 == 3 {
            self.angle += 1.2;
            let pose = Pose::block_centred([self.size; 3]).turned(shape::quat(self.spin_axis, self.angle));
            if let Some(prop) = &mut self.prop {
                prop.pose(host, pose, 6, Tier::Ambient);
            }
        }
        let landed = self.velocity[1] < 0.0 && self.at[1] <= self.floor + 0.2;
        if landed || self.t >= self.life {
            look::puff(
                host,
                level,
                &Look::block(self.block).spread(0.3, 0.2, 0.3).speed(0.1).count(8),
                self.at,
                Tier::Ambient,
            );
            if landed {
                sound::play(host, level, "block.stone.break", self.at, 0.6, 0.6, Tier::Ambient);
            }
            return false;
        }
        true
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(prop) = self.prop.take() {
            prop.remove(host);
            DEBRIS_COUNT.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
        }
    }
}

/// A prop (spawned by the caller) left on stage: posed through `keys` (each `(ticks after the
/// last, pose)`), then removed `hold` ticks after the last. For a show piece an attack hands off.
pub struct Keyframed {
    pub prop: Option<Prop>,
    pub keys: Vec<(i32, Pose)>,
    pub hold: i32,
    pub next: usize,
    pub wait: i32,
    tries: u8,
}

impl Keyframed {
    pub fn new(prop: Prop, keys: Vec<(i32, Pose)>, hold: i32) -> Self {
        Self {
            prop: Some(prop),
            keys,
            hold,
            next: 0,
            // A display posed on the tick it's spawned snaps instead of easing.
            wait: 2,
            tries: 0,
        }
    }
}

impl Effect for Keyframed {
    fn tick(&mut self, host: &mut dyn ServerHost, _: LevelRef, _: &str, _: &mut Rng) -> bool {
        if self.wait > 0 {
            self.wait -= 1;
            return true;
        }
        let Some(&(ticks, pose)) = self.keys.get(self.next) else {
            return false;
        };
        if let Some(prop) = &mut self.prop
            && !prop.pose(host, pose, ticks, Tier::Show)
            && self.tries < 3
        {
            // The command pool is dry: try again next tick (a few times, then move on).
            self.tries += 1;
            return true;
        }
        self.tries = 0;
        self.next += 1;
        self.wait = if self.next == self.keys.len() {
            ticks + self.hold
        } else {
            ticks
        };
        true
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(prop) = self.prop.take() {
            prop.remove(host);
        }
    }
}

/// Spikes of `block` erupting from the ground at `points`: each grows from nothing to
/// `height` (and `width` across) over `rise` ticks, tilted a little at random, holds `hold`,
/// then sinks back over `sink` and is gone. Rock, ice, bone, crystal, roots.
pub struct Spikes {
    props: Vec<(Prop, Pose)>,
    rise: i32,
    hold: i32,
    sink: i32,
    t: i32,
}

static SPIKE_COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

impl Spikes {
    #[allow(clippy::too_many_arguments)]
    pub fn erupt(
        host: &mut dyn ServerHost,
        dimension: &str,
        block: &'static str,
        points: &[P],
        height: f32,
        width: f32,
        rise: i32,
        hold: i32,
        sink: i32,
        rng: &mut Rng,
    ) {
        use std::sync::atomic::Ordering;
        let mut props = Vec::new();
        for at in points {
            if SPIKE_COUNT.load(Ordering::Relaxed) >= MAX_SPIKES || !super::budget::spend(Tier::Show, 0) {
                break;
            }
            let lean = shape::quat(
                [rng.range(-1.0, 1.0) as f32, 0.0, rng.range(-1.0, 1.0) as f32],
                rng.range(0.05, 0.3) as f32,
            );
            let w = width * rng.range(0.75, 1.2) as f32;
            let h = height * rng.range(0.7, 1.15) as f32;
            let flat = Pose::block([w, 0.01, w]).turned(lean);
            let full = Pose::block([w, h, w]).turned(lean);
            let sunk = shape::up(*at, -0.3);
            if let Some(prop) = Prop::spawn(host, dimension, Body::Block(block), sunk, [rng.range(0.0, 360.0) as f32, 0.0], flat, Style::plain()) {
                SPIKE_COUNT.fetch_add(1, Ordering::Relaxed);
                props.push((prop, full));
            }
        }
        if !props.is_empty() {
            play(host, dimension, Spikes { props, rise: rise.max(1), hold, sink: sink.max(1), t: 0 });
        }
    }
}

impl Effect for Spikes {
    fn tick(&mut self, host: &mut dyn ServerHost, _: LevelRef, _: &str, _: &mut Rng) -> bool {
        // Wait a tick after the spawn: a display posed on its spawn tick snaps.
        if self.t == 1 {
            for (prop, full) in &mut self.props {
                prop.pose(host, *full, self.rise, Tier::Show);
            }
        }
        if self.t == 1 + self.rise + self.hold {
            for (prop, full) in &mut self.props {
                let flat = Pose { scale: [full.scale[0] * 0.6, 0.01, full.scale[2] * 0.6], ..*full };
                prop.pose(host, flat, self.sink, Tier::Ambient);
            }
        }
        self.t += 1;
        self.t < 2 + self.rise + self.hold + self.sink
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for (prop, _) in self.props.drain(..) {
            prop.remove(host);
            SPIKE_COUNT.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
        }
    }
}

/// A blade's arc: `look` swept around `center` at `radius` from `from` (flat direction) through
/// `sweep` radians over `ticks`, a trail of `trail` points behind its edge. A slash, a tail, a
/// scythe. Cosmetic: the attack hits its own shape.
pub struct Slash {
    pub center: P,
    pub radius: f64,
    pub from: [f64; 2],
    pub sweep: f64,
    pub ticks: i32,
    pub look: Look,
    /// Thickness: points across the blade from the centre out (1 draws only the edge).
    pub depth: usize,
    pub t: i32,
}

impl Effect for Slash {
    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, _: &str, _: &mut Rng) -> bool {
        let k0 = shape::ease_out(self.t as f64 / self.ticks.max(1) as f64);
        let k1 = shape::ease_out((self.t + 1) as f64 / self.ticks.max(1) as f64);
        let a0 = self.sweep * k0;
        let a1 = self.sweep * k1;
        let steps = ((a1 - a0).abs() * self.radius * 2.0) as usize + 3;
        let mut points = Vec::new();
        for i in 0..steps {
            let a = a0 + (a1 - a0) * i as f64 / (steps - 1) as f64;
            let dir = shape::turn(self.from, a);
            for d in 0..self.depth.max(1) {
                let r = self.radius * (1.0 - d as f64 * 0.18);
                points.push(shape::ahead(self.center, dir, r));
            }
        }
        let n = super::budget::points(Tier::Show, points.len(), 4);
        let step = (points.len() / n.max(1)).max(1);
        let thin: Vec<P> = points.into_iter().step_by(step).collect();
        look::draw(host, level, &self.look, &thin, Tier::Show);
        self.t += 1;
        self.t < self.ticks
    }
}

/// A beam from `from` to `to`, drawn for `ticks` with `look`, pulsing `width` wide.
pub struct Beam {
    pub from: P,
    pub to: P,
    pub ticks: i32,
    pub look: Look,
    pub density: f64,
    pub t: i32,
}

impl Effect for Beam {
    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, _: &str, rng: &mut Rng) -> bool {
        let n = super::budget::points(Tier::Show, (shape::len(shape::sub(self.to, self.from)) * self.density) as usize + 2, 2);
        let jitter = rng.unit() * 0.3;
        let points: Vec<P> = (0..n)
            .map(|i| shape::lerp(self.from, self.to, (i as f64 + jitter) / n as f64))
            .collect();
        look::draw(host, level, &self.look, &points, Tier::Show);
        self.t += 1;
        self.t < self.ticks
    }
}
