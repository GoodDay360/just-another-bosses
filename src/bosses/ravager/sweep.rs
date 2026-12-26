//! Horn Sweep: the Unyoked Ravager lowers its head and drags its tusks through a wide arc of
//! the arena, tearing up every floor tile it passes.
//!
//! A broad wedge in front of it is marked (road dust, pale road-bone locked) together with the
//! floor tiles inside it; it turns to track its target until the arc locks. On the sweep,
//! everyone caught in the wedge takes physical damage (blockable) and is thrown, and **every
//! marked tile shatters into a hazard pit** (`Shatterfloor`, brain). Then it drags its head
//! back up: the opening. Stand behind it, or get out of the wedge.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Debris, Shockwave};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::brain::{self, Pending, PitRequest};
use super::hit::{self, LOCK};
use super::REACH;

pub const CONFIG: &str = "\
[horn_sweep]
# Horn Sweep: a wide arc in front of it that tears up the floor tiles inside it (physical,
# blockable). Stand behind it or out of the wedge.
damage = 16.0
push = 1.2
lift = 0.35
# Arc radius and half-angle, in vanilla-humanoid units x bulk (2.8 x bulk, 80 degrees either way).
radius = 2.8
half_angle_degrees = 80
tile_half = 1.0
wind_up_ticks = 15
wind_up_jitter = 5
settle_ticks = 14
";

struct Settings {
    damage: f32,
    push: f64,
    lift: f64,
    radius: f64,
    half_angle: f64,
    tile_half: f64,
    wind: i32,
    jitter: i32,
    settle: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(super::NAME);
        Self {
            damage: v.ranged("horn_sweep.damage", 16.0, 0.0, 1000.0) as f32,
            push: v.ranged("horn_sweep.push", 1.2, 0.0, 10.0),
            lift: v.ranged("horn_sweep.lift", 0.35, 0.0, 4.0),
            radius: v.ranged("horn_sweep.radius", 2.8, 0.5, 10.0),
            half_angle: v.ranged("horn_sweep.half_angle_degrees", 80.0, 20.0, 160.0).to_radians(),
            tile_half: v.ranged("horn_sweep.tile_half", 1.0, 0.3, 4.0),
            wind: v.ranged("horn_sweep.wind_up_ticks", 15.0, 4.0, 200.0) as i32,
            jitter: v.ranged("horn_sweep.wind_up_jitter", 5.0, 0.0, 100.0) as i32,
            settle: v.ranged("horn_sweep.settle_ticks", 14.0, 2.0, 80.0) as i32,
        }
    }
}

const CUE: Score = &[
    hit(0, "entity.ravager.roar", 0.55, 3.8),
    roll(2, "entity.ravager.step", 0.55, 2.8, 3, 4, 0.05),
    hit(12, "item.goat_horn.sound.3", 0.55, 4.0),
];
const SWEEP: Score = &[
    hit(0, "entity.ravager.attack", 0.6, 3.8),
    hit(0, "item.trident.riptide_3", 0.65, 3.0),
    roll(2, "block.stone.break", 0.6, 3.0, 3, 3, -0.05),
];

enum Step {
    Wind {
        left: i32,
        dir: [f64; 2],
    },
    Settle {
        left: i32,
    },
}

pub struct HornSweep {
    settings: Settings,
    k: f64,
    me: P,
    focus: Option<u32>,
    enraged: bool,
    pending: Pending,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl HornSweep {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        pending: Pending,
        enraged: bool,
    ) -> Option<Self> {
        let me = cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let dir = shape::flat_dir(me, aim);
        let wind = tell::windup(rng, settings.wind, settings.jitter, 0.2).max(LOCK + 2);
        let mut sweep = Self {
            settings,
            k,
            me,
            focus,
            enraged,
            pending,
            step: Step::Wind { left: wind, dir },
            sound: Vec::new(),
            tick: 0,
        };
        sweep
            .sound
            .push((shape::up(me, 1.4 * k), Playing::new(CUE)));
        Some(sweep)
    }

    fn radius(&self) -> f64 {
        let boost = if self.enraged { 1.08 } else { 1.0 };
        self.settings.radius * self.k * boost
    }

