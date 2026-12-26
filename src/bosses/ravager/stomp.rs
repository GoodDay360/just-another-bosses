//! Rampage Stomp: the Unyoked Ravager rears and drives its forelegs into the floor.
//!
//! A disc around it is marked (road dust, pale road-bone locked) together with a cross of five
//! **floor tiles** (nine in its second wind). When the stomp lands, everything in the disc is
//! hit (physical, blockable, full at the centre and `edge_share` at the rim, thrown back) and
//! **every marked tile shatters into a hazard pit** (`Shatterfloor`, brain): dark, pulsing soul
//! damage to anyone standing on it for several seconds. Then it kneels for a moment: the
//! opening.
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
[rampage_stomp]
# Rampage Stomp: a slam on the disc around it that also shatters a cross of floor tiles (nine
# tiles in the second wind) into hazard pits. Physical, blockable.
damage = 16.0
edge_share = 0.5
push = 1.0
lift = 0.4
radius = 1.9
tile_half = 1.2
wind_up_ticks = 22
wind_up_jitter = 5
settle_ticks = 14
";

struct Settings {
    damage: f32,
    edge: f32,
    push: f64,
    lift: f64,
    radius: f64,
    tile_half: f64,
    wind: i32,
    jitter: i32,
    settle: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(super::NAME);
        Self {
            damage: v.ranged("rampage_stomp.damage", 16.0, 0.0, 1000.0) as f32,
            edge: v.ranged("rampage_stomp.edge_share", 0.5, 0.0, 1.0) as f32,
            push: v.ranged("rampage_stomp.push", 1.0, 0.0, 10.0),
            lift: v.ranged("rampage_stomp.lift", 0.4, 0.0, 4.0),
            radius: v.ranged("rampage_stomp.radius", 1.9, 0.4, 8.0),
            tile_half: v.ranged("rampage_stomp.tile_half", 1.2, 0.3, 4.0),
            wind: v.ranged("rampage_stomp.wind_up_ticks", 22.0, 4.0, 200.0) as i32,
            jitter: v.ranged("rampage_stomp.wind_up_jitter", 5.0, 0.0, 100.0) as i32,
            settle: v.ranged("rampage_stomp.settle_ticks", 14.0, 2.0, 80.0) as i32,
        }
    }
}

const CUE: Score = &[
    hit(0, "entity.ravager.roar", 0.55, 4.0),
    roll(2, "entity.ravager.step", 0.55, 3.0, 3, 4, 0.05),
    hit(12, "item.goat_horn.sound.1", 0.55, 4.0),
];
const SLAM: Score = &[
    hit(0, "item.mace.smash_ground_heavy", 0.5, 4.5),
    hit(0, "entity.generic.explode", 0.55, 4.0),
    hit(1, "block.stone.break", 0.55, 3.5),
    roll(3, "block.gravel.break", 0.6, 3.0, 4, 3, -0.04),
];

enum Step {
    Wind {
        left: i32,
    },
    Settle {
        left: i32,
    },
}

pub struct RampageStomp {
    settings: Settings,
    k: f64,
    me: P,
    enraged: bool,
    pending: Pending,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl RampageStomp {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        pending: Pending,
        enraged: bool,
    ) -> Option<Self> {
        let me = cx.position()?;
        cx.aim_at(None, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let wind = tell::windup(rng, settings.wind, settings.jitter, 0.2).max(LOCK + 2);
        let mut stomp = Self {
            settings,
            k,
            me,
            enraged,
            pending,
            step: Step::Wind { left: wind },
            sound: Vec::new(),
            tick: 0,
        };
        stomp
            .sound
            .push((shape::up(me, 1.6 * k), Playing::new(CUE)));
        Some(stomp)
    }

    fn tiles(&self) -> Vec<P> {
        let k = self.k;
        let side = self.settings.tile_half * k * 2.0;
        let mut tiles = Vec::new();
        hit::cross_tiles(self.me, side, &mut tiles);
        if self.enraged {
            for (sx, sz) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                tiles.push([
                    self.me[0] + sx * side,
                    self.me[1],
                    self.me[2] + sz * side,
                ]);
            }
        }
        tiles
    }

    fn slam(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let k = self.k;
        let radius = self.settings.radius * k;
        let blow = Blow::new(self.settings.damage, Kind::Physical)
            .push(self.settings.push, self.settings.lift);
        strike::disc(cx, self.me, radius, 2.6 * k, blow, self.settings.edge, None);
        let half = self.settings.tile_half * k;
        let tiles = self.tiles();
        {
            let mut pending = brain::lock(&self.pending);
            for tile in &tiles {
                pending.push(PitRequest { at: *tile, half });
            }
        }
        impact::flash(cx.host, cx.level, shape::up(self.me, 0.6), 0xF2E3C8, Tier::Show);
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(self.me, radius + 3.0, 14, hit::AIM),
        );
        Debris::burst(cx.host, cx.dimension, "minecraft:stone", self.me, 7, 0.55, 0.3, rng);
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::LargeSmoke).spread(radius * 0.6, 0.4, radius * 0.6).speed(0.06).count(16),
            shape::up(self.me, 0.5),
            Tier::Show,
        );
        self.sound.push((shape::up(self.me, 0.5), Playing::new(SLAM)));
        self.step = Step::Settle {
            left: self.settings.settle.max(2),
        };
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for RampageStomp {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        let k = self.k;
        let radius = self.settings.radius * k;
        let step = std::mem::replace(&mut self.step, Step::Settle { left: 0 });
        match step {
            Step::Wind { left } => {
                let locked = left <= LOCK;
                let half = self.settings.tile_half * k;
                let mut pts = hit::disc_points(self.me, radius);
                for tile in self.tiles() {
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
                        "block.anvil.place",
                        shape::up(self.me, 1.2 * k),
                        2.0,
                        0.5,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    self.slam(cx, rng);
                } else {
                    self.step = Step::Wind { left: left - 1 };
                }
            }
            Step::Settle { left } => {
                if left % 5 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Smoke).spread(0.6, 0.25, 0.6).speed(0.02).count(3),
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
