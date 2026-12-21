//! Dune Walk: the Dune Husk sinks into the sand and rides a wave of it along a marked lane.
//!
//! The path's tiles are drawn from him to just past the target, following the ground's height
//! (terrain decides where the wave runs and climbs). Each tile is a circle of dunesand that
//! erupts in turn as the wave reaches it — the boss himself is carried to the far end with the
//! crest — cutting and draining moisture from anyone still standing on it. The danger is every
//! tile on the lane; step off it, and the wave carries him past you into a short settle.
//! Physical, blockable.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Spikes};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::hit::{self, LOCK, SAND};
use super::thirst;
use super::{NAME, REACH};

pub const CONFIG: &str = "\
[dune_walk]
# Dune Walk: rides a wave of sand along the drawn lane; each tile erupts as the wave reaches it.
damage = 10.0
drain = 18.0
# Tiles along the lane (a second-wind boss adds one), seconds between eruptions, and lane length
# in vanilla-humanoid heights (scaled by the boss's bulk).
tiles = 6
spread_ticks = 3
length = 4.6
tile_radius = 1.15
";

struct Settings {
    damage: f32,
    drain: f32,
    tiles: usize,
    spread: i32,
    length: f64,
    radius: f64,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let tiles = v.ranged("dune_walk.tiles", 6.0, 2.0, 14.0) as usize + usize::from(enraged);
        Self {
            damage: v.ranged("dune_walk.damage", 10.0, 0.0, 1000.0) as f32,
            drain: v.ranged("dune_walk.drain", 18.0, 0.0, 200.0) as f32,
            tiles: tiles.max(2),
            spread: v.ranged("dune_walk.spread_ticks", 3.0, 1.0, 12.0) as i32,
            length: v.ranged("dune_walk.length", 4.6, 1.0, 12.0),
            radius: v.ranged("dune_walk.tile_radius", 1.15, 0.4, 4.0),
        }
    }
}

const CUE: Score = &[
    hit(0, "entity.husk.ambient", 0.5, 4.0),
    roll(0, "block.sand.break", 0.5, 2.5, 4, 5, 0.07),
    hit(10, "item.goat_horn.sound.4", 0.6, 3.5),
];
const WAVE: Score = &[
    hit(0, "block.sand.break", 0.5, 3.5),
    roll(0, "entity.husk.step", 0.55, 3.0, 4, 3, 0.05),
    hit(2, "entity.breeze.wind_burst", 0.6, 3.0),
];
const ERUPT: Score = &[
    hit(0, "block.sand.break", 0.5, 3.0),
    hit(0, "item.mace.smash_ground", 0.6, 2.5),
];

enum Step {
    Wind {
        left: i32,
        dir: [f64; 2],
        locked: bool,
    },
    Wave {
        t: i32,
    },
    Settle {
        left: i32,
    },
}

pub struct DuneWalk {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    /// Where the wave starts (his feet when the path froze) and its tiles.
    start: P,
    dir: [f64; 2],
    tiles: Vec<P>,
    /// Wave tick each tile erupts.
    when: Vec<i32>,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl DuneWalk {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
    ) -> Option<Self> {
        let me = cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let k = hit::bulk(cx);
        let dir = shape::flat_dir(me, aim);
        let wind = tell::windup(rng, 20, 6, 0.25).max(2);
        let mut walk = Self {
            settings: Settings::load(enraged),
            k,
            focus,
            start: me,
            dir,
            tiles: Vec::new(),
            when: Vec::new(),
            step: Step::Wind {
                left: wind,
                dir,
                locked: false,
            },
            sound: Vec::new(),
            tick: 0,
        };
        walk.sound.push((shape::up(me, 1.2 * k), Playing::new(CUE)));
        Some(walk)
    }

    /// Lays the wave's tiles from `start` along `dir`, following the ground.
    fn layout(&mut self, cx: &Ctx<'_>, start: P, dir: [f64; 2], length: f64) {
        let n = self.settings.tiles.max(2);
        let mut tiles = Vec::with_capacity(n);
        for i in 0..n {
            let d = length * i as f64 / (n - 1) as f64;
            let x = start[0] + dir[0] * d;
            let z = start[2] + dir[1] * d;
            let probe = [x, start[1] + 1.5, z];
            let ground = cx
                .ground_below(probe, 3.0, 6.0)
                .unwrap_or([x, start[1], z]);
            tiles.push(ground);
        }
        self.tiles = tiles;
    }

    fn draw_tile(&self, cx: &mut Ctx<'_>, i: usize, left: i32, warn: i32) {
        let k = self.k;
        let at = self.tiles[i];
        let radius = self.settings.radius * k;
        let frac = 1.0 - left as f64 / warn.max(1) as f64;
        let ground = shape::up(at, 0.12);
        let mut pts = shape::ring(ground, radius, 20, 0.0);
        let inner = (radius * frac.max(0.0)).max(0.25);
        pts.extend(shape::ring(ground, inner, ((16.0 * frac) as usize + 4).min(16), i as f64 + left as f64 * 0.1));
        hit::danger(cx, &pts, left <= LOCK);
    }

