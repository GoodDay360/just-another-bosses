//! Anchor Toss — the Drowned Captain's signature: **Anchor Chain**.
//!
//! He hurls a heavy anchor in an arc onto a marked circle where his prey stands (it follows them
//! until it locks brass). If it lands on them (physical: a raised shield facing the Captain
//! blocks it) the anchor bites and a **chain** links it to him — the anchor sits on the ground
//! with a strikeable hitbox, and while the chain holds he hauls the hooked player toward him and
//! reels in for a heavy slam around himself (marked before it lands).
//!
//! **Sever the chain:** strike the anchor's hitbox. The chain snaps, the haul and slam end at
//! once, and the Captain stumbles dazed for the opening. (Out of reach of the anchor's circle at
//! impact and the hook misses altogether.) Below half health the haul is quicker and harder.
use mod_api::{ServerHost, Tag};

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit};
use crate::common::cine::stage::{self, Shockwave};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::fx;
use crate::common::rng::Rng;
use crate::common::strike::Blow;
use crate::common::strikes;
use crate::FX_TAG;

use super::{danger, ground_at, hit_disc, landing, mark_points, score, warn_sound, BRASS, BRINE, LOCK, NAME};

pub const CONFIG: &str = "\
[anchor_toss]
# The anchor lands in a circle (radius) where the prey stands: physical damage (a raised shield
# facing the Captain blocks it). If it lands on them the chain bites: the hooked prey is hauled
# toward the Captain (pull, stopping at pull_stop blocks) for haul_seconds, then he slams around
# himself (slam_radius, slam_damage; shield facing the Captain blocks it). Strike the anchor's
# hitbox to sever the chain: the haul ends and the Captain stumbles (stumble_seconds).
range = 44.0
radius = 2.4
impact_damage = 6.0
slam_radius = 2.8
slam_damage = 11.0
haul_seconds = 3.2
pull = 0.26
pull_stop = 1.9
stumble_seconds = 1.6
flight_ticks = 10
";

/// Ticks before the slam that its circle is drawn (the slam itself locks in the last `LOCK`).
const SLAM_WARN: i32 = 18;

const OPEN: Score = &[
    hit(0, "item.trident.throw", 0.65, 4.0),
    hit(0, "block.chain.place", 0.7, 3.0),
    hit(2, "entity.drowned.ambient", 0.8, 3.0),
];
const HOOK: Score = &[
    hit(0, "block.chain.place", 0.5, 4.5),
    hit(0, "entity.drowned.shoot", 0.8, 3.0),
    hit(2, "entity.drowned.ambient", 0.7, 3.0),
];
const SLAM: Score = &[
    hit(0, "entity.generic.splash", 0.6, 4.5),
    hit(0, "item.trident.hit_ground", 0.55, 4.0),
    hit(0, "entity.drowned.hurt", 0.7, 3.5),
];
const SEVER: Score = &[
    hit(0, "block.chain.break", 0.6, 4.5),
    hit(0, "block.glass.break", 0.8, 3.5),
    hit(2, "entity.drowned.hurt", 0.6, 4.0),
    hit(4, "entity.drowned.ambient", 0.7, 3.0),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    radius: f64,
    impact_damage: f32,
    slam_radius: f64,
    slam_damage: f32,
    haul: i32,
    pull: f64,
    pull_stop: f64,
    stumble: i32,
    flight: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let ticks = |key: &str, default: f64| -> i32 {
            (v.ranged(key, default, 0.05, 30.0) * 20.0).round() as i32
        };
        let haul = ticks("anchor_toss.haul_seconds", 3.2);
        let stumble = ticks("anchor_toss.stumble_seconds", 1.6);
        let pull = v.ranged("anchor_toss.pull", 0.26, 0.0, 1.0);
        Self {
            range: v.ranged("anchor_toss.range", 44.0, 8.0, 64.0),
            radius: v.ranged("anchor_toss.radius", 2.4, 1.0, 8.0),
            impact_damage: v.ranged("anchor_toss.impact_damage", 6.0, 0.0, 1000.0) as f32,
            slam_radius: v.ranged("anchor_toss.slam_radius", 2.8, 1.0, 8.0),
            slam_damage: v.ranged("anchor_toss.slam_damage", 11.0, 0.0, 1000.0) as f32,
            haul: if enraged { (haul as f64 * 0.85).round() as i32 } else { haul },
            pull: if enraged { pull * 1.25 } else { pull },
            pull_stop: v.ranged("anchor_toss.pull_stop", 1.9, 0.5, 6.0),
            stumble,
            flight: v.ranged("anchor_toss.flight_ticks", 10.0, 4.0, 30.0) as i32,
        }
    }
}

