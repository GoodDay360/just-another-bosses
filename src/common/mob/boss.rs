//! The one brain every one of the mob bosses runs: load, gear, bar, scaling, the below-50% turn,
//! ability choice, the false end of a mini-boss's first phase, and the final death.
use std::sync::Arc;

use mod_api::{
    ActiveEffect, EquipmentSlot, Host, Identifier, ItemStack, ServerHost, Tag, Text,
};

use crate::common::advancements;
use crate::common::armor::{self, Armor};
use crate::common::boss::{Attack, Boss, Ctx, Progress};
use crate::common::cadence::{self, Cadence};
use crate::common::config;
use crate::common::fx;
use crate::common::health;
use crate::common::phases::{self, Bar, Phase, Prelude};
use crate::common::rng::Rng;
use crate::common::souls;
use crate::common::speech;

use super::attacks;
use crate::common::kit::{Mood, Presence};
use super::effects;
use super::profile::{GearPiece, Profile};

pub struct MobBoss {
    profile: &'static Profile,
    id: u32,
    loaded: bool,
    dead: bool,
    phase: usize,
    cached: Option<Arc<Phase>>,
    cache_in: i32,
    bar: Bar,
    scaling: health::Scaling,
    armor: Armor,
    settings: Settings,
    rng: Rng,
    state: State,
    cadence: Cadence,
    paused: bool,
    last_target: Option<u32>,
    last_ability: Option<usize>,
    enraged: bool,
    aura_in: i32,
    last_health: f32,
    fraction: f32,
    refresh_in: i32,
    /// A Magma Cube's vanilla size, put back in `clean_up`.
    original_size: Option<i32>,
    /// The orbiting showpiece display props (helpers).
    props: Vec<u32>,
    prop_phase: f64,
    prop_tick: i32,
    /// Its own look, turn and death, when its profile has a kit (`common::kit`).
    presence: Option<Box<dyn Presence>>,
    /// Ticks its turn lasts (the presence's own length).
    enrage_total: i32,
}

enum State {
    Idle { cooldown: i32 },
    Recovering { left: i32 },
    Attacking(Box<dyn Attack>),
    /// The below-50% turn: a short roar, then the full kit.
    Enrage { left: i32 },
    Dead,
}

struct Settings {
    cadence: cadence::Settings,
    armor: armor::Settings,
    armor_below: bool,
    base_armor: f64,
    base_toughness: f64,
    melee: f64,
    knockback: f64,
    phase1_rate: f64,
    enraged_rate: f64,
    recovery: i32,
    transition_jitter: i32,
}

impl Settings {
    fn load(profile: &'static Profile) -> Self {
        let values = config::current(profile.name);
        let seconds = |name: &str, default: f64| {
            (values.ranged(name, default, 0.0, 600.0) * 20.0).round() as i32
        };
        Self {
            cadence: cadence::Settings::load(&values),
            armor: armor::Settings::load(&values),
            armor_below: values.ranged("boss.armor_below_health", 0.5, 0.0, 1.0) > 0.0,
            base_armor: values.ranged("body.base_armor", profile.base_armor, 0.0, 30.0),
            base_toughness: values.ranged(
                "body.base_toughness",
                profile.base_toughness,
                0.0,
                20.0,
            ),
            melee: values.ranged("body.melee_damage", profile.melee_damage, 0.0, 200.0),
            knockback: values.ranged("body.knockback_resistance", profile.knockback, 0.0, 1.0),
            phase1_rate: values.ranged("boss.phase1_rate", 0.75, 0.1, 4.0),
            enraged_rate: values.ranged("boss.enraged_rate", 1.25, 0.1, 4.0),
            recovery: seconds("boss.recovery_seconds", 1.5).max(1),
            transition_jitter: seconds("transition.jitter_seconds", 2.0),
        }
    }
}

impl MobBoss {
    pub fn new(profile: &'static Profile, id: u32) -> Self {
        Self {
            profile,
            id,
            loaded: false,
            dead: false,
            phase: 0,
            cached: None,
            cache_in: 0,
            bar: Bar::default(),
            scaling: health::Scaling::with_scale(profile.name, profile.reach, profile.health_scale),
            armor: Armor::default(),
            settings: Settings::load(profile),
            rng: Rng::new(u64::from(id) ^ 0x51ed_2701),
            state: State::Idle {
                cooldown: profile.first_cooldown,
            },
            cadence: Cadence::default(),
            paused: false,
            last_target: None,
            last_ability: None,
            enraged: false,
            aura_in: 0,
            last_health: 0.0,
            fraction: 1.0,
            refresh_in: 0,
            original_size: None,
            props: Vec::new(),
            prop_phase: 0.0,
            prop_tick: 0,
            presence: None,
            enrage_total: 30,
        }
    }

