//! Sorrow Rain: the Ghast cries and tears fall from the sky onto marked circles around its prey,
//! each a 2.6-block soul strike a second and a bit after its ring appears. The tears come one
//! after another, following where the prey moves.
//!
//! **The arena matters:** a tear falls from 24 blocks up and breaks on whatever it meets first.
//! Any overhead cover — a roof, ceiling, overhang or dense canopy — takes the tears: no ring is
//! drawn on the ground beneath cover and the rain never reaches you; the tear merely splashes on
//! the roof above.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::Prop;
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Shockwave};
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::{
    cover_above, danger, hit_disc, landing, mark_points, score, tear_prop, warn_sound, LOCK, NAME, TEAR,
};

pub const CONFIG: &str = "\
[sorrow_rain]
# Tears fall from high above onto marked rings around the prey. Overhead cover (a roof, ceiling
# or overhang) catches a tear before it reaches the ground: no ring is drawn beneath cover and
# nothing is struck there.
range = 44.0
tears = 5
tears_enraged = 6
radius = 2.6
damage = 7.0
# Seconds a tear takes to fall, how high it starts, and the gap between tears.
fall_seconds = 1.3
drop_height = 24.0
interval_seconds = 0.5
";

const OPEN: Score = &[
    hit(0, "entity.ghast.ambient", 0.45, 4.5),
    hit(0, "entity.ghast.warn", 0.6, 3.0),
    roll(6, "entity.ghast.ambient", 0.6, 2.8, 3, 6, 0.08),
];
const IMPACT: Score = &[
    hit(0, "block.glass.break", 0.65, 3.5),
    hit(0, "entity.ghast.shoot", 0.65, 3.0),
    hit(2, "entity.ghast.ambient", 0.75, 2.5),
];
const SPLASH: Score = &[
    hit(0, "block.glass.break", 0.9, 1.8),
    hit(1, "block.pointed_dripstone.drip_water_into_cauldron", 0.8, 1.6),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    tears: i32,
    radius: f64,
    damage: f32,
    fall: i32,
    height: f64,
    interval: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let key = if enraged { "sorrow_rain.tears_enraged" } else { "sorrow_rain.tears" };
        Self {
            range: v.ranged("sorrow_rain.range", 44.0, 8.0, 64.0),
            tears: v.ranged(key, if enraged { 6.0 } else { 5.0 }, 1.0, 12.0) as i32,
            radius: v.ranged("sorrow_rain.radius", 2.6, 1.0, 8.0),
            damage: v.ranged("sorrow_rain.damage", 7.0, 0.0, 1000.0) as f32,
            fall: (v.ranged("sorrow_rain.fall_seconds", 1.3, 0.3, 6.0) * 20.0).round() as i32,
            height: v.ranged("sorrow_rain.drop_height", 24.0, 8.0, 48.0),
            interval: (v.ranged("sorrow_rain.interval_seconds", 0.5, 0.1, 5.0) * 20.0).round() as i32,
        }
    }
}

struct Drop {
    at: P,
    left: i32,
    total: i32,
    prop: Option<Prop>,
    /// Roof height above `at` when overhead cover catches this tear.
    roof: Option<f64>,
    warned: bool,
}

pub struct SorrowRain {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    remaining: i32,
    gap: i32,
    drops: Vec<Drop>,
    sound: Vec<(P, Playing)>,
    opened: bool,
}

impl SorrowRain {
    pub fn start(
        cx: &mut Ctx<'_>,
        _rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        cx.aim_at(focus, settings.range * 1.5)?;
        Some(Self {
            settings,
            focus,
            k,
            remaining: settings.tears,
            gap: 0,
            drops: Vec::new(),
            sound: Vec::new(),
            opened: false,
        })
    }

    fn spawn(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5) else {
            return;
        };
        let at = landing(cx, target);
        let total = (self.settings.fall + (rng.unit() * 6.0) as i32).max(LOCK + 4);
        let roof = cover_above(cx, at, self.settings.height);
        let prop = if let Some(h) = roof {
            // It will break on the roof: it only falls the last stretch onto it.
            let from = [at[0], at[1] + h + 6.0, at[2]];
            tear_prop(cx, from, (1.5 * self.k) as f32, 0xBFE9FF)
        } else {
            let from = [at[0], at[1] + self.settings.height, at[2]];
            tear_prop(cx, from, (2.0 * self.k) as f32, 0xFFFFFF)
        };
        self.drops.push(Drop {
            at,
            left: total,
            total,
            prop,
            roof,
            warned: false,
        });
        self.remaining -= 1;
        self.gap = self.settings.interval;
        if !self.opened {
            self.opened = true;
            if let Some(eyes) = cx.eyes() {
                score(&mut self.sound, eyes, OPEN);
            }
        }
    }
}

