//! Coin Toll: the Hoardkeeper slams his axe down on a marked disc at his target's feet.
//!
//! The disc tracks the target until it locks (gold, then pale gold-white). When it bursts it is
//! a gold burst (physical, blockable) and **scatters coins** in a ring around the marked spot —
//! the start of the Toll (`toll`): grab them before they drift back to him.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::hit::{self, LOCK};
use super::toll;
use super::{NAME, REACH};

pub const CONFIG: &str = "\
[coin_toll]
# Coin Toll: a gold burst on a marked disc at the target; it scatters coins in a ring.
damage = 13.0
radius = 2.6
coins = 6
spread = 2.8
wind_up_ticks = 18
wind_up_jitter = 5
";

struct Settings {
    damage: f32,
    radius: f64,
    coins: usize,
    spread: f64,
    wind: i32,
    jitter: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            damage: v.ranged("coin_toll.damage", 13.0, 0.0, 500.0) as f32,
            radius: v.ranged("coin_toll.radius", 2.6, 0.5, 8.0),
            coins: v.ranged("coin_toll.coins", 6.0, 1.0, 12.0) as usize,
            spread: v.ranged("coin_toll.spread", 2.8, 0.4, 8.0),
            wind: v.ranged("coin_toll.wind_up_ticks", 18.0, 4.0, 200.0) as i32,
            jitter: v.ranged("coin_toll.wind_up_jitter", 5.0, 0.0, 100.0) as i32,
        }
    }
}

const CUE: Score = &[
    hit(0, "entity.piglin.angry", 0.55, 3.5),
    hit(0, "block.bell.resonate", 0.65, 3.5),
    roll(3, "block.amethyst_block.chime", 0.7, 2.0, 3, 5, 0.06),
];
const BURST: Score = &[
    hit(0, "item.mace.smash_ground", 0.6, 3.5),
    hit(0, "entity.piglin.celebrate", 0.65, 3.0),
    roll(2, "entity.experience_orb.pickup", 0.8, 2.5, 4, 2, 0.1),
];

enum Step {
    Wind {
        left: i32,
        spot: P,
    },
    Leave {
        left: i32,
    },
}

pub struct CoinToll {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl CoinToll {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>) -> Option<Self> {
        cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let spot = cx.ground_below(shape::up(aim, 0.6), 2.0, 8.0).unwrap_or(aim);
        let wind = tell::windup(rng, settings.wind, settings.jitter, 0.2).max(LOCK + 2);
        let me = cx.position().unwrap_or(aim);
        let mut toll = Self {
            settings,
            k,
            focus,
            step: Step::Wind { left: wind, spot },
            sound: Vec::new(),
            tick: 0,
        };
        toll.sound
            .push((shape::up(me, 1.4 * k), Playing::new(CUE)));
        Some(toll)
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for CoinToll {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let k = self.k;
        let radius = self.settings.radius * k;
        let step = std::mem::replace(&mut self.step, Step::Leave { left: 1 });
        match step {
            Step::Wind { left, mut spot } => {
                let locked = left <= LOCK;
                if !locked
                    && let Some(aim) = cx.aim_at(self.focus, REACH * 1.5)
                {
                    spot = cx.ground_below(shape::up(aim, 0.6), 2.0, 8.0).unwrap_or(aim);
                }
                let pts = hit::disc_points(spot, radius);
                hit::danger(cx, &pts, locked);
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.bell.use",
                        shape::up(spot, 1.0),
                        1.8,
                        0.7,
                        Tier::Danger,
                    );
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Glow),
                        &shape::ring(shape::up(spot, 0.2), radius * 0.6, 12, self.tick as f64 * 0.2),
                        Tier::Show,
                    );
                }
                if left <= 1 {
                    let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.6, 0.25);
                    hit::disc_hit(cx, spot, radius, 2.6 * k, blow);
                    let center = shape::up(spot, 0.6);
                    impact::flash(cx.host, cx.level, center, 0xFFF4C2, Tier::Show);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::EnchantedHit).spread(radius * 0.5, 0.5, radius * 0.5).speed(0.06).count(18),
                        center,
                        Tier::Show,
                    );
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Glow).spread(radius * 0.6, 0.4, radius * 0.6).speed(0.04).count(12),
                        center,
                        Tier::Show,
                    );
                    // The coins fall in a ring around the marked spot.
                    let n = self.settings.coins.max(1);
                    let ring = self.settings.spread * k;
                    let phase = self.tick as f64 * 0.7;
                    let mut spots: Vec<P> = Vec::with_capacity(n);
                    for i in 0..n {
                        let a = phase + i as f64 / n as f64 * std::f64::consts::TAU;
                        let x = spot[0] + a.cos() * ring;
                        let z = spot[2] + a.sin() * ring;
                        spots.push(
                            cx.ground_below([x, spot[1] + 1.5, z], 3.0, 8.0)
                                .unwrap_or([x, spot[1], z]),
                        );
                    }
                    toll::drop_coins(cx.entity.id(), &spots);
                    self.sound.push((center, Playing::new(BURST)));
                    self.step = Step::Leave { left: 10 };
                } else {
                    self.step = Step::Wind { left: left - 1, spot };
                }
            }
            Step::Leave { left } => {
                if left <= 1 {
                    self.tick_sounds(cx);
                    return Progress::Done;
                }
                self.step = Step::Leave { left: left - 1 };
            }
        }
        self.tick_sounds(cx);
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