    fn phase(&mut self) -> Arc<Phase> {
        self.cache_in -= 1;
        match &self.cached {
            Some(phase) if self.cache_in > 0 => phase.clone(),
            _ => {
                let mut phases = phases::load_all(self.profile.phases, self.profile.name);
                let index = self.phase.min(phases.len().saturating_sub(1));
                let phase = Arc::new(phases.remove(index));
                self.cached = Some(phase.clone());
                self.cache_in = 20;
                phase
            }
        }
    }

    fn is_mini(&self) -> bool {
        self.profile.phases.len() > 1
    }

    fn last_phase(&self) -> bool {
        self.phase + 1 >= self.profile.phases.len()
    }

    fn load(&mut self, cx: &mut Ctx<'_>) {
        self.loaded = true;
        cx.entity.merge_nbt(cx.host, fx::persistent());
        let saved = phases::saved_phase(&*cx.host, cx.entity);
        if let Some(saved) = saved {
            self.phase = saved.min(self.profile.phases.len() - 1);
        } else {
            self.phase = 0;
            phases::mark_phase(cx.host, cx.entity, 0);
        }
        let rising = phases::take_rising(cx.host, cx.entity);
        // A Magma Cube must not split into ordinary cubes when the boss dies: keep it small
        // (the phase size scales its model and hitbox), and put its vanilla size back on
        // clean-up. Its health is divided by the profile's own scale.
        if self.profile.kind == "minecraft:magma_cube" {
            self.original_size = cx.entity.nbt(cx.host).and_then(|nbt| {
                match nbt.get(&"Size".into()) {
                    Some(Tag::Int(size)) => Some(*size),
                    _ => None,
                }
            });
            let Tag::Compound(nbt) = fx::compound(vec![("Size", Tag::Int(1))]) else {
                unreachable!()
            };
            cx.entity.merge_nbt(cx.host, nbt);
        }
        self.attributes(cx);
        self.dress(cx);
        let phase_size = self.phase().size;
        if let Some(kit) = self.profile.kit {
            self.presence = Some(kit.presence());
        } else {
            self.spawn_props(cx, phase_size);
        }
        if !self.profile.gear.is_empty() || self.profile.offhand.is_some() {
            cx.entity.merge_nbt(cx.host, no_gear_drops());
        }
        let phase = self.phase();
        if saved.is_none() {
            speech::say(
                cx.host,
                cx.entity,
                self.profile.reach,
                phase.speaker(self.profile.title),
                &phase.rise_line,
                &phase.text_color,
            );
        }
        if (saved.is_none() || rising)
            && let Some(presence) = &mut self.presence
        {
            presence.arrive(cx, &mut self.rng);
        } else if saved.is_none() || rising {
            if let Some(at) = cx.eyes() {
                fx::sound(
                    cx.host,
                    cx.level,
                    self.profile.spawn_sound,
                    at,
                    4.0,
                    0.6,
                );
                if let Some(key) = self.profile.enrage_particle.key() {
                    fx::burst(cx.host, cx.level, key, at, [1.2; 3], 0.06, 30);
                }
            }
        }
        if rising {
            self.state = State::Idle {
                cooldown: self.profile.first_cooldown / 2,
            };
        }
        self.last_health = cx.living.health(&*cx.host).unwrap_or(0.0);
    }

    /// Its hide, its blows, and the effects it keeps on itself.
    fn attributes(&mut self, cx: &mut Ctx<'_>) {
        cx.living
            .set_attribute_base(cx.host, "minecraft:armor", self.settings.base_armor);
        cx.living.set_attribute_base(
            cx.host,
            "minecraft:armor_toughness",
            self.settings.base_toughness,
        );
        cx.living.set_attribute_base(
            cx.host,
            "minecraft:knockback_resistance",
            self.settings.knockback,
        );
        cx.living
            .set_attribute_base(cx.host, "minecraft:attack_damage", self.settings.melee);
        for effect in self.profile.effects {
            if let Some(key) = cx.host.effect_key(effect) {
                let active = ActiveEffect::new(key, -1, 0, true, false, false);
                cx.living.add_effect(cx.host, &active);
            }
        }
    }

