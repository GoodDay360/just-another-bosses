//! Brood Sac: below half health she spits glowing egg sacs onto marked spots.
//!
//! A sac sits pulsing on the ground for a moment, then hatches into cave spiderlings out of the
//! nest (helpers of the Widow, up to a cap, which expire on their own). The sacs themselves deal
//! no damage: the danger is what comes out of them, so step away from the mark and cull them.
use mod_api::{ServerHost, Tag};

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Prop, Style};
use crate::common::cine::prop::Pose;
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave};
use crate::common::cine::tell::{Mark, Voices, tick_marks};
use crate::common::fx;
use crate::common::rng::Rng;

use super::aim::{self, PALETTE};
use super::web;

pub const CONFIG: &str = "\
[brood_sac]
# Below half health: glowing egg sacs land on marks and hatch into cave spiderlings.
range = 30.0
radius = 3.0
count = 2
# Seconds a sac sits before hatching, and how long its spiderlings last.
hatch_seconds = 0.8
spider_seconds = 15.0
max_adds = 6
weight = 1.1
";

const SPIT: Score = &[
    hit(0, "entity.spider.death", 0.8, 4.0),
    hit(0, "entity.spider.hiss", 0.9, 3.5),
    roll(4, "block.cobweb.place", 0.8, 3.0, 4, 3, 0.08),
    hit(12, "item.goat_horn.sound.4", 0.55, 3.5),
];
const HATCH: Score = &[
    hit(0, "entity.spider.death", 0.55, 4.5),
    hit(1, "block.cobweb.break", 0.6, 4.0),
    hit(2, "entity.spider.hiss", 0.8, 4.0),
    hit(4, "entity.cave_spider.ambient", 0.7, 3.5),
];

const HATCH_BLAST: Blast = Blast {
    radius: 2.4,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:poof", 4), ("minecraft:cobweb", 2)],
    sound: "minecraft:entity.spider.death",
};

/// Ticks a sac is in the air before it lands.
const FLIGHT: i32 = 10;

struct Sac {
    at: P,
    radius: f64,
    start: P,
    mark: Mark,
    prop: Option<Prop>,
    age: i32,
    hatched: bool,
    linger: i32,
}

pub struct BroodSac {
    owner: u32,
    sacs: Vec<Sac>,
    spiders: usize,
    spider_ticks: i32,
    voices: Voices,
    tick: i32,
}

