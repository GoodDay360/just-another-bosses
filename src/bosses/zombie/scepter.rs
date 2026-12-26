//! Hollow Scepter: the Hollow Lord raises his phantom mace overhead and brings it down.
//!
//! The slam sends a **ring** of force rolling outward from his feet from `ring_start` to
//! `ring_end` over a few ticks, the band itself the only hurtful part and drawn as it moves:
//! hug him inside the inner edge or stand beyond the outer edge — being in the middle distance
//! is standing in the wave. The drawn annulus is exactly what can hurt: the wave never reaches
//! past its inner or outer edge. Physical, blockable. In his second wind the scepter bites
//! twice: a second, wider ring follows after a short held beat (drawn before it rolls). After
//! the slam he leans on the planted mace: the opening. When a court is up, the courtiers echo
//! the slam.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Debris, Shockwave};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::court::{self, EchoKind};
use super::hit::{self, GLOW, LOCK};
use super::{NAME, REACH};

pub const CONFIG: &str = "\
[hollow_scepter]
# Hollow Scepter: a ring of force rolls out from him; in the second wind a second ring follows.
# Radii in vanilla-humanoid units (x bulk).
damage = 18.0
second_damage = 14.0
ring_start = 0.6
ring_end = 3.25
ring_band = 0.5
ring_ticks = 16
second_start = 1.6
second_end = 3.9
";

#[derive(Clone, Copy)]
struct Settings {
    damage: f32,
    second_damage: f32,
    start: f64,
    end: f64,
    band: f64,
    ticks: i32,
    second_start: f64,
    second_end: f64,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            damage: v.ranged("hollow_scepter.damage", 18.0, 0.0, 1000.0) as f32,
            second_damage: v.ranged("hollow_scepter.second_damage", 14.0, 0.0, 1000.0) as f32,
            start: v.ranged("hollow_scepter.ring_start", 0.6, 0.0, 10.0),
            end: v.ranged("hollow_scepter.ring_end", 3.25, 0.2, 12.0),
            band: v.ranged("hollow_scepter.ring_band", 0.5, 0.1, 4.0),
            ticks: v.ranged("hollow_scepter.ring_ticks", 16.0, 4.0, 80.0) as i32,
            second_start: v.ranged("hollow_scepter.second_start", 1.6, 0.0, 12.0),
            second_end: v.ranged("hollow_scepter.second_end", 3.9, 0.2, 14.0),
        }
    }
}

const SETTLE: i32 = 13;
const SECOND_BEAT: i32 = 10;

const CUE: Score = &[
    hit(0, "entity.zombie.ambient", 0.45, 4.0),
    hit(0, "item.goat_horn.sound.1", 0.5, 4.0),
    roll(4, "item.trident.riptide_1", 0.6, 2.0, 4, 5, 0.08),
];
const SLAM: Score = &[
    hit(0, "item.mace.smash_ground_heavy", 0.5, 4.0),
    hit(0, "entity.zombie.attack_iron_door", 0.5, 3.0),
    hit(2, "block.anvil.land", 0.5, 3.0),
    roll(4, "block.stone.break", 0.55, 2.5, 2, 4, -0.05),
];
const RING_BEAT: Score = &[
    hit(0, "block.bell.resonate", 0.5, 3.5),
    hit(0, "entity.zombie.ambient", 0.5, 3.5),
    roll(3, "entity.iron_golem.step", 0.5, 3.0, 4, 3, 0.04),
];
const SECOND: Score = &[
    hit(0, "item.goat_horn.sound.7", 0.55, 4.0),
    roll(2, "item.trident.riptide_2", 0.6, 2.5, 4, 4, 0.07),
];

enum Step {
    Wind {
        left: i32,
        total: i32,
    },
    Ring {
        pulse: u8,
        t: i32,
    },
    SecondWind {
        left: i32,
    },
    Settle {
        left: i32,
    },
}

pub struct HollowScepter {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    enraged: bool,
    me: P,
    dir: [f64; 2],
    hit_ids: Vec<u32>,
    prop: Option<Prop>,
    prop_planted: bool,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl HollowScepter {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
    ) -> Option<Self> {
        let me = cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let wind = tell::windup(rng, 19, 6, 0.2).max(LOCK + 2);
        let dir = shape::flat_dir(me, aim);
        let pose = Pose::sized(1.2 * k as f32).turned(shape::quat([0.0, 0.0, 1.0], -0.35));
        let prop = Prop::spawn(
            cx.host,
            cx.dimension,
            Body::Item("minecraft:mace"),
            shape::up(me, 2.6 * k),
            [0.0, 0.0],
            pose,
            Style::glowing(GLOW).glide(3),
        );
        let mut scepter = Self {
            settings,
            k,
            focus,
            enraged,
            me,
            dir,
            hit_ids: Vec::new(),
            prop,
            prop_planted: false,
            step: Step::Wind {
                left: wind,
                total: wind,
            },
            sound: Vec::new(),
            tick: 0,
        };
        scepter.sound.push((shape::up(me, 2.0 * k), Playing::new(CUE)));
        Some(scepter)
    }

    /// The annulus that the next ring sweeps: its inner and outer edges.
    fn annulus(&self, pulse: u8) -> (f64, f64) {
        if pulse == 0 {
            (self.settings.start * self.k, self.settings.end * self.k)
        } else {
            (self.settings.second_start * self.k, self.settings.second_end * self.k)
        }
    }

    /// Draws the full annulus a pulse will sweep, with the given lock state.
    fn draw_annulus(&self, cx: &mut Ctx<'_>, me: P, pulse: u8, locked: bool, t: i32) {
        let (inner, outer) = self.annulus(pulse);
        let ground = shape::up(me, 0.12);
        let mut pts = shape::ring(ground, outer, 40, 0.0);
        pts.extend(shape::ring(ground, inner, 20, 0.0));
        let mid = (inner + outer) * 0.5;
        pts.extend(shape::ring(ground, mid, 28, t as f64 * 0.1));
        hit::danger(cx, &pts, locked);
    }