    /// Puts on its vanilla gear, once per fresh boss.
    fn dress(&mut self, cx: &mut Ctx<'_>) {
        for piece in self.profile.gear {
            if let Some(stack) = gear_piece(cx.host, *piece) {
                let _ = cx.living.set_equipment(cx.host, piece.slot, Some(stack));
            }
        }
        if let Some(item) = self.profile.offhand {
            if let Some(mut stack) = item_stack(cx.host, item) {
                if let Some(name) = self.profile.offhand_name {
                    let host: &dyn Host = &*cx.host;
                    let _ = stack.set_display(
                        host,
                        Some(&Text::literal(name)),
                        &[Text::literal("It does not let go")],
                    );
                }
                let _ = cx
                    .living
                    .set_equipment(cx.host, EquipmentSlot::OffHand, Some(stack));
            }
        }
    }

    fn set_paused(&mut self, host: &mut dyn ServerHost, paused: bool) {
        if self.paused == paused {
            return;
        }
        if let Some(mob) = host.entity(self.id).and_then(|entity| host.mob(entity)) {
            let _ = mob.set_ai_paused(host, paused);
        }
        self.paused = paused;
    }

    fn next_cooldown(&mut self, rate: f64) -> i32 {
        self.cadence.next(&mut self.rng, &self.settings.cadence, rate)
    }

    /// The abilities it may use now: the first phase's few, the above-half subset, or all.
    fn pool(&self) -> Vec<usize> {
        if self.is_mini()
            && self.phase == 0
            && !self.profile.phase1_pool.is_empty()
        {
            return self.profile.phase1_pool.to_vec();
        }
        let fraction = self.fraction;
        if fraction > 0.5 && !self.profile.half_pool.is_empty() {
            return self.profile.half_pool.to_vec();
        }
        (0..self.ability_count()).collect()
    }

    /// How many abilities it has: its kit's, or its shared patterns'.
    fn ability_count(&self) -> usize {
        self.profile
            .kit
            .map_or(self.profile.abilities.len(), |kit| kit.count())
    }

    fn choose(&mut self) -> Option<usize> {
        let pool = self.pool();
        if pool.is_empty() {
            return None;
        }
        let weights: Vec<f64> = pool
            .iter()
            .map(|index| {
                if Some(*index) == self.last_ability && pool.len() > 1 {
                    0.35
                } else {
                    1.0
                }
            })
            .collect();
        let total: f64 = weights.iter().sum();
        let mut roll = self.rng.unit() * total;
        for (index, weight) in pool.iter().zip(weights) {
            roll -= weight;
            if roll < 0.0 {
                return Some(*index);
            }
        }
        pool.last().copied()
    }

    fn start_attack(&mut self, cx: &mut Ctx<'_>) -> Option<Box<dyn Attack>> {
        if cx.fighters(self.profile.reach).is_empty() && cx.target().is_none() {
            return None;
        }
        let index = self.choose()?;
        let attack = match self.profile.kit {
            Some(kit) => kit.start(index, cx, &mut self.rng, self.last_target, self.enraged),
            None => {
                let ability = &self.profile.abilities[index];
                let values = config::current(self.profile.name);
                attacks::start_with(ability, cx, &mut self.rng, &values, self.last_target)
            }
        };
        if let Some(target) = cx.target() {
            self.last_target = Some(target.entity().id());
        }
        if attack.is_some() {
            self.last_ability = Some(index);
        }
        attack
    }

    fn spawn_props(&mut self, cx: &mut Ctx<'_>, size: f64) {
        if !self.props.is_empty() {
            return;
        }
        let Some(center) = cx.position() else {
            return;
        };
        let show = self.profile.showpiece;
        for i in 0..show.count.max(1) {
            let angle = i as f64 / show.count.max(1) as f64 * std::f64::consts::TAU;
            let at = [
                center[0] + angle.cos() * show.radius * size,
                center[1] + show.height * size,
                center[2] + angle.sin() * show.radius * size,
            ];
            if let Some(id) = showpiece_prop(cx, at, show.display, show.scale, show.glow) {
                self.props.push(id);
            }
        }
    }