    /// The floor tiles inside the arc, laid on two rings and a fan of angles.
    fn tiles(&self, dir: [f64; 2]) -> Vec<P> {
        let k = self.k;
        let radius = self.radius();
        let half = self.settings.half_angle;
        let base = dir[1].atan2(dir[0]);
        let mut tiles = Vec::new();
        for ring in [0.55, 1.0] {
            let r = radius * ring;
            for i in 0..5 {
                let a = base + half * (i as f64 / 4.0 * 2.0 - 1.0) * 0.85;
                let at = [self.me[0] + a.cos() * r, self.me[1], self.me[2] + a.sin() * r];
                if tiles
                    .iter()
                    .all(|t: &P| shape::flat_distance(*t, at) > self.settings.tile_half * k * 1.1)
                {
                    tiles.push(at);
                }
            }
        }
        tiles
    }

    fn arc_points(&self, dir: [f64; 2]) -> Vec<P> {
        let ground = shape::up(self.me, 0.12);
        let radius = self.radius();
        let mut pts = shape::wedge(ground, dir, radius, self.settings.half_angle * 2.0, 30);
        pts.extend(shape::arc(ground, radius * 0.58, dir, self.settings.half_angle * 2.0, 12));
        pts
    }

    fn inside(me: P, dir: [f64; 2], radius: f64, half: f64, at: P) -> bool {
        let dx = at[0] - me[0];
        let dz = at[2] - me[2];
        let d = (dx * dx + dz * dz).sqrt();
        if d > radius {
            return false;
        }
        if d < 0.05 {
            return true;
        }
        ((dx * dir[0] + dz * dir[1]) / d) >= half.cos()
    }

    fn sweep(&mut self, cx: &mut Ctx<'_>, dir: [f64; 2], rng: &mut Rng) {
        let k = self.k;
        let radius = self.radius();
        let blow = Blow::new(self.settings.damage, Kind::Physical)
            .push(self.settings.push, self.settings.lift);
        let mut hit_ids = Vec::new();
        for (entity, at) in strike::within(cx, self.me, radius, 2.6 * k) {
            if Self::inside(self.me, dir, radius, self.settings.half_angle, at)
                && !hit_ids.contains(&entity.id())
            {
                hit_ids.push(entity.id());
                strike::land(cx, entity, self.me, blow, None);
            }
        }
        let half = self.settings.tile_half * k;
        let tiles = self.tiles(dir);
        {
            let mut pending = brain::lock(&self.pending);
            for tile in &tiles {
                pending.push(PitRequest { at: *tile, half });
            }
        }
        impact::flash(cx.host, cx.level, shape::up(self.me, 0.6), 0xF2E3C8, Tier::Show);
        stage::play(cx.host, cx.dimension, Shockwave::new(self.me, radius + 1.5, 14, hit::AIM));
        Debris::burst(cx.host, cx.dimension, "minecraft:stone", self.me, 8, 0.6, 0.3, rng);
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::LargeSmoke).spread(radius * 0.45, 0.35, radius * 0.45).speed(0.06).count(16),
            shape::up(self.me, 0.5),
            Tier::Show,
        );
        self.sound.push((shape::up(self.me, 0.5), Playing::new(SWEEP)));
        self.step = Step::Settle {
            left: self.settings.settle.max(2),
        };
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for HornSweep {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        let k = self.k;
        let step = std::mem::replace(&mut self.step, Step::Settle { left: 0 });
        match step {
            Step::Wind { left, mut dir } => {
                let locked = left <= LOCK;
                if !locked
                    && let Some(aim) = cx.aim_at(self.focus, REACH * 1.5)
                {
                    dir = shape::flat_dir(self.me, aim);
                }
                let half = self.settings.tile_half * k;
                let mut pts = self.arc_points(dir);
                for tile in self.tiles(dir) {
                    pts.extend(hit::square_points(tile, half));
                }
                hit::danger(cx, &pts, locked);
                if self.tick % 4 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::LargeSmoke).spread(0.6 * k, 0.2, 0.6 * k).speed(0.03).count(3),
                        shape::up(self.me, 0.3),
                        Tier::Ambient,
                    );
                }
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "entity.ravager.hurt",
                        shape::up(self.me, 1.0 * k),
                        1.8,
                        0.8,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    self.sweep(cx, dir, rng);
                } else {
                    self.step = Step::Wind { left: left - 1, dir };
                }
            }
            Step::Settle { left } => {
                if left % 4 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Smoke).spread(0.5, 0.25, 0.5).speed(0.02).count(3),
                        shape::up(self.me, 0.4),
                        Tier::Ambient,
                    );
                }
                if left <= 1 {
                    self.tick_sounds(cx);
                    return Progress::Done;
                }
                self.step = Step::Settle { left: left - 1 };
            }
        }
        self.tick_sounds(cx);
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
