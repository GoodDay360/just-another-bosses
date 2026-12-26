//! Sorrow Bloom: tears drop in sequence around the Ghast's prey; each lands in a small marked
//! circle for soul damage. A beat later that spot blooms: eight petal bursts appear on a ring
//! around it (each its own marked circle), then all eight erupt at once for soul damage. The
//! centre of the bloom and the ground outside the ring are safe; the gaps between petals are
//! narrow. Below half health one more tear drops.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::Prop;
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave};
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::{
    danger, hit_disc, landing, mark_points, score, tear_prop, warn_sound, GHOST, LOCK, NAME, TEAR,
};

pub const CONFIG: &str = "\
[sorrow_bloom]
# Tears drop around the prey; each bursts, then a beat later blooms into a ring of petal bursts
# around it. Below half health one more tear drops.
range = 44.0
drops = 3
drops_enraged = 4
radius = 2.2
damage = 8.5
petals = 8
petal_ring = 4.0
petal_radius = 1.35
petal_damage = 8.0
# Seconds from the drop landing to the petal ring appearing, the petals' fuse, the fall and the
# gap between drops.
beat_seconds = 0.4
petal_fuse_seconds = 0.6
fall_seconds = 0.75
interval_seconds = 0.38
";

const OPEN: Score = &[
    hit(0, "entity.ghast.ambient", 0.65, 4.0),
    roll(2, "block.pointed_dripstone.drip_water_into_cauldron", 1.3, 2.2, 4, 5, 0.06),
    hit(14, "entity.ghast.ambient", 0.75, 3.0),
];
const DROP: Score = &[
    hit(0, "block.glass.break", 0.7, 3.0),
    hit(0, "entity.ghast.shoot", 0.7, 2.5),
];
const PETALS: Score = &[
    hit(0, "entity.ghast.ambient", 0.55, 4.0),
    hit(0, "block.glass.break", 0.55, 3.5),
    roll(2, "entity.ghast.shoot", 0.7, 2.5, 2, 4, 0.12),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    drops: i32,
    radius: f64,
    damage: f32,
    petals: usize,
    petal_ring: f64,
    petal_radius: f64,
    petal_damage: f32,
    beat: i32,
    petal_fuse: i32,
    fall: i32,
    interval: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let key = if enraged { "sorrow_bloom.drops_enraged" } else { "sorrow_bloom.drops" };
        Self {
            range: v.ranged("sorrow_bloom.range", 44.0, 8.0, 64.0),
            drops: v.ranged(key, if enraged { 4.0 } else { 3.0 }, 1.0, 8.0) as i32,
            radius: v.ranged("sorrow_bloom.radius", 2.2, 0.8, 6.0),
            damage: v.ranged("sorrow_bloom.damage", 8.5, 0.0, 1000.0) as f32,
            petals: v.ranged("sorrow_bloom.petals", 8.0, 3.0, 16.0) as usize,
            petal_ring: v.ranged("sorrow_bloom.petal_ring", 4.0, 1.5, 8.0),
            petal_radius: v.ranged("sorrow_bloom.petal_radius", 1.35, 0.4, 4.0),
            petal_damage: v.ranged("sorrow_bloom.petal_damage", 8.0, 0.0, 1000.0) as f32,
            beat: (v.ranged("sorrow_bloom.beat_seconds", 0.4, 0.1, 5.0) * 20.0).round() as i32,
            petal_fuse: ((v.ranged("sorrow_bloom.petal_fuse_seconds", 0.6, 0.1, 5.0) * 20.0).round() as i32)
                .max(LOCK + 4),
            fall: ((v.ranged("sorrow_bloom.fall_seconds", 0.75, 0.2, 5.0) * 20.0).round() as i32)
                .max(LOCK + 4),
            interval: (v.ranged("sorrow_bloom.interval_seconds", 0.38, 0.05, 5.0) * 20.0).round() as i32,
        }
    }
}

struct Drop {
    at: P,
    left: i32,
    total: i32,
    prop: Option<Prop>,
    warned: bool,
}