    fn tick_props(&mut self, cx: &mut Ctx<'_>, size: f64) {
        self.prop_tick -= 1;
        if self.prop_tick > 0 || self.props.is_empty() {
            return;
        }
        self.prop_tick = 2;
        let show = self.profile.showpiece;
        let speed = show.spin * if self.enraged { 1.8 } else { 1.0 };
        self.prop_phase += speed;
        if let Some(center) = cx.position() {
            for (i, id) in self.props.iter().enumerate() {
                let angle = self.prop_phase
                    + i as f64 / show.count.max(1) as f64 * std::f64::consts::TAU;
                let at = [
                    center[0] + angle.cos() * show.radius * size,
                    center[1] + show.height * size,
                    center[2] + angle.sin() * show.radius * size,
                ];
                super::attacks::teleport(cx, *id, at, (angle * 57.2958) as f32);
            }
        }
    }

    fn discard_props(&mut self, host: &mut dyn ServerHost) {
        for id in self.props.drain(..) {
            fx::discard_helper(host, id);
        }
    }

    fn enrage(&mut self, cx: &mut Ctx<'_>) {
        self.enraged = true;
        self.set_paused(cx.host, true);
        if let Some(presence) = &self.presence {
            self.enrage_total = presence.enrage_ticks().max(1);
            self.state = State::Enrage {
                left: self.enrage_total,
            };
            return;
        }
        self.enrage_total = 30;
        if self.profile.showpiece.enrage_glow != self.profile.showpiece.glow {
            let Tag::Compound(nbt) = fx::compound(vec![(
                "glow_color_override",
                Tag::Int(self.profile.showpiece.enrage_glow),
            )]) else {
                unreachable!()
            };
            for id in &self.props {
                if let Some(entity) = cx.host.entity(*id) {
                    entity.merge_nbt(cx.host, nbt.clone());
                }
            }
        }
        if let Some(at) = cx.eyes() {
            fx::sound(
                cx.host,
                cx.level,
                self.profile.enrage_sound,
                at,
                4.0,
                0.55,
            );
        }
        self.state = State::Enrage { left: 30 };
    }

    fn aura(&mut self, cx: &mut Ctx<'_>) {
        let Some(aura) = self.profile.aura else { return };
        self.aura_in -= 1;
        if self.aura_in > 0 {
            return;
        }
        self.aura_in = aura.every.max(1);
        let Some(feet) = cx.position() else { return };
        let center = [feet[0], feet[1] + aura.height, feet[2]];
        if let Some(key) = aura.particle.key() {
            fx::burst(
                cx.host,
                cx.level,
                key,
                center,
                [aura.radius * 0.6, 0.2, aura.radius * 0.6],
                0.02,
                12,
            );
        }
    }

    /// It died: its last words. When `rises`, the next phase is on its way.
    fn die(&mut self, cx: &mut Ctx<'_>, rises: bool) {
        if let State::Attacking(mut attack) = std::mem::replace(&mut self.state, State::Dead) {
            attack.clean_up(cx.host);
        }
        self.dead = true;
        self.set_paused(cx.host, false);
        self.bar.remove(cx.host);
        health::clear(self.id);
        self.armor.clear(cx.host, self.id);
        self.discard_props(cx.host);
        if let Some(mut presence) = self.presence.take() {
            let last = !rises || self.last_phase();
            presence.death(cx, last, &mut self.rng);
            presence.clean_up(cx.host);
        } else {
            effects::start_death(cx, self.profile);
        }
        let phase = self.phase();
        speech::say(
            cx.host,
            cx.entity,
            self.profile.reach,
            phase.speaker(self.profile.title),
            &phase.death_line,
            &phase.text_color,
        );
        let fair = phases::take_fair(self.id);
        if fair && !rises && self.last_phase() {
            let earned = advancements::grant(
                cx.host,
                cx.entity,
                self.profile.reach,
                &self.profile.advancement,
            );
            crate::common::souls_power::granted(
                cx.host,
                &earned,
                crate::bosses::ADVANCEMENTS,
            );
            crate::common::souls_power::announce(
                cx.host,
                &earned,
                &self.profile.advancement,
            );
        } else if !fair {
            advancements::forget(self.profile.advancement.key);
        }
        if rises && !self.last_phase() {
            self.schedule_next(cx);
        }
    }

