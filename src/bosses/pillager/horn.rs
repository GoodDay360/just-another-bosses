//! Horn Call: the Raid Captain's signature. It raises the great raid horn and blows.
//!
//! The blast of the horn puts a **horn bearer** (two below half health) on the field: a
//! raider planted in place, holding a horn, sounding the call. Its feet carry a ring counting
//! down the channel. Kill every bearer before the ring closes and the call is broken — nothing
//! else comes. Let one finish and the call is answered: every surviving bearer brings raiders
//! out of the smoke, up to the captain's cap.
use mod_api::{EquipmentSlot, ServerHost};

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Shockwave};
use crate::common::cine::tell::Voices;
use crate::common::config;
use crate::common::rng::Rng;
use crate::common::variant;

use super::aim::{self, AddList, AIM, LOCKED, PALETTE};
use super::NAME;

pub const CONFIG: &str = "\
[horn_call]
# The captain raises the great horn and blows; a horn bearer (two below half health) answers.
# Kill every bearer before the channel ends to break the call.
channel_seconds = 2.6
bearers_high = 1
bearers_low = 2
max_adds = 4

[reinforcements]
# How many raiders each surviving horn bearer brings when the call completes.
count = 2
";

const BLOW: Score = &[
    hit(0, "item.goat_horn.sound.5", 0.5, 5.0),
    hit(0, "entity.pillager.ambient", 0.55, 4.0),
    roll(2, "event.raid.horn", 0.6, 3.0, 2, 8, 0.04),
    hit(14, "item.goat_horn.sound.0", 0.55, 4.5),
];
const ANSWER: Score = &[
    hit(0, "event.raid.horn", 0.5, 5.0),
    hit(0, "entity.pillager.celebrate", 0.6, 4.0),
    roll(2, "entity.pillager.ambient", 0.6, 3.5, 3, 4, 0.06),
    hit(10, "item.goat_horn.sound.4", 0.55, 4.5),
];
const BROKEN: Score = &[
    hit(0, "item.goat_horn.sound.0", 1.8, 3.5),
    hit(1, "block.wood.break", 0.7, 3.5),
    hit(2, "block.fire.extinguish", 0.55, 4.0),
    roll(4, "entity.pillager.hurt", 0.7, 3.0, 2, 6, -0.05),
];

const BLOW_TICKS: i32 = 22;

enum Phase {
    Blow,
    Channel,
    After,
}

pub struct HornCall {
    center: P,
    left: i32,
    total: i32,
    phase: Phase,
    horn: Option<Prop>,
    bearers: Vec<u32>,
    adds: AddList,
    low: bool,
    voices: Voices,
    sound_in: i32,
    after: i32,
    tick: i32,
}

