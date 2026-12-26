//! Burrow Dig (The Buried Things): the Rootkeeper's signature. It roots itself in place and digs
//! at range under its prey's ground.
//!
//! A wide circle at the prey's feet is marked (turned earth while it can still follow, sprout
//! green once locked), the Rootkeeper digging where it stands. When the circle closes, the
//! ground erupts: physical damage to everyone inside (a raised shield facing the Rootkeeper
//! blocks it) and a shove. Around the scar it turns up **two relics** — old seeds that pop free
//! as glowing pickups, a shield of Absorption and a burst of Speed to the player who grabs one —
//! and **one root pod** that swells with its own closing ring and bursts a beat later (Soul);
//! read the marks: take the relics, leave the pod.
use mod_api::{ServerHost, Tag};

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Debris, Shockwave, Spikes};
use crate::common::cine::tell::Voices;
use crate::common::damage::Kind;
use crate::common::fx;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};

pub const CONFIG: &str = "\
[burrow_dig]
# The Rootkeeper roots itself and digs at range under the prey: the marked circle erupts
# (Physical, a shield facing the Rootkeeper blocks it), turning up two relics and one root pod
# that bursts a beat later. Grab a relic for Absorption and Speed; leave the pod's circle.
range = 28.0
radius = 4.2
damage = 13.0
pod_damage = 9.5
pod_radius = 3.0
pod_seconds = 1.3
wind_up_ticks = 20
wind_up_jitter = 5
weight = 1.0
";

const CALL: Score = &[
    hit(0, "entity.sniffer.digging", 0.6, 4.0),
    hit(0, "block.rooted_dirt.place", 0.6, 3.5),
    roll(3, "block.gravel.break", 0.6, 3.0, 5, 2, 0.08),
    hit(12, "item.goat_horn.sound.4", 0.55, 3.5),
];
const DIG: Score = &[
    hit(0, "block.rooted_dirt.break", 0.5, 5.0),
    roll(0, "block.mud.break", 0.55, 4.0, 5, 2, 0.08),
    hit(1, "entity.sniffer.sniffing", 0.6, 4.0),
];
const POD: Score = &[
    hit(0, "block.mangrove_roots.break", 0.55, 5.0),
    hit(0, "entity.generic.explode", 0.7, 4.0),
    roll(1, "block.roots.break", 0.6, 4.0, 4, 2, 0.06),
];
const RELIC: Score = &[
    hit(0, "entity.experience_orb.pickup", 0.7, 3.5),
    roll(1, "block.amethyst_block.chime", 0.8, 3.0, 3, 2, 0.1),
];

const DIG_BLAST: Blast = Blast {
    radius: 4.2,
    centre: "minecraft:explosion_emitter",
    scatter: &[("minecraft:mycelium", 5), ("minecraft:poof", 3)],
    sound: "minecraft:block.rooted_dirt.break",
};

const POD_BLAST: Blast = Blast {
    radius: 3.4,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:mycelium", 4), ("minecraft:poof", 3)],
    sound: "minecraft:block.mangrove_roots.break",
};

/// Ticks the relics stay grabbable after the pod has burst, before the Rootkeeper moves on.
const AFTER_TICKS: i32 = 30;
/// Ticks a relic lies on the ground before the Rootkeeper's pull reclaims it.
const RELIC_TICKS: i32 = 300;

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    radius: f64,
    damage: f32,
    pod_damage: f32,
    pod_radius: f64,
    pod_ticks: i32,
    wind: i32,
    jitter: i32,
}