    fn schedule_next(&mut self, cx: &mut Ctx<'_>) {
        let Some(at) = cx.position() else { return };
        let next = self.phase + 1;
        let phase = {
            let all = phases::load_all(self.profile.phases, self.profile.name);
            all.into_iter()
                .nth(next)
                .unwrap_or_else(|| phases::load_all(self.profile.phases, self.profile.name).remove(0))
        };
        let jitter = if self.settings.transition_jitter > 0 {
            (self.rng.unit() * self.settings.transition_jitter as f64) as i32
        } else {
            0
        };
        let speaker = phase.speaker(self.profile.title).to_owned();
        phases::schedule(phases::Rise {
            dimension: cx.dimension.to_owned(),
            kind: self.profile.kind,
            at,
            phase: next,
            delay: phase.delay + jitter,
            title: phase.rise_title,
            subtitle: phase.rise_subtitle,
            color: phase.text_color,
            reach: self.profile.reach,
            titled: false,
            speaker,
            line: phase.rise_line,
            spoke: false,
            prelude: Some(
                self.profile
                    .kit
                    .and_then(|kit| kit.prelude())
                    .unwrap_or_else(|| Box::new(MiniRise::new(self.profile))),
            ),
        });
    }
}

impl Boss for MobBoss {
    fn tick(&mut self, cx: &mut Ctx<'_>) {
        if !self.loaded {
            self.load(cx);
        }
        if self.dead {
            return;
        }
        let rises = phases::take_died(self.id);
        let health = cx.living.health(&*cx.host).unwrap_or(0.0);
        if rises || health <= 0.0 {
            self.die(cx, rises);
            return;
        }
        self.last_health = health;
        self.fraction = cx.health_fraction();
        if self.profile.defuse {
            cx.entity.merge_nbt(cx.host, defuse_nbt());
        }
        let phase = self.phase();
        if let Some(mut presence) = self.presence.take() {
            let mood = Mood {
                enraged: self.enraged,
                attacking: matches!(self.state, State::Attacking(_)),
                health: self.fraction,
                size: phase.size,
                phase: self.phase,
            };
            presence.tick(cx, mood, &mut self.rng);
            self.presence = Some(presence);
        } else {
            self.tick_props(cx, phase.size);
        }
        self.bar.tick(cx, &phase);
        self.scaling.tick(cx, phase.health_share);
        // While a next phase is left, its death brings it.
        phases::guard(self.id, !self.last_phase());

        self.refresh_in -= 1;
        if self.refresh_in <= 0 {
            self.refresh_in = 20;
            self.settings = Settings::load(self.profile);
            self.attributes(cx);
            phases::apply_name(cx.host, cx.entity, &phase);
            phases::apply_size(cx.host, cx.living, &phase);
        }
        if self.settings.armor_below {
            self.armor.tick(cx, &self.settings.armor);
        }
        if self.presence.is_none() {
            self.aura(cx);
        }

        // Below half of the last phase: the full kit and a short roar.
        let half = 0.5;
        if !self.enraged
            && self.last_phase()
            && cx.health_fraction() <= half
            && (!self.profile.half_pool.is_empty()
                && self.profile.half_pool.len() < self.ability_count())
            && !matches!(self.state, State::Enrage { .. })
        {
            self.enrage(cx);
            return;
        }

        let state = std::mem::replace(&mut self.state, State::Dead);
        self.state = match state {
            State::Attacking(mut attack) => {
                self.set_paused(cx.host, true);
                if attack.tick(cx, &mut self.rng) == Progress::Done {
                    self.set_paused(cx.host, false);
                    State::Recovering {
                        left: self.settings.recovery,
                    }
                } else {
                    State::Attacking(attack)
                }
            }
            State::Recovering { left } => {
                if left <= 1 {
                    let rate = if self.enraged {
                        self.settings.enraged_rate
                    } else if self.is_mini() && self.phase == 0 {
                        self.settings.phase1_rate
                    } else {
                        1.0
                    };
                    State::Idle {
                        cooldown: self.next_cooldown(rate),
                    }
                } else {
                    State::Recovering { left: left - 1 }
                }
            }
            State::Enrage { left } => {
                self.set_paused(cx.host, true);
                if left <= 1 {
                    self.set_paused(cx.host, false);
                    State::Recovering {
                        left: self.settings.recovery,
                    }
                } else if let Some(presence) = &mut self.presence {
                    presence.enrage(cx, self.enrage_total - left, &mut self.rng);
                    State::Enrage { left: left - 1 }
                } else {
                    if let Some(at) = cx.eyes() {
                        if left % 6 == 0 {
                            fx::sound(
                                cx.host,
                                cx.level,
                                self.profile.enrage_sound,
                                at,
                                2.0,
                                0.5 + (30 - left) as f32 * 0.02,
                            );
                        }
                        if let Some(key) = self.profile.enrage_particle.key() {
                            fx::burst(cx.host, cx.level, key, at, [1.5; 3], 0.08, 12);
                        }
                    }
                    State::Enrage { left: left - 1 }
                }
            }
            State::Idle { cooldown } => {
                self.set_paused(cx.host, false);
                if cooldown > 1 {
                    State::Idle {
                        cooldown: cooldown - 1,
                    }
                } else if let Some(attack) = self.start_attack(cx) {
                    self.set_paused(cx.host, true);
                    State::Attacking(attack)
                } else {
                    State::Idle { cooldown: 20 }
                }
            }
            State::Dead => State::Dead,
        };
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let State::Attacking(mut attack) = std::mem::replace(&mut self.state, State::Dead) {
            attack.clean_up(host);
        }
        self.set_paused(host, false);
        self.bar.remove(host);
        self.discard_props(host);
        if let Some(mut presence) = self.presence.take() {
            presence.clean_up(host);
        }
        health::clear(self.id);
        self.armor.clear(host, self.id);
        phases::forget(self.id);
        phases::clear_size(host, self.id);
        souls::forget(self.id);
        if let Some(living) = host.entity(self.id).and_then(|entity| host.living(entity)) {
            for effect in self.profile.effects {
                if let Some(key) = host.effect_key(effect) {
                    living.remove_effect(host, key);
                }
            }
            living.set_attribute_base(host, "minecraft:armor", self.profile.vanilla_armor);
            living.set_attribute_base(
                host,
                "minecraft:armor_toughness",
                self.profile.vanilla_toughness,
            );
            living.set_attribute_base(
                host,
                "minecraft:knockback_resistance",
                self.profile.vanilla_knockback,
            );
            living.set_attribute_base(host, "minecraft:attack_damage", self.profile.vanilla_melee);
        }
        if let (Some(size), Some(entity)) = (self.original_size, host.entity(self.id)) {
            let Tag::Compound(nbt) = fx::compound(vec![("Size", Tag::Int(size))]) else {
                unreachable!()
            };
            entity.merge_nbt(host, nbt);
        }
        self.original_size = None;
        self.loaded = false;
    }
}

