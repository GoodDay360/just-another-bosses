//! Rite Unbound: the Evoker's second-wind finisher. It lifts its totem and the unfinished rite
//! spirals out of it: two arms of fangs unwind from its feet to 10.5 blocks out, a rotating
//! pinwheel of bone that erupts pair by pair as it turns. Each fang draws its circle then
//! erupts (physical: a shield facing the Evoker blocks it). The arms are close near the Evoker
//! and spread apart outward — run between them, or outside their reach.
use mod_api::ServerHost;

use crate::common::cine::budget::Tier;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::impact;
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::stage::Spikes;
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::{danger, hit_disc, mark_points, score, NAME};

pub const CONFIG: &str = "\
[rite_unbound]
# The finisher: a double spiral of fangs unwinds from the Evoker out to reach, spinning as it
# goes. Physical (a shield facing the Evoker blocks it). Only used below half health.
reach = 10.5
pairs = 14
fang_radius = 1.65
damage = 11.0
spin_degrees = 24.0
";

/// Ticks a fang of the spiral is drawn before it erupts.
const FUSE: i32 = 12;

const OPEN: Score = &[
    hit(0, "entity.evoker.prepare_wololo", 0.45, 4.5),
    hit(0, "entity.evoker.prepare_summon", 0.5, 3.5),
    roll(6, "entity.evoker.cast_spell", 0.55, 3.0, 5, 5, 0.05),
];
const ERUPT: Score = &[
    hit(0, "entity.evoker_fangs.attack", 0.55, 3.5),
    hit(0, "block.bone_block.break", 0.65, 2.5),
    hit(2, "block.stone.break", 0.8, 2.0),
];

#[derive(Clone, Copy)]
struct Settings {
    reach: f64,
    pairs: i32,
    fang_radius: f64,
    damage: f32,
    spin: f64,
}

impl Settings {
    fn load(_enraged: bool) -> Self {
        let v = config::current(NAME);
        Self {
            reach: v.ranged("rite_unbound.reach", 10.5, 4.0, 20.0),
            pairs: v.ranged("rite_unbound.pairs", 14.0, 4.0, 30.0) as i32,
            fang_radius: v.ranged("rite_unbound.fang_radius", 1.65, 0.6, 4.0),
            damage: v.ranged("rite_unbound.damage", 11.0, 0.0, 1000.0) as f32,
            spin: v.ranged("rite_unbound.spin_degrees", 24.0, 4.0, 90.0).to_radians(),
        }
    }
}

struct Fang {
    at: P,
    left: i32,
}

pub struct RiteUnbound {
    settings: Settings,
    k: f64,
    angle: f64,
    placed: i32,
    next_in: i32,
    fangs: Vec<Fang>,
    sound: Vec<(P, Playing)>,
}

impl RiteUnbound {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        _focus: Option<u32>,
        _enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(_enraged);
        cx.position()?;
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        Some(Self {
            settings,
            k,
            angle: rng.range(0.0, std::f64::consts::TAU),
            placed: 0,
            next_in: tell::windup(rng, 14, 8, 0.25),
            fangs: Vec::new(),
            sound,
        })
    }

    fn snap(cx: &Ctx<'_>, spot: P) -> P {
        cx.ground_below(shape::up(spot, 1.5), 2.5, 6.0).unwrap_or(spot)
    }

    fn place_pair(&mut self, cx: &mut Ctx<'_>) {
        let Some(feet) = cx.position() else { return };
        let total = self.settings.pairs.max(1) as f64;
        let inner = 1.5 * self.k;
        let outer = self.settings.reach * self.k;
        let r = inner + (outer - inner) * (self.placed as f64 / total);
        self.angle += self.settings.spin;
        for arm in 0..2 {
            let a = self.angle + arm as f64 * std::f64::consts::PI;
            let spot = [feet[0] + r * a.cos(), feet[1], feet[2] + r * a.sin()];
            let at = Self::snap(cx, spot);
            self.fangs.push(Fang { at, left: FUSE });
        }
        self.placed += 1;
        self.next_in = 3;
    }
}

impl Attack for RiteUnbound {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        if self.placed < self.settings.pairs {
            if self.next_in <= 0 {
                self.place_pair(cx);
            } else {
                self.next_in -= 1;
            }
        }
        let radius = self.settings.fang_radius * self.k;
        let mut i = 0;
        while i < self.fangs.len() {
            let at = self.fangs[i].at;
            let left = self.fangs[i].left;
            let points = mark_points(at, radius, left, FUSE);
            danger(cx, &points, left);
            if left <= 1 {
                self.fangs.remove(i);
                let from = cx.position().unwrap_or(at);
                let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.4, 0.5);
                let _ = hit_disc(cx, at, radius, 2.8 * self.k, from, blow, 0.65);
                Spikes::erupt(
                    cx.host,
                    cx.dimension,
                    "minecraft:bone_block",
                    &[at],
                    (2.2 * self.k) as f32,
                    (1.05 * self.k) as f32,
                    3,
                    7,
                    7,
                    rng,
                );
                impact::flash(cx.host, cx.level, shape::up(at, 0.5), 0xFFF2C2, Tier::Show);
                score(&mut self.sound, shape::up(at, 0.5), ERUPT);
            } else {
                self.fangs[i].left = left - 1;
                i += 1;
            }
        }
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
        if self.placed >= self.settings.pairs && self.fangs.is_empty() {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
