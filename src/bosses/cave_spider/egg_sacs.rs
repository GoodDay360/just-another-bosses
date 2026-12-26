//! Egg Sacs: below half health the Stalker hangs glowing egg sacs above the fight on threads.
//!
//! Each sac hangs overhead (just under a low roof, else three blocks up on a thread), pulsing,
//! with its venom-drop circle closing on the ground below. **Break a sac** by striking it (its
//! hitbox hangs in the air at reach) and it pops to nothing. Let one hatch and its venom drops
//! on the circle (Soul, bites with venom) and cave spiderlings crawl out of the nest.
use mod_api::{ServerHost, Tag};

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave};
use crate::common::cine::tell::Voices;
use crate::common::damage::Kind;
use crate::common::fx;
use crate::common::neutral::sustain;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};
use crate::common::strikes;

use super::aim::{self, LOCKED, PALETTE};
use super::venom;

pub const CONFIG: &str = "\
[egg_sacs]
# Below half health: egg sacs hang over the fight; break them before they hatch, or their
# venom drops on the circle below and spawns cave spiderlings.
range = 28.0
radius = 3.75
count = 3
hatch_seconds = 2.2
damage = 8.0
spider_seconds = 12.0
spiders = 2
weight = 1.1
";

const HANG: Score = &[
    hit(0, "entity.cave_spider.ambient", 0.6, 4.0),
    hit(0, "block.cobweb.place", 0.6, 3.5),
    roll(4, "block.tripwire.attach", 0.7, 3.0, 4, 4, 0.07),
    hit(16, "item.goat_horn.sound.6", 0.55, 3.5),
];
const POP: Score = &[
    hit(0, "block.cobweb.break", 0.55, 4.0),
    hit(0, "entity.spider.hiss", 0.9, 3.5),
    hit(1, "block.tripwire.detach", 0.7, 3.5),
];
const HATCH: Score = &[
    hit(0, "entity.spider.death", 0.55, 4.5),
    hit(0, "block.cobweb.break", 0.6, 4.0),
    hit(2, "entity.cave_spider.ambient", 0.65, 4.0),
    hit(4, "entity.spider.hiss", 0.75, 4.0),
];

const DROP_BLAST: Blast = Blast {
    radius: 2.8,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:poof", 4), ("minecraft:cobweb", 2)],
    sound: "minecraft:entity.spider.death",
};

/// Hitbox size of a hanging sac.
const HITBOX: (f32, f32) = (1.4, 1.4);

struct Sac {
    /// Where the sac hangs.
    spot: P,
    /// The ground below it, where the venom falls.
    ground: P,
    radius: f64,
    left: i32,
    total: i32,
    prop: Option<Prop>,
    hitbox: Option<u32>,
    resolved: bool,
    tick: i32,
    voices: Voices,
}

pub struct EggSacs {
    owner: u32,
    sacs: Vec<Sac>,
    damage: f32,
    spiders: usize,
    spider_ticks: i32,
    tail: i32,
    tick: i32,
}

impl EggSacs {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        if !enraged {
            return None;
        }
        let range = aim::value("egg_sacs.range", 28.0, 4.0, 64.0);
        let radius = aim::value("egg_sacs.radius", 3.75, 1.2, 8.0);
        let count = aim::value("egg_sacs.count", 3.0, 1.0, 5.0) as usize;
        let hatch = (aim::value("egg_sacs.hatch_seconds", 2.2, 0.8, 6.0) * 20.0).round() as i32;
        let first = cx.aim_at(focus, range)?;
        let fighters = cx.fighters(range);
        let mut bases = vec![first];
        for i in 1..count {
            let base = fighters.get(i % fighters.len().max(1)).copied().unwrap_or(first);
            let a = i as f64 * 2.1 + rng.unit() * 0.6;
            bases.push([base[0] + 3.2 * a.cos(), base[1], base[2] + 3.2 * a.sin()]);
        }
        let mut sacs = Vec::new();
        for (i, base) in bases.into_iter().enumerate() {
            let ground = aim::ground(cx, base);
            let spot = aim::sac_spot(cx, base);
            let left = hatch + i as i32 * 8 + PALETTE.lock;
            let Tag::Compound(hitbox_nbt) = fx::compound(vec![
                ("width", fx::float(HITBOX.0)),
                ("height", fx::float(HITBOX.1)),
                ("response", Tag::Byte(1)),
                ("Tags", Tag::List(vec![fx::string(crate::FX_TAG)])),
            ]) else {
                continue;
            };
            let hitbox = fx::summon_helper(
                cx.host,
                cx.dimension,
                "minecraft:interaction",
                shape::up(spot, -HITBOX.1 as f64 / 2.0),
                hitbox_nbt,
            );
            if let Some(id) = hitbox {
                strikes::watch(id);
            }
            let prop = Prop::spawn(
                cx.host,
                cx.dimension,
                Body::Item("minecraft:spider_eye"),
                spot,
                [0.0, 0.0],
                Pose::sized(2.0),
                Style::glowing(LOCKED as i32).glide(2),
            );
            let mut voices = Voices::default();
            voices.play(spot, HANG);
            sacs.push(Sac {
                spot,
                ground,
                radius,
                left,
                total: left,
                prop,
                hitbox,
                resolved: false,
                tick: 0,
                voices,
            });
        }
        if sacs.is_empty() {
            return None;
        }
        Some(Self {
            owner: cx.entity.id(),
            sacs,
            damage: aim::value("egg_sacs.damage", 8.0, 0.0, 1000.0) as f32,
            spiders: aim::value("egg_sacs.spiders", 2.0, 0.0, 4.0) as usize,
            spider_ticks: (aim::value("egg_sacs.spider_seconds", 12.0, 2.0, 60.0) * 20.0).round() as i32,
            tail: 8,
            tick: 0,
        })
    }
}

