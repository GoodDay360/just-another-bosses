//! Snow Quake: the Glacier Bear rears and slams the ground. An 8.5-block circle around it fills
//! with frost (pale, locking deep blue for the last ticks); when it closes the ground bursts in
//! snow: physical damage (40% at the rim; a raised shield facing the bear blocks it), a launch
//! upward, and **Cold** on everyone in the circle. Step out of the circle.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Shockwave};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::{cold, danger, ground_at, hit_disc, mark_points, score, warn_sound, LOCK, NAME};

pub const CONFIG: &str = "\
[snow_quake]
# A circle around the bear bursts in snow: physical damage (falloff to edge_share; a raised
# shield facing the bear blocks it), a launch, and Cold on everyone inside.
radius = 8.5
damage = 13.5
edge_share = 0.4
windup_seconds = 1.05
push = 0.8
lift = 0.7
cold = 25.0
";

const OPEN: Score = &[
    hit(0, "entity.polar_bear.growl", 0.55, 4.5),
    hit(0, "entity.polar_bear.warning", 0.7, 3.0),
    roll(4, "block.snow.break", 0.7, 2.8, 2, 4, 0.06),
];
const QUAKE: Score = &[
    hit(0, "item.mace.smash_ground", 0.55, 4.5),
    hit(0, "entity.generic.explode", 0.7, 4.0),
    hit(1, "block.powder_snow.break", 0.7, 3.5),
    hit(2, "entity.polar_bear.hurt", 0.8, 2.5),
];

#[derive(Clone, Copy)]
struct Settings {
    radius: f64,
    damage: f32,
    edge: f32,
    windup: i32,
    push: f64,
    lift: f64,
    cold: f32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let windup = (v.ranged("snow_quake.windup_seconds", 1.05, 0.2, 10.0) * 20.0).round() as i32;
        Self {
            radius: v.ranged("snow_quake.radius", 8.5, 2.0, 14.0),
            damage: v.ranged("snow_quake.damage", 13.5, 0.0, 1000.0) as f32,
            edge: v.ranged("snow_quake.edge_share", 0.4, 0.0, 1.0) as f32,
            windup: if enraged {
                (windup as f64 * 0.84).round() as i32
            } else {
                windup
            },
            push: v.ranged("snow_quake.push", 0.8, 0.0, 5.0),
            lift: v.ranged("snow_quake.lift", 0.7, 0.0, 3.0),
            cold: v.ranged("snow_quake.cold", 25.0, 0.0, 100.0) as f32,
        }
    }
}

enum Phase {
    Aim { left: i32, total: i32, warned: bool },
    Settle { left: i32 },
    Done,
}

pub struct SnowQuake {
    settings: Settings,
    k: f64,
    center: P,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl SnowQuake {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        _focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let center = ground_at(cx, cx.position()?);
        let total = tell::windup(rng, (settings.windup - 6).max(LOCK + 4), 6, 0.2).max(LOCK + 4);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        Some(Self {
            settings,
            k,
            center,
            phase: Phase::Aim {
                left: total,
                total,
                warned: false,
            },
            sound,
        })
    }
}

impl Attack for SnowQuake {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Aim {
                left,
                total,
                mut warned,
            } => {
                let radius = self.settings.radius * self.k;
                let points = mark_points(self.center, radius, left, total);
                danger(cx, &points, left);
                if left % 4 == 0 {
                    let swirl = shape::ring(shape::up(self.center, 0.14), radius * 0.6, 16, left as f64 * 0.1);
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Snowflake).spread(0.15, 0.1, 0.15).count(1),
                        &swirl,
                        Tier::Ambient,
                    );
                }
                if !warned && left <= LOCK {
                    warned = true;
                    warn_sound(cx, "entity.polar_bear.warning", shape::up(self.center, 1.0), 2.0, 1.0);
                }
                if left <= 1 {
                    let blow = Blow::new(self.settings.damage, Kind::Physical)
                        .push(self.settings.push, self.settings.lift);
                    let _ = hit_disc(cx, self.center, radius, 4.0 * self.k, self.center, blow, self.settings.edge);
                    for (entity, _) in strike::within(cx, self.center, radius, 4.0 * self.k) {
                        cold::add(cx, entity, self.settings.cold);
                    }
                    impact::flash(cx.host, cx.level, shape::up(self.center, 0.7), super::GLINT, Tier::Show);
                    impact::blast(
                        cx.host,
                        cx.level,
                        Some(cx.entity),
                        shape::up(self.center, 0.4),
                        &super::SNOW_BLAST,
                        Tier::Show,
                    );
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Shockwave::new(shape::up(self.center, 0.08), radius + 1.8, 10, Look::dust(super::FROST, 1.8))
                            .trail(Look::of(Pt::Snowflake)),
                    );
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Column::new(
                            shape::up(self.center, 0.05),
                            4.0 * self.k,
                            0.8 * self.k,
                            4,
                            6,
                            Look::block("minecraft:snow_block").spread(0.25, 0.3, 0.25),
                        ),
                    );
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::block("minecraft:snow_block").spread(0.3, 0.15, 0.3).count(2),
                        &shape::ring(shape::up(self.center, 0.3), radius * 0.8, 18, 0.0),
                        Tier::Show,
                    );
                    score(&mut self.sound, shape::up(self.center, 0.7), QUAKE);
                    Phase::Settle { left: 10 }
                } else {
                    Phase::Aim {
                        left: left - 1,
                        total,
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

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