enum Phase {
    Aim { left: i32, total: i32, at: P, warned: bool },
    Flight { left: i32, total: i32, from: P, at: P, prop: Option<Prop> },
    Haul {
        left: i32,
        at: P,
        hooked: u32,
        hit: Option<u32>,
        prop: Option<Prop>,
        warned: bool,
    },
    Stumble { left: i32 },
    Settle { left: i32 },
    Done,
}

pub struct AnchorToss {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    tick: i32,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

fn anchor_prop(cx: &mut Ctx<'_>, at: P) -> Option<Prop> {
    Prop::spawn(
        cx.host,
        cx.dimension,
        Body::Block("minecraft:lodestone"),
        at,
        [0.0, 0.0],
        Pose::block([0.7, 0.7, 0.7]),
        Style::glowing(BRASS as i32).glide(2),
    )
}

impl AnchorToss {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let at = landing(cx, cx.aim_at(focus, settings.range * 1.5)?);
        let total = tell::windup(rng, 22, 10, 0.3).max(LOCK + 4);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        Some(Self {
            settings,
            focus,
            k,
            tick: 0,
            phase: Phase::Aim {
                left: total,
                total,
                at,
                warned: false,
            },
            sound,
        })
    }

    /// Angle of the chain's anchor from the Captain.
    fn anchor_point(at: P) -> P {
        shape::up(at, 0.35)
    }
}