impl HornCall {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, enraged: bool, adds: AddList) -> Option<Self> {
        let center = aim::ground(cx, cx.position()?);
        let eyes = cx.eyes()?;
        let horn = Prop::spawn(
            cx.host,
            cx.dimension,
            Body::Item("minecraft:goat_horn"),
            shape::up(eyes, 0.2),
            [0.0, 0.0],
            Pose::sized(2.6),
            Style::glowing(LOCKED as i32).glide(2),
        );
        let mut voices = Voices::default();
        voices.play(eyes, BLOW);
        let _ = rng;
        Some(Self {
            center,
            left: BLOW_TICKS,
            total: BLOW_TICKS,
            phase: Phase::Blow,
            horn,
            bearers: Vec::new(),
            adds,
            low: enraged,
            voices,
            sound_in: 0,
            after: 0,
            tick: 0,
        })
    }

    fn alive(&self, cx: &Ctx<'_>) -> Vec<u32> {
        self.bearers
            .iter()
            .copied()
            .filter(|id| {
                cx.host
                    .entity(*id)
                    .and_then(|e| cx.host.living(e))
                    .and_then(|l| l.health(&*cx.host))
                    .is_some_and(|h| h > 0.0)
            })
            .collect()
    }

    fn alive_adds(&self, cx: &Ctx<'_>) -> usize {
        let ids: Vec<u32> = match self.adds.lock() {
            Ok(list) => list.clone(),
            Err(_) => return 0,
        };
        ids.into_iter()
            .filter(|id| {
                cx.host
                    .entity(*id)
                    .and_then(|e| cx.host.living(e))
                    .and_then(|l| l.health(&*cx.host))
                    .is_some_and(|h| h > 0.0)
            })
            .count()
    }

    fn pause_bearer(cx: &mut Ctx<'_>, id: u32, paused: bool) {
        if let Some(mob) = cx.host.entity(id).and_then(|e| cx.host.mob(e)) {
            let _ = mob.set_ai_paused(cx.host, paused);
        }
    }

    fn unpause_all(&mut self, cx: &mut Ctx<'_>) {
        let ids = self.bearers.clone();
        for id in ids {
            Self::pause_bearer(cx, id, false);
        }
    }

    fn spawn_bearers(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let values = config::current(NAME);
        let count = if self.low {
            values.count("horn_call.bearers_low", 2, 0, 4)
        } else {
            values.count("horn_call.bearers_high", 1, 0, 3)
        };
        let me = cx.position().unwrap_or(self.center);
        let toward = cx
            .aim_at(None, 44.0)
            .map(|t| shape::flat_dir(me, t))
            .unwrap_or([0.0, 1.0]);
        let side = [-toward[1], toward[0]];
        for i in 0..count {
            let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
            let shift = sign * (2.0 + (i / 2) as f64 * 1.2);
            let spot = [
                me[0] + side[0] * shift + toward[0] * 0.6,
                me[1],
                me[2] + side[1] * shift + toward[1] * 0.6,
            ];
            let Some(at) = cx.ground_below([spot[0], spot[1] + 2.0, spot[2]], 3.0, 6.0) else {
                continue;
            };
            let Some(id) = aim::summon_raider(cx.host, cx.dimension, at, true, Some("Horn Bearer")) else {
                continue;
            };
            if let Some(entity) = cx.host.entity(id)
                && let Some(living) = cx.host.living(entity)
            {
                if let Some(horn) = variant::gear(cx.host, "minecraft:goat_horn", "Raid Horn", true) {
                    let _ = living.set_equipment(cx.host, EquipmentSlot::MainHand, Some(horn));
                }
            }
            Self::pause_bearer(cx, id, true);
            self.bearers.push(id);
            if let Ok(mut list) = self.adds.lock() {
                list.push(id);
            }
            look::puff(cx.host, cx.level, &Look::of(Pt::LargeSmoke).spread(0.6, 0.9, 0.6).count(18), shape::up(at, 0.9), Tier::Show);
            look::puff(cx.host, cx.level, &Look::dust(LOCKED, 1.8).spread(0.5, 0.8, 0.5).count(12), shape::up(at, 1.0), Tier::Show);
            sound::play(cx.host, cx.level, "item.goat_horn.sound.5", shape::up(at, 1.2), 3.0, 0.55, Tier::Danger);
            stage::play(cx.host, cx.dimension, Shockwave::new(at, 2.6, 8, Look::dust(AIM, 1.3)).trail(Look::of(Pt::Poof)));
        }
        let _ = rng;
    }

    fn complete(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let values = config::current(NAME);
        let each = values.count("reinforcements.count", 2, 1, 5);
        let cap = values.count("horn_call.max_adds", 4, 0, 12);
        let alive = self.alive(cx);
        let mut room = cap.saturating_sub(self.alive_adds(cx));
        for bearer in alive {
            let Some(at) = cx.host.entity(bearer).and_then(|e| e.position(&*cx.host)) else {
                continue;
            };
            for i in 0..each {
                if room == 0 {
                    break;
                }
                let a = i as f64 / each.max(1) as f64 * std::f64::consts::TAU + rng.unit() * 0.6;
                let spot = [at[0] + 1.9 * a.cos(), at[1], at[2] + 1.9 * a.sin()];
                let Some(ground) = cx.ground_below([spot[0], spot[1] + 2.0, spot[2]], 3.0, 6.0) else {
                    continue;
                };
                let Some(id) = aim::summon_raider(cx.host, cx.dimension, ground, false, None) else {
                    continue;
                };
                if let Ok(mut list) = self.adds.lock() {
                    list.push(id);
                }
                room -= 1;
                look::puff(cx.host, cx.level, &Look::of(Pt::LargeSmoke).spread(0.5, 0.8, 0.5).count(14), shape::up(ground, 0.9), Tier::Show);
                look::puff(cx.host, cx.level, &Look::dust(AIM, 1.5).spread(0.4, 0.7, 0.4).count(8), shape::up(ground, 0.9), Tier::Show);
            }
        }
        sound::play(cx.host, cx.level, "event.raid.horn", shape::up(self.center, 1.2), 4.5, 0.5, Tier::Danger);
        self.voices.play(shape::up(self.center, 1.0), ANSWER);
        stage::play(cx.host, cx.dimension, Shockwave::new(self.center, 6.5, 12, Look::dust(LOCKED, 1.5)).trail(Look::of(Pt::Poof)));
        stage::play(cx.host, cx.dimension, Column::new(self.center, 7.0, 0.7, 6, 10, Look::dust(AIM, 1.4).spread(0.2, 0.3, 0.2).count(2)));
    }
}

