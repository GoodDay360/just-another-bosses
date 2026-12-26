//! Frenzy: below half health the Alpha throws her head back in a howl and the pack loses itself.
//!
//! A shockwave circle is drawn around her, closing on its edge (moonlight while it gathers, ember
//! for the last ticks). When it bursts it throws back whoever stands inside (Physical; a raised
//! shield facing her stops it) and drives her and every nearby pack wolf into a frenzy for a few
//! seconds: Speed II and Strength I. It is a timed storm, not a dash — step out of the circle,
//! then kite or hold a shield until it lapses. The buffs are removed when she falls, leaves or
//! the fight ends.
use mod_api::{ActiveEffect, ServerHost};

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::cine::tell::Voices;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};

pub const CONFIG: &str = "\
[frenzy]
# Below half health: a howl bursts in a shockwave (physical; a raised shield facing her stops it)
# and sends her and the pack into a frenzy for a few seconds (Speed + Strength).
radius = 8.0
damage = 11.0
frenzy_seconds = 6.0
weight = 1.0
";

const CALL: Score = &[
    hit(0, "entity.wolf.growl", 0.5, 4.0),
    roll(0, "entity.wolf.step", 0.55, 3.5, 4, 2, 0.1),
    hit(6, "entity.wolf.attack", 0.85, 3.5),
    hit(12, "entity.wolf.growl", 0.75, 4.0),
];
const RELEASE: Score = &[
    hit(0, "entity.wolf.howl", 0.55, 4.5),
    hit(0, "item.goat_horn.sound.4", 0.6, 4.0),
    roll(1, "entity.wolf.step", 0.55, 4.0, 4, 2, 0.06),
    hit(4, "entity.wolf.ambient", 0.8, 4.0),
];

const BLAST: Blast = Blast {
    radius: 4.2,
    centre: "minecraft:explosion_emitter",
    scatter: &[("minecraft:poof", 4), ("minecraft:crit", 3)],
    sound: "minecraft:entity.wolf.howl",
};

/// How far from her the pack answers the frenzy.
const PACK_REACH: f64 = 12.0;
const BUFFS: [(&str, i32); 2] = [("minecraft:speed", 1), ("minecraft:strength", 0)];

enum Phase {
    Wind,
    Tail,
}

pub struct Frenzy {
    owner: u32,
    center: P,
    radius: f64,
    damage: f32,
    left: i32,
    total: i32,
    phase: Phase,
    locked: bool,
    buff_ticks: i32,
    buffed: Vec<u32>,
    voices: Voices,
    tail: i32,
}

