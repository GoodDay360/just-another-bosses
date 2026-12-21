//! The brain of every one of the neutral bosses: one type for normal bosses and mini-bosses.
//!
//! It keeps the boss aggressive (they are neutral mobs by nature), runs the cadence between
//! attacks, chooses from the profile's pools (above/below half health; a mini's phase 1 teases
//! a few), plays the arrival, the false end and the final death, and cleans up everything it
//! changed on the entity. A mini-boss's phase 1 death schedules phase 2 with a short, randomized
//! silence and a [`Transition`] prelude (the body pulling itself back together).
use std::sync::Arc;

use mod_api::{EntityRef, EquipmentSlot, Host, Identifier, ItemStack, ServerHost, Tag};

use crate::common::advancements;
use crate::common::armor;
use crate::common::boss::{Attack, Boss, Ctx, Progress};
use crate::common::cadence::{self, Cadence};
use crate::common::config;
use crate::common::fx;
use crate::common::health;
use crate::common::kit::{Mood, Presence};
use crate::common::phases::{self, Bar, Phase, Prelude};
use crate::common::rng::Rng;
use crate::common::souls_power;
use crate::common::speech;

use super::attacks;
use super::death;
use super::profile::Profile;

/// Ticks between checks that the boss is still after a player.
const AGGRO_EVERY: i32 = 20;
/// Ticks between re-applying its looks and re-reading its config.
const REFRESH_EVERY: i32 = 20;

/// The boss's numbers, re-read from its config file every second.
struct Settings {
    cadence: cadence::Settings,
    rate_above: f64,
    rate_below: f64,
    armor: f64,
    toughness: f64,
    knockback: f64,
    worn: armor::Settings,
}

impl Settings {
    fn load(profile: &Profile) -> Self {
        let values = config::current(profile.name);
        Self {
            cadence: cadence::Settings::load(&values),
            rate_above: values.ranged("boss.cadence_rate_above", profile.cadence_rate_above, 0.2, 5.0),
            rate_below: values.ranged("boss.cadence_rate_below", profile.cadence_rate_below, 0.2, 5.0),
            armor: values.ranged("boss.base_armor", profile.armor, 0.0, 30.0),
            toughness: values.ranged("boss.base_toughness", profile.toughness, 0.0, 20.0),
            knockback: values.ranged(
                "boss.knockback_resistance",
                profile.knockback,
                0.0,
                1.0,
            ),
            worn: armor::Settings::load(&values),
        }
    }
}

enum State {
    Idle { cooldown: i32 },
    Attacking(Box<dyn Attack>),
    Dead,
}

