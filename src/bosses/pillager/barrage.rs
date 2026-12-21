//! Barrage: the captain cranks the crossbow and looses bolt after bolt in quick succession.
//!
//! Every bolt is its own narrow lane from the captain to where the mark stood when that bolt
//! started to aim; the lane follows for a beat, then locks, then the bolt flies. Keep moving
//! sideways and the lanes trail behind you. Cover stops a bolt lane short. Below half health
//! the last two bolts are heavy slugs, wider and harder to shrug off.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::tell::{Palette, Voices};
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, AIM, LOCKED};

pub const CONFIG: &str = "\
[barrage]
# A rapid stream of single bolts, each down its own locked lane. The last one (two below
# half health) is a heavy slug with a wider lane.
range = 34.0
damage = 5.0
width = 0.9
bolt_seconds = 0.35
bolts = 5
bolts_low = 7
";

/// The barrage's own quick palette: lanes lock only 5 ticks before the bolt.
const FAST: Palette = Palette::new(Look::dust(AIM, 1.5), Look::dust(LOCKED, 1.9), 5);

const DRAW: Score = &[
    hit(0, "entity.pillager.celebrate", 0.6, 4.0),
    roll(0, "item.crossbow.loading_middle", 0.5, 3.5, 3, 5, 0.08),
    hit(10, "item.goat_horn.sound.0", 0.55, 3.5),
];
const BOLT: Score = &[
    hit(0, "item.crossbow.shoot", 0.5, 4.5),
    hit(0, "entity.arrow.shoot", 0.55, 4.0),
    hit(1, "block.wood.hit", 0.7, 2.5),
];

struct Pending {
    start_in: i32,
    heavy: bool,
}

struct Flying {
    prop: Option<Prop>,
    from: P,
    dir: [f64; 2],
    length: f64,
    at: f64,
    heavy: bool,
}

struct Shot {
    from: P,
    dir: [f64; 2],
    length: f64,
    half: f64,
    damage: f32,
    left: i32,
    heavy: bool,
    focus: Option<u32>,
    range: f64,
    fired: bool,
}

pub struct Barrage {
    pending: Vec<Pending>,
    active: Vec<Shot>,
    flying: Vec<Flying>,
    focus: Option<u32>,
    range: f64,
    base_half: f64,
    damage: f32,
    voices: Voices,
    tick: i32,
}

impl Barrage {
    pub fn start(cx: &mut Ctx<'_>, _rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Self> {
        let range = aim::value("barrage.range", 34.0, 4.0, 64.0);
        cx.aim_at(focus, range)?;
        let bolts = if enraged {
            aim::value("barrage.bolts_low", 7.0, 1.0, 14.0) as usize
        } else {
            aim::value("barrage.bolts", 5.0, 1.0, 14.0) as usize
        };
        let interval = (aim::value("barrage.bolt_seconds", 0.35, 0.1, 1.5) * 20.0).round() as i32;
        let heavies = if enraged { 2 } else { 1 };
        let mut pending = Vec::new();
        for i in 0..bolts {
            let heavy = i >= bolts.saturating_sub(heavies);
            let start = 2 + i as i32 * interval.max(4) + if heavy { 5 } else { 0 };
            pending.push(Pending { start_in: start, heavy });
        }
        let mut voices = Voices::default();
        if let Some(eyes) = cx.eyes() {
            voices.play(eyes, DRAW);
        }
        Some(Self {
            pending,
            active: Vec::new(),
            flying: Vec::new(),
            focus,
            range,
            base_half: aim::value("barrage.width", 0.9, 0.4, 3.0) * 0.5,
            damage: aim::value("barrage.damage", 5.0, 0.0, 1000.0) as f32,
            voices,
            tick: 0,
        })
    }
}

