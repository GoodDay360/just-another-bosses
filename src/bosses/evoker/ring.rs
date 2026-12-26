//! Fang Ring: the Evoker speaks a ring of eight fangs onto the ground around its prey. The ring
//! follows while jade and locks bone-white ten ticks before it closes; the fang circles drawn
//! are the exact hitboxes (the centre is safe; the gaps between fangs are narrow). All eight
//! erupt at once: physical damage, a shield facing the Evoker blocks it. Below half health the
//! ring answers a second time, a short beat after the first eruption — don't step back in.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::Spikes;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::{danger, hit_disc, landing, mark_points, score, windup, LOCK, NAME};

pub const CONFIG: &str = "\
[fang_ring]
# A ring of fangs around the prey's feet: the drawn fang circles are the hitbox, the centre is
# safe. Physical (a shield facing the Evoker blocks it). Below half health the ring answers twice.
range = 28.0
ring_radius = 3.5
fang_radius = 1.55
fangs = 8
damage = 12.0
windup_seconds = 1.35
";

const OPEN: Score = &[
    hit(0, "entity.evoker.prepare_attack", 0.55, 4.0),
    hit(0, "entity.evoker.cast_spell", 0.6, 3.0),
    roll(6, "entity.evoker_fangs.attack", 0.6, 2.5, 3, 5, 0.06),
];
const ERUPT: Score = &[
    hit(0, "entity.evoker_fangs.attack", 0.5, 4.0),
    hit(0, "block.bone_block.break", 0.65, 3.0),
    hit(1, "entity.generic.explode", 0.85, 2.0),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    ring_radius: f64,
    fang_radius: f64,
    fangs: usize,
    damage: f32,
    windup: i32,
}

impl Settings {
    fn load(_enraged: bool) -> Self {
        let v = config::current(NAME);
        Self {
            range: v.ranged("fang_ring.range", 28.0, 6.0, 64.0),
            ring_radius: v.ranged("fang_ring.ring_radius", 3.5, 1.2, 8.0),
            fang_radius: v.ranged("fang_ring.fang_radius", 1.55, 0.5, 4.0),
            fangs: v.ranged("fang_ring.fangs", 8.0, 3.0, 16.0) as usize,
            damage: v.ranged("fang_ring.damage", 12.0, 0.0, 1000.0) as f32,
            windup: (v.ranged("fang_ring.windup_seconds", 1.35, 0.3, 10.0) * 20.0).round() as i32,
        }
    }
}

pub struct FangRing {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    at: P,
    left: i32,
    total: i32,
    wave: i32,
    waves: i32,
    warned: bool,
    done_in: i32,
    spin: f64,
    sound: Vec<(P, Playing)>,
}

impl FangRing {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let target = cx.aim_at(focus, settings.range * 1.5)?;
        let at = landing(cx, target);
        let total = windup(rng, (settings.windup - 8).max(LOCK + 4), 10, 0.3);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        Some(Self {
            settings,
            focus,
            k,
            at,
            left: total,
            total,
            wave: 1,
            waves: if enraged { 2 } else { 1 },
            warned: false,
            done_in: 0,
            spin: rng.range(0.0, std::f64::consts::TAU),
            sound,
        })
    }

    fn fang_spots(&self) -> Vec<P> {
        let ring = self.settings.ring_radius * self.k;
        (0..self.settings.fangs.max(1))
            .map(|i| {
                let a = self.spin + i as f64 / self.settings.fangs.max(1) as f64 * std::f64::consts::TAU;
                [
                    self.at[0] + ring * a.cos(),
                    self.at[1],
                    self.at[2] + ring * a.sin(),
                ]
            })
            .collect()
    }

    fn erupt(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let spots = self.fang_spots();
        let radius = self.settings.fang_radius * self.k;
        let from = cx.position().unwrap_or(self.at);
        let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.45, 0.55);
        for spot in &spots {
            let _ = hit_disc(cx, *spot, radius, 2.8 * self.k, from, blow, 0.65);
        }
        Spikes::erupt(
            cx.host,
            cx.dimension,
            "minecraft:bone_block",
            &spots,
            (2.3 * self.k) as f32,
            (1.1 * self.k) as f32,
            3,
            8,
            8,
            rng,
        );
        impact::flash(cx.host, cx.level, shape::up(self.at, 0.8), 0xFFF2C2, Tier::Show);
        look::puff(
            cx.host,
            cx.level,
            &Look::dust(super::JADE, 1.7).spread(2.4 * self.k, 0.3, 2.4 * self.k).count(14),
            shape::up(self.at, 0.4),
            Tier::Show,
        );
        score(&mut self.sound, shape::up(self.at, 0.5), ERUPT);
    }
}

impl Attack for FangRing {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        if self.done_in > 0 {
            self.done_in -= 1;
            if self.done_in == 0 {
                self.sound
                    .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
                return Progress::Done;
            }
        }
        if self.left > 0 {
            let radius = self.settings.fang_radius * self.k;
            // Only the first ring follows its prey; the answering ring is fixed where it formed.
            if self.wave == 1
                && self.left > LOCK
                && let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5)
            {
                self.at = landing(cx, target);
            }
            for spot in self.fang_spots() {
                let points = mark_points(spot, radius, self.left, self.total);
                danger(cx, &points, self.left);
            }
            if !self.warned && self.left <= LOCK {
                self.warned = true;
                sound::play(
                    cx.host,
                    cx.level,
                    "entity.evoker.cast_spell",
                    shape::up(self.at, 0.8),
                    1.6,
                    1.45,
                    Tier::Danger,
                );
            }
            self.left -= 1;
            if self.left <= 0 {
                self.erupt(cx, rng);
                if self.wave < self.waves {
                    self.wave += 1;
                    self.total = 12;
                    self.left = 12;
                    self.warned = false;
                } else {
                    self.done_in = 5;
                }
            }
        }
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
