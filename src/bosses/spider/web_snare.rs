//! Web Snare: a bundle of webbing is spat onto the mark.
//!
//! It bursts once (Soul: it goes through armour), then the web lies there tightening: the ring
//! on the ground shrinks over a second, and when it snaps shut anyone still inside is bound in
//! silk for a moment (Slowness, no damage). Step out before it snaps. Below half health two
//! snares are spat, one after the other.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave};
use crate::common::cine::tell::{Mark, Voices, tick_marks};
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};

pub const CONFIG: &str = "\
[web_snare]
# A web patch bursts, then tightens and roots whoever is still inside (no damage).
range = 32.0
damage = 10.0
radius = 5.8
# Ticks from the burst until the web snaps shut, and how long it roots (by config default
# 0.8 s), in seconds.
tighten_seconds = 0.8
root_seconds = 1.3
weight = 1.0
";

const SPIT: Score = &[
    hit(0, "entity.spider.hiss", 0.6, 4.0),
    hit(0, "block.cobweb.place", 0.85, 3.0),
    roll(4, "block.tripwire.attach", 0.7, 2.5, 3, 3, 0.08),
    hit(12, "entity.spider.ambient", 0.6, 3.5),
];
const BURST: Score = &[
    hit(0, "block.cobweb.place", 0.55, 4.5),
    hit(1, "block.cobweb.break", 0.8, 3.5),
    hit(2, "entity.spider.step", 0.5, 3.5),
];
const SNAP: Score = &[
    hit(0, "block.tripwire.click_on", 0.55, 4.0),
    hit(0, "block.cobweb.place", 0.5, 4.0),
    hit(1, "entity.spider.hiss", 0.75, 3.5),
];

const SNARE_BLAST: Blast = Blast {
    radius: 3.0,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:poof", 4), ("minecraft:cobweb", 2)],
    sound: "minecraft:block.cobweb.place",
};

struct Snare {
    at: P,
    radius: f64,
    mark: Mark,
    burst: bool,
    tight_left: i32,
    tight_total: i32,
    snapped: bool,
    linger: i32,
}

pub struct WebSnare {
    snares: Vec<Snare>,
    damage: f32,
    root_ticks: i32,
    voices: Voices,
    tick: i32,
}

impl WebSnare {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let range = aim::value("web_snare.range", 32.0, 4.0, 64.0);
        let radius = aim::value("web_snare.radius", 5.8, 1.5, 10.0);
        let first = cx.aim_at(focus, range)?;
        let mut spots = vec![aim::ground(cx, first)];
        if enraged {
            let other = cx
                .fighters(range)
                .into_iter()
                .find(|p| shape::flat_distance(*p, first) > radius * 1.6)
                .unwrap_or_else(|| {
                    let a = rng.unit() * std::f64::consts::TAU;
                    [first[0] + 7.5 * a.cos(), first[1], first[2] + 7.5 * a.sin()]
                });
            spots.push(aim::ground(cx, other));
        }
        let tight = (aim::value("web_snare.tighten_seconds", 0.8, 0.2, 4.0) * 20.0).round() as i32;
        let mut voices = Voices::default();
        let mut snares = Vec::new();
        for (i, at) in spots.into_iter().enumerate() {
            let wind = aim::windup(rng, 16, 6, 0.2) + PALETTE.lock + i as i32 * 10;
            voices.play(at, SPIT);
            snares.push(Snare {
                at,
                radius,
                mark: Mark::new(at, radius, wind, 0),
                burst: false,
                tight_left: 0,
                tight_total: tight.max(4),
                snapped: false,
                linger: 0,
            });
        }
        Some(Self {
            snares,
            damage: aim::value("web_snare.damage", 10.0, 0.0, 1000.0) as f32,
            root_ticks: (aim::value("web_snare.root_seconds", 1.3, 0.2, 5.0) * 20.0).round() as i32,
            voices,
            tick: 0,
        })
    }
}