pub struct MobBoss {
    profile: &'static Profile,
    id: u32,
    loaded: bool,
    dead: bool,
    /// 0-based; a reload resumes it from the entity's phase tag.
    phase: usize,
    cached: Option<Arc<Phase>>,
    cache_in: i32,
    bar: Bar,
    scaling: health::Scaling,
    worn: armor::Armor,
    cadence: Cadence,
    rng: Rng,
    state: State,
    last_target: Option<u32>,
    paused: bool,
    ticks: i32,
    refresh_in: i32,
    settings: Settings,
    /// Its own look, turn and death, when its profile has a kit (`common::kit`).
    presence: Option<Box<dyn Presence>>,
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
            scaling: health::Scaling::with_scale(profile.name, profile.reach, profile.fight_scale),
            worn: armor::Armor::default(),
            cadence: Cadence::default(),
            rng: Rng::new(u64::from(id)),
            state: State::Idle {
                cooldown: profile.first_cooldown,
            },
            last_target: None,
            paused: false,
            ticks: id as i32,
            refresh_in: 0,
            settings: Settings::load(profile),
            presence: None,
        }
    }

    fn mini(&self) -> bool {
        self.profile.phase_count() > 1
    }

    fn phase_of(&self, index: usize) -> Arc<Phase> {
        let mut phases = phases::load_all(self.profile.phases, self.profile.name);
        if phases.is_empty() {
            panic!("{} has no phase", self.profile.name);
        }
        let index = index.min(phases.len() - 1);
        Arc::new(phases.swap_remove(index))
    }

    fn current_phase(&mut self) -> Arc<Phase> {
        self.cache_in -= 1;
        match &self.cached {
            Some(phase) if self.cache_in > 0 => phase.clone(),
            _ => {
                let phase = self.phase_of(self.phase);
                self.cached = Some(phase.clone());
                self.cache_in = 20;
                phase
            }
        }
    }

    fn refresh_phase(&mut self) {
        self.cache_in = 0;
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

    /// The first tick: persistence, the saved phase, the weapon, and (a new summon) its words.
    fn load(&mut self, cx: &mut Ctx<'_>) {
        self.loaded = true;
        cx.entity.merge_nbt(cx.host, fx::persistent());
        let fresh = match phases::saved_phase(&*cx.host, cx.entity) {
            Some(index) => {
                self.phase = index.min(self.profile.phase_count().saturating_sub(1));
                false
            }
            None => {
                self.phase = 0;
                phases::mark_phase(cx.host, cx.entity, 0);
                true
            }
        };
        self.refresh_phase();
        if fresh {
            self.equip_weapon(cx);
        } else {
            self.adopt_weapon(cx);
        }
        if self.mini() {
            phases::guard(self.id, true);
        }
        self.apply_looks(cx);
        if let Some(kit) = self.profile.kit {
            self.presence = Some(kit.presence());
            if fresh {
                if let Some(presence) = &mut self.presence {
                    presence.arrive(cx, &mut self.rng);
                }
            }
        }
        if fresh {
            self.greet(cx);
        }
    }

    /// Names, size, and the hide it fights with.
    fn apply_looks(&mut self, cx: &mut Ctx<'_>) {
        let phase = self.current_phase();
        phases::apply_name(cx.host, cx.entity, &phase);
        phases::apply_size(cx.host, cx.living, &phase);
        cx.living
            .set_attribute_base(cx.host, "minecraft:armor", self.settings.armor);
        cx.living.set_attribute_base(
            cx.host,
            "minecraft:armor_toughness",
            self.settings.toughness,
        );
        cx.living.set_attribute_base(
            cx.host,
            "minecraft:knockback_resistance",
            self.settings.knockback,
        );
    }

    fn equip_weapon(&mut self, cx: &mut Ctx<'_>) {
        let Some(weapon) = self.profile.weapon else {
            return;
        };
        let Ok(id) = Identifier::parse(weapon) else {
            return;
        };
        let Some(key) = cx.host.item_key(&id) else {
            return;
        };
        let mut stack = ItemStack::of(key);
        if !self.profile.weapon_enchantments.is_empty() {
            let enchantments = fx::compound(
                self.profile
                    .weapon_enchantments
                    .iter()
                    .map(|&(id, level)| (id, Tag::Int(level)))
                    .collect(),
            );
            if let Tag::Compound(patch) =
                fx::compound(vec![("minecraft:enchantments", enchantments)])
            {
                let _ = stack.set_components(patch);
            }
        }
        let _ = cx
            .living
            .set_equipment(cx.host, EquipmentSlot::MainHand, Some(stack));
    }

    /// A reload: the weapon is still in its hand, or is put back.
    fn adopt_weapon(&mut self, cx: &mut Ctx<'_>) {
        let Some(weapon) = self.profile.weapon else {
            return;
        };
        let has = cx
            .living
            .equipment(&*cx.host, EquipmentSlot::MainHand)
            .is_some_and(|stack| stack.item().id(&*cx.host) == weapon);
        if !has {
            self.equip_weapon(cx);
        }
    }

    /// Its first words, as the rite's dust settles.
    fn greet(&mut self, cx: &mut Ctx<'_>) {
        let phase = self.current_phase();
        speech::say(
            cx.host,
            cx.entity,
            self.profile.reach,
            phase.speaker(self.profile.own_name),
            &phase.rise_line,
            &phase.text_color,
        );
        if let Some(at) = cx.eyes() {
            fx::sound(
                cx.host,
                cx.level,
                self.profile.voice,
                at,
                3.0,
                0.65,
            );
            if let Some(particles) = fx::particles() {
                fx::burst(
                    cx.host,
                    cx.level,
                    particles.large_smoke,
                    at,
                    [1.2; 3],
                    0.06,
                    24,
                );
            }
            fx::dust(
                cx.host,
                cx.level,
                self.profile.death_color,
                1.5,
                at,
                [1.4; 3],
                0.1,
                30,
            );
        }
    }

    /// Keeps it after a player: a neutral mob left alone would wander off.
    fn aggravate(&mut self, cx: &mut Ctx<'_>) {
        if self.ticks.rem_euclid(AGGRO_EVERY) != 0 {
            return;
        }
        let after_player = cx.target().is_some_and(|target| {
            let entity = target.entity();
            is_player(&*cx.host, entity)
                && cx
                    .host
                    .living(entity)
                    .and_then(|living| living.health(&*cx.host))
                    .is_some_and(|health| health > 0.0)
        });
        if after_player {
            return;
        }
        if let Some(target) = cx.pick_target(&mut self.rng, self.profile.reach, self.last_target) {
            self.last_target = Some(target.id());
        }
    }

    fn enraged(&self, cx: &Ctx<'_>) -> bool {
        cx.health_fraction() <= 0.5
    }

    fn next_cooldown(&mut self, rate: f64) -> i32 {
        self.cadence
            .next(&mut self.rng, &self.settings.cadence, rate)
    }

    /// Starts the next attack from the pool the phase and health allow.
    fn start_attack(&mut self, cx: &mut Ctx<'_>) -> Option<Box<dyn Attack>> {
        let enraged = self.enraged(cx);
        let mini = self.mini();
        let phase = self.phase;
        let count = self
            .profile
            .kit
            .map_or(self.profile.abilities.len(), |kit| kit.count());
        let mut pool: Vec<(usize, f64)> = Vec::new();
        for index in 0..count {
            let (allowed, weight) = match self.profile.abilities.get(index) {
                Some(ability) => (
                    self.profile.picks(index, phase, enraged, mini),
                    self.profile.tuning(ability).weight,
                ),
                None => (true, 1.0),
            };
            if allowed && weight > 0.0 {
                pool.push((index, weight));
            }
        }
        let total: f64 = pool.iter().map(|(_, weight)| weight).sum();
        if pool.is_empty() || total <= 0.0 {
            return None;
        }
        let mut pick = self.rng.unit() * total;
        let index = pool
            .iter()
            .position(|(_, weight)| {
                pick -= weight;
                pick < 0.0
            })
            .unwrap_or(pool.len() - 1);
        let index = pool[index].0;
        let focus = self.last_target;
        let started = match self.profile.kit {
            Some(kit) => kit.start(index, cx, &mut self.rng, focus, enraged),
            None => self
                .profile
                .abilities
                .get(index)
                .and_then(|ability| attacks::start(self.profile, ability, cx, &mut self.rng, focus)),
        };
        if let Some(target) = cx.pick_target(&mut self.rng, self.profile.reach, self.last_target) {
            self.last_target = Some(target.id());
        }
        started
    }

    /// Its death. A mini-boss's first phase schedules the next one; the last one ends the fight.
    fn die(&mut self, cx: &mut Ctx<'_>) {
        self.dead = true;
        if let State::Attacking(mut attack) = std::mem::replace(&mut self.state, State::Dead) {
            attack.clean_up(cx.host);
        }
        self.set_paused(cx.host, false);
        self.bar.remove(cx.host);
        health::clear(self.id);
        let phase = self.current_phase();
        speech::say(
            cx.host,
            cx.entity,
            self.profile.reach,
            phase.speaker(self.profile.own_name),
            &phase.death_line,
            &phase.text_color,
        );
        let next = self.mini()
            && self.phase + 1 < self.profile.phase_count()
            && phases::take_died(self.id);
        if let Some(mut presence) = self.presence.take() {
            presence.death(cx, !next, &mut self.rng);
            presence.clean_up(cx.host);
        }
        if next {
            // The false end: a short aftermath, then a silence the player cannot time. Its
            // fair death is spent here; only the last body may grant the advancement.
            phases::take_fair(self.id);
            death::start(
                cx,
                self.profile.death_item,
                self.profile.death_color,
                self.profile.voice,
                34,
            );
            self.schedule_next(cx);
        } else {
            death::start(
                cx,
                self.profile.death_item,
                self.profile.death_color,
                self.profile.voice,
                70,
            );
            if phases::take_fair(self.id) {
                let earned = advancements::grant(
                    cx.host,
                    cx.entity,
                    self.profile.reach,
                    self.profile.advancement,
                );
                souls_power::granted(cx.host, &earned, crate::bosses::ADVANCEMENTS);
                souls_power::announce(cx.host, &earned, self.profile.advancement);
            } else {
                advancements::forget(self.profile.advancement.key);
            }
        }
    }

    /// Schedules the next phase after a silence whose length is slightly random.
    fn schedule_next(&mut self, cx: &mut Ctx<'_>) {
        let Some(at) = cx.position() else {
            return;
        };
        let index = self.phase + 1;
        let next = self.phase_of(index);
        let jitter = (self.rng.range(0.0, 2.5) * 20.0).round() as i32;
        let rise = phases::Rise {
            dimension: cx.dimension.to_owned(),
            kind: self.profile.kind,
            at,
            phase: index,
            delay: (next.delay + jitter).max(40),
            title: next.rise_title.clone(),
            subtitle: next.rise_subtitle.clone(),
            color: next.text_color.clone(),
            reach: self.profile.reach,
            titled: false,
            speaker: next.speaker(self.profile.own_name).to_owned(),
            line: next.rise_line.clone(),
            spoke: false,
            prelude: Some(match self.profile.kit.and_then(|kit| kit.prelude()) {
                Some(prelude) => prelude,
                None => Box::new(Transition::new(self.profile)),
            }),
        };
        phases::schedule(rise);
    }
}

