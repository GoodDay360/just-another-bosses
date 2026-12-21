//! Rod Lattice: the Blaze drives a row of smouldering `blaze_rod` stakes into the ground across its
//! target, each **planted rod** sustaining a lane of fire along the same axis (the lanes run
//! parallel through the row, one of them through the target). Every lane is drawn as a strip of
//! ember while it charges and turns white-hot for the last ticks; then the standing lanes erupt
//! in walls of flame (soul fire: armor and shields don't help), and a second wall follows a beat
//! later for every rod still standing.
//!
//! **Smash a rod for a gap:** each rod has a strikeable hitbox (an `interaction` watched by
//! `common::strikes`). Break a rod before the first wall and its lane never lights; break the
//! rest between the walls and the second wall leaves your square safe. Below half health the row
//! is wider and the walls come closer together.
use mod_api::{ServerHost, Tag};

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave};
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::fx;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};
use crate::common::strikes;
use crate::FX_TAG;

use super::kit::{self, FIRE_BLAST, LOCK, WHITE_HOT};

pub const CONFIG: &str = "\
[ember_lattice]
# A row of planted blaze-rod stakes across the target, each sustaining a fire lane along the
# shared axis: the drawn strips are the hitboxes. Smash a rod (strike its hitbox) to snuff its
# lane. Two walls, a beat apart, for every rod still standing. Below half health more rods and
# tighter spacing.
range = 30.0
rods = 3
rods_enraged = 4
spacing = 4.2
spacing_enraged = 3.5
lane_length = 22.0
lane_half = 0.9
damage = 8.0
fuse_seconds = 1.3
second_after = 16
";

const CALL: Score = &[
    hit(0, "entity.blaze.burn", 0.5, 4.0),
    roll(0, "block.respawn_anchor.charge", 0.5, 2.5, 3, 7, 0.15),
    hit(4, "item.goat_horn.sound.2", 0.6, 2.5),
];
const ERUPT: Score = &[
    hit(0, "item.firecharge.use", 0.5, 4.0),
    hit(0, "entity.blaze.shoot", 0.5, 3.0),
    roll(2, "block.fire.ambient", 0.5, 3.0, 4, 2, 0.1),
    hit(3, "entity.generic.explode", 0.6, 2.0),
];
const SMASH: Score = &[
    hit(0, "block.glass.break", 0.8, 2.5),
    hit(0, "entity.blaze.burn", 0.8, 2.5),
    hit(2, "block.fire.extinguish", 0.8, 2.5),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    rods: usize,
    spacing: f64,
    length: f64,
    half: f64,
    damage: f32,
    fuse: i32,
    second_after: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(super::NAME);
        let key = if enraged { "ember_lattice.rods_enraged" } else { "ember_lattice.rods" };
        let spacing_key = if enraged { "ember_lattice.spacing_enraged" } else { "ember_lattice.spacing" };
        let fuse = (v.ranged("ember_lattice.fuse_seconds", 1.3, 0.2, 10.0) * 20.0).round() as i32;
        Self {
            range: v.ranged("ember_lattice.range", 30.0, 4.0, 64.0),
            rods: v.ranged(key, if enraged { 4.0 } else { 3.0 }, 1.0, 8.0) as usize,
            spacing: v.ranged(spacing_key, if enraged { 3.5 } else { 4.2 }, 1.5, 8.0),
            length: v.ranged("ember_lattice.lane_length", 22.0, 6.0, 48.0),
            half: v.ranged("ember_lattice.lane_half", 0.9, 0.3, 3.0),
            damage: v.ranged("ember_lattice.damage", 8.0, 0.0, 1000.0) as f32,
            fuse: fuse.max(LOCK + 4),
            second_after: v.ranged("ember_lattice.second_after", 16.0, 4.0, 60.0) as i32,
        }
    }
}

struct Rod {
    at: P,
    prop: Option<Prop>,
    hit: Option<u32>,
}

enum Phase {
    /// Lanes charging; rods can be smashed. `left` ticks to the first wall.
    Charge { left: i32, total: i32, warned: bool },
    /// Between the first and second walls (`left` ticks to the second; lanes drawn in white-hot).
    Between { left: i32, warned: bool },
    Settle { left: i32 },
    Done,
}

