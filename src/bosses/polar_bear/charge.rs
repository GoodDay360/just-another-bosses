//! Ice Charge: the Glacier Bear lowers its head and marks a broad lane (2.6 wide, 15 long) from
//! itself through its prey — the bearing follows the prey until it locks deep blue. Then it
//! charges down the lane in a snow-plough rush: physical damage and a heavy shove to everyone on
//! the strip (a raised shield facing the lane's start — the bear — blocks it) and **Cold**; at
//! the far end it slews to a halt with a small crash burst (physical, 40% at the rim) and Cold
//! again. Step off the lane.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::{cold, danger, ground_at, hit_disc, landing, score, warn_sound, GLINT, LOCK, NAME};

pub const CONFIG: &str = "\
[ice_charge]
# A broad lane from the bear through its prey that it charges down: physical damage on the strip
# (a raised shield facing the lane's start blocks it), a heavy shove and Cold; then a crash burst
# at the far end.
range = 40.0
length = 15.0
half_width = 1.3
damage = 12.0
windup_seconds = 1.2
dash_ticks = 9
crash_radius = 3.4
crash_damage = 8.0
edge_share = 0.4
cold = 25.0
crash_cold = 15.0
";

const OPEN: Score = &[
    hit(0, "entity.polar_bear.warning", 0.6, 4.5),
    hit(0, "entity.polar_bear.growl", 0.7, 3.5),
    roll(4, "block.snow.break", 0.7, 2.8, 2, 4, 0.06),
];
const RUSH: Score = &[
    hit(0, "entity.ravager.roar", 0.6, 4.0),
    hit(0, "block.powder_snow.break", 0.7, 3.5),
    hit(1, "entity.player.attack.sweep", 0.9, 3.5),
];
const CRASH: Score = &[
    hit(0, "item.mace.smash_ground", 0.55, 4.0),
    hit(0, "entity.generic.explode", 0.6, 3.5),
    hit(1, "block.glass.break", 0.75, 3.0),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    length: f64,
    half: f64,
    damage: f32,
    windup: i32,
    dash: i32,
    crash_radius: f64,
    crash_damage: f32,
    edge: f32,
    cold: f32,
    crash_cold: f32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let windup = (v.ranged("ice_charge.windup_seconds", 1.2, 0.2, 10.0) * 20.0).round() as i32;
        Self {
            range: v.ranged("ice_charge.range", 40.0, 8.0, 64.0),
            length: v.ranged("ice_charge.length", 15.0, 4.0, 30.0),
            half: v.ranged("ice_charge.half_width", 1.3, 0.4, 5.0),
            damage: v.ranged("ice_charge.damage", 12.0, 0.0, 1000.0) as f32,
            windup: if enraged {
                (windup as f64 * 0.84).round() as i32
            } else {
                windup
            },
            dash: v.ranged("ice_charge.dash_ticks", 9.0, 2.0, 30.0) as i32,
            crash_radius: v.ranged("ice_charge.crash_radius", 3.4, 1.0, 8.0),
            crash_damage: v.ranged("ice_charge.crash_damage", 8.0, 0.0, 1000.0) as f32,
            edge: v.ranged("ice_charge.edge_share", 0.4, 0.0, 1.0) as f32,
            cold: v.ranged("ice_charge.cold", 25.0, 0.0, 100.0) as f32,
            crash_cold: v.ranged("ice_charge.crash_cold", 15.0, 0.0, 100.0) as f32,
        }
    }
}

enum Phase {
    Aim { left: i32, total: i32, dir: [f64; 2], warned: bool },
    Dash { left: i32, total: i32, dir: [f64; 2] },
    Settle { left: i32 },
    Done,
}

pub struct IceCharge {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    start: P,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl IceCharge {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let target = landing(cx, cx.aim_at(focus, settings.range * 1.5)?);
        let start = ground_at(cx, cx.position()?);
        let dir = shape::flat_dir(start, target);
        let total = tell::windup(rng, (settings.windup - 6).max(LOCK + 4), 8, 0.25).max(LOCK + 4);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        Some(Self {
            settings,
            focus,
            k,
            start,
            phase: Phase::Aim {
                left: total,
                total,
                dir,
                warned: false,
            },
            sound,
        })
    }

