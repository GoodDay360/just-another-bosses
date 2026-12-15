//! Cinder Rods: the Blaze tears rods from its own body and hurls them like javelins, one after
//! another. Each rod is aimed at someone (a line from the Blaze to a ring where it will land,
//! ember while it follows, white-hot once locked); it strikes the ring (physical: a shield
//! raised toward the ring's centre holds), sticks there smouldering, and a moment later bursts in a cross of
//! flame along and across its flight (soul fire: step off the drawn arms).
//!
//! The next throw starts as the last rod lands, so the crosses overlap a beat behind the throws.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Debris};
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::kit::{self, EMBER, FIRE_BLAST, LOCK};

pub const CONFIG: &str = "\
[cinder_rods]
# Rods hurled at marked rings, each bursting in a cross of flame a moment after it lands.
range = 26.0
# The rod's strike (physical: armor and a shield facing the Blaze help) and the cross (soul).
damage = 10.0
cross_damage = 6.0
rods = 3
rods_enraged = 4
";

const IMPACT_RADIUS: f64 = 1.6;
/// The cross: each arm this long from the rod, this wide each side.
const ARM: f64 = 4.5;
const ARM_HALF: f64 = 0.7;
const FLIGHT: i32 = 6;
/// Ticks a rod smoulders before its cross bursts (white-hot for the last `LOCK`).
const SMOULDER: i32 = 18;

const THROW: Score = &[
    hit(0, "entity.blaze.ambient", 0.6, 3.0),
    hit(0, "block.chain.break", 0.5, 2.0),
    roll(4, "block.fire.ambient", 0.6, 2.0, 3, 4, 0.15),
];
const LAUNCH: Score = &[hit(0, "item.trident.throw", 0.6, 3.0), hit(0, "entity.blaze.shoot", 0.7, 2.0)];
const STRIKE: Score = &[
    hit(0, "item.trident.hit_ground", 0.5, 3.0),
    hit(0, "block.anvil.land", 0.5, 1.5),
    hit(1, "block.basalt.break", 0.5, 2.0),
];
const BURST: Score = &[hit(0, "item.firecharge.use", 0.5, 3.0), hit(0, "entity.blaze.shoot", 0.5, 3.0), hit(2, "block.fire.ambient", 0.5, 3.0)];

struct Settings {
    range: f64,
    damage: f32,
    cross: f32,
    rods: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(super::NAME);
        let key = if enraged { "cinder_rods.rods_enraged" } else { "cinder_rods.rods" };
        Self {
            range: v.ranged("cinder_rods.range", 26.0, 4.0, 64.0),
            damage: v.ranged("cinder_rods.damage", 10.0, 0.0, 1000.0) as f32,
            cross: v.ranged("cinder_rods.cross_damage", 6.0, 0.0, 1000.0) as f32,
            rods: v.ranged(key, if enraged { 4.0 } else { 3.0 }, 1.0, 10.0) as i32,
        }
    }
}

enum Flight {
    /// Aiming: `left` ticks to the throw.
    Aim { left: i32 },
    /// In the air, tick `t`.
    Air { t: i32 },
    /// Stuck in the ground, `left` ticks to its cross.
    Stuck { left: i32 },
}

struct Rod {
    prop: Option<Prop>,
    from: P,
    to: P,
    dir: [f64; 2],
    flight: Flight,
}

pub struct CinderRods {
    settings: Settings,
    focus: Option<u32>,
    rods: Vec<Rod>,
    thrown: i32,
    first: bool,
    sound: Vec<(P, Playing)>,
    ended: i32,
}

impl CinderRods {
    pub fn start(cx: &mut Ctx<'_>, _rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let settings = Settings::load(enraged);
        cx.aim_at(focus, settings.range)?;
        let at = cx.eyes()?;
        Some(Self {
            settings,
            focus,
            rods: Vec::new(),
            thrown: 0,
            first: true,
            sound: vec![(at, Playing::new(THROW))],
            ended: 0,
        })
    }

    /// A new rod in the Blaze's grasp, aiming.
    fn draw_rod(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let Some(eyes) = cx.eyes() else { return };
        let hand = shape::up(eyes, 0.8);
        let wind = if self.first {
            kit::windup(rng, 16, 10, 0.0)
        } else {
            kit::windup(rng, 9, 5, 0.3)
        };
        self.first = false;
        let pose = Pose::sized(2.2).turned(shape::quat([0.0, 0.0, 1.0], -std::f32::consts::FRAC_PI_4));
        let prop = Prop::spawn(cx.host, cx.dimension, Body::Item("minecraft:blaze_rod"), hand, [0.0, 0.0], pose, Style::glowing(EMBER as i32).glide(2));
        self.rods.push(Rod {
            prop,
            from: hand,
            to: hand,
            dir: [0.0, 1.0],
            flight: Flight::Aim { left: wind + LOCK },
        });
        self.thrown += 1;
    }

    fn aim(&self, cx: &Ctx<'_>, rod: &mut Rod) {
        let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.4) else { return };
        let ground = cx.ground_below(shape::up(target, 0.5), 2.0, 6.0).unwrap_or(target);
        rod.to = ground;
        rod.dir = shape::flat_dir(rod.from, ground);
    }
}