pub struct EmberLattice {
    settings: Settings,
    k: f64,
    axis: [f64; 2],
    rods: Vec<Rod>,
    phase: Phase,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl EmberLattice {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let settings = Settings::load(enraged);
        let target = cx.aim_at(focus, settings.range)?;
        let ground = cx.ground_below(shape::up(target, 0.5), 2.0, 6.0).unwrap_or(target);
        let angle = rng.unit() * std::f64::consts::PI;
        let axis = [angle.cos(), angle.sin()];
        let across = shape::turn(axis, std::f64::consts::FRAC_PI_2);
        let n = settings.rods.max(1);
        let spacing = settings.spacing * scaled(1.0);
        let mut rods = Vec::new();
        for i in 0..n {
            let off = (i as f64 - (n - 1) as f64 / 2.0) * spacing;
            let raw = shape::ahead(ground, across, off);
            let at = cx.ground_below(shape::up(raw, 1.5), 2.5, 7.0).unwrap_or(raw);
            rods.push(plant(cx, at));
        }
        let total = kit::windup(rng, (settings.fuse - 6).max(LOCK + 4), 8, 0.25).max(LOCK + 4);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            sound.push((eyes, Playing::new(CALL)));
        }
        Some(Self {
            settings,
            k: scaled(1.0),
            axis,
            rods,
            phase: Phase::Charge {
                left: total,
                total,
                warned: false,
            },
            sound,
            tick: 0,
        })
    }

    /// The strip of a lane through `rod`, `left` ticks before it erupts.
    fn lane_points(&self, at: P, left: i32, total: i32) -> Vec<P> {
        let len = self.settings.length * self.k;
        let half = self.settings.half * self.k;
        let from = shape::ahead(at, self.axis, -len / 2.0);
        let start = shape::up(from, 0.1);
        let mut points = shape::strip(start, self.axis, len, half, 14, 3);
        if left <= LOCK {
            // The shrinking timer: a core of fire running down the lane.
            let grow = (1.0 - (left - 1).max(0) as f64 / total.max(1) as f64).clamp(0.05, 1.0);
            let mid = shape::ahead(at, self.axis, 0.0);
            let half_len = len / 2.0 * grow;
            points.extend(shape::line(
                shape::up(shape::ahead(mid, self.axis, -half_len), 0.12),
                shape::up(shape::ahead(mid, self.axis, half_len), 0.12),
                7,
            ));
        }
        points
    }

    /// The standing lanes erupt: each lane is struck, its fire a wall of flame.
    fn wall(&self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let len = self.settings.length * self.k;
        let half = self.settings.half * self.k;
        let blow = Blow::new(self.settings.damage, Kind::Soul).push(0.4, 0.4);
        for rod in &self.rods {
            let from = shape::ahead(rod.at, self.axis, -len / 2.0);
            let _ = strike::lane(cx, from, self.axis, len, half, 3.4 * self.k, blow, None);
            // A wall of flame flickers along the lane.
            let look = Look::of(Pt::Flame).spread(0.2, 0.3, 0.2).count(2);
            let middle = shape::line(shape::up(from, 0.4), shape::up(shape::ahead(rod.at, self.axis, len / 2.0), 0.4), 9);
            for p in &middle {
                let _ = rng;
                look::puff(cx.host, cx.level, &look, *p, Tier::Show);
            }
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::LargeSmoke).spread(0.3, 0.4, 0.3).count(4),
                shape::up(rod.at, 0.8),
                Tier::Show,
            );
        }
        if let Some(first) = self.rods.first() {
            impact::flash(cx.host, cx.level, shape::up(first.at, 0.8), WHITE_HOT, Tier::Show);
            impact::blast(
                cx.host,
                cx.level,
                Some(cx.entity),
                shape::up(first.at, 0.5),
                &FIRE_BLAST,
                Tier::Show,
            );
            stage::play(
                cx.host,
                cx.dimension,
                Shockwave::new(shape::up(first.at, 0.08), 6.0 * self.k, 9, Look::dust(kit::EMBER, 1.7))
                    .trail(Look::of(Pt::Lava)),
            );
        }
    }

    /// Smash a rod that was struck: its lane goes dark.
    fn smash_struck(&mut self, cx: &mut Ctx<'_>) {
        let mut i = 0;
        while i < self.rods.len() {
            let struck = self.rods[i].hit.is_some_and(|id| strikes::take(id));
            if struck {
                let rod = self.rods.remove(i);
                if let Some(id) = rod.hit {
                    strikes::forget(id);
                    fx::discard_helper(cx.host, id);
                }
                if let Some(prop) = rod.prop {
                    prop.remove(cx.host);
                }
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::LargeSmoke).spread(0.35, 0.4, 0.35).count(12),
                    shape::up(rod.at, 0.8),
                    Tier::Show,
                );
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Flame).spread(0.3, 0.3, 0.3).count(8),
                    shape::up(rod.at, 0.6),
                    Tier::Show,
                );
                if let Some(eyes) = cx.eyes() {
                    self.sound.push((eyes, Playing::new(SMASH)));
                }
                continue;
            }
            i += 1;
        }
    }

    fn clear_rods(&mut self, host: &mut dyn ServerHost) {
        for rod in self.rods.drain(..) {
            if let Some(id) = rod.hit {
                strikes::forget(id);
                fx::discard_helper(host, id);
            }
            if let Some(prop) = rod.prop {
                prop.remove(host);
            }
        }
    }
}