impl Attack for AnchorToss {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Aim {
                left,
                total,
                mut at,
                mut warned,
            } => {
                let radius = self.settings.radius * self.k;
                if left > LOCK
                    && let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5)
                {
                    at = landing(cx, target);
                }
                let points = mark_points(at, radius, left, total);
                danger(cx, &points, left);
                if !warned && left <= LOCK {
                    warned = true;
                    warn_sound(cx, "item.trident.throw", shape::up(at, 0.8), 1.7, 1.4);
                }
                if left <= 1 {
                    let from = cx
                        .eyes()
                        .map(|eyes| shape::up(eyes, 0.4))
                        .unwrap_or(shape::up(at, 1.2));
                    let prop = anchor_prop(cx, from);
                    let flight = self.settings.flight;
                    Phase::Flight {
                        left: flight,
                        total: flight,
                        from,
                        at,
                        prop,
                    }
                } else {
                    Phase::Aim {
                        left: left - 1,
                        total,
                        at,
                        warned,
                    }
                }
            }
            Phase::Flight {
                left,
                total,
                from,
                at,
                mut prop,
            } => {
                let progress = 1.0 - (left - 1).max(0) as f64 / total.max(1) as f64;
                let mut pos = shape::lerp(from, shape::up(at, 0.4), progress);
                pos[1] += (progress * std::f64::consts::PI).sin() * 2.2 * self.k;
                if let Some(anchor) = &prop {
                    anchor.glide(cx.host, pos, None);
                }
                // The landing circle is locked in while the anchor is in the air.
                let radius = self.settings.radius * self.k;
                let points = mark_points(at, radius, 1, 1);
                danger(cx, &points, 1);
                if left <= 1 {
                    let captain = cx.position().unwrap_or(at);
                    let blow = Blow::new(self.settings.impact_damage, Kind::Physical).push(0.5, 0.3);
                    let struck = hit_disc(cx, at, radius, 3.0 * self.k, captain, blow, 0.5);
                    impact::flash(cx.host, cx.level, shape::up(at, 0.6), BRASS, Tier::Show);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Splash).spread(radius * 0.4, 0.3, radius * 0.4).count(12),
                        shape::up(at, 0.4),
                        Tier::Show,
                    );
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Shockwave::new(shape::up(at, 0.08), radius + 1.2, 8, Look::dust(BRINE, 1.6)),
                    );
                    let hooked = struck
                        .iter()
                        .copied()
                        .find(|entity| Some(entity.id()) == self.focus)
                        .or_else(|| struck.first().copied());
                    if let Some(prey) = hooked {
                        // Keep the anchor on the ground and open its strikeable hitbox.
                        if let Some(anchor) = &prop {
                            anchor.glide(cx.host, Self::anchor_point(at), None);
                        }
                        let hitbox = fx::compound(vec![
                            ("width", fx::float(1.1)),
                            ("height", fx::float(1.1)),
                            ("response", Tag::Byte(1)),
                            ("Tags", Tag::List(vec![fx::string(FX_TAG)])),
                        ]);
                        let hit = match hitbox {
                            Tag::Compound(nbt) => {
                                fx::summon_helper(cx.host, cx.dimension, "minecraft:interaction", shape::up(at, 0.55), nbt)
                            }
                            _ => None,
                        };
                        if let Some(id) = hit {
                            strikes::watch(id);
                        }
                        score(&mut self.sound, shape::up(at, 0.6), HOOK);
                        Phase::Haul {
                            left: self.settings.haul,
                            at,
                            hooked: prey.id(),
                            hit,
                            prop,
                            warned: false,
                        }
                    } else {
                        if let Some(anchor) = prop.take() {
                            anchor.remove(cx.host);
                        }
                        Phase::Settle { left: 8 }
                    }
                } else {
                    Phase::Flight {
                        left: left - 1,
                        total,
                        from,
                        at,
                        prop,
                    }
                }
            }
            Phase::Haul {
                left,
                at,
                hooked,
                mut hit,
                mut prop,
                mut warned,
            } => {
                let anchor_at = Self::anchor_point(at);
                // Severed? The chain snaps and the Captain stumbles.
                if let Some(id) = hit
                    && strikes::take(id)
                {
                    strikes::forget(id);
                    fx::discard_helper(cx.host, id);
                    if let Some(anchor) = prop.take() {
                        anchor.remove(cx.host);
                    }
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::LargeSmoke).spread(0.5, 0.4, 0.5).speed(0.05).count(16),
                        anchor_at,
                        Tier::Show,
                    );
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::dust(BRASS, 1.8).spread(0.4, 0.4, 0.4).count(12),
                        anchor_at,
                        Tier::Show,
                    );
                    score(&mut self.sound, anchor_at, SEVER);
                    self.phase = Phase::Stumble {
                        left: self.settings.stumble,
                    };
                    self.sound
                        .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
                    return Progress::Running;
                }
                // The hooked prey: dragged toward the Captain.
                let prey = cx.host.entity(hooked).filter(|entity| {
                    cx.host
                        .living(*entity)
                        .and_then(|living| living.health(&*cx.host))
                        .is_some_and(|health| health > 0.0)
                });
                let Some(prey) = prey else {
                    if let Some(id) = hit.take() {
                        strikes::forget(id);
                        fx::discard_helper(cx.host, id);
                    }
                    if let Some(anchor) = prop.take() {
                        anchor.remove(cx.host);
                    }
                    self.phase = Phase::Settle { left: 8 };
                    self.sound
                        .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
                    return Progress::Running;
                };
                if let (Some(prey_pos), Some(captain)) = (prey.position(&*cx.host), cx.position()) {
                    let d = shape::flat_distance(prey_pos, captain);
                    if d > self.settings.pull_stop * self.k {
                        let dir = shape::flat_dir(prey_pos, captain);
                        let f = self.settings.pull * self.k;
                        prey.push(cx.host, [dir[0] * f, 0.02, dir[1] * f]);
                    }
                    // The chain itself.
                    if self.tick % 2 == 0 {
                        let taut = shape::line(anchor_at, shape::up(captain, 1.4 * self.k), 12);
                        look::draw(cx.host, cx.level, &Look::dust(BRASS, 1.45), &taut, Tier::Danger);
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::Bubble).spread(0.2, 0.2, 0.2).count(1),
                            shape::up(prey_pos, 0.8 * self.k),
                            Tier::Ambient,
                        );
                    }
                    // The slam circle around the Captain shows before the reel-in.
                    if left <= SLAM_WARN {
                        let ground = ground_at(cx, captain);
                        let radius = self.settings.slam_radius * self.k;
                        let points = mark_points(ground, radius, left, SLAM_WARN);
                        danger(cx, &points, left);
                        if !warned && left <= LOCK {
                            warned = true;
                            warn_sound(cx, "entity.drowned.shoot", shape::up(ground, 0.8), 1.8, 1.3);
                        }
                    }
                    if left <= 1 {
                        let ground = ground_at(cx, captain);
                        let radius = self.settings.slam_radius * self.k;
                        let blow = Blow::new(self.settings.slam_damage, Kind::Physical).push(0.7, 0.4);
                        let _ = hit_disc(cx, ground, radius, 3.5 * self.k, ground, blow, 0.5);
                        if let Some(id) = hit.take() {
                            strikes::forget(id);
                            fx::discard_helper(cx.host, id);
                        }
                        if let Some(anchor) = prop.take() {
                            anchor.remove(cx.host);
                        }
                        impact::flash(cx.host, cx.level, shape::up(ground, 0.8), BRASS, Tier::Show);
                        impact::blast(
                            cx.host,
                            cx.level,
                            Some(cx.entity),
                            shape::up(ground, 0.4),
                            &super::BRINE_BLAST,
                            Tier::Show,
                        );
                        stage::play(
                            cx.host,
                            cx.dimension,
                            Shockwave::new(shape::up(ground, 0.08), radius + 1.4, 9, Look::dust(BRINE, 1.7))
                                .trail(Look::of(Pt::Splash)),
                        );
                        score(&mut self.sound, shape::up(ground, 0.7), SLAM);
                        Phase::Settle { left: 12 }
                    } else {
                        Phase::Haul {
                            left: left - 1,
                            at,
                            hooked,
                            hit,
                            prop,
                            warned,
                        }
                    }
                } else {
                    Phase::Haul {
                        left: left - 1,
                        at,
                        hooked,
                        hit,
                        prop,
                        warned,
                    }
                }
            }
            Phase::Stumble { left } => {
                if left % 3 == 0
                    && let Some(feet) = cx.position()
                {
                    let ring = shape::ring(shape::up(feet, 1.6 * self.k), 0.6 * self.k, 7, left as f64 * 0.3);
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::tinted(Pt::Effect, BRINE).sized(1.4),
                        &ring,
                        Tier::Show,
                    );
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::LargeSmoke).spread(0.3 * self.k, 0.3 * self.k, 0.3 * self.k).count(1),
                        shape::up(feet, 1.2 * self.k),
                        Tier::Ambient,
                    );
                }
                if left <= 1 {
                    Phase::Done
                } else {
                    Phase::Stumble { left: left - 1 }
                }
            }
            Phase::Settle { left } => {
                if left % 3 == 0 {
                    let feet = cx.position().unwrap_or([0.0; 3]);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Bubble).spread(0.3, 0.2, 0.3).count(1),
                        feet,
                        Tier::Ambient,
                    );
                }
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
        match &mut self.phase {
            Phase::Flight { prop, .. } => {
                if let Some(anchor) = prop.take() {
                    anchor.remove(host);
                }
            }
            Phase::Haul { hit, prop, .. } => {
                if let Some(id) = hit.take() {
                    strikes::forget(id);
                    fx::discard_helper(host, id);
                }
                if let Some(anchor) = prop.take() {
                    anchor.remove(host);
                }
            }
            _ => {}
        }
    }
}
