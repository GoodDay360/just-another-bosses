//! Gilded Cage: the Hoardkeeper drives his axe down and a ring of gold bars erupts around him.
//!
//! The ring is marked around him (gold, then pale gold-white once locked). When the bars rise,
//! everyone standing in that ring band is thrown outward (physical, blockable) — an anti-melee
//! ward that buys him room while the golden bars stand for a moment. A few coins are shaken
//! out of the floor by the bars and join the Toll (`toll`).
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::hit::{self, GLOW, LOCK};
use super::toll;
use super::{NAME, REACH};

pub const CONFIG: &str = "\
[gilded_cage]
# Gilded Cage: a ring of gold bars erupts around him; the band shoves melee away and drops coins.
damage = 10.0
radius = 2.3
band = 0.55
push = 1.4
lift = 0.4
coins = 3
wind_up_ticks = 26
wind_up_jitter = 6
hold_ticks = 20
";

struct Settings {
    damage: f32,
    radius: f64,
    band: f64,
    push: f64,
    lift: f64,
    coins: usize,
    wind: i32,
    jitter: i32,
    hold: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            damage: v.ranged("gilded_cage.damage", 10.0, 0.0, 500.0) as f32,
            radius: v.ranged("gilded_cage.radius", 2.3, 0.8, 8.0),
            band: v.ranged("gilded_cage.band", 0.55, 0.1, 3.0),
            push: v.ranged("gilded_cage.push", 1.4, 0.0, 10.0),
            lift: v.ranged("gilded_cage.lift", 0.4, 0.0, 4.0),
            coins: v.ranged("gilded_cage.coins", 3.0, 0.0, 8.0) as usize,
            wind: v.ranged("gilded_cage.wind_up_ticks", 26.0, 4.0, 200.0) as i32,
            jitter: v.ranged("gilded_cage.wind_up_jitter", 6.0, 0.0, 100.0) as i32,
            hold: v.ranged("gilded_cage.hold_ticks", 20.0, 4.0, 100.0) as i32,
        }
    }
}

const BARS: usize = 10;

const CUE: Score = &[
    hit(0, "entity.piglin.angry", 0.55, 3.5),
    hit(0, "block.chain.place", 0.65, 3.0),
    roll(4, "block.netherite_block.place", 0.6, 2.0, 2, 6, 0.06),
];
const RISE: Score = &[
    hit(0, "block.iron_trapdoor.close", 0.55, 3.5),
    hit(0, "block.anvil.land", 0.6, 3.5),
    roll(2, "entity.piglin_brute.angry", 0.65, 2.5, 2, 4, 0.05),
];

enum Step {
    Wind {
        left: i32,
    },
    Hold {
        left: i32,
    },
}

pub struct GildedCage {
    settings: Settings,
    k: f64,
    me: P,
    bars: Vec<Prop>,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl GildedCage {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng) -> Option<Self> {
        let me = cx.position()?;
        cx.aim_at(None, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let wind = tell::windup(rng, settings.wind, settings.jitter, 0.2).max(LOCK + 2);
        let mut cage = Self {
            settings,
            k,
            me,
            bars: Vec::new(),
            step: Step::Wind { left: wind },
            sound: Vec::new(),
            tick: 0,
        };
        cage.sound
            .push((shape::up(me, 1.2 * k), Playing::new(CUE)));
        Some(cage)
    }

    fn remove_bars(&mut self, cx: &mut Ctx<'_>) {
        for prop in self.bars.drain(..) {
            prop.remove(cx.host);
        }
    }

    fn rise(&mut self, cx: &mut Ctx<'_>) {
        let k = self.k;
        let radius = self.settings.radius * k;
        let band = self.settings.band * k;
        let height = 2.6 * k;
        // The band shoves outward.
        let blow = Blow::new(self.settings.damage, Kind::Physical)
            .push(self.settings.push, self.settings.lift);
        for (entity, at) in hit::around(cx, self.me, radius + band, height) {
            let d = shape::flat_distance(at, self.me);
            if (d - radius).abs() > band {
                continue;
            }
            if strike::land(cx, entity, self.me, blow, None) {
                hit::hit_sparks(cx, at);
            }
        }
        // The golden bars rise around him.
        for i in 0..BARS {
            let a = i as f64 / BARS as f64 * std::f64::consts::TAU;
            let x = self.me[0] + a.cos() * radius;
            let z = self.me[2] + a.sin() * radius;
            let ground = cx
                .ground_below([x, self.me[1] + 1.5, z], 3.0, 8.0)
                .unwrap_or([x, self.me[1], z]);
            let pose = Pose::block([0.32 * k as f32, 1.5 * k as f32, 0.32 * k as f32]);
            if let Some(prop) = Prop::spawn(
                cx.host,
                cx.dimension,
                Body::Block("minecraft:gold_block"),
                ground,
                [0.0, 0.0],
                pose,
                Style::glowing(GLOW).glide(2),
            ) {
                self.bars.push(prop);
            }
        }
        impact::flash(cx.host, cx.level, shape::up(self.me, 0.6), 0xFFF4C2, Tier::Show);
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::EnchantedHit)
                .spread(radius * 0.8, 0.4, radius * 0.8)
                .speed(0.06)
                .count(18),
            shape::up(self.me, 0.5),
            Tier::Show,
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Glow).spread(radius * 0.7, 0.3, radius * 0.7).count(12),
            shape::up(self.me, 0.3),
            Tier::Show,
        );
        self.sound
            .push((shape::up(self.me, 0.8), Playing::new(RISE)));
        // Coins shaken loose from the floor.
        let n = self.settings.coins;
        if n > 0 {
            let phase = self.tick as f64 * 0.9;
            let mut spots = Vec::with_capacity(n);
            for i in 0..n {
                let a = phase + i as f64 / n as f64 * std::f64::consts::TAU + 0.4;
                let r = (self.settings.radius + self.settings.band + 0.8) * k;
                let x = self.me[0] + a.cos() * r;
                let z = self.me[2] + a.sin() * r;
                spots.push(
                    cx.ground_below([x, self.me[1] + 1.5, z], 3.0, 8.0)
                        .unwrap_or([x, self.me[1], z]),
                );
            }
            toll::drop_coins(cx.entity.id(), &spots);
        }
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for GildedCage {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let k = self.k;
        let radius = self.settings.radius * k;
        let band = self.settings.band * k;
        let step = std::mem::replace(&mut self.step, Step::Hold { left: 1 });
        match step {
            Step::Wind { left } => {
                let locked = left <= LOCK;
                let pts = hit::ring_points(self.me, radius, band);
                hit::danger(cx, &pts, locked);
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.chain.place",
                        shape::up(self.me, 1.2 * k),
                        1.8,
                        0.6,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    self.rise(cx);
                    self.step = Step::Hold {
                        left: self.settings.hold.max(4),
                    };
                } else {
                    self.step = Step::Wind { left: left - 1 };
                }
            }
            Step::Hold { left } => {
                if left % 5 == 0 {
                    let r = radius;
                    let ring = shape::ring(shape::up(self.me, 0.3), r, 18, self.tick as f64 * 0.1);
                    look::draw(cx.host, cx.level, &Look::of(Pt::Glow), &ring, Tier::Ambient);
                }
                if left <= 1 {
                    self.remove_bars(cx);
                    self.tick_sounds(cx);
                    return Progress::Done;
                }
                self.step = Step::Hold { left: left - 1 };
            }
        }
        self.tick_sounds(cx);
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for prop in self.bars.drain(..) {
            prop.remove(host);
        }
    }
}