impl Attack for Barrage {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        // Start the next bolt when its turn comes.
        for p in &mut self.pending {
            p.start_in -= 1;
        }
        let ready: Vec<Pending> = {
            let mut now = Vec::new();
            self.pending.retain(|p| {
                if p.start_in <= 0 {
                    now.push(Pending { start_in: p.start_in, heavy: p.heavy });
                    false
                } else {
                    true
                }
            });
            now
        };
        for p in ready {
            let Some(me) = cx.position() else { continue };
            let from = aim::ground(cx, me);
            let dir = match cx.aim_at(self.focus, self.range) {
                Some(target) => shape::flat_dir(from, target),
                None => continue,
            };
            let half = if p.heavy { self.base_half * 1.9 } else { self.base_half };
            let length = aim::lane_cover(cx, from, dir, self.range, 2.4);
            let wind = if p.heavy {
                aim::windup(rng, 12, 4, 0.2) + FAST.lock
            } else {
                aim::windup(rng, 6, 3, 0.15) + FAST.lock
            };
            self.active.push(Shot {
                from,
                dir,
                length,
                half,
                damage: if p.heavy { self.damage * 1.5 } else { self.damage },
                left: wind,
                heavy: p.heavy,
                focus: self.focus,
                range: self.range,
                fired: false,
            });
        }
        // Aim, lock, loose.
        for i in 0..self.active.len() {
            if self.active[i].left > 0 {
                if self.active[i].left > FAST.lock
                    && let Some(target) = cx.aim_at(self.active[i].focus, self.active[i].range)
                {
                    let from = self.active[i].from;
                    self.active[i].dir = shape::flat_dir(from, target);
                    self.active[i].length = aim::lane_cover(cx, from, self.active[i].dir, self.active[i].range, 2.4);
                }
                if self.active[i].left > FAST.lock {
                    // Keep the muzzle anchored on the boss as it stands.
                    if let Some(me) = cx.position() {
                        self.active[i].from = aim::ground(cx, me);
                    }
                }
                let pts = aim::lane_points(
                    self.active[i].from,
                    self.active[i].dir,
                    self.active[i].length,
                    self.active[i].half,
                );
                FAST.draw(cx, &pts, self.active[i].left);
                let left = self.active[i].left;
                self.active[i].left -= 1;
                if left == FAST.lock && self.active[i].heavy {
                    sound::play(
                        cx.host,
                        cx.level,
                        "item.crossbow.loading_end",
                        shape::up(self.active[i].from, 1.2),
                        2.5,
                        0.6,
                        Tier::Danger,
                    );
                }
                if self.active[i].left == 0 {
                    self.active[i].fired = true;
                    let shot = &self.active[i];
                    let blow = if shot.heavy {
                        Blow::new(shot.damage, Kind::Physical).push(0.9, 0.35)
                    } else {
                        Blow::new(shot.damage, Kind::Physical).push(0.3, 0.15)
                    };
                    let (from, dir, length, half) = (shot.from, shot.dir, shot.length, shot.half);
                    strike::lane(cx, from, dir, length, half, 2.6, blow, None);
                    let start = shape::up(from, 1.0);
                    let prop = Prop::spawn(
                        cx.host,
                        cx.dimension,
                        Body::Item("minecraft:arrow"),
                        start,
                        [shape::yaw_of(dir), 90.0],
                        aim::arrow_pose(if shot.heavy { 2.6 } else { 1.6 }),
                        Style::glowing(LOCKED as i32).glide(1),
                    );
                    self.flying.push(Flying { prop, from, dir, length, at: 0.0, heavy: shot.heavy });
                    sound::play(
                        cx.host,
                        cx.level,
                        if shot.heavy { "item.crossbow.shoot" } else { "entity.arrow.shoot" },
                        start,
                        if shot.heavy { 4.0 } else { 2.5 },
                        if shot.heavy { 0.6 } else { 1.1 },
                        Tier::Danger,
                    );
                    self.voices.play(start, BOLT);
                    if shot.heavy {
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::dust(AIM, 2.0).spread(0.4, 0.2, 0.4).count(10),
                            start,
                            Tier::Show,
                        );
                    }
                }
            }
            let _ = rng;
        }
        // Fly the bolts already loosed.
        for f in &mut self.flying {
            f.at += if f.heavy { 3.2 } else { 4.2 };
            if let Some(prop) = &f.prop {
                let k = (f.at / f.length.max(0.5)).min(1.0);
                let at = shape::ahead(f.from, f.dir, f.length * k);
                prop.glide(cx.host, shape::up(at, 1.0), Some([shape::yaw_of(f.dir), 90.0]));
            }
            if f.at >= f.length {
                if let Some(prop) = f.prop.take() {
                    prop.remove(cx.host);
                }
                let at = shape::up(shape::ahead(f.from, f.dir, f.length), 1.0);
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Poof).spread(0.3, 0.3, 0.3).count(6),
                    at,
                    Tier::Ambient,
                );
            }
        }
        self.flying.retain(|f| f.prop.is_some());
        self.active.retain(|s| !s.fired);
        self.voices.tick(cx.host, cx.level);
        if self.pending.is_empty() && self.active.is_empty() && self.flying.is_empty() {
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for f in self.flying.drain(..) {
            if let Some(prop) = f.prop {
                prop.remove(host);
            }
        }
    }
}