impl Attack for EggSacs {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        for index in 0..self.sacs.len() {
            let sac = &mut self.sacs[index];
            if sac.resolved {
                sac.voices.tick(cx.host, cx.level);
                continue;
            }
            sac.tick += 1;
            // Broken by a player?
            if let Some(id) = sac.hitbox
                && strikes::take(id)
            {
                if let Some(prop) = sac.prop.take() {
                    prop.remove(cx.host);
                }
                strikes::forget(id);
                fx::discard_helper(cx.host, id);
                sac.hitbox = None;
                sac.resolved = true;
                let at = sac.spot;
                look::puff(cx.host, cx.level, &Look::dust(super::aim::AIM, 1.5).spread(0.4, 0.4, 0.4).count(14), at, Tier::Show);
                look::puff(cx.host, cx.level, &Look::of(Pt::Poof).spread(0.4, 0.4, 0.4).count(8), at, Tier::Show);
                sound::play(cx.host, cx.level, "block.cobweb.break", at, 2.4, 1.15, Tier::Danger);
                sac.voices.play(at, POP);
                sac.voices.tick(cx.host, cx.level);
                continue;
            }
            // The thread, the pulsing sac and its closing circle.
            let ground = sac.ground;
            let spot = sac.spot;
            let pts = shape::line(shape::up(ground, 0.2), spot, 10);
            look::draw(cx.host, cx.level, &Look::dust(super::aim::AIM, 0.9), &pts, Tier::Ambient);
            let circle = aim::circle_points(ground, sac.radius, sac.left, sac.total);
            PALETTE.draw(cx, &circle, sac.left);
            if let Some(prop) = &mut sac.prop {
                if sac.tick % 5 == 0 {
                    let pulse = 2.0 + 0.25 * ((sac.tick as f32) * 0.6).sin();
                    prop.pose(cx.host, Pose::sized(pulse), 5, Tier::Show);
                }
            }
            if sac.tick % 4 == 0 {
                look::puff(cx.host, cx.level, &Look::dust(LOCKED, 1.1).spread(0.2, 0.2, 0.2).count(2), spot, Tier::Ambient);
            }
            sac.left -= 1;
            if sac.left <= 0 {
                sac.resolved = true;
                if let Some(prop) = sac.prop.take() {
                    prop.remove(cx.host);
                }
                if let Some(id) = sac.hitbox.take() {
                    strikes::forget(id);
                    fx::discard_helper(cx.host, id);
                }
                // Venom falls on the circle.
                let blow = Blow::new(self.damage, Kind::Soul).push(0.3, 0.2);
                for (entity, _) in aim::near(cx, ground, sac.radius) {
                    if strike::land(cx, entity, ground, blow, None) {
                        venom::bite(self.owner, entity.id());
                    }
                }
                impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(ground, 0.6), &DROP_BLAST, Tier::Show);
                stage::play(cx.host, cx.dimension, Shockwave::new(ground, sac.radius + 1.4, 8, Look::dust(LOCKED, 1.4)).trail(Look::of(Pt::SporeAir)));
                look::puff(cx.host, cx.level, &Look::of(Pt::SporeAir).spread(sac.radius * 0.5, 0.4, sac.radius * 0.5).count(18), shape::up(ground, 0.6), Tier::Show);
                sound::play(cx.host, cx.level, "entity.spider.hiss", shape::up(ground, 0.5), 2.8, 0.8, Tier::Danger);
                sac.voices.play(spot, HATCH);
                // Cave spiderlings crawl out.
                if self.spiders > 0 {
                    let mut spots = Vec::new();
                    for k in 0..self.spiders {
                        let a = k as f64 / self.spiders as f64 * std::f64::consts::TAU + rng.unit() * 0.6;
                        spots.push([ground[0] + 1.3 * a.cos(), ground[1], ground[2] + 1.3 * a.sin()]);
                    }
                    sustain::summon(cx.host, cx.dimension, "minecraft:cave_spider", &spots, self.spider_ticks, look::rgb_f(LOCKED));
                }
            }
            sac.voices.tick(cx.host, cx.level);
        }
        if self.sacs.iter().all(|s| s.resolved) {
            self.tail -= 1;
            if self.tail <= 0 {
                return Progress::Done;
            }
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for sac in &mut self.sacs {
            if let Some(prop) = sac.prop.take() {
                prop.remove(host);
            }
            if let Some(id) = sac.hitbox.take() {
                strikes::forget(id);
                fx::discard_helper(host, id);
            }
        }
    }
}