enum BloomPhase {
    Beat { left: i32 },
    Petals { left: i32, warned: bool },
}

struct Bloom {
    at: P,
    angle: f64,
    phase: BloomPhase,
}

pub struct SorrowBloom {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    remaining: i32,
    gap: i32,
    drops: Vec<Drop>,
    blooms: Vec<Bloom>,
    sound: Vec<(P, Playing)>,
    opened: bool,
}

impl SorrowBloom {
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
            remaining: settings.drops,
            gap: 0,
            drops: Vec::new(),
            blooms: Vec::new(),
            sound: Vec::new(),
            opened: false,
        })
    }

    fn spawn(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5) else {
            return;
        };
        let mut at = landing(cx, target);
        let index = self.settings.drops - self.remaining;
        if index > 0 {
            // Later tears scatter a little around the prey so the blooms overlap the arena.
            let a = rng.range(0.0, std::f64::consts::TAU);
            let r = rng.range(2.4, 4.2) * self.k;
            let spot = [
                at[0] + r * a.cos(),
                at[1],
                at[2] + r * a.sin(),
            ];
            at = cx.ground_below(shape::up(spot, 1.5), 2.5, 6.0).unwrap_or(spot);
        }
        let total = self.settings.fall + (rng.unit() * 5.0) as i32;
        let sky = [at[0], at[1] + 12.0 * self.k, at[2]];
        let prop = tear_prop(cx, sky, (1.8 * self.k) as f32, 0xFFFFFF);
        self.drops.push(Drop {
            at,
            left: total,
            total,
            prop,
            warned: false,
        });
        self.remaining -= 1;
        self.gap = if self.settings.drops > 3 {
            (self.settings.interval * 3 / 4).max(2)
        } else {
            self.settings.interval
        };
        if !self.opened {
            self.opened = true;
            if let Some(eyes) = cx.eyes() {
                score(&mut self.sound, eyes, OPEN);
            }
        }
    }

    fn petal_centers(&self, at: P, angle: f64) -> Vec<P> {
        let ring = self.settings.petal_ring * self.k;
        (0..self.settings.petals.max(1))
            .map(|i| {
                let a = angle + i as f64 / self.settings.petals.max(1) as f64 * std::f64::consts::TAU;
                [at[0] + ring * a.cos(), at[1], at[2] + ring * a.sin()]
            })
            .collect()
    }

    fn bloom(&mut self, cx: &mut Ctx<'_>, at: P, angle: f64) {
        let radius = self.settings.petal_radius * self.k;
        let centers = self.petal_centers(at, angle);
        let blow = Blow::new(self.settings.petal_damage, Kind::Soul).push(0.3, 0.4);
        for i in 0..self.settings.petals.max(1) {
            let p = centers[i];
            let _ = hit_disc(cx, p, radius, 2.6 * self.k, blow, 0.7);
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::SoulFlame).spread(0.25, 0.35, 0.25).speed(0.04).count(4),
                shape::up(p, 0.4),
                Tier::Show,
            );
            look::puff(
                cx.host,
                cx.level,
                &Look::dust(TEAR, 1.6).spread(0.3, 0.3, 0.3).count(3),
                shape::up(p, 0.3),
                Tier::Show,
            );
        }
        impact::flash(cx.host, cx.level, shape::up(at, 0.8), 0xFFFFFF, Tier::Show);
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(
                shape::up(at, 0.08),
                (self.settings.petal_ring + radius) * self.k,
                10,
                Look::dust(TEAR, 1.6),
            ),
        );
        score(&mut self.sound, shape::up(at, 0.6), PETALS);
    }
}

