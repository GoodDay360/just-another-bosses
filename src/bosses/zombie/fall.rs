//! Sovereign's Fall: the Hollow Lord's turn at half health of each phase.
//!
//! He tears a piece of the Rift open over a player's head: a dark sun of crying obsidian gathers
//! high above a marked ring (violet while it follows, soul-white once locked), then falls slowly
//! and drives into the ground. Everything inside the ring takes **soul** damage, most at the
//! centre: armor and shields will not save you; step out of the ring. After the impact he is
//! left standing in the dust for a moment — the pause before his second wind begins in earnest.
//! Every phase is a fresh entity, so it opens the Rift over the players' heads once in each.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Debris, Shockwave, Vortex};
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::hit::{self, GLOW, LOCK};
use super::{NAME, REACH};

pub const CONFIG: &str = "\
[sovereign_fall]
# Sovereign's Fall (half-health transition): a marked ring where a falling sun of soul lands.
# Soul damage, full at the centre and `edge_share` of it at the rim. Radius in
# vanilla-humanoid units (x bulk).
damage = 15.0
edge_share = 0.45
radius = 4.0
rise_ticks = 22
fall_ticks = 38
";

#[derive(Clone, Copy)]
struct Settings {
    damage: f32,
    edge: f32,
    radius: f64,
    rise: i32,
    fall: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            damage: v.ranged("sovereign_fall.damage", 15.0, 0.0, 1000.0) as f32,
            edge: v.ranged("sovereign_fall.edge_share", 0.45, 0.0, 1.0) as f32,
            radius: v.ranged("sovereign_fall.radius", 4.0, 1.0, 10.0),
            rise: v.ranged("sovereign_fall.rise_ticks", 22.0, 4.0, 120.0) as i32,
            fall: v.ranged("sovereign_fall.fall_ticks", 38.0, 6.0, 200.0) as i32,
        }
    }
}

const SETTLE: i32 = 16;
/// Height the sun gathers at, in vanilla-humanoid units x bulk.
const HIGH: f64 = 6.5;

const CUE: Score = &[
    hit(0, "entity.zombie.ambient", 0.4, 4.5),
    hit(0, "entity.ender_dragon.growl", 0.5, 3.0),
    roll(4, "entity.wither.hurt", 0.45, 2.5, 4, 8, 0.05),
    hit(20, "item.goat_horn.sound.0", 0.45, 4.5),
];
const FALL: Score = &[
    hit(0, "entity.ender_dragon.flap", 0.45, 4.0),
    roll(0, "block.fire.ambient", 0.4, 3.0, 8, 5, 0.03),
    hit(10, "item.trident.thunder", 0.5, 4.0),
];
const IMPACT: Score = &[
    hit(0, "entity.generic.explode", 0.4, 5.0),
    hit(0, "item.mace.smash_ground_heavy", 0.45, 4.5),
    hit(1, "entity.warden.sonic_boom", 0.5, 2.0),
    roll(4, "block.stone.break", 0.5, 3.0, 4, 3, -0.04),
];

const SUN_BLAST: Blast = Blast {
    radius: 8.0,
    centre: "minecraft:explosion_emitter",
    scatter: &[("minecraft:soul", 4), ("minecraft:large_smoke", 3), ("minecraft:squid_ink", 2)],
    sound: "minecraft:entity.generic.explode",
};

enum Step {
    Rise {
        left: i32,
    },
    Fall {
        t: i32,
    },
    Settle {
        left: i32,
    },
}

pub struct SovereignsFall {
    settings: Settings,
    k: f64,
    spot: P,
    radius: f64,
    prop: Option<Prop>,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl SovereignsFall {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng) -> Option<Self> {
        let target = cx.pick_target(rng, REACH, None)?;
        let at = target.position(&*cx.host)?;
        let spot = cx.ground_below(at, 3.0, 10.0).unwrap_or(at);
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let radius = settings.radius * k;
        let high = shape::up(spot, HIGH * k);
        let pose = Pose::block_centred([0.6 * k as f32; 3]).turned(shape::quat([0.4, 1.0, 0.3], 0.8));
        let prop = Prop::spawn(
            cx.host,
            cx.dimension,
            Body::Block("minecraft:crying_obsidian"),
            high,
            [0.0, 0.0],
            pose,
            Style::glowing(GLOW).glide(2),
        );
        let mut fall = Self {
            settings,
            k,
            spot,
            radius,
            prop,
            step: Step::Rise {
                left: settings.rise.max(LOCK + 2),
            },
            sound: Vec::new(),
            tick: 0,
        };
        fall.sound.push((high, Playing::new(CUE)));
        stage::play(
            cx.host,
            cx.dimension,
            Vortex {
                center: high,
                radius: radius,
                height: 4.0,
                ticks: settings.rise,
                arms: 6,
                inward: true,
                look: Look::of(Pt::SculkSoul),
                t: 0,
            },
        );
        Some(fall)
    }

    fn mark(&self, cx: &mut Ctx<'_>, locked: bool, frac: f64) {
        let ground = shape::up(self.spot, 0.12);
        let mut pts = shape::ring(ground, self.radius, 46, 0.0);
        let inner = (self.radius * frac.max(0.0)).max(0.5);
        pts.extend(shape::ring(ground, inner, ((36.0 * frac) as usize + 6).min(36), self.tick as f64 * 0.1));
        hit::danger(cx, &pts, locked);
    }

