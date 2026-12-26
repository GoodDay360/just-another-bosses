//! Primordial Wave: the Rootkeeper bellows and a ring of old root-magic rolls out along the
//! ground to its outer limit (Soul; through armour). Get beyond the marked edge, or be behind
//! something that stops the roll (solid cover stops the wave short).
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave};
use crate::common::cine::tell::Voices;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};

pub const CONFIG: &str = "\
[primordial_wave]
# Below half health: a ring of old magic rolls out from its feet to the marked edge.
radius = 10.0
damage = 9.5
weight = 1.0
";

const CALL: Score = &[
    hit(0, "entity.sniffer.ambient", 0.5, 5.0),
    hit(0, "block.rooted_dirt.place", 0.6, 4.0),
    roll(0, "block.mangrove_roots.place", 0.65, 3.5, 5, 3, 0.06),
    hit(12, "entity.warden.sonic_boom", 0.5, 2.5),
];

const WAVE_TICKS: i32 = 15;

pub struct PrimordialWave {
    center: P,
    radius: f64,
    damage: f32,
    left: i32,
    total: i32,
    wave_t: i32,
    phase: u8,
    struck: Vec<u32>,
    locked: bool,
    voices: Voices,
    tail: i32,
}

impl PrimordialWave {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, enraged: bool) -> Option<Self> {
        if !enraged {
            return None;
        }
        let center = aim::ground(cx, cx.position()?);
        let left = aim::windup(rng, 19, 5, 0.15) + PALETTE.lock;
        let mut voices = Voices::default();
        voices.play(shape::up(center, 0.8), CALL);
        Some(Self {
            center,
            radius: aim::value("primordial_wave.radius", 10.0, 3.0, 12.0),
            damage: aim::value("primordial_wave.damage", 9.5, 0.0, 1000.0) as f32,
            left,
            total: left,
            wave_t: 0,
            phase: 0,
            struck: Vec::new(),
            locked: false,
            voices,
            tail: 6,
        })
    }
}

impl Attack for PrimordialWave {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        if self.phase == 0 {
            if let Some(me) = cx.position() {
                self.center = aim::ground(cx, me);
            }
            let pts = aim::circle_points(self.center, self.radius, self.left.max(1), self.total.max(1));
            PALETTE.draw(cx, &pts, self.left);
            if self.left == PALETTE.lock && !self.locked {
                self.locked = true;
                sound::play(cx.host, cx.level, "entity.sniffer.ambient", shape::up(self.center, 1.0), 3.2, 0.7, Tier::Danger);
            }
            self.left -= 1;
            if self.left <= 0 {
                self.phase = 1;
                self.wave_t = 0;
            }
        } else if self.phase == 1 {
            let k = (self.wave_t as f64 + 1.0) / WAVE_TICKS as f64;
            let r = 1.0 + (self.radius - 1.0) * shape::ease_out(k);
            let ring = shape::ring(shape::up(self.center, 0.14), r, 34, 0.0);
            look::draw(cx.host, cx.level, &Look::dust(aim::LOCKED, 1.7), &ring, Tier::Danger);
            let back = shape::ring(shape::up(self.center, 0.2), (r - 1.1).max(0.3), 22, 0.0);
            look::draw(cx.host, cx.level, &Look::of(Pt::Mycelium), &back, Tier::Show);
            let blow = Blow::new(self.damage, Kind::Soul).push(0.8, 0.4);
            for (entity, at) in aim::near(cx, self.center, r) {
                if self.struck.contains(&entity.id()) {
                    continue;
                }
                let d = shape::flat_distance(at, self.center);
                if d <= r && d >= r - 1.0 {
                    self.struck.push(entity.id());
                    // Solid cover hides from the wave too: a wall between stops it.
                    let blocked = {
                        let from = shape::up(self.center, 0.6);
                        let to = shape::up(at, 0.6);
                        let steps = (shape::flat_distance(from, to) / 0.4).ceil().max(1.0) as i32;
                        (1..steps).any(|i| {
                            let p = shape::lerp(from, to, i as f64 / steps as f64);
                            cx.level
                                .has_collisions(&*cx.host, [p[0] - 0.12, p[1] - 0.5, p[2] - 0.12, p[0] + 0.12, p[1] + 0.5, p[2] + 0.12])
                                .unwrap_or(false)
                        })
                    };
                    if !blocked {
                        strike::land(cx, entity, self.center, blow, None);
                    }
                }
            }
            if self.wave_t % 3 == 0 {
                sound::play(cx.host, cx.level, "block.rooted_dirt.step", shape::up(self.center, 0.4), 2.0, 0.7, Tier::Ambient);
            }
            self.wave_t += 1;
            if self.wave_t > WAVE_TICKS {
                stage::play(cx.host, cx.dimension, Shockwave::new(self.center, self.radius + 1.0, 8, Look::of(Pt::Mycelium).count(2)));
                self.phase = 2;
                self.tail = 6;
            }
        } else {
            self.tail -= 1;
            if self.tail <= 0 {
                self.voices.tick(cx.host, cx.level);
                return Progress::Done;
            }
        }
        self.voices.tick(cx.host, cx.level);
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