impl Attack for CinderRods {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        // A rod in hand while none is aiming and some are left.
        let aiming = self.rods.iter().any(|r| matches!(r.flight, Flight::Aim { .. } | Flight::Air { .. }));
        if !aiming && self.thrown < self.settings.rods {
            self.draw_rod(cx, rng);
        }
        let mut sounds = Vec::new();
        let mut i = 0;
        while i < self.rods.len() {
            let mut rod = self.rods.remove(i);
            let keep = match rod.flight {
                Flight::Aim { left } => {
                    let locked = left <= LOCK;
                    if !locked {
                        if let Some(eyes) = cx.eyes() {
                            rod.from = shape::up(eyes, 0.8);
                        }
                        self.aim(cx, &mut rod);
                    }
                    if let Some(prop) = &rod.prop {
                        // Held overhead, tip toward its mark, quivering as it heats.
                        let yaw = shape::yaw_of(rod.dir);
                        let pitch = if locked { 70.0 } else { 40.0 + (left as f32 * 0.9).sin() * 6.0 };
                        prop.glide(cx.host, rod.from, Some([yaw, pitch]));
                    }
                    let mut line = shape::line(shape::up(rod.from, -1.0), shape::up(rod.to, 0.1), (shape::flat_distance(rod.from, rod.to) / 1.2) as usize + 2);
                    line.retain(|p| shape::flat_distance(*p, rod.to) > IMPACT_RADIUS);
                    line.extend(shape::ring(shape::up(rod.to, 0.1), IMPACT_RADIUS, 14, 0.0));
                    kit::danger(cx, &line, locked);
                    if left == LOCK {
                        sound::play(cx.host, cx.level, "block.respawn_anchor.charge", rod.to, 1.5, 1.2, Tier::Danger);
                    }
                    if left <= 1 {
                        sounds.push((rod.from, Playing::new(LAUNCH)));
                        rod.flight = Flight::Air { t: 0 };
                    } else {
                        rod.flight = Flight::Aim { left: left - 1 };
                    }
                    true
                }
                Flight::Air { t } => {
                    let k = (t + 1) as f64 / FLIGHT as f64;
                    let mut at = shape::lerp(rod.from, shape::up(rod.to, 0.6), k);
                    at[1] += (k * std::f64::consts::PI).sin() * 1.5;
                    if let Some(prop) = &rod.prop {
                        prop.glide(cx.host, at, Some([shape::yaw_of(rod.dir), 90.0 + 30.0 * k as f32]));
                    }
                    look::puff(cx.host, cx.level, &Look::of(Pt::Flame).spread(0.1, 0.1, 0.1).count(3), at, Tier::Show);
                    if t + 1 >= FLIGHT {
                        // It strikes.
                        let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.9, 0.45);
                        let direct = rod.prop.as_ref().and_then(|p| cx.host.entity(p.id()));
                        strike::disc(cx, rod.to, IMPACT_RADIUS, 2.5, blow, 1.0, direct);
                        impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(rod.to, 0.3), &FIRE_BLAST, Tier::Show);
                        Debris::burst(cx.host, cx.dimension, "minecraft:netherrack", rod.to, 3, 0.4, 0.3, rng);
                        look::puff(cx.host, cx.level, &Look::block("minecraft:netherrack").spread(0.6, 0.2, 0.6).speed(0.2).count(16), rod.to, Tier::Show);
                        sounds.push((rod.to, Playing::new(STRIKE)));
                        if let Some(prop) = &rod.prop {
                            // Stuck, leaning back along its flight.
                            prop.glide(cx.host, shape::up(rod.to, 1.0), Some([shape::yaw_of(rod.dir), 150.0]));
                        }
                        rod.flight = Flight::Stuck { left: SMOULDER };
                    } else {
                        rod.flight = Flight::Air { t: t + 1 };
                    }
                    true
                }
                Flight::Stuck { left } => {
                    let locked = left <= LOCK;
                    let across = shape::turn(rod.dir, std::f64::consts::FRAC_PI_2);
                    let mut arms = shape::strip(shape::ahead(rod.to, rod.dir, -ARM), rod.dir, ARM * 2.0, ARM_HALF, 10, 3);
                    arms.extend(shape::strip(shape::ahead(rod.to, across, -ARM), across, ARM * 2.0, ARM_HALF, 10, 3));
                    for p in &mut arms {
                        p[1] += 0.1;
                    }
                    kit::danger(cx, &arms, locked);
                    if left % 3 == 0 {
                        look::puff(cx.host, cx.level, &Look::of(Pt::Lava).spread(0.2, 0.3, 0.2), shape::up(rod.to, 1.0), Tier::Ambient);
                    }
                    if left <= 1 {
                        let blow = Blow::new(self.settings.cross, Kind::Soul).push(0.5, 0.5);
                        for dir in [rod.dir, across] {
                            let from = shape::ahead(rod.to, dir, -ARM);
                            strike::lane(cx, from, dir, ARM * 2.0, ARM_HALF, 3.0, blow, None);
                            for k in 0..5 {
                                let at = shape::ahead(from, dir, ARM * 2.0 * (k as f64 + 0.5) / 5.0);
                                stage::play(cx.host, cx.dimension, Column::new(at, 3.5, 0.35, 3, 5, Look::of(Pt::Flame).spread(0.1, 0.3, 0.1)));
                            }
                        }
                        impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(rod.to, 0.5), &FIRE_BLAST, Tier::Show);
                        sounds.push((rod.to, Playing::new(BURST)));
                        if let Some(prop) = rod.prop.take() {
                            prop.remove(cx.host);
                        }
                        false
                    } else {
                        rod.flight = Flight::Stuck { left: left - 1 };
                        true
                    }
                }
            };
            if keep {
                self.rods.insert(i, rod);
                i += 1;
            }
        }
        self.sound.extend(sounds);
        self.sound.retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
        if self.rods.is_empty() && self.thrown >= self.settings.rods {
            self.ended += 1;
            if self.ended > 4 {
                return Progress::Done;
            }
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for rod in self.rods.drain(..) {
            if let Some(prop) = rod.prop {
                prop.remove(host);
            }
        }
    }
}