impl Attack for SorrowBloom {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        if self.remaining > 0 {
            if self.gap > 0 {
                self.gap -= 1;
            } else {
                self.spawn(cx, rng);
            }
        }
        let drop_radius = self.settings.radius * self.k;
        let mut i = 0;
        while i < self.drops.len() {
            let at = self.drops[i].at;
            let left = self.drops[i].left;
            let total = self.drops[i].total;
            let py = at[1] + 12.0 * self.k;
            let progress = (1.0 - (left - 1).max(0) as f64 / total.max(1) as f64).min(1.0);
            let fall = shape::ease(progress);
            if let Some(prop) = &self.drops[i].prop {
                prop.glide(
                    cx.host,
                    [at[0], py + (at[1] + 0.4 - py) * fall, at[2]],
                    None,
                );
            }
            let points = mark_points(at, drop_radius, left, total);
            danger(cx, &points, left);
            if !self.drops[i].warned && left <= LOCK {
                self.drops[i].warned = true;
                warn_sound(cx, "entity.ghast.warn", shape::up(at, 0.8), 1.4, 1.5);
            }
            if left <= 1 {
                if let Some(prop) = self.drops[i].prop.take() {
                    prop.remove(cx.host);
                }
                let blow = Blow::new(self.settings.damage, Kind::Soul).push(0.3, 0.35);
                let _ = hit_disc(cx, at, drop_radius, 3.0 * self.k, blow, 0.5);
                impact::blast(
                    cx.host,
                    cx.level,
                    Some(cx.entity),
                    shape::up(at, 0.4),
                    &impact::Blast {
                        radius: (drop_radius * 0.9) as f32,
                        ..super::TEAR_BLAST
                    },
                    Tier::Show,
                );
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Soul).spread(drop_radius * 0.5, 0.35, drop_radius * 0.5).count(12),
                    shape::up(at, 0.4),
                    Tier::Show,
                );
                score(&mut self.sound, shape::up(at, 0.6), DROP);
                let angle = rng.range(0.0, std::f64::consts::TAU);
                self.blooms.push(Bloom {
                    at,
                    angle,
                    phase: BloomPhase::Beat {
                        left: self.settings.beat,
                    },
                });
                self.drops.remove(i);
                continue;
            }
            self.drops[i].left = left - 1;
            i += 1;
        }
        let petal_radius = self.settings.petal_radius * self.k;
        let mut j = 0;
        while j < self.blooms.len() {
            let at = self.blooms[j].at;
            let angle = self.blooms[j].angle;
            let next = match self.blooms[j].phase {
                BloomPhase::Beat { left } => {
                    // The bud: a ghost ring where the petals will open.
                    if left % 2 == 0 {
                        let ring = shape::ring(
                            shape::up(at, 0.12),
                            self.settings.petal_ring * self.k,
                            (self.settings.petals * 3).clamp(12, 40),
                            angle,
                        );
                        look::draw(
                            cx.host,
                            cx.level,
                            &Look::dust(GHOST, 1.2),
                            &ring,
                            Tier::Show,
                        );
                    }
                    if left <= 1 {
                        BloomPhase::Petals {
                            left: self.settings.petal_fuse,
                            warned: false,
                        }
                    } else {
                        BloomPhase::Beat { left: left - 1 }
                    }
                }
                BloomPhase::Petals { left, warned } => {
                    let centers = self.petal_centers(at, angle);
                    let mut warned = warned;
                    for p in &centers {
                        let points = mark_points(*p, petal_radius, left, self.settings.petal_fuse);
                        danger(cx, &points, left);
                    }
                    if !warned && left <= LOCK {
                        warned = true;
                        warn_sound(cx, "entity.ghast.ambient", shape::up(at, 0.8), 1.6, 1.25);
                    }
                    if left <= 1 {
                        self.bloom(cx, at, angle);
                        // Marked for removal below.
                        BloomPhase::Petals {
                            left: 0,
                            warned,
                        }
                    } else {
                        BloomPhase::Petals {
                            left: left - 1,
                            warned,
                        }
                    }
                }
            };
            let finished = matches!(next, BloomPhase::Petals { left: 0, .. });
            self.blooms[j].phase = next;
            if finished {
                self.blooms.remove(j);
            } else {
                j += 1;
            }
        }
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
        if self.remaining <= 0
            && self.drops.is_empty()
            && self.blooms.is_empty()
        {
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