    fn erupt(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, i: usize) {
        let k = self.k;
        let at = self.tiles[i];
        let radius = self.settings.radius * k;
        let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.6, 0.45);
        let outcome = hit::disc_hit(cx, at, radius, 2.6 * k, blow);
        for victim in &outcome.struck {
            thirst::drain(cx, *victim, self.settings.drain);
        }
        Spikes::erupt(
            cx.host,
            cx.dimension,
            "minecraft:sand",
            &[shape::up(at, 0.05)],
            (1.25 * k) as f32,
            (0.85 * k) as f32,
            5,
            8,
            7,
            rng,
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(at, 4.0 * k, 0.6 * k, 4, 6, SAND),
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Poof).spread(radius * 0.6, 0.3, radius * 0.6).speed(0.08).count(10),
            shape::up(at, 0.4),
            Tier::Show,
        );
        self.sound.push((shape::up(at, 0.6), Playing::new(ERUPT)));
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for DuneWalk {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        let Some(me) = cx.position() else {
            return Progress::Done;
        };
        let k = self.k;
        let step = std::mem::replace(&mut self.step, Step::Settle { left: 0 });
        match step {
            Step::Wind {
                left,
                mut dir,
                mut locked,
            } => {
                if !locked {
                    if left > LOCK {
                        if let Some(aim) = cx.aim_at(self.focus, REACH * 1.5) {
                            dir = shape::flat_dir(me, aim);
                        }
                        let dist = cx
                            .aim_at(self.focus, REACH * 1.5)
                            .map(|a| shape::flat_distance(me, a))
                            .unwrap_or(self.settings.length * k);
                        let reach = (dist + 1.2 * k).min(self.settings.length * k).max(1.5 * k);
                        self.start = me;
                        self.dir = dir;
                        self.layout(cx, me, dir, reach);
                    } else {
                        locked = true;
                    }
                }
                // Everything on the lane counts down to the wave.
                let n = self.tiles.len();
                for i in 0..n {
                    // During the wind-up every tile shows the same approaching wave.
                    self.draw_tile(cx, i, left + LOCK, left + LOCK + 1);
                }
                // Sand pours off him as he sinks.
                if self.tick % 3 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::block("minecraft:sand")
                            .spread(0.5 * k, 0.2, 0.5 * k)
                            .speed(0.05)
                            .count(5),
                        shape::up(me, 0.3),
                        Tier::Ambient,
                    );
                }
                if left <= 1 {
                    if self.tiles.is_empty() {
                        return Progress::Done;
                    }
                    let spread = self.settings.spread;
                    self.when = (0..self.tiles.len())
                        .map(|i| 2 + i as i32 * spread)
                        .collect();
                    self.sound.push((shape::up(me, 1.0), Playing::new(WAVE)));
                    self.step = Step::Wave { t: 0 };
                } else {
                    self.step = Step::Wind {
                        left: left - 1,
                        dir,
                        locked,
                    };
                }
            }
            Step::Wave { t } => {
                let n = self.tiles.len();
                // The crest carries him along the lane: tile `i` at wave tick `i * spread`.
                let mut crest = 0;
                let whens = self.when.clone();
                for (i, when) in whens.iter().enumerate() {
                    if t >= i as i32 * self.settings.spread && i < n {
                        crest = i;
                    }
                    if t == *when {
                        self.erupt(cx, rng, i);
                    }
                }
                if let Some(at) = self.tiles.get(crest) {
                    let yaw = shape::yaw_of(self.dir);
                    cx.entity.teleport_to(cx.host, *at, Some([yaw, 0.0]));
                    if t % 2 == 0 {
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::block("minecraft:sand")
                                .spread(0.4 * k, 0.2, 0.4 * k)
                                .speed(0.04)
                                .count(4),
                            shape::up(*at, 0.3),
                            Tier::Ambient,
                        );
                    }
                }
                // The tiles still to come keep their countdown drawn; past ones are gone.
                for i in 0..n {
                    if let Some(when) = self.when.get(i)
                        && *when >= t
                    {
                        let left = when - t;
                        self.draw_tile(cx, i, left, LOCK + 6);
                    }
                }
                let last = self.when.last().copied().unwrap_or(0);
                if t > last + 3 {
                    self.step = Step::Settle { left: 12 };
                } else {
                    self.step = Step::Wave { t: t + 1 };
                }
            }
            Step::Settle { left } => {
                if left <= 1 {
                    self.tick_sounds(cx);
                    return Progress::Done;
                }
                if left % 4 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &SAND,
                        shape::up(me, 0.2),
                        Tier::Ambient,
                    );
                }
                self.step = Step::Settle { left: left - 1 };
            }
        }
        self.tick_sounds(cx);
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