impl Settings {
    fn load() -> Self {
        Self {
            range: aim::value("burrow_dig.range", 28.0, 4.0, 64.0),
            radius: aim::value("burrow_dig.radius", 4.2, 1.5, 8.0),
            damage: aim::value("burrow_dig.damage", 13.0, 0.0, 1000.0) as f32,
            pod_damage: aim::value("burrow_dig.pod_damage", 9.5, 0.0, 1000.0) as f32,
            pod_radius: aim::value("burrow_dig.pod_radius", 3.0, 1.2, 6.0),
            pod_ticks: (aim::value("burrow_dig.pod_seconds", 1.3, 0.4, 4.0) * 20.0)
                .round()
                .max(8.0) as i32,
            wind: aim::value("burrow_dig.wind_up_ticks", 20.0, 4.0, 200.0) as i32,
            jitter: aim::value("burrow_dig.wind_up_jitter", 5.0, 0.0, 100.0) as i32,
        }
    }
}

struct Pod {
    at: P,
    radius: f64,
    left: i32,
    total: i32,
    prop: Option<Prop>,
}

struct Relic {
    id: u32,
    at: P,
    left: i32,
}

pub struct BurrowDig {
    settings: Settings,
    focus: Option<u32>,
    center: P,
    left: i32,
    total: i32,
    dug: bool,
    locked: bool,
    pods: Vec<Pod>,
    relics: Vec<Relic>,
    after: i32,
    voices: Voices,
    tick: i32,
}

impl BurrowDig {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>) -> Option<Self> {
        let settings = Settings::load();
        let target = cx.aim_at(focus, settings.range)?;
        let center = aim::ground(cx, target);
        let left = aim::windup(rng, settings.wind, settings.jitter, 0.15) + PALETTE.lock;
        let mut voices = Voices::default();
        if let Some(eyes) = cx.eyes() {
            voices.play(eyes, CALL);
        }
        Some(Self {
            settings,
            focus,
            center,
            left,
            total: left,
            dug: false,
            locked: false,
            pods: Vec::new(),
            relics: Vec::new(),
            after: 0,
            voices,
            tick: 0,
        })
    }

    fn dig(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        self.dug = true;
        let center = self.center;
        let radius = self.settings.radius;
        let source = cx
            .position()
            .map(|p| aim::ground(cx, p))
            .unwrap_or(center);
        let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.9, 0.4);
        for (entity, _) in aim::near(cx, center, radius) {
            strike::land(cx, entity, source, blow, None);
        }
        let up = shape::up(center, 0.6);
        impact::flash(cx.host, cx.level, up, aim::LOCKED, Tier::Show);
        impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(center, 0.4), &DIG_BLAST, Tier::Show);
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(shape::up(center, 0.08), radius + 1.6, 10, Look::of(Pt::Mycelium).count(2))
                .trail(Look::of(Pt::Poof)),
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::block("minecraft:rooted_dirt").spread(radius * 0.5, 0.25, radius * 0.5).speed(0.2).count(20),
            shape::up(center, 0.4),
            Tier::Show,
        );
        let ring: Vec<P> = (0..10)
            .map(|k| {
                let a = k as f64 / 10.0 * std::f64::consts::TAU;
                shape::ahead(center, [a.cos(), a.sin()], radius * 0.66)
            })
            .collect();
        Spikes::erupt(cx.host, cx.dimension, "minecraft:rooted_dirt", &ring, 2.0, 0.65, 2, 16, 9, rng);
        Debris::burst(cx.host, cx.dimension, "minecraft:rooted_dirt", shape::up(center, 0.4), 8, 0.6, 0.3, rng);
        sound::play(cx.host, cx.level, "block.rooted_dirt.break", shape::up(center, 0.4), 3.4, 0.6, Tier::Danger);
        self.voices.play(shape::up(center, 0.4), DIG);
        // Two relics and one root pod surface in a ring around the scar.
        let n = 3usize;
        let base_a = rng.unit() * std::f64::consts::TAU;
        let hazard = (rng.unit() * n as f64) as usize % n;
        let ring_r = radius + 1.5;
        for i in 0..n {
            let a = base_a + i as f64 / n as f64 * std::f64::consts::TAU;
            let flat = [center[0] + ring_r * a.cos(), center[1], center[2] + ring_r * a.sin()];
            let spot = aim::ground(cx, [flat[0], flat[1] + 1.0, flat[2]]);
            if i == hazard {
                let prop = Prop::spawn(
                    cx.host,
                    cx.dimension,
                    Body::Item("minecraft:pitcher_pod"),
                    shape::up(spot, 0.6),
                    [0.0, 0.0],
                    Pose::sized(2.2),
                    Style::glowing(aim::LOCKED as i32).glide(2),
                );
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::block("minecraft:rooted_dirt").spread(0.4, 0.3, 0.4).count(10),
                    shape::up(spot, 0.5),
                    Tier::Show,
                );
                sound::play(cx.host, cx.level, "entity.sniffer.sniffing", shape::up(spot, 0.5), 2.4, 0.8, Tier::Danger);
                self.pods.push(Pod {
                    at: spot,
                    radius: self.settings.pod_radius,
                    left: self.settings.pod_ticks,
                    total: self.settings.pod_ticks,
                    prop,
                });
            } else {
                let Tag::Compound(nbt) = fx::compound(vec![
                    ("Item", fx::compound(vec![("id", fx::string("minecraft:torchflower_seeds")), ("count", Tag::Int(1))])),
                    ("PickupDelay", Tag::Short(0)),
                    ("Age", Tag::Short(0)),
                    ("GlowColorOverride", Tag::Int(0xffd76a as i32)),
                    ("Tags", Tag::List(vec![fx::string(crate::FX_TAG)])),
                ]) else {
                    continue;
                };
                if let Some(id) = fx::summon_helper(cx.host, cx.dimension, "minecraft:item", shape::up(spot, 0.4), nbt) {
                    if let Some(e) = cx.host.entity(id) {
                        let _ = e.set_velocity(cx.host, [rng.range(-0.1, 0.1), 0.26, rng.range(-0.1, 0.1)]);
                    }
                    look::puff(cx.host, cx.level, &Look::dust(aim::LOCKED, 1.5).spread(0.3, 0.3, 0.3).count(10), shape::up(spot, 0.5), Tier::Show);
                    self.relics.push(Relic {
                        id,
                        at: spot,
                        left: RELIC_TICKS,
                    });
                }
            }
        }
    }
}