impl Boss for MobBoss {
    fn tick(&mut self, cx: &mut Ctx<'_>) {
        if !self.loaded {
            self.load(cx);
        }
        self.ticks = self.ticks.wrapping_add(1);
        let dead = cx
            .living
            .health(&*cx.host)
            .is_some_and(|health| health <= 0.0);
        if dead && !self.dead {
            self.die(cx);
        }
        if self.dead {
            return;
        }
        self.refresh_in -= 1;
        if self.refresh_in <= 0 {
            self.refresh_in = REFRESH_EVERY;
            self.settings = Settings::load(self.profile);
            self.apply_looks(cx);
        }
        let phase = self.current_phase();
        let enraged = self.enraged(cx);
        if self.presence.is_some() {
            let mood = Mood {
                enraged,
                attacking: matches!(self.state, State::Attacking(_)),
                health: cx.health_fraction(),
                size: phase.size,
                phase: self.phase,
            };
            if let Some(mut presence) = self.presence.take() {
                presence.tick(cx, mood, &mut self.rng);
                self.presence = Some(presence);
            }
        }
        self.bar.tick(cx, &phase);
        self.scaling.tick(cx, phase.health_share);
        if self.profile.worn_below_half {
            self.worn.tick(cx, &self.settings.worn);
        }
        self.aggravate(cx);
        let rate = if enraged {
            self.settings.rate_below
        } else {
            self.settings.rate_above
        };
        let state = std::mem::replace(&mut self.state, State::Dead);
        self.state = match state {
            State::Attacking(mut attack) => {
                self.set_paused(cx.host, true);
                if attack.tick(cx, &mut self.rng) == Progress::Done {
                    self.set_paused(cx.host, false);
                    State::Idle {
                        cooldown: self.next_cooldown(rate),
                    }
                } else {
                    State::Attacking(attack)
                }
            }
            State::Idle { cooldown } => {
                let cooldown = cooldown - 1;
                if cooldown > 0 {
                    State::Idle { cooldown }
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
        if let Some(mut presence) = self.presence.take() {
            presence.clean_up(host);
        }
        self.set_paused(host, false);
        self.bar.remove(host);
        health::clear(self.id);
        phases::forget(self.id);
        phases::clear_size(host, self.id);
        self.worn.clear(host, self.id);
        if let Some(living) = host.entity(self.id).and_then(|entity| host.living(entity)) {
            living.set_attribute_base(host, "minecraft:armor", 0.0);
            living.set_attribute_base(host, "minecraft:armor_toughness", 0.0);
            living.set_attribute_base(host, "minecraft:knockback_resistance", 0.0);
            // The cries and curses it put on itself go with the fight; nothing the mod added
            // may be saved on the entity.
            for effect in [
                "minecraft:speed",
                "minecraft:strength",
                "minecraft:resistance",
                "minecraft:regeneration",
            ] {
                if let Some(key) = host.effect_key(effect) {
                    living.remove_effect(host, key);
                }
            }
        }
    }
}

/// Whether entity `entity` is a player.
fn is_player(host: &dyn Host, entity: EntityRef) -> bool {
    entity
        .kind(host)
        .is_some_and(|kind| kind.id(host).as_str() == "minecraft:player")
}

/// The prelude of a mini-boss's second phase: its body's pieces pull back into its shape, then
/// the new body tears out. Removed as the phase rises.
pub struct Transition {
    profile: &'static Profile,
    spawned: bool,
    pieces: Vec<u32>,
}

impl Transition {
    pub fn new(profile: &'static Profile) -> Self {
        Self {
            profile,
            spawned: false,
            pieces: Vec::new(),
        }
    }
}

impl Prelude for Transition {
    fn ticks(&self) -> i32 {
        70
    }

    fn tick(
        &mut self,
        host: &mut dyn ServerHost,
        dimension: &str,
        level: mod_api::LevelRef,
        at: [f64; 3],
        t: i32,
    ) {
        let ticks = self.ticks();
        if !self.spawned {
            self.spawned = true;
            for index in 0..16 {
                let angle = index as f64 / 16.0 * std::f64::consts::TAU;
                let radius = 3.0 + (index % 3) as f64 * 0.7;
                let spot = [
                    at[0] + angle.cos() * radius,
                    at[1] + 0.4 + (index % 4) as f64 * 0.7,
                    at[2] + angle.sin() * radius,
                ];
                let nbt = fx::item_display(
                    self.profile.death_item,
                    1.2,
                    glow(self.profile.death_color),
                    2,
                );
                if let Some(id) = fx::summon_helper(
                    host,
                    dimension,
                    "minecraft:item_display",
                    spot,
                    nbt,
                ) {
                    self.pieces.push(id);
                }
            }
            fx::sound(host, level, self.profile.voice, at, 4.0, 0.5);
            fx::sound(
                host,
                level,
                "minecraft:entity.lightning_bolt.thunder",
                at,
                3.0,
                0.7,
            );
        }
        let p = (t as f64 / ticks as f64).min(1.0);
        let pull = p * p;
        for (index, id) in self.pieces.iter().enumerate() {
            let angle = index as f64 / 16.0 * std::f64::consts::TAU + t as f64 * 0.18;
            let radius = (3.0 + (index % 3) as f64 * 0.7) * (1.0 - pull);
            let spot = [
                at[0] + angle.cos() * radius,
                at[1] + 0.4 + (1.0 - pull) * ((index % 4) as f64 * 0.7),
                at[2] + angle.sin() * radius,
            ];
            if let Some(entity) = host.entity(*id) {
                entity.teleport_to(host, spot, Some([8.0, 0.0]));
            }
        }
        if t % 3 == 0 {
            let ring = fx::ring(
                [at[0], at[1] + 0.15, at[2]],
                (4.2 * (1.0 - pull)).max(0.6),
                36,
                t as f64 * 0.1,
            );
            fx::dust_points(host, level, self.profile.death_color, 1.3, &ring);
        }
        if let Some(particles) = fx::particles() {
            fx::burst(
                host,
                level,
                particles.crit,
                [at[0], at[1] + 1.2, at[2]],
                [1.2; 3],
                0.1,
                4,
            );
        }
        if t + 1 >= ticks {
            fx::sound(
                host,
                level,
                "minecraft:entity.generic.explode",
                at,
                3.0,
                0.6,
            );
            if let Some(particles) = fx::particles() {
                fx::burst(
                    host,
                    level,
                    particles.large_smoke,
                    at,
                    [2.0; 3],
                    0.1,
                    40,
                );
            }
            fx::dust(host, level, self.profile.death_color, 2.0, at, [1.8; 3], 0.12, 50);
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for id in self.pieces.drain(..) {
            fx::discard_helper(host, id);
        }
    }
}

fn glow(rgb: [f32; 3]) -> i32 {
    let channel = |c: f32| (c.clamp(0.0, 1.0) * 255.0).round() as i32;
    (channel(rgb[0]) << 16) | (channel(rgb[1]) << 8) | channel(rgb[2])
}
