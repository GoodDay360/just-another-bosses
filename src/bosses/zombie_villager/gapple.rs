//! The Greedy Villager eats a golden apple, just like a player: it brings out the apple, chews
//! for a moment (eat sounds and a bob), and if left alone it swallows it — healing, gaining
//! Absorption and a short Regeneration. Any damage it takes while it eats interrupts the bite
//! (even a poison tick, scaled down as it is): the apple is wasted.
use mod_api::{ActiveEffect, ServerHost};

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound;
use crate::common::rng::Rng;

use super::hit;

const GOLD: u32 = 0xFFD860;
const PALE: u32 = 0xFFF0C0;

/// Ticks it chews before swallowing; heal and buffs at the end.
const BITE: i32 = 26;
const HEAL: f32 = 6.0;
const ABSORB_TICKS: i32 = 220;
const REGEN_TICKS: i32 = 80;

pub struct GoldenApple {
    start_health: f32,
    tick: i32,
    prop: Option<Prop>,
    done: bool,
}

impl GoldenApple {
    pub fn start(cx: &mut Ctx<'_>, _rng: &mut Rng) -> Option<Self> {
        let at = cx.position()?;
        let k = hit::bulk(cx);
        let hand = [at[0], at[1] + 1.45 * k, at[2]];
        let prop = Prop::spawn(
            cx.host,
            cx.dimension,
            Body::Item("minecraft:golden_apple"),
            hand,
            [0.0, 0.0],
            Pose::sized(0.75 * k as f32),
            Style::glowing(GOLD as i32).glide(3),
        );
        sound::play(cx.host, cx.level, "entity.villager.trade", hand, 1.8, 1.2, Tier::Show);
        let start_health = cx.living.health(&*cx.host).unwrap_or(0.0);
        Some(Self {
            start_health,
            tick: 0,
            prop,
            done: false,
        })
    }

    fn remove_prop(&mut self, host: &mut dyn ServerHost) {
        if let Some(prop) = self.prop.take() {
            prop.remove(host);
        }
    }

    fn hand(&self, cx: &Ctx<'_>) -> P {
        let at = cx.position().unwrap_or([0.0; 3]);
        let k = hit::bulk(cx);
        [at[0], at[1] + 1.45 * k, at[2]]
    }
}

impl Attack for GoldenApple {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        if self.done {
            return Progress::Done;
        }
        // Any damage while chewing spoils the bite, however small after boss health scaling
        // (a poison tick is enough).
        let health = cx.living.health(&*cx.host).unwrap_or(self.start_health);
        if health < self.start_health {
            self.done = true;
            self.remove_prop(cx.host);
            let at = self.hand(cx);
            sound::play(cx.host, cx.level, "entity.villager.hurt", at, 2.0, 1.0, Tier::Show);
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::Poof).spread(0.4, 0.4, 0.4).count(8),
                at,
                Tier::Show,
            );
            return Progress::Running;
        }
        let at = self.hand(cx);
        if let Some(prop) = &self.prop {
            let bob = (self.tick as f64 * 0.5).sin() * 0.04;
            prop.glide(cx.host, shape::up(at, bob), Some([self.tick as f32 * 12.0, 0.0]));
        }
        if self.tick <= BITE && self.tick % 6 == 0 {
            sound::play(cx.host, cx.level, "entity.generic.eat", at, 1.4, 1.0, Tier::Show);
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::Totem).spread(0.25, 0.3, 0.25).speed(0.04).count(3),
                at,
                Tier::Ambient,
            );
        }
        if self.tick >= BITE {
            self.remove_prop(cx.host);
            if cx.living.heal(cx.host, HEAL) {
                if let Some(key) = cx.host.effect_key("minecraft:absorption") {
                    cx.living.add_effect(
                        cx.host,
                        &ActiveEffect::new(key, ABSORB_TICKS, 1, true, true, true),
                    );
                }
                if let Some(key) = cx.host.effect_key("minecraft:regeneration") {
                    cx.living.add_effect(
                        cx.host,
                        &ActiveEffect::new(key, REGEN_TICKS, 1, true, true, true),
                    );
                }
            }
            sound::play(cx.host, cx.level, "entity.player.burp", at, 1.8, 0.9, Tier::Show);
            sound::play(cx.host, cx.level, "entity.villager.celebrate", at, 2.0, 1.1, Tier::Show);
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::Totem).spread(0.6, 0.9, 0.6).speed(0.08).count(20),
                at,
                Tier::Show,
            );
            look::puff(
                cx.host,
                cx.level,
                &Look::dust(PALE, 1.5).spread(0.6, 0.9, 0.6).count(14),
                at,
                Tier::Show,
            );
            self.done = true;
            return Progress::Running;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        self.remove_prop(host);
    }
}