fn scaled(base: f64) -> f64 {
    use crate::common::sizes;
    base * sizes::scale_for(super::NAME, super::PHASE.key, super::PHASE.size) / super::PHASE.size
}

fn plant(cx: &mut Ctx<'_>, at: P) -> Rod {
    let prop = Prop::spawn(
        cx.host,
        cx.dimension,
        Body::Item("minecraft:blaze_rod"),
        shape::up(at, 0.6),
        [0.0, 0.0],
        Pose::sized(1.2).turned(shape::quat([0.0, 0.0, 1.0], std::f32::consts::FRAC_PI_2)),
        Style::glowing(kit::EMBER as i32).glide(2),
    );
    let hitbox = fx::compound(vec![
        ("width", fx::float(1.0)),
        ("height", fx::float(1.1)),
        ("response", Tag::Byte(1)),
        ("Tags", Tag::List(vec![fx::string(FX_TAG)])),
    ]);
    let hit = match hitbox {
        Tag::Compound(nbt) => fx::summon_helper(cx.host, cx.dimension, "minecraft:interaction", shape::up(at, 0.75), nbt),
        _ => None,
    };
    if let Some(id) = hit {
        strikes::watch(id);
    }
    look::puff(
        cx.host,
        cx.level,
        &Look::of(Pt::Flame).spread(0.25, 0.25, 0.25).count(8),
        shape::up(at, 0.4),
        Tier::Show,
    );
    Rod { at, prop, hit }
}

impl Attack for EmberLattice {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        self.smash_struck(cx);
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Charge {
                left,
                total,
                mut warned,
            } => {
                for rod in &self.rods {
                    let points = self.lane_points(rod.at, left, total);
                    kit::danger(cx, &points, left <= LOCK);
                    // The rod glows as its lane charges.
                    if left % 4 == 0 {
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::SmallFlame).spread(0.15, 0.2, 0.15).count(1),
                            shape::up(rod.at, 0.9),
                            Tier::Ambient,
                        );
                    }
                }
                if !warned && left <= LOCK {
                    warned = true;
                    if let Some(first) = self.rods.first() {
                        crate::common::cine::sound::play(
                            cx.host,
                            cx.level,
                            "block.respawn_anchor.set_spawn",
                            shape::up(first.at, 0.8),
                            1.7,
                            1.0,
                            Tier::Danger,
                        );
                    }
                }
                if left <= 1 {
                    self.wall(cx, rng);
                    if let Some(eyes) = cx.eyes() {
                        self.sound.push((eyes, Playing::new(ERUPT)));
                    }
                    if self.rods.is_empty() {
                        Phase::Settle { left: 6 }
                    } else {
                        Phase::Between {
                            left: self.settings.second_after,
                            warned: false,
                        }
                    }
                } else {
                    Phase::Charge {
                        left: left - 1,
                        total,
                        warned,
                    }
                }
            }
            Phase::Between { left, warned } => {
                // The second wall charges on whatever rods are still standing.
                let total = self.settings.second_after.max(LOCK + 1);
                for rod in &self.rods {
                    let points = self.lane_points(rod.at, left, total);
                    kit::danger(cx, &points, left <= LOCK);
                }
                let mut warned = warned;
                if !warned && left <= LOCK {
                    warned = true;
                    if let Some(first) = self.rods.first() {
                        crate::common::cine::sound::play(
                            cx.host,
                            cx.level,
                            "block.respawn_anchor.set_spawn",
                            shape::up(first.at, 0.8),
                            1.7,
                            1.1,
                            Tier::Danger,
                        );
                    }
                }
                if left <= 1 {
                    if !self.rods.is_empty() {
                        self.wall(cx, rng);
                        if let Some(eyes) = cx.eyes() {
                            self.sound.push((eyes, Playing::new(ERUPT)));
                        }
                    }
                    // The stakes burn down with the last wall.
                    for rod in self.rods.drain(..) {
                        if let Some(id) = rod.hit {
                            strikes::forget(id);
                            fx::discard_helper(cx.host, id);
                        }
                        if let Some(prop) = rod.prop {
                            prop.remove(cx.host);
                        }
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::LargeSmoke).spread(0.3, 0.3, 0.3).count(6),
                            shape::up(rod.at, 0.5),
                            Tier::Ambient,
                        );
                    }
                    Phase::Settle { left: 8 }
                } else {
                    Phase::Between {
                        left: left - 1,
                        warned,
                    }
                }
            }
            Phase::Settle { left } => {
                if left <= 1 {
                    Phase::Done
                } else {
                    Phase::Settle { left: left - 1 }
                }
            }
            Phase::Done => Phase::Done,
        };
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
        if matches!(self.phase, Phase::Done) {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        self.clear_rods(host);
    }
}