impl Attack for WebSnare {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        let mut bursts = Vec::new();
        for index in 0..self.snares.len() {
            let s = &mut self.snares[index];
            if !s.burst {
                let mut one = vec![s.mark];
                let landed = tick_marks(cx, &PALETTE, &mut one);
                if let Some(m) = one.pop() {
                    s.mark = m;
                }
                if !landed.is_empty() {
                    bursts.push(index);
                }
            } else if !s.snapped {
                let at = s.at;
                let radius = s.radius;
                let left = s.tight_left;
                let total = s.tight_total.max(1);
                let k = 1.0 - left as f64 / total as f64;
                // The tightening web: outer ring fixed, inner ring closing on it.
                let mut pts = shape::ring(shape::up(at, 0.1), radius, 26, 0.0);
                pts.extend(shape::ring(shape::up(at, 0.1), radius * (1.0 - k * 0.92).max(0.08), 20, left as f64 * 0.1));
                PALETTE.draw(cx, &pts, left);
                if left % 3 == 0 {
                    let a = rng.unit() * std::f64::consts::TAU;
                    let r = radius * (1.0 - k);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::dust(aim::AIM, 1.1).spread(0.2, 0.05, 0.2).count(3),
                        [at[0] + r * a.cos(), at[1] + 0.15, at[2] + r * a.sin()],
                        Tier::Ambient,
                    );
                }
                s.tight_left -= 1;
                if s.tight_left <= 0 {
                    s.snapped = true;
                    s.linger = 26;
                    let root = self.root_ticks;
                    let radius = s.radius;
                    for (entity, _) in aim::near(cx, at, radius) {
                        aim::lay(cx, entity, "minecraft:slowness", root, 5);
                    }
                    look::puff(cx.host, cx.level, &Look::dust(aim::AIM, 1.7).spread(radius * 0.55, 0.3, radius * 0.55).count(22), shape::up(at, 0.4), Tier::Show);
                    stage::play(cx.host, cx.dimension, Shockwave::new(at, radius + 1.0, 8, Look::dust(aim::LOCKED, 1.3)).trail(Look::of(Pt::Poof)));
                    sound::play(cx.host, cx.level, "block.cobweb.place", shape::up(at, 0.3), 3.0, 0.6, Tier::Danger);
                    self.voices.play(at, SNAP);
                    let _ = rng;
                }
            } else if s.linger > 0 {
                let at = s.at;
                let radius = s.radius;
                if s.linger % 5 == 0 {
                    let pts = shape::ring(shape::up(at, 0.12), radius, 22, s.linger as f64 * 0.15);
                    look::draw(cx.host, cx.level, &Look::dust(aim::AIM, 1.1), &pts, Tier::Ambient);
                }
                s.linger -= 1;
            }
        }
        for index in bursts {
            let at = self.snares[index].at;
            let radius = self.snares[index].radius;
            let blow = Blow::new(self.damage, Kind::Soul).push(0.2, 0.1);
            strike::disc(cx, at, radius, 3.0, blow, 0.5, None);
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 0.8), &SNARE_BLAST, Tier::Show);
            stage::play(cx.host, cx.dimension, Shockwave::new(at, radius + 1.2, 8, Look::dust(aim::AIM, 1.4)).trail(Look::of(Pt::Poof)));
            look::puff(cx.host, cx.level, &Look::dust(aim::LOCKED, 1.6).spread(radius * 0.5, 0.4, radius * 0.5).count(18), shape::up(at, 0.5), Tier::Show);
            sound::play(cx.host, cx.level, "block.cobweb.place", shape::up(at, 0.4), 2.8, 0.75, Tier::Danger);
            self.voices.play(at, BURST);
            let s = &mut self.snares[index];
            s.burst = true;
            s.tight_left = s.tight_total;
        }
        self.voices.tick(cx.host, cx.level);
        if self.snares.iter().all(|s| s.snapped && s.linger <= 0) {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