/// One orbiting showpiece display prop, through the tracked helper path.
fn showpiece_prop(
    cx: &mut Ctx<'_>,
    at: [f64; 3],
    display: super::profile::Display,
    scale: f32,
    glow: i32,
) -> Option<u32> {
    let block = super::profile::is_block(display);
    let mut nbt = if block {
        let mut nbt = fx::block_display(super::profile::display_id(display), glow, 2);
        fx::set_transformation(&mut nbt, [0.0, 0.0, 0.0, 1.0], [0.0, 0.0, 0.0], scale);
        nbt
    } else {
        fx::item_display(super::profile::display_id(display), scale, glow, 2)
    };
    nbt.insert("Glowing".into(), Tag::Byte(1));
    fx::summon_helper(
        cx.host,
        cx.dimension,
        if block {
            "minecraft:block_display"
        } else {
            "minecraft:item_display"
        },
        at,
        nbt,
    )
}

/// The boss's gear is its own: it never drops, whatever the vanilla equipment chances are.
fn no_gear_drops() -> mod_api::Compound {
    let zero = || fx::float(0.0);
    let Tag::Compound(nbt) = fx::compound(vec![
        ("ArmorDropChances", Tag::List(vec![zero(), zero(), zero(), zero()])),
        ("HandDropChances", Tag::List(vec![zero(), zero()])),
    ]) else {
        unreachable!()
    };
    nbt
}

/// Its own blast is taken away and its fuse is out of reach: it fights with the boss's moves,
/// never its own self-destruct. `Fuse` is the creeper's maximum swell (30 in vanilla), not the
/// running count, so 0 makes it explode on its very next tick (a 0-radius blast still removes
/// it); the largest short keeps the swell far out of reach.
fn defuse_nbt() -> mod_api::Compound {
    let Tag::Compound(nbt) = fx::compound(vec![
        ("Fuse", Tag::Short(i16::MAX)),
        ("ExplosionRadius", Tag::Byte(0)),
        ("ignited", Tag::Byte(0)),
    ]) else {
        unreachable!()
    };
    nbt
}