impl Attack for BurrowDig {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        if !self.dug {
            if self.left > PALETTE.lock
                && let Some(target) = cx.aim_at(self.focus, self.settings.range)
            {
                self.center = aim::ground(cx, target);
            }
            let pts = aim::circle_points(self.center, self.settings.radius, self.left.max(1), self.total.max(1));
            PALETTE.draw(cx, &pts, self.left);
            if self.tick % 4 == 0
                && let Some(me) = cx.position()
            {
                let ground = aim::ground(cx, me);
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::block("minecraft:rooted_dirt").spread(1.2, 0.2, 1.2).speed(0.08).count(4),
                    shape::up(ground, 0.3),
                    Tier::Ambient,
                );
            }
            if self.left == PALETTE.lock && !self.locked {
                self.locked = true;
                sound::play(
                    cx.host,
                    cx.level,
                    "entity.sniffer.digging",
                    shape::up(self.center, 0.8),
                    3.0,
                    0.9,
                    Tier::Danger,
                );
            }
            self.left -= 1;
            if self.left <= 0 {
                self.dig(cx, rng);
            }
        } else {
            // The pods swell and burst.
            for index in 0..self.pods.len() {
                let pod = &mut self.pods[index];
                let pts = aim::circle_points(pod.at, pod.radius, pod.left.max(1), pod.total);
                PALETTE.draw(cx, &pts, pod.left);
                if pod.prop.is_some() {
                    if self.tick % 4 == 0 {
                        look::puff(cx.host, cx.level, &Look::block("minecraft:mangrove_roots").spread(0.2, 0.2, 0.2).count(3), shape::up(pod.at, 0.7), Tier::Ambient);
                        sound::play(cx.host, cx.level, "block.roots.break", shape::up(pod.at, 0.5), 1.4, 0.8, Tier::Ambient);
                    }
                }
                pod.left -= 1;
                if pod.left <= 0 {
                    let at = pod.at;
                    let radius = pod.radius;
                    if let Some(prop) = pod.prop.take() {
                        prop.remove(cx.host);
                    }
                    let blow = Blow::new(self.settings.pod_damage, Kind::Soul).push(0.7, 0.3);
                    for (entity, _) in aim::near(cx, at, radius) {
                        strike::land(cx, entity, at, blow, None);
                    }
                    impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 0.6), &POD_BLAST, Tier::Show);
                    stage::play(cx.host, cx.dimension, Shockwave::new(at, radius + 1.4, 8, Look::of(Pt::Mycelium).count(2)).trail(Look::of(Pt::Poof)));
                    let ring = shape::ring(shape::up(at, 0.0), radius * 0.5, 6, 0.0);
                    Spikes::erupt(cx.host, cx.dimension, "minecraft:mangrove_roots", &ring, 1.9, 0.6, 2, 14, 9, rng);
                    Debris::burst(cx.host, cx.dimension, "minecraft:rooted_dirt", shape::up(at, 0.4), 5, 0.55, 0.3, rng);
                    sound::play(cx.host, cx.level, "block.mangrove_roots.break", shape::up(at, 0.4), 3.0, 0.75, Tier::Danger);
                    self.voices.play(shape::up(at, 0.4), POD);
                }
            }
            self.pods.retain(|p| p.left > 0);
            // The relics: grab them before the Rootkeeper's pull reclaims them.
            let mut picked = Vec::new();
            for index in 0..self.relics.len() {
                let (id, at, left) = {
                    let r = &self.relics[index];
                    (r.id, r.at, r.left)
                };
                if cx.host.entity(id).is_none() {
                    // Taken: the player nearest the spot gets the relic's gift.
                    let winner = aim::near(cx, at, 4.0).into_iter().min_by(|a, b| {
                        shape::flat_distance(a.1, at).total_cmp(&shape::flat_distance(b.1, at))
                    });
                    if let Some((entity, _)) = winner {
                        aim::lay(cx, entity, "minecraft:absorption", 200, 1);
                        aim::lay(cx, entity, "minecraft:speed", 120, 0);
                        let up = shape::up(at, 0.9);
                        look::puff(cx.host, cx.level, &Look::dust(aim::LOCKED, 1.6).spread(0.4, 0.6, 0.4).count(14), up, Tier::Show);
                        sound::play(cx.host, cx.level, "entity.experience_orb.pickup", up, 2.2, 1.2, Tier::Danger);
                        self.voices.play(up, RELIC);
                    }
                    fx::discard_helper(cx.host, id);
                    picked.push(index);
                } else if left <= 1 {
                    fx::discard_helper(cx.host, id);
                    picked.push(index);
                }
            }
            for index in picked.into_iter().rev() {
                self.relics.remove(index);
            }
            for r in &mut self.relics {
                r.left -= 1;
            }
            // Once the pod is spent, give the relics a short window, then move on.
            if self.pods.is_empty() {
                if self.relics.is_empty() {
                    self.voices.tick(cx.host, cx.level);
                    return Progress::Done;
                }
                if self.after <= 0 {
                    self.after = AFTER_TICKS;
                }
                self.after -= 1;
                if self.after <= 1 {
                    for r in self.relics.drain(..) {
                        fx::discard_helper(cx.host, r.id);
                    }
                    self.voices.tick(cx.host, cx.level);
                    return Progress::Done;
                }
            }
        }
        self.voices.tick(cx.host, cx.level);
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for pod in &mut self.pods {
            if let Some(prop) = pod.prop.take() {
                prop.remove(host);
            }
        }
        for r in self.relics.drain(..) {
            fx::discard_helper(host, r.id);
        }
    }
}
