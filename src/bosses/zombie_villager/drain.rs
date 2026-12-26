//! Rot Feast: the Rotting Villager plants its emerald talisman and a ring of rot closes around
//! it; everyone caught inside at the end is drained for **soul** damage and the rot feeds him,
//! mending him a little for each one caught.
//!
//! The ring is drawn around its feet and locks sick-white in its last ticks; step out of it.
//! Soul damage ignores armor and a shield cannot stop it. Healing is capped, so a crowd helps
//! him but cannot make him unkillable.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave};
use crate::common::cine::tell::{self, Voices};
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::hit::{self, LOCK};
use super::NAME;

pub const CONFIG: &str = "\
[rot_feast]
# Rot Feast: a ring around the Villager; everyone inside takes soul damage and heals him per
# victim caught (up to max_heal). Step out of the ring.
radius = 3.6
damage = 9.0
heal_per_victim = 3.0
max_heal = 8.0
wind_up_ticks = 16
wind_up_jitter = 5
";

struct Settings {
    radius: f64,
    damage: f32,
    heal: f32,
    max_heal: f32,
    wind: i32,
    jitter: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            radius: v.ranged("rot_feast.radius", 3.6, 1.0, 10.0),
            damage: v.ranged("rot_feast.damage", 9.0, 0.0, 1000.0) as f32,
            heal: v.ranged("rot_feast.heal_per_victim", 3.0, 0.0, 20.0) as f32,
            max_heal: v.ranged("rot_feast.max_heal", 8.0, 0.0, 20.0) as f32,
            wind: v.ranged("rot_feast.wind_up_ticks", 16.0, 4.0, 200.0) as i32,
            jitter: v.ranged("rot_feast.wind_up_jitter", 5.0, 0.0, 100.0) as i32,
        }
    }
}

const CUE: Score = &[
    hit(0, "entity.zombie_villager.ambient", 0.55, 4.2),
    roll(0, "block.brewing_stand.brew", 0.55, 3.0, 5, 4, 0.07),
    hit(12, "item.goat_horn.sound.4", 0.5, 4.0),
];
const DRAIN: Score = &[
    hit(0, "entity.zombie_villager.hurt", 0.6, 3.8),
    roll(0, "block.soul_sand.break", 0.55, 3.2, 5, 3, 0.05),
    hit(3, "item.goat_horn.sound.4", 0.5, 4.5),
];
const FED: Score = &[
    hit(0, "entity.experience_orb.pickup", 0.6, 0.9),
    hit(1, "block.brewing_stand.brew", 0.5, 1.4),
];

const TAIL: i32 = 8;

pub struct RotFeast {
    settings: Settings,
    k: f64,
    center: P,
    radius: f64,
    left: i32,
    locked: bool,
    done: bool,
    tail: i32,
    voices: Voices,
}

impl RotFeast {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, _focus: Option<u32>) -> Option<Self> {
        let me = cx.position()?;
        cx.aim_at(None, 48.0)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let center = cx.ground_below(shape::up(me, 0.6), 2.0, 8.0).unwrap_or(me);
        let left = tell::windup(rng, settings.wind, settings.jitter, 0.2).max(LOCK + 2);
        let radius = settings.radius * k;
        let mut voices = Voices::default();
        voices.play(shape::up(center, 0.6 * k), CUE);
        Some(Self {
            settings,
            k,
            center,
            radius,
            left,
            locked: false,
            done: false,
            tail: TAIL,
            voices,
        })
    }

    fn drain(&mut self, cx: &mut Ctx<'_>) {
        let blow = Blow::new(self.settings.damage, Kind::Soul).push(0.25, 0.1);
        let outcome = hit::disc_hit(cx, self.center, self.radius, 2.8 * self.k, blow);
        let caught = outcome.struck.len() as f32;
        if caught > 0.0 && self.settings.heal > 0.0 && self.settings.max_heal > 0.0 {
            let heal = (self.settings.heal * caught).min(self.settings.max_heal);
            cx.living.heal(cx.host, heal);
            self.voices.play(shape::up(self.center, 1.0 * self.k), FED);
        }
        stage::play(cx.host, cx.dimension, Shockwave::new(self.center, self.radius + 1.5, 10, hit::AIM));
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Witch).spread(self.radius * 0.5, 0.6, self.radius * 0.5).speed(0.08).count(22),
            shape::up(self.center, 0.8 * self.k),
            Tier::Show,
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Soul).spread(self.radius * 0.4, 0.5, self.radius * 0.4).speed(0.06).count(14),
            shape::up(self.center, 1.0 * self.k),
            Tier::Show,
        );
        self.voices.play(shape::up(self.center, 0.6 * self.k), DRAIN);
    }
}

impl Attack for RotFeast {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        if self.done {
            self.tail -= 1;
            self.voices.tick(cx.host, cx.level);
            if self.tail <= 0 {
                return Progress::Done;
            }
            return Progress::Running;
        }
        if let Some(me) = cx.position() {
            self.center = cx.ground_below(shape::up(me, 0.6), 2.0, 8.0).unwrap_or(me);
        }
        let radius = self.radius;
        let locked = self.left <= LOCK;
        let mut pts = hit::disc_points(self.center, radius);
        let pulse = shape::ring(shape::up(self.center, 0.16), radius * (0.45 + 0.55 * (1.0 - self.left.max(0) as f64 / (LOCK as f64 + 8.0)).clamp(0.0, 1.0)), 28, 0.0);
        pts.extend(pulse);
        hit::danger(cx, &pts, locked);
        if !self.locked && locked {
            self.locked = true;
            sound::play(cx.host, cx.level, "entity.zombie_villager.ambient", shape::up(self.center, 0.8), 2.2, 0.8, Tier::Danger);
        }
        if self.left % 4 == 0 {
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::Witch).spread(radius * 0.6, 0.15, radius * 0.6).speed(0.03).count(3),
                shape::up(self.center, 0.3),
                Tier::Ambient,
            );
        }
        self.left -= 1;
        if self.left <= 0 {
            self.drain(cx);
            self.done = true;
            self.tail = TAIL;
        }
        self.voices.tick(cx.host, cx.level);
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