impl BroodSac {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        if !enraged {
            return None;
        }
        let owner = cx.entity.id();
        let range = aim::value("brood_sac.range", 30.0, 4.0, 64.0);
        let radius = aim::value("brood_sac.radius", 3.0, 1.0, 8.0);
        let count = aim::value("brood_sac.count", 2.0, 1.0, 5.0) as usize;
        let hatch = (aim::value("brood_sac.hatch_seconds", 0.8, 0.2, 4.0) * 20.0).round() as i32;
        let first = cx.aim_at(focus, range)?;
        let start = cx.eyes()?;
        let mut spots = vec![aim::ground(cx, first)];
        for i in 1..count {
            let other = cx
                .fighters(range)
                .into_iter()
                .find(|p| spots.iter().all(|s| shape::flat_distance(*s, *p) > radius * 1.5))
                .unwrap_or_else(|| {
                    let a = rng.unit() * std::f64::consts::TAU;
                    [first[0] + 4.5 * a.cos(), first[1], first[2] + 4.5 * a.sin()]
                });
            let _ = i;
            spots.push(aim::ground(cx, other));
        }
        let mut voices = Voices::default();
        voices.play(start, SPIT);
        let mut sacs = Vec::new();
        for (i, at) in spots.into_iter().enumerate() {
            let wind = FLIGHT + hatch + PALETTE.lock + i as i32 * 8;
            let prop = Prop::spawn(
                cx.host,
                cx.dimension,
                Body::Block("minecraft:white_wool"),
                start,
                [0.0, 0.0],
                Pose::block_centred([0.7; 3]),
                Style::glowing(aim::LOCKED as i32).glide(2),
            );
            sacs.push(Sac {
                at,
                radius,
                start,
                mark: Mark::new(at, radius, wind, 0),
                prop,
                age: 0,
                hatched: false,
                linger: 0,
            });
        }
        Some(Self {
            owner,
            sacs,
            spiders: 2,
            spider_ticks: (aim::value("brood_sac.spider_seconds", 15.0, 2.0, 60.0) * 20.0).round() as i32,
            voices,
            tick: 0,
        })
    }

    fn hatch(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, index: usize) {
        let at = self.sacs[index].at;
        let radius = self.sacs[index].radius;
        self.sacs[index].hatched = true;
        self.sacs[index].linger = 8;
        if let Some(prop) = self.sacs[index].prop.take() {
            prop.remove(cx.host);
        }
        impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 0.6), &HATCH_BLAST, Tier::Show);
        stage::play(cx.host, cx.dimension, Shockwave::new(at, radius + 1.5, 8, Look::dust(aim::LOCKED, 1.4)).trail(Look::of(Pt::Poof)));
        look::puff(cx.host, cx.level, &Look::dust(aim::AIM, 1.6).spread(radius * 0.5, 0.3, radius * 0.5).count(16), shape::up(at, 0.4), Tier::Show);
        sound::play(cx.host, cx.level, "entity.spider.hiss", shape::up(at, 0.5), 2.6, 0.75, Tier::Danger);
        self.voices.play(at, HATCH);
        let cap = aim::value("brood_sac.max_adds", 6.0, 0.0, 16.0) as usize;
        let mut room = cap.saturating_sub(web::snapshot(self.owner).map_or(0, |(_, _, adds)| adds));
        for k in 0..self.spiders {
            if room == 0 {
                break;
            }
            let a = k as f64 / self.spiders.max(1) as f64 * std::f64::consts::TAU + rng.unit() * 0.6;
            let spot = [at[0] + 1.2 * a.cos(), at[1], at[2] + 1.2 * a.sin()];
            let Some(ground) = cx.ground_below([spot[0], spot[1] + 1.5, spot[2]], 2.5, 5.0) else {
                continue;
            };
            let mut nbt = fx::helper_mob();
            nbt.insert("Glowing".into(), Tag::Byte(1));
            if let Some(id) = fx::summon_helper(cx.host, cx.dimension, "minecraft:cave_spider", ground, nbt) {
                web::push_add(self.owner, id, self.spider_ticks);
                room -= 1;
                look::puff(cx.host, cx.level, &Look::of(Pt::Poof).spread(0.3, 0.3, 0.3).count(8), shape::up(ground, 0.4), Tier::Show);
            }
        }
    }
}

impl Attack for BroodSac {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        let mut hatches = Vec::new();
        for index in 0..self.sacs.len() {
            let sac = &mut self.sacs[index];
            if sac.hatched {
                if sac.linger > 0 {
                    sac.linger -= 1;
                }
                continue;
            }
            sac.age += 1;
            let at = sac.at;
            if sac.age <= FLIGHT {
                let k = (sac.age as f64 / FLIGHT as f64).clamp(0.0, 1.0);
                let mut pos = shape::lerp(sac.start, shape::up(at, 0.35), k);
                pos[1] += (k * std::f64::consts::PI).sin() * 2.5;
                if let Some(prop) = &sac.prop {
                    prop.glide(cx.host, pos, None);
                }
            } else if let Some(prop) = &mut sac.prop {
                prop.glide(cx.host, shape::up(at, 0.35), None);
                if sac.age % 4 == 0 {
                    let pulse = 0.72 + 0.12 * ((sac.age as f32) * 0.9).sin();
                    prop.pose(cx.host, Pose::block_centred([pulse; 3]), 4, Tier::Show);
                }
                if sac.age % 3 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::dust(aim::LOCKED, 1.2).spread(0.25, 0.25, 0.25).count(3),
                        shape::up(at, 0.7),
                        Tier::Ambient,
                    );
                }
            }
            let mut one = vec![sac.mark];
            let landed = tick_marks(cx, &PALETTE, &mut one);
            if let Some(m) = one.pop() {
                sac.mark = m;
            }
            if !landed.is_empty() {
                hatches.push(index);
            }
        }
        for index in hatches {
            self.hatch(cx, rng, index);
        }
        self.voices.tick(cx.host, cx.level);
        if self.sacs.iter().all(|s| s.hatched && s.linger <= 0) {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for sac in &mut self.sacs {
            if let Some(prop) = sac.prop.take() {
                prop.remove(host);
            }
        }
    }
}