    fn strip(&self, dir: [f64; 2], left: i32, total: i32) -> Vec<P> {
        let len = self.settings.length * self.k;
        let half = self.settings.half * self.k;
        let from = shape::up(self.start, 0.12);
        let mut pts = shape::strip(from, dir, len, half, 13, 3);
        let grow = (1.0 - (left - 1).max(0) as f64 / total.max(1) as f64).clamp(0.05, 1.0);
        pts.extend(shape::line(from, shape::up(shape::ahead(self.start, dir, len * grow), 0.12), 9));
        pts
    }
}

impl Attack for IceCharge {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Aim {
                left,
                total,
                mut dir,
                mut warned,
            } => {
                if left > LOCK
                    && let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5)
                {
                    dir = shape::flat_dir(self.start, landing(cx, target));
                }
                let pts = self.strip(dir, left, total);
                danger(cx, &pts, left);
                if !warned && left <= LOCK {
                    warned = true;
                    warn_sound(cx, "entity.polar_bear.growl", shape::up(self.start, 1.0), 2.0, 1.1);
                }
                if left <= 1 {
                    let len = self.settings.length * self.k;
                    let half = self.settings.half * self.k;
                    let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.9, 0.5);
                    let _ = strike::lane(cx, self.start, dir, len, half, 3.6 * self.k, blow, None);
                    for (entity, at) in strike::within(cx, shape::ahead(self.start, dir, len * 0.5), len * 0.5 + half + 1.0, 3.6 * self.k) {
                        if strike::on_lane(self.start, dir, len, half, at) {
                            cold::add(cx, entity, self.settings.cold);
                        }
                    }
                    impact::flash(cx.host, cx.level, shape::up(self.start, 1.0), GLINT, Tier::Show);
                    score(&mut self.sound, shape::up(self.start, 1.0), RUSH);
                    Phase::Dash {
                        left: self.settings.dash,
                        total: self.settings.dash,
                        dir,
                    }
                } else {
                    Phase::Aim {
                        left: left - 1,
                        total,
                        dir,
                        warned,
                    }
                }
            }
            Phase::Dash { left, total, dir } => {
                let len = self.settings.length * self.k;
                let progress = 1.0 - (left - 1).max(0) as f64 / total.max(1) as f64;
                let pos = shape::ahead(self.start, dir, len * progress);
                cx.entity.teleport_to(cx.host, shape::up(pos, 0.1), Some([shape::yaw_of(dir), 0.0]));
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Snowflake).spread(0.5 * self.k, 0.5 * self.k, 0.5 * self.k).count(3),
                    shape::up(pos, 1.0 * self.k),
                    Tier::Show,
                );
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::block("minecraft:snow_block").spread(0.4 * self.k, 0.2, 0.4 * self.k).speed(0.1).count(3),
                    shape::up(pos, 0.3),
                    Tier::Show,
                );
                if left <= 1 {
                    // Slew to a halt: a crash burst at the far end.
                    let end = shape::ahead(self.start, dir, len);
                    let radius = self.settings.crash_radius * self.k;
                    let blow = Blow::new(self.settings.crash_damage, Kind::Physical).push(0.7, 0.4);
                    let _ = hit_disc(cx, end, radius, 3.5 * self.k, end, blow, self.settings.edge);
                    for (entity, _) in strike::within(cx, end, radius, 3.5 * self.k) {
                        cold::add(cx, entity, self.settings.crash_cold);
                    }
                    impact::flash(cx.host, cx.level, shape::up(end, 0.8), GLINT, Tier::Show);
                    impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(end, 0.4), &super::SNOW_BLAST, Tier::Show);
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Shockwave::new(shape::up(end, 0.08), radius + 1.4, 9, Look::dust(super::FROST, 1.7))
                            .trail(Look::of(Pt::Snowflake)),
                    );
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::block("minecraft:snow_block").spread(0.3, 0.15, 0.3).count(2),
                        &shape::ring(shape::up(end, 0.3), radius * 0.8, 14, 0.0),
                        Tier::Show,
                    );
                    score(&mut self.sound, shape::up(end, 0.8), CRASH);
                    Phase::Settle { left: 12 }
                } else {
                    Phase::Dash {
                        left: left - 1,
                        total,
                        dir,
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

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