impl Frenzy {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, _focus: Option<u32>, enraged: bool) -> Option<Self> {
        if !enraged {
            return None;
        }
        let center = aim::ground(cx, cx.position()?);
        let left = aim::windup(rng, 18, 5, 0.2) + PALETTE.lock;
        let mut voices = Voices::default();
        if let Some(eyes) = cx.eyes() {
            voices.play(eyes, CALL);
        }
        Some(Self {
            owner: cx.entity.id(),
            center,
            radius: aim::value("frenzy.radius", 8.0, 2.0, 14.0),
            damage: aim::value("frenzy.damage", 11.0, 0.0, 1000.0) as f32,
            left,
            total: left,
            phase: Phase::Wind,
            locked: false,
            buff_ticks: (aim::value("frenzy.frenzy_seconds", 6.0, 1.0, 20.0) * 20.0).round() as i32,
            buffed: Vec::new(),
            voices,
            tail: 6,
        })
    }

    fn lay_buffs(&mut self, cx: &mut Ctx<'_>, entity: mod_api::EntityRef) {
        for (effect, amp) in BUFFS {
            let Some(key) = cx.host.effect_key(effect) else {
                continue;
            };
            let active = ActiveEffect::new(key, self.buff_ticks, amp, false, true, true);
            if let Some(living) = cx.host.living(entity) {
                living.add_effect(cx.host, &active);
            }
        }
    }

    fn burst(&mut self, cx: &mut Ctx<'_>) {
        let center = self.center;
        let radius = self.radius;
        let blow = Blow::new(self.damage, Kind::Physical).push(1.0, 0.35);
        let _ = strike::disc(cx, center, radius, 3.5, blow, 0.65, None);
        impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(center, 0.7), &BLAST, Tier::Show);
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(shape::up(center, 0.08), radius + 1.4, 12, Look::dust(aim::LOCKED, 1.6))
                .trail(Look::of(Pt::Poof)),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Vortex {
                center: shape::up(center, 0.2),
                radius: radius * 0.7,
                height: 2.6,
                ticks: 18,
                arms: 6,
                inward: false,
                look: Look::dust(aim::LOCKED, 1.4),
                t: 0,
            },
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::dust(aim::LOCKED, 1.8).spread(radius * 0.45, 0.5, radius * 0.45).speed(0.12).count(24),
            shape::up(center, 0.8),
            Tier::Show,
        );
        sound::play(cx.host, cx.level, "entity.wolf.howl", shape::up(center, 1.0), 3.2, 0.9, Tier::Danger);
        self.voices.play(shape::up(center, 0.8), RELEASE);
        // She and the pack run hot.
        let me = cx.entity;
        self.lay_buffs(cx, me);
        let min = [center[0] - PACK_REACH, center[1] - 4.0, center[2] - PACK_REACH];
        let max = [center[0] + PACK_REACH, center[1] + 4.0, center[2] + PACK_REACH];
        let owner = self.owner;
        let mut pack: Vec<mod_api::EntityRef> = Vec::new();
        for entity in cx.level.entities_in(&*cx.host, min, max).unwrap_or_default() {
            if entity.id() == owner {
                continue;
            }
            if entity
                .kind(&*cx.host)
                .is_some_and(|kind| kind.id(&*cx.host).as_str() == "minecraft:wolf")
            {
                pack.push(entity);
            }
        }
        for entity in pack {
            self.lay_buffs(cx, entity);
            self.buffed.push(entity.id());
            let at = entity.position(&*cx.host).unwrap_or(center);
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::Crit).spread(0.3, 0.4, 0.3).speed(0.08).count(6),
                shape::up(at, 0.8),
                Tier::Show,
            );
        }
    }
}

impl Attack for Frenzy {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        match self.phase {
            Phase::Wind => {
                if let Some(at) = cx.position() {
                    self.center = aim::ground(cx, at);
                }
                let k = 1.0 - self.left as f64 / self.total.max(1) as f64;
                let outer = shape::ring(shape::up(self.center, 0.12), self.radius, 40, self.left as f64 * 0.08);
                PALETTE.draw(cx, &outer, self.left);
                let inner = shape::ring(
                    shape::up(self.center, 0.12),
                    (self.radius * k).max(0.4),
                    18,
                    -self.left as f64 * 0.2,
                );
                look::draw(cx.host, cx.level, &Look::dust(aim::AIM, 1.2), &inner, Tier::Danger);
                if self.left == PALETTE.lock && !self.locked {
                    self.locked = true;
                    sound::play(
                        cx.host,
                        cx.level,
                        "entity.wolf.howl",
                        shape::up(self.center, 1.0),
                        3.2,
                        1.1,
                        Tier::Danger,
                    );
                }
                self.left -= 1;
                if self.left <= 0 {
                    self.burst(cx);
                    self.phase = Phase::Tail;
                    self.tail = 6;
                }
            }
            Phase::Tail => {
                self.tail -= 1;
                if self.tail <= 0 {
                    self.voices.tick(cx.host, cx.level);
                    return Progress::Done;
                }
            }
        }
        self.voices.tick(cx.host, cx.level);
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        let keys: Vec<_> = BUFFS
            .iter()
            .filter_map(|(effect, _)| host.effect_key(effect))
            .collect();
        if let Some(living) = host.entity(self.owner).and_then(|e| host.living(e)) {
            for key in &keys {
                living.remove_effect(host, *key);
            }
        }
        for id in self.buffed.drain(..) {
            if let Some(living) = host.entity(id).and_then(|e| host.living(e)) {
                for key in &keys {
                    living.remove_effect(host, *key);
                }
            }
        }
    }
}