    fn sun_at(&self) -> P {
        let k = self.k;
        shape::up(self.spot, HIGH * k + 2.0)
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for SovereignsFall {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        let k = self.k;
        let settings = Settings::load();
        let step = std::mem::replace(&mut self.step, Step::Settle { left: 0 });
        match step {
            Step::Rise { left } => {
                let total = self.settings.rise.max(LOCK + 2);
                let frac = 1.0 - left as f64 / total as f64;
                let locked = left <= LOCK;
                self.mark(cx, locked, frac);
                // The dark sun grows overhead.
                let high = self.sun_at();
                if let Some(prop) = &mut self.prop {
                    prop.glide(cx.host, high, None);
                    if left == total - 1 {
                        prop.pose(
                            cx.host,
                            Pose::block_centred([1.1 * k as f32; 3])
                                .turned(shape::quat([0.4, 1.0, 0.3], 2.4)),
                            total.min(59),
                            Tier::Show,
                        );
                    }
                }
                if self.tick % 3 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::SculkSoul).spread(0.6, 0.6, 0.6).speed(0.04).count(3),
                        high,
                        Tier::Ambient,
                    );
                }
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.respawn_anchor.charge",
                        shape::up(self.spot, 0.5),
                        3.0,
                        0.5,
                        Tier::Danger,
                    );
                    impact::flash(cx.host, cx.level, high, 0xD8F6FF, Tier::Show);
                }
                if left <= 1 {
                    self.sound.push((self.sun_at(), Playing::new(FALL)));
                    self.step = Step::Fall { t: 0 };
                } else {
                    self.step = Step::Rise { left: left - 1 };
                }
            }
            Step::Fall { t } => {
                let ticks = settings.fall.max(6);
                let locked = true;
                self.mark(cx, locked, 1.0);
                let k_fall = (t + 1) as f64 / ticks as f64;
                // Slow at first, accelerating: the sun comes down.
                let down = k_fall * k_fall;
                let at = shape::up(self.spot, (HIGH * k + 2.0) * (1.0 - down) + 1.2 * k * down);
                if let Some(prop) = &self.prop {
                    prop.glide(cx.host, at, None);
                }
                let look = Look::of(Pt::Soul).spread(0.5, 0.7, 0.5).speed(0.05).count(4);
                look::puff(cx.host, cx.level, &look, at, Tier::Show);
                if t % 3 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::LargeSmoke).spread(0.7, 0.7, 0.7).speed(0.03).count(3),
                        at,
                        Tier::Show,
                    );
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.fire.ambient",
                        at,
                        2.5,
                        0.4,
                        Tier::Ambient,
                    );
                }
                if t + 1 >= ticks {
                    // Impact: soul damage, strongest at the centre.
                    let radius = self.radius;
                    let blow = Blow::new(self.settings.damage, Kind::Soul).push(1.2, 0.6);
                    if let Some(prop) = self.prop.take() {
                        prop.remove(cx.host);
                    }
                    for (entity, at) in hit::around(cx, self.spot, radius, 4.0 * k) {
                        let d = shape::flat_distance(at, self.spot);
                        if d > radius {
                            continue;
                        }
                        let share = 1.0 - (1.0 - self.settings.edge) * (d / radius) as f32;
                        let scaled = Blow {
                            damage: blow.damage * share,
                            ..blow
                        };
                        if strike::land(cx, entity, self.spot, scaled, None)
                            && let Some(p) = entity.position(&*cx.host)
                        {
                            hit::hit_sparks(cx, p);
                        }
                    }
                    impact::flash(
                        cx.host,
                        cx.level,
                        shape::up(self.spot, 1.2),
                        0xD8F6FF,
                        Tier::Show,
                    );
                    impact::blast(
                        cx.host,
                        cx.level,
                        Some(cx.entity),
                        shape::up(self.spot, 0.6),
                        &SUN_BLAST,
                        Tier::Show,
                    );
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Shockwave::new(self.spot, radius + 4.0, 16, hit::AIM),
                    );
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Column::new(
                            self.spot,
                            5.0 * k,
                            1.0 * k,
                            6,
                            14,
                            Look::of(Pt::SculkSoul).spread(0.3, 0.5, 0.3),
                        ),
                    );
                    Debris::burst(
                        cx.host,
                        cx.dimension,
                        "minecraft:crying_obsidian",
                        self.spot,
                        8,
                        0.7,
                        0.4,
                        rng,
                    );
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Soul).spread(radius * 0.5, 0.8, radius * 0.5).speed(0.12).count(36),
                        shape::up(self.spot, 1.0),
                        Tier::Show,
                    );
                    self.sound.push((self.spot, Playing::new(IMPACT)));
                    self.step = Step::Settle { left: SETTLE };
                } else {
                    self.step = Step::Fall { t: t + 1 };
                }
            }
            Step::Settle { left } => {
                if left % 5 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Smoke).spread(1.2, 0.3, 1.2).speed(0.02).count(3),
                        shape::up(self.spot, 0.3),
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

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(prop) = self.prop.take() {
            prop.remove(host);
        }
    }
}