    fn ring_tick(&mut self, cx: &mut Ctx<'_>, me: P, pulse: u8, t: i32) -> bool {
        let (inner, outer) = self.annulus(pulse);
        let ticks = self.settings.ticks.max(4);
        let k_t = shape::ease_out((t + 1) as f64 / ticks as f64);
        let r = inner + (outer - inner) * k_t;
        let band = self.settings.band * self.k;
        let ground = shape::up(me, 0.15);
        let ring = shape::ring(ground, r, 36, 0.0);
        look::draw(cx.host, cx.level, &hit::LOCKED, &ring, Tier::Danger);
        let back = shape::ring(ground, (r - band * 0.7).max(0.1), 24, 0.0);
        look::draw(cx.host, cx.level, &hit::AIM, &back, Tier::Ambient);
        let height = 2.8 * self.k;
        let damage = if pulse == 0 {
            self.settings.damage
        } else {
            self.settings.second_damage
        };
        let blow = Blow::new(damage, Kind::Physical).push(0.8, 0.3);
        for (entity, at) in hit::around(cx, me, outer, height) {
            if self.hit_ids.contains(&entity.id()) {
                continue;
            }
            let d = shape::flat_distance(at, me);
            // The wave's edge never spills past the annulus that was drawn: [inner, outer].
            let low = (r - band).max(inner);
            let high = (r + band).min(outer);
            if d >= low && d <= high {
                self.hit_ids.push(entity.id());
                strike::land(cx, entity, me, blow, None);
                hit::hit_sparks(cx, at);
            }
        }
        t + 1 >= ticks
    }

    fn settle_prop(&mut self, cx: &mut Ctx<'_>) {
        if self.prop_planted {
            return;
        }
        self.prop_planted = true;
        if let Some(prop) = &mut self.prop {
            let at = shape::ahead(self.me, self.dir, 0.8 * self.k);
            prop.glide(cx.host, shape::up(at, 0.6 * self.k), Some([90.0, 25.0]));
            let pose = Pose::sized(1.4 * self.k as f32).turned(shape::quat([0.0, 0.0, 1.0], 0.45));
            prop.pose(cx.host, pose, 6, Tier::Show);
        }
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for HollowScepter {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let me = self.me;
        let k = self.k;
        let step = std::mem::replace(&mut self.step, Step::Settle { left: 0 });
        match step {
            Step::Wind { left, total } => {
                let locked = left <= LOCK;
                self.draw_annulus(cx, me, 0, locked, self.tick);
                // The mace hangs overhead and grows as the blow is held.
                if let Some(prop) = &mut self.prop {
                    let size = if locked { 1.45 } else { 1.2 };
                    prop.glide(
                        cx.host,
                        shape::up(me, 2.6 * k + (left as f64 * 0.02).sin() * 0.06),
                        None,
                    );
                    if locked && left == LOCK {
                        prop.pose(
                            cx.host,
                            Pose::sized(size * k as f32)
                                .turned(shape::quat([0.0, 0.0, 1.0], -0.5)),
                            6,
                            Tier::Show,
                        );
                    }
                }
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.anvil.place",
                        shape::up(me, 1.2 * k),
                        2.0,
                        0.5,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    // The slam.
                    self.sound.push((me, Playing::new(SLAM)));
                    self.settle_prop(cx);
                    impact::flash(cx.host, cx.level, shape::up(me, 0.5), 0xD8F6FF, Tier::Show);
                    Debris::burst(cx.host, cx.dimension, "minecraft:stone", me, 4, 0.4, 0.28, _rng);
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Shockwave::new(me, self.settings.end * k + 1.5, 10, hit::AIM),
                    );
                    court::mimic(cx, EchoKind::Scepter, self.focus);
                    self.hit_ids.clear();
                    self.step = Step::Ring { pulse: 0, t: 0 };
                } else {
                    self.step = Step::Wind { left: left - 1, total };
                }
            }
            Step::Ring { pulse, t } => {
                if t == 0 {
                    self.sound.push((me, Playing::new(RING_BEAT)));
                }
                let done = self.ring_tick(cx, me, pulse, t);
                if done {
                    if self.enraged && pulse == 0 {
                        // Second wind: the mace bites again after a held beat.
                        self.sound
                            .push((shape::up(me, 1.6 * k), Playing::new(SECOND)));
                        self.step = Step::SecondWind { left: SECOND_BEAT };
                    } else {
                        self.step = Step::Settle { left: SETTLE };
                    }
                } else {
                    self.step = Step::Ring { pulse, t: t + 1 };
                }
            }
            Step::SecondWind { left } => {
                let locked = left <= LOCK;
                self.draw_annulus(cx, me, 1, locked, self.tick);
                if left <= 1 {
                    self.hit_ids.clear();
                    self.step = Step::Ring { pulse: 1, t: 0 };
                } else {
                    self.step = Step::SecondWind { left: left - 1 };
                }
            }
            Step::Settle { left } => {
                if left % 5 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Smoke).spread(0.6, 0.25, 0.6).speed(0.02).count(3),
                        shape::up(me, 0.3),
                        Tier::Ambient,
                    );
                }
                if left <= 1 {
                    if let Some(prop) = self.prop.take() {
                        prop.remove(cx.host);
                    }
                    self.tick_sounds(cx);
                    return Progress::Done;
                }
                self.step = Step::Settle { left: left - 1 };
            }
        }
        self.tick_sounds(cx);
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(prop) = self.prop.take() {
            prop.remove(host);
        }
    }
}