impl Attack for HornCall {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        match self.phase {
            Phase::Blow => {
                if let Some(pos) = cx.position() {
                    self.center = aim::ground(cx, pos);
                }
                if let Some(eyes) = cx.eyes() {
                    if let Some(horn) = &self.horn {
                        factor(eyes, horn, cx, self.left as f64 / self.total as f64);
                    }
                    let k = 1.0 - self.left as f64 / self.total.max(1) as f64;
                    let pts = shape::ring(shape::up(self.center, 0.2), 1.4 + 3.0 * k, 20, self.left as f64 * 0.16);
                    PALETTE.draw(cx, &pts, 1);
                    if self.tick % 3 == 0 {
                        look::puff(cx.host, cx.level, &Look::dust(LOCKED, 1.3).spread(0.8 + k, 0.5, 0.8 + k).count(5), shape::up(self.center, 1.2 + k), Tier::Ambient);
                    }
                }
                self.left -= 1;
                if self.left == 0 {
                    if let Some(horn) = self.horn.take() {
                        horn.remove(cx.host);
                    }
                    self.spawn_bearers(cx, rng);
                    let values = config::current(NAME);
                    let base = (values.ranged("horn_call.channel_seconds", 2.6, 0.5, 10.0) * 20.0).round() as i32;
                    let jittered = (base as f64 * rng.range(0.85, 1.15)).round() as i32;
                    self.left = jittered.max(20);
                    self.total = self.left;
                    self.sound_in = 0;
                    self.phase = Phase::Channel;
                    if self.bearers.is_empty() {
                        // No room on the field for a bearer: the call fizzles.
                        self.phase = Phase::After;
                        self.after = 6;
                    }
                }
            }
            Phase::Channel => {
                let alive = self.alive(cx);
                self.bearers = alive.clone();
                if alive.is_empty() {
                    self.unpause_all(cx);
                    self.voices.play(shape::up(self.center, 1.0), BROKEN);
                    look::puff(cx.host, cx.level, &Look::of(Pt::LargeSmoke).spread(1.2, 1.0, 1.2).count(18), shape::up(self.center, 1.0), Tier::Show);
                    self.phase = Phase::After;
                    self.after = 6;
                } else {
                    let k = (self.left as f64 / self.total.max(1) as f64).clamp(0.0, 1.0);
                    for id in &alive {
                        let Some(at) = cx.host.entity(*id).and_then(|e| e.position(&*cx.host)) else {
                            continue;
                        };
                        let pts = shape::ring(shape::up(at, 0.16), 0.7 + 2.1 * k, 18, self.left as f64 * 0.12);
                        look::draw(cx.host, cx.level, &Look::dust(LOCKED, 1.6), &pts, Tier::Danger);
                        if self.tick % 2 == 0 {
                            look::draw(
                                cx.host,
                                cx.level,
                                &Look::dust(AIM, 1.2),
                                &shape::ring(shape::up(at, 0.16), 0.5, 8, -(self.left as f64) * 0.2),
                                Tier::Ambient,
                            );
                        }
                    }
                    self.sound_in -= 1;
                    if self.sound_in <= 0 {
                        self.sound_in = 12;
                        let pitch = (0.55 + 0.55 * (1.0 - k)) as f32;
                        if let Some(at) = cx.host.entity(alive[0]).and_then(|e| e.position(&*cx.host)) {
                            sound::play(cx.host, cx.level, "item.goat_horn.sound.3", shape::up(at, 1.2), 2.6, pitch, Tier::Danger);
                            if self.tick % 4 == 0 {
                                sound::play(cx.host, cx.level, "entity.pillager.celebrate", shape::up(at, 1.0), 2.0, pitch * 0.8, Tier::Ambient);
                            }
                        }
                    }
                    self.left -= 1;
                    if self.left <= 0 {
                        self.unpause_all(cx);
                        self.complete(cx, rng);
                        self.phase = Phase::After;
                        self.after = 10;
                    }
                }
            }
            Phase::After => {
                self.after -= 1;
                if self.after <= 0 && self.horn.is_none() {
                    self.voices.tick(cx.host, cx.level);
                    self.unpause_all(cx);
                    self.bearers.clear();
                    return Progress::Done;
                }
            }
        }
        self.voices.tick(cx.host, cx.level);
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(horn) = self.horn.take() {
            horn.remove(host);
        }
        for id in self.bearers.drain(..) {
            if let Some(mob) = host.entity(id).and_then(|e| host.mob(e)) {
                let _ = mob.set_ai_paused(host, false);
            }
        }
    }
}

/// Holds the great horn up beside the captain's head while it blows, tilting with the swell.
fn factor(eyes: P, horn: &Prop, cx: &mut Ctx<'_>, left: f64) {
    let lift = (1.0 - left).sin() * 0.18;
    let at = [eyes[0] + 0.55, eyes[1] + 0.1 + lift, eyes[2] + 0.15];
    horn.glide(cx.host, at, Some([-20.0, -18.0]));
}
