//! Burrow Dig: the Rootkeeper's signature. It lowers its great snout and plows a lane through
//! the earth toward its mark, turning up whatever was buried along the way.
//!
//! The plow is a strip (Physical, blockable facing it). The digs turn up two **relics** — old
//! seeds that pop free as glowing pickups, a shield of Absorption and a burst of Speed to the
//! player who grabs one — and one **pod**: a root pod that swells with its own closing ring
//! and bursts (Soul) a beat later. Read the marks: take the relics, leave the pod.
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
# A lane plowed through the earth; along it, two relics pop free and one root pod bursts a beat
# later (you can grab a relic first). The plow itself is Physical.
range = 28.0
length = 11.0
width = 3.2
dig_damage = 7.0
pod_damage = 7.0
pod_radius = 2.6
pod_seconds = 1.3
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

const POD_BLAST: Blast = Blast {
    radius: 2.8,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:mycelium", 4), ("minecraft:poof", 3)],
    sound: "minecraft:block.mangrove_roots.break",
};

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
    from: P,
    dir: [f64; 2],
    length: f64,
    half: f64,
    spots: Vec<P>,
    focus: Option<u32>,
    range: f64,
    left: i32,
    total: i32,
    dug: bool,
    locked: bool,
    dig_damage: f32,
    pod_damage: f32,
    pod_radius: f64,
    pod_ticks: i32,
    pods: Vec<Pod>,
    relics: Vec<Relic>,
    voices: Voices,
    tail: i32,
    tick: i32,
}

impl BurrowDig {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>) -> Option<Self> {
        let range = aim::value("burrow_dig.range", 28.0, 4.0, 64.0);
        let target = cx.aim_at(focus, range)?;
        let from = aim::ground(cx, cx.position()?);
        let dir = shape::flat_dir(from, target);
        let want = aim::value("burrow_dig.length", 11.0, 5.0, 20.0);
        let length = aim::lane_cover(cx, from, dir, want, 2.0).max(4.0);
        let spots: Vec<P> = [0.28f64, 0.54, 0.8]
            .iter()
            .map(|k| {
                let flat = shape::ahead(from, dir, length * k);
                cx.ground_below([flat[0], flat[1] + 2.0, flat[2]], 3.0, 6.0).unwrap_or(flat)
            })
            .collect();
        let left = aim::windup(rng, 24, 6, 0.15) + PALETTE.lock;
        let mut voices = Voices::default();
        if let Some(eyes) = cx.eyes() {
            voices.play(eyes, CALL);
        }
        Some(Self {
            from,
            dir,
            length,
            half: aim::value("burrow_dig.width", 3.2, 1.2, 6.0) * 0.5,
            spots,
            focus,
            range,
            left,
            total: left,
            dug: false,
            locked: false,
            dig_damage: aim::value("burrow_dig.dig_damage", 7.0, 0.0, 1000.0) as f32,
            pod_damage: aim::value("burrow_dig.pod_damage", 7.0, 0.0, 1000.0) as f32,
            pod_radius: aim::value("burrow_dig.pod_radius", 2.6, 1.2, 6.0),
            pod_ticks: (aim::value("burrow_dig.pod_seconds", 1.3, 0.4, 4.0) * 20.0).round().max(8.0) as i32,
            pods: Vec::new(),
            relics: Vec::new(),
            voices,
            tail: 6,
            tick: 0,
        })
    }

    fn dig(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        self.dug = true;
        let blow = Blow::new(self.dig_damage, Kind::Physical).push(0.5, 0.3);
        strike::lane(cx, self.from, self.dir, self.length, self.half, 2.6, blow, None);
        for k in 0..6 {
            let at = shape::ahead(self.from, self.dir, self.length * (k as f64 + 0.5) / 6.0);
            let g = aim::ground(cx, at);
            look::puff(cx.host, cx.level, &Look::block("minecraft:rooted_dirt").spread(0.5, 0.2, 0.5).speed(0.25).count(10), shape::up(g, 0.3), Tier::Show);
            if k % 2 == 0 {
                Debris::burst(cx.host, cx.dimension, "minecraft:rooted_dirt", shape::up(g, 0.3), 2, 0.45, 0.28, rng);
            }
        }
        let end = aim::ground(cx, shape::ahead(self.from, self.dir, self.length));
        stage::play(cx.host, cx.dimension, Shockwave::new(end, 2.6, 6, Look::of(Pt::Mycelium).count(2)));
        sound::play(cx.host, cx.level, "block.rooted_dirt.break", shape::up(end, 0.4), 3.2, 0.6, Tier::Danger);
        self.voices.play(shape::up(end, 0.4), DIG);
        // One buried pod and two relics along the turned earth.
        let hazard = (rng.unit() * self.spots.len() as f64) as usize % self.spots.len();
        for (i, spot) in self.spots.clone().into_iter().enumerate() {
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
                look::puff(cx.host, cx.level, &Look::block("minecraft:rooted_dirt").spread(0.4, 0.3, 0.4).count(10), shape::up(spot, 0.5), Tier::Show);
                sound::play(cx.host, cx.level, "entity.sniffer.sniffing", shape::up(spot, 0.5), 2.4, 0.8, Tier::Danger);
                self.pods.push(Pod {
                    at: spot,
                    radius: self.pod_radius,
                    left: self.pod_ticks,
                    total: self.pod_ticks,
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
                    self.relics.push(Relic { id, at: spot, left: 300 });
                }
            }
        }
    }
}

impl Attack for BurrowDig {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        if !self.dug {
            if self.left > 0 {
                if self.left > PALETTE.lock
                    && let Some(target) = cx.aim_at(self.focus, self.range)
                {
                    if let Some(me) = cx.position() {
                        self.from = aim::ground(cx, me);
                    }
                    self.dir = shape::flat_dir(self.from, target);
                }
                let pts = aim::lane_points(self.from, self.dir, self.length, self.half);
                PALETTE.draw(cx, &pts, self.left);
                for spot in &self.spots {
                    let pts = aim::circle_points(*spot, 1.4, self.left, self.total);
                    PALETTE.draw(cx, &pts, self.left);
                }
                if self.left == PALETTE.lock && !self.locked {
                    self.locked = true;
                    sound::play(cx.host, cx.level, "entity.sniffer.digging", shape::up(self.from, 0.8), 3.0, 0.9, Tier::Danger);
                }
                self.left -= 1;
                if self.left <= 0 {
                    self.dig(cx, rng);
                }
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
                    let blow = Blow::new(self.pod_damage, Kind::Soul).push(0.7, 0.3);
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
            // The relics: grab them before the Rootkeeper can.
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
                        aim::lay(cx, entity, "minecraft:speed", 80, 0);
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
        }
        self.voices.tick(cx.host, cx.level);
        if self.dug && self.pods.is_empty() && self.relics.is_empty() {
            self.tail -= 1;
            if self.tail <= 0 {
                return Progress::Done;
            }
        }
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