/// A phase beginning again: its pieces converge on the spot, then the body tears in.
pub struct MiniRise {
    profile: &'static Profile,
    pieces: Vec<u32>,
    started: bool,
}

impl MiniRise {
    pub fn new(profile: &'static Profile) -> Self {
        Self {
            profile,
            pieces: Vec::new(),
            started: false,
        }
    }
}

impl Prelude for MiniRise {
    fn ticks(&self) -> i32 {
        80
    }

    fn tick(
        &mut self,
        host: &mut dyn ServerHost,
        dimension: &str,
        level: mod_api::LevelRef,
        at: [f64; 3],
        t: i32,
    ) {
        let total = self.ticks();
        if !self.started {
            self.started = true;
            let display = self.profile.death.display.unwrap_or(self.profile.advancement.icon);
            for index in 0..14 {
                let angle = index as f64 / 14.0 * std::f64::consts::TAU;
                let start = [
                    at[0] + angle.cos() * 4.5,
                    at[1] + 1.0 + (index % 5) as f64 * 0.9,
                    at[2] + angle.sin() * 4.5,
                ];
                let mut nbt = fx::item_display(display, 0.7, self.profile.death.glow, 2);
                nbt.insert("Glowing".into(), Tag::Byte(1));
                if let Some(id) =
                    fx::summon_helper(host, dimension, "minecraft:item_display", start, nbt)
                {
                    self.pieces.push(id);
                }
            }
            fx::sound(
                host,
                level,
                "minecraft:entity.wither.spawn",
                at,
                3.5,
                0.55,
            );
        }
        let p = (t as f64 / total as f64).clamp(0.0, 1.0);
        let pull = p * p;
        for (index, id) in self.pieces.iter().enumerate() {
            let angle = index as f64 / 14.0 * std::f64::consts::TAU + t as f64 * 0.05;
            let wobble = (1.0 - pull) * 0.8;
            let here = [
                at[0] + angle.cos() * 4.5 * (1.0 - pull) + angle.cos() * wobble,
                at[1] + 1.0 + (index % 5) as f64 * 0.9 * (1.0 - pull) + pull * 1.5,
                at[2] + angle.sin() * 4.5 * (1.0 - pull) + angle.sin() * wobble,
            ];
            if let Some(entity) = host.entity(*id) {
                entity.teleport_to(host, here, Some([t as f32 * 20.0 + index as f32 * 30.0, 0.0]));
            }
        }
        if t % 3 == 0
            && let Some(key) = self.profile.enrage_particle.key()
        {
            fx::burst(host, level, key, [at[0], at[1] + 2.0, at[2]], [1.6; 3], 0.05, 8);
        }
        if t % 20 == 0 && t < total {
            fx::sound(
                host,
                level,
                "minecraft:entity.warden.heartbeat",
                at,
                2.5,
                0.5,
            );
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for id in self.pieces.drain(..) {
            fx::discard_helper(host, id);
        }
    }
}

fn item_stack(host: &mut dyn ServerHost, id: &str) -> Option<ItemStack> {
    let id = Identifier::parse(id).ok()?;
    Some(ItemStack::of(host.item_key(&id)?))
}

fn gear_piece(host: &mut dyn ServerHost, piece: GearPiece) -> Option<ItemStack> {
    let mut stack = item_stack(host, piece.item)?;
    let lore: Vec<Text> = piece
        .lore
        .iter()
        .map(|line| Text::literal(*line))
        .collect();
    {
        let host: &dyn Host = &*host;
        let _ = stack.set_display(host, Some(&Text::literal(piece.name)), &lore);
    }
    if !piece.enchants.is_empty() {
        let enchantments = fx::compound(
            piece
                .enchants
                .iter()
                .map(|(id, level)| (*id, Tag::Int(*level)))
                .collect(),
        );
        let Tag::Compound(patch) =
            fx::compound(vec![("minecraft:enchantments", enchantments)])
        else {
            return Some(stack);
        };
        let _ = stack.set_components(patch);
    }
    if let Some(color) = piece.color {
        let Tag::Compound(patch) = fx::compound(vec![(
            "minecraft:dyed_color",
            fx::compound(vec![("rgb", Tag::Int(color))]),
        )]) else {
            return Some(stack);
        };
        let _ = stack.set_components(patch);
    }
    Some(stack)
}