impl Attack for SorrowRain {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        if self.remaining > 0 {
            if self.gap > 0 {
                self.gap -= 1;
            } else {
                self.spawn(cx, rng);
            }
        }
        let radius = self.settings.radius * self.k;
        let mut i = 0;
        while i < self.drops.len() {
            let at = self.drops[i].at;
            let left = self.drops[i].left;
            let total = self.drops[i].total;
            let roof = self.drops[i].roof;
            let progress = 1.0 - (left - 1).max(0) as f64 / total.max(1) as f64;
            match roof {
                Some(h) => {
                    // Covered: it falls onto the roof; no ground ring, no damage.
                    let sky = [at[0], at[1] + h + 6.0, at[2]];
                    let ground = [at[0], at[1] + h + 0.6, at[2]];
                    let fall = shape::ease(progress.min(1.0));
                    if let Some(prop) = &self.drops[i].prop {
                        prop.glide(cx.host, shape::lerp(sky, ground, fall), None);
                    }
                    if left <= 1 {
                        if let Some(prop) = self.drops[i].prop.take() {
                            prop.remove(cx.host);
                        }
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::Splash).spread(0.5, 0.2, 0.5).speed(0.08).count(14),
                            ground,
                            Tier::Show,
                        );
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::dust(TEAR, 1.4).spread(0.6, 0.2, 0.6).count(8),
                            ground,
                            Tier::Show,
                        );
                        score(&mut self.sound, ground, SPLASH);
                        self.drops.remove(i);
                        i += 0;
                        continue;
                    }
                }
                None => {
                    let sky = [at[0], at[1] + self.settings.height, at[2]];
                    let ground = [at[0], at[1] + 0.5, at[2]];
                    let fall = shape::ease(progress.min(1.0));
                    if let Some(prop) = &self.drops[i].prop {
                        prop.glide(cx.host, shape::lerp(sky, ground, fall), None);
                    }
                    let points = mark_points(at, radius, left, total);
                    danger(cx, &points, left);
                    if !self.drops[i].warned && left <= LOCK {
                        self.drops[i].warned = true;
                        warn_sound(cx, "entity.ghast.warn", shape::up(at, 0.8), 1.5, 1.5);
                    }
                    if left <= 1 {
                        if let Some(prop) = self.drops[i].prop.take() {
                            prop.remove(cx.host);
                        }
                        let blow = Blow::new(self.settings.damage, Kind::Soul).push(0.35, 0.3);
                        let _ = hit_disc(cx, at, radius, 3.2 * self.k, blow, 0.5);
                        impact::blast(
                            cx.host,
                            cx.level,
                            Some(cx.entity),
                            shape::up(at, 0.4),
                            &Blast {
                                radius: (radius * 0.9) as f32,
                                ..super::TEAR_BLAST
                            },
                            Tier::Show,
                        );
                        stage::play(
                            cx.host,
                            cx.dimension,
                            Shockwave::new(shape::up(at, 0.08), radius + 1.4, 8, Look::dust(TEAR, 1.7))
                                .trail(Look::of(Pt::Soul)),
                        );
                        stage::play(
                            cx.host,
                            cx.dimension,
                            Column::new(
                                shape::up(at, 0.05),
                                4.5 * self.k,
                                0.4 * self.k,
                                4,
                                5,
                                Look::of(Pt::SoulFlame).spread(0.1, 0.3, 0.1),
                            ),
                        );
                        score(&mut self.sound, shape::up(at, 0.6), IMPACT);
                        self.drops.remove(i);
                        continue;
                    }
                }
            }
            self.drops[i].left = left - 1;
            i += 1;
        }
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
        if self.remaining <= 0 && self.drops.is_empty() {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for drop in self.drops.drain(..) {
            if let Some(prop) = drop.prop {
                prop.remove(host);
            }
        }
    }
}
