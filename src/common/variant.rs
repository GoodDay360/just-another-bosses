//! The the `common::summoned` brain boss driver: one fight loop shared by every hostile-mob boss variant.
//!
//! A boss supplies a [`VariantSpec`] (its kind, marker tag, phases, advancement, vanilla stats
//! and defaults) and a [`Brain`] (its gear, its attacks, and its per-tick flavour). Everything
//! else is here: loading and re-loading, the phase tag, size and name, the boss bar, health
//! scaling, cadence and recovery, the false end for mini-bosses (a jittered, cinematic silence),
//! the final death and advancement, and a complete `clean_up`.
//!
//! Every number is read from the boss's own config file with the spec's default, so a whole
//! fight can be retuned without a rebuild. This module is the common::summoned brain's; the `common::mob` brain keeps its own
//! registry and helpers.
use std::sync::{Arc, Mutex};

use mod_api::{ActiveEffect, Compound, EquipmentSlot, ServerHost, Tag};

use crate::common::advancements::{self, BossAdvancement};
use crate::common::armor::{self, Armor};
use crate::common::boss::{Attack, Boss, Ctx, Progress};
use crate::common::cadence::{self, Cadence};
use crate::common::config;
use crate::common::fx;
use crate::common::health;
use crate::common::phases::{self, Bar, Phase, PhaseSpec, Prelude, Rise};
use crate::common::rng::Rng;
use crate::common::souls;
use crate::common::speech;

/// Ticks a rising phase spends on its arrival (roar, ring, shockwave).
const RISE: i32 = 60;
/// The shockwave's tick in that arrival.
const RISE_SHOCKWAVE: i32 = 44;

/// What a the `common::summoned` brain boss is: identity, phases and its defaults.
pub struct VariantSpec {
    /// Its config file's name (`piglin_brute` for `config/just_another_bosses/piglin_brute.toml`).
    pub name: &'static str,
    /// Its vanilla entity kind.
    pub kind: &'static str,
    /// Its name when a phase's config name is empty.
    pub own_name: &'static str,
    /// How far away it fights and speaks.
    pub reach: f64,
    /// Its phases, the first to the last.
    pub phases: &'static [PhaseSpec],
    /// Its entry in the mod's advancement tab.
    pub advancement: &'static BossAdvancement,
    /// The whole fight's health, in times vanilla's, when the file has no value.
    pub fight_scale: f64,
    /// The vanilla attribute values put back in `clean_up`.
    pub vanilla_melee: f64,
    pub vanilla_armor: f64,
    pub vanilla_toughness: f64,
    pub vanilla_knockback: f64,
    /// Ticks before its first attack in a phase.
    pub first_cooldown: i32,
    /// The opening after an attack, in seconds (the window to punish it).
    pub recovery_seconds: f64,
    /// Its whole armor and toughness (gear included; the gear's own values are subtracted).
    pub base_armor: f64,
    pub base_toughness: f64,
    pub melee_damage: f64,
    pub knockback: f64,
    /// Whether fire and lava cannot burn it.
    pub fire_resistance: bool,
    /// The vanilla item shown in the phase transition (and in the rite's own animation).
    pub icon: &'static str,
    /// The transition display's glow colour (0xRRGGBB).
    pub glow: i32,
    /// The sound the phase transition opens with.
    pub transition_sound: &'static str,
    /// The sound its final death opens with.
    pub death_sound: &'static str,
}

/// The boss's own half: gear, attacks and flourishes.
pub trait Brain: Send {
    /// Called on a fresh phase entity: put its gear on. Gear is cosmetic armour/weaponry; the
    /// fight's armour stat already counts it (see [`VariantSpec::base_armor`]).
    fn dress(&mut self, _cx: &mut Ctx<'_>) {}

    /// Called while idle and due to attack, with players in reach. None means it holds back
    /// (a mini-boss phase 1 leaning on its vanilla attacks).
    fn pick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, phase: usize) -> Option<Box<dyn Attack>>;

    /// Per-tick flavour (auras, idle tells, pose resets), every tick it is alive and not rising.
    fn tick(&mut self, _cx: &mut Ctx<'_>, _rng: &mut Rng, _phase: usize) {}

    /// A phase starts fighting (its first phase, or a phase that just rose).
    fn enter(&mut self, _cx: &mut Ctx<'_>, _phase: usize) {}

    /// How fast its rhythm runs at this phase and health share (1.0: as configured).
    fn rate(&self, _phase: usize, _health: f32) -> f64 {
        1.0
    }

    /// A custom phase-transition animation; None uses the generic one.
    fn transition(&mut self, _from: usize) -> Option<Box<dyn Prelude>> {
        None
    }

    /// Its own death burst, played before the generic one.
    fn death(&mut self, _cx: &mut Ctx<'_>) {}

    /// Remove anything this brain summoned (helpers, displays).
    fn clean(&mut self, _host: &mut dyn ServerHost) {}
}

/// The `[boss]` values every variant reads.
struct Settings {
    cadence: cadence::Settings,
    armor: armor::Settings,
    melee_damage: f64,
    base_armor: f64,
    base_toughness: f64,
    knockback: f64,
    recovery: i32,
    fire_resistance: bool,
}

impl Settings {
    fn load(spec: &VariantSpec) -> Self {
        let values = config::current(spec.name);
        let seconds = |name: &str, default: f64, lo: f64, hi: f64| {
            (values.ranged(&format!("boss.{name}"), default, lo, hi) * 20.0).round() as i32
        };
        Self {
            cadence: cadence::Settings::load(&values),
            armor: armor::Settings::load(&values),
            melee_damage: values.ranged("boss.melee_damage", spec.melee_damage, 0.0, 200.0),
            base_armor: values.ranged("boss.base_armor", spec.base_armor, 0.0, 60.0),
            base_toughness: values.ranged("boss.base_toughness", spec.base_toughness, 0.0, 40.0),
            knockback: values.ranged("boss.knockback_resistance", spec.knockback, 0.0, 1.0),
            recovery: seconds("recovery_seconds", spec.recovery_seconds, 0.0, 60.0),
            fire_resistance: values.flag("boss.fire_resistance", spec.fire_resistance),
        }
    }
}

/// The default `[boss]` section of a the `common::summoned` brain boss's config file.
pub fn config_text(spec: &VariantSpec) -> String {
    let mut text = String::from(
        "# Saved changes apply within a second.\n\n[boss]\n",
    );
    text.push_str(&health::config(spec.fight_scale));
    text.push_str(&cadence::CONFIG);
    text.push_str(&armor::CONFIG);
    text.push_str(&format!(
        "# Its melee blow, when it lands one with its own body.\n\
         melee_damage = {}\n\
         # Its whole armor and toughness, gear included: the gear's own values are taken out\n\
         # before the base is set, so they never count twice.\n\
         base_armor = {}\n\
         base_toughness = {}\n\
         knockback_resistance = {}\n\
         # Seconds it stands open after an attack: the window to punish it.\n\
         recovery_seconds = {}\n\
         # Whether fire and lava cannot burn it.\n\
         fire_resistance = {}\n",
        spec.melee_damage,
        spec.base_armor,
        spec.base_toughness,
        spec.knockback,
        spec.recovery_seconds,
        if spec.fire_resistance { "true" } else { "false" },
    ));
    text
}

enum State {
    /// Vanilla AI, waiting to attack.
    Idle { cooldown: i32 },
    /// A signature move is running; it stands still.
    Attacking(Box<dyn Attack>),
    /// The opening after a move.
    Recovering { left: i32 },
    /// Arriving into this phase: invulnerable, no attacks.
    Rising { tick: i32 },
    Dead,
}

/// One tracked boss.
pub struct Variant {
    id: u32,
    spec: &'static VariantSpec,
    brain: Box<dyn Brain>,
    rng: Rng,
    settings: Settings,
    cadence: Cadence,
    bar: Bar,
    scaling: health::Scaling,
    armor: Armor,
    cached: Option<(usize, Arc<Phase>)>,
    cache_in: i32,
    settings_in: i32,
    size_in: i32,
    loaded: bool,
    dead: bool,
    paused: bool,
    phase: usize,
    state: State,
}

impl Variant {
    pub fn new(id: u32, spec: &'static VariantSpec, brain: impl Brain + 'static) -> Self {
        Self {
            id,
            spec,
            brain: Box::new(brain),
            rng: Rng::new(u64::from(id)),
            settings: Settings::load(spec),
            cadence: Cadence::default(),
            bar: Bar::default(),
            scaling: health::Scaling::with_scale(spec.name, spec.reach, spec.fight_scale),
            armor: Armor::default(),
            cached: None,
            cache_in: 0,
            settings_in: 0,
            size_in: 0,
            loaded: false,
            dead: false,
            paused: false,
            phase: 0,
            state: State::Idle {
                cooldown: spec.first_cooldown,
            },
        }
    }

    fn current_phase(&mut self) -> Arc<Phase> {
        self.cache_in -= 1;
        match &self.cached {
            Some((index, phase)) if *index == self.phase && self.cache_in > 0 => phase.clone(),
            _ => {
                let index = self.phase.min(self.spec.phases.len().saturating_sub(1));
                let phase = Arc::new(
                    phases::load_all(self.spec.phases, self.spec.name).swap_remove(index),
                );
                self.cached = Some((self.phase, phase.clone()));
                self.cache_in = 20;
                phase
            }
        }
    }

    /// The first tick: persistence, the saved phase (or phase 0 and a greeting), gear for a
    /// fresh phase entity, attributes, and the arrival into a phase that just rose.
    fn load(&mut self, cx: &mut Ctx<'_>) {
        self.loaded = true;
        let rising = phases::take_rising(cx.host, cx.entity);
        cx.entity.merge_nbt(cx.host, fx::persistent());
        cx.entity.merge_nbt(cx.host, no_drop());
        // A crash may have saved a paused AI: start clean.
        self.force_unpause(cx.host);
        let saved = phases::saved_phase(&*cx.host, cx.entity);
        match saved {
            Some(saved) => self.phase = saved.min(self.spec.phases.len().saturating_sub(1)),
            None => {
                phases::mark_phase(cx.host, cx.entity, 0);
                self.brain.dress(cx);
                let phase = self.current_phase();
                speech::say(
                    cx.host,
                    cx.entity,
                    self.spec.reach,
                    phase.speaker(self.spec.own_name),
                    &phase.rise_line,
                    &phase.text_color,
                );
            }
        }
        // A phase entity summoned by the false end is fresh: its gear must go on again.
        if rising {
            self.brain.dress(cx);
        }
        self.apply_attributes(cx);
        self.cache_in = 0;
        let phase = self.current_phase();
        phases::apply_name(cx.host, cx.entity, &phase);
        phases::apply_size(cx.host, cx.living, &phase);
        if rising {
            self.state = State::Rising { tick: 0 };
            self.set_paused(cx.host, true);
        } else if saved.is_none() {
            // Just called: its arrival plays once.
            self.brain.enter(cx, self.phase);
        }
    }

    /// Keeps the vanilla values out of the config's way? No: puts the config's whole armor and
    /// toughness in, taking the gear's own values out so the two never count twice.
    fn apply_attributes(&mut self, cx: &mut Ctx<'_>) {
        cx.living.set_attribute_base(
            cx.host,
            "minecraft:attack_damage",
            self.settings.melee_damage,
        );
        cx.living.set_attribute_base(
            cx.host,
            "minecraft:knockback_resistance",
            self.settings.knockback,
        );
        self.fit_armor(cx);
        self.apply_ward(cx);
    }

    fn fit_armor(&mut self, cx: &mut Ctx<'_>) {
        let (gear_armor, gear_toughness) = worn_gear(cx);
        cx.living.set_attribute_base(
            cx.host,
            "minecraft:armor",
            (self.settings.base_armor - gear_armor).max(0.0),
        );
        cx.living.set_attribute_base(
            cx.host,
            "minecraft:armor_toughness",
            (self.settings.base_toughness - gear_toughness).max(0.0),
        );
    }

    fn apply_ward(&mut self, cx: &mut Ctx<'_>) {
        let Some(effect) = cx.host.effect_key("minecraft:fire_resistance") else {
            return;
        };
        if self.settings.fire_resistance {
            let resistance = ActiveEffect::new(effect, -1, 0, true, false, false);
            cx.living.add_effect(cx.host, &resistance);
        } else {
            cx.living.remove_effect(cx.host, effect);
        }
    }

    fn force_unpause(&mut self, host: &mut dyn ServerHost) {
        if let Some(mob) = host.entity(self.id).and_then(|entity| host.mob(entity)) {
            let _ = mob.set_ai_paused(host, false);
        }
        self.paused = false;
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

    fn next_cooldown(&mut self, health: f32) -> i32 {
        let rate = self.brain.rate(self.phase, health);
        self.cadence
            .next(&mut self.rng, &self.settings.cadence, rate)
    }

    /// It died: its words, its effects, the next phase after a jittered silence, or the true end.
    fn die(&mut self, cx: &mut Ctx<'_>, rises: bool) {
        if let State::Attacking(mut attack) = std::mem::replace(&mut self.state, State::Dead) {
            attack.clean_up(cx.host);
        }
        self.brain.death(cx);
        self.brain.clean(cx.host);
        self.set_paused(cx.host, false);
        self.bar.remove(cx.host);
        health::clear(self.id);
        self.armor.clear(cx.host, self.id);
        self.dead = true;
        let phase = self.current_phase();
        speech::say(
            cx.host,
            cx.entity,
            self.spec.reach,
            phase.speaker(self.spec.own_name),
            &phase.death_line,
            &phase.text_color,
        );
        death_burst(cx, self.spec);
        let next = self.phase + 1;
        let fair = phases::take_fair(self.id);
        if fair && next >= self.spec.phases.len() {
            let earned = advancements::grant(cx.host, cx.entity, self.spec.reach, self.spec.advancement);
            crate::common::souls_power::granted(
                cx.host,
                &earned,
                crate::bosses::ADVANCEMENTS,
            );
            crate::common::souls_power::announce(cx.host, &earned, self.spec.advancement);
        } else if !fair {
            advancements::forget(self.spec.advancement.key);
        }
        if !rises || next >= self.spec.phases.len() {
            return;
        }
        let Some(at) = cx.position() else {
            return;
        };
        let all = phases::load_all(self.spec.phases, self.spec.name);
        let Some(next_phase) = all.get(next) else {
            return;
        };
        // The silence is never the same length twice: 80% to 120% of its configured delay.
        let delay = (next_phase.delay as f64 * self.rng.range(0.8, 1.2)).round() as i32;
        let prelude = self.brain.transition(self.phase).or_else(|| {
            Some(Box::new(Transition::new(
                self.spec.icon,
                self.spec.glow,
                self.spec.transition_sound,
            )) as Box<dyn Prelude>)
        });
        phases::schedule(Rise {
            dimension: cx.dimension.to_owned(),
            kind: self.spec.kind,
            at,
            phase: next,
            delay,
            title: next_phase.rise_title.clone(),
            subtitle: next_phase.rise_subtitle.clone(),
            color: next_phase.text_color.clone(),
            reach: self.spec.reach,
            titled: false,
            speaker: next_phase.speaker(self.spec.own_name).to_owned(),
            line: next_phase.rise_line.clone(),
            spoke: false,
            prelude,
        });
    }

    /// The arrival into a phase that just rose: a roar, a closing ring, a shockwave, then the fight.
    fn rise(&mut self, cx: &mut Ctx<'_>, tick: i32, phase: &Phase) -> Progress {
        if tick == 0 {
            phases::apply_name(cx.host, cx.entity, phase);
            phases::apply_size(cx.host, cx.living, phase);
        }
        let (Some(particles), Some(at)) = (fx::particles(), cx.eyes()) else {
            return Progress::Running;
        };
        if tick == 0 {
            fx::sound(
                cx.host,
                cx.level,
                self.spec.transition_sound,
                at,
                5.0,
                0.7,
            );
            fx::burst(cx.host, cx.level, particles.large_smoke, at, [1.6; 3], 0.1, 50);
            fx::burst(cx.host, cx.level, particles.soul, at, [1.2; 3], 0.08, 40);
        }
        if tick < RISE_SHOCKWAVE {
            let radius = 6.0 * (1.0 - tick as f64 / RISE_SHOCKWAVE as f64) + 0.5;
            let ring = fx::ring([at[0], at[1] - 0.5, at[2]], radius, 10, tick as f64 * 0.3);
            fx::points(cx.host, cx.level, particles.sculk_soul, &ring);
        }
        if tick == RISE_SHOCKWAVE {
            fx::sound(cx.host, cx.level, self.spec.transition_sound, at, 4.0, 0.6);
            fx::burst(cx.host, cx.level, particles.explosion, at, [1.2; 3], 0.0, 4);
            fx::burst(cx.host, cx.level, particles.large_smoke, at, [1.6; 3], 0.1, 60);
        }
        Progress::Running
    }
}

impl Boss for Variant {
    fn tick(&mut self, cx: &mut Ctx<'_>) {
        if !self.loaded {
            self.load(cx);
        }
        let rises = phases::take_died(self.id);
        let dead = cx
            .living
            .health(&*cx.host)
            .is_some_and(|health| health <= 0.0);
        if (rises || dead) && !self.dead {
            self.die(cx, rises);
        }
        if self.dead {
            return;
        }
        let rising = matches!(self.state, State::Rising { .. });
        phases::guard(
            self.id,
            self.phase + 1 < self.spec.phases.len() && !rising,
        );
        let phase = self.current_phase();
        self.bar.tick(cx, &phase);
        // Saved config edits apply within a second, like every other boss.
        self.settings_in -= 1;
        if self.settings_in <= 0 {
            self.settings_in = 20;
            self.settings = Settings::load(self.spec);
            self.apply_attributes(cx);
        }
        self.size_in -= 1;
        if self.size_in <= 0 {
            self.size_in = 20;
            phases::apply_name(cx.host, cx.entity, &phase);
            phases::apply_size(cx.host, cx.living, &phase);
        }
        if rising {
            health::set_invulnerable(self.id);
            self.scaling.refresh();
            let tick = match self.state {
                State::Rising { tick } => tick,
                _ => 0,
            };
            self.rise(cx, tick, &phase);
            if tick + 1 >= RISE {
                self.set_paused(cx.host, false);
                self.state = State::Idle {
                    cooldown: self.spec.first_cooldown,
                };
                self.scaling.refresh();
                phases::apply_size(cx.host, cx.living, &phase);
                self.brain.enter(cx, self.phase);
            } else {
                self.state = State::Rising { tick: tick + 1 };
            }
            return;
        }
        self.scaling.tick(cx, phase.health_share);
        self.armor.tick(cx, &self.settings.armor);
        self.brain.tick(cx, &mut self.rng, self.phase);
        let health = cx.health_fraction();
        let state = std::mem::replace(&mut self.state, State::Dead);
        self.state = match state {
            State::Attacking(mut attack) => {
                self.set_paused(cx.host, true);
                if attack.tick(cx, &mut self.rng) == Progress::Done {
                    attack.clean_up(cx.host);
                    State::Recovering {
                        left: self.settings.recovery.max(1),
                    }
                } else {
                    State::Attacking(attack)
                }
            }
            State::Recovering { left } => {
                self.set_paused(cx.host, true);
                if left > 1 {
                    State::Recovering { left: left - 1 }
                } else {
                    self.set_paused(cx.host, false);
                    State::Idle {
                        cooldown: self.next_cooldown(health),
                    }
                }
            }
            State::Idle { cooldown } => {
                self.set_paused(cx.host, false);
                if cooldown > 1 {
                    State::Idle {
                        cooldown: cooldown - 1,
                    }
                } else if cx.victims(self.spec.reach).is_empty() {
                    State::Idle { cooldown: 20 }
                } else if let Some(attack) = self.brain.pick(cx, &mut self.rng, self.phase) {
                    self.set_paused(cx.host, true);
                    State::Attacking(attack)
                } else {
                    // It holds back: let the vanilla AI carry the fight for a moment.
                    State::Idle { cooldown: 20 }
                }
            }
            other => other,
        };
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let State::Attacking(mut attack) = std::mem::replace(&mut self.state, State::Dead) {
            attack.clean_up(host);
        }
        self.brain.clean(host);
        self.set_paused(host, false);
        self.bar.remove(host);
        health::clear(self.id);
        self.armor.clear(host, self.id);
        phases::forget(self.id);
        phases::clear_size(host, self.id);
        souls::forget(self.id);
        if let Some(living) = host.entity(self.id).and_then(|entity| host.living(entity)) {
            if let Some(effect) = host.effect_key("minecraft:fire_resistance") {
                living.remove_effect(host, effect);
            }
            living.set_attribute_base(host, "minecraft:attack_damage", self.spec.vanilla_melee);
            living.set_attribute_base(host, "minecraft:armor", self.spec.vanilla_armor);
            living.set_attribute_base(
                host,
                "minecraft:armor_toughness",
                self.spec.vanilla_toughness,
            );
            living.set_attribute_base(host, "minecraft:knockback_resistance", self.spec.vanilla_knockback);
        }
    }
}

/// A fresh phase entity must never drop the gear it was given.
fn no_drop() -> Compound {
    let Tag::Compound(nbt) = fx::compound(vec![
        ("ArmorDropChances", fx::floats(&[0.0; 4])),
        ("HandDropChances", fx::floats(&[0.0; 2])),
    ]) else {
        unreachable!()
    };
    nbt
}

/// The armour points and toughness the worn gear itself grants, so the configured whole stat
/// can leave them out (they are counted in the stat, never added on top of it).
fn worn_gear(cx: &Ctx<'_>) -> (f64, f64) {
    let mut armor = 0.0;
    let mut toughness = 0.0;
    for slot in [
        EquipmentSlot::Head,
        EquipmentSlot::Chest,
        EquipmentSlot::Legs,
        EquipmentSlot::Feet,
    ] {
        let Some(item) = cx.living.equipment(&*cx.host, slot) else {
            continue;
        };
        let id = item.item().id(&*cx.host).as_str().to_owned();
        let (a, t) = vanilla_armor(&id);
        armor += a;
        toughness += t;
    }
    (armor, toughness)
}

/// A vanilla armour item's armour points and toughness (unknown items grant nothing here).
pub fn vanilla_armor(id: &str) -> (f64, f64) {
    match id {
        "minecraft:leather_helmet" => (1.0, 0.0),
        "minecraft:leather_chestplate" => (3.0, 0.0),
        "minecraft:leather_leggings" => (2.0, 0.0),
        "minecraft:leather_boots" => (1.0, 0.0),
        "minecraft:chainmail_helmet" => (2.0, 0.0),
        "minecraft:chainmail_chestplate" => (5.0, 0.0),
        "minecraft:chainmail_leggings" => (4.0, 0.0),
        "minecraft:chainmail_boots" => (1.0, 0.0),
        "minecraft:iron_helmet" => (2.0, 0.0),
        "minecraft:iron_chestplate" => (6.0, 0.0),
        "minecraft:iron_leggings" => (5.0, 0.0),
        "minecraft:iron_boots" => (2.0, 0.0),
        "minecraft:golden_helmet" => (2.0, 0.0),
        "minecraft:golden_chestplate" => (5.0, 0.0),
        "minecraft:golden_leggings" => (3.0, 0.0),
        "minecraft:golden_boots" => (1.0, 0.0),
        "minecraft:diamond_helmet" => (3.0, 2.0),
        "minecraft:diamond_chestplate" => (8.0, 2.0),
        "minecraft:diamond_leggings" => (6.0, 2.0),
        "minecraft:diamond_boots" => (3.0, 2.0),
        "minecraft:netherite_helmet" => (3.0, 3.0),
        "minecraft:netherite_chestplate" => (8.0, 3.0),
        "minecraft:netherite_leggings" => (6.0, 3.0),
        "minecraft:netherite_boots" => (3.0, 3.0),
        "minecraft:turtle_helmet" => (2.0, 0.0),
        _ => (0.0, 0.0),
    }
}

/// A piece of boss gear: a vanilla item, named, optionally with the enchanted shine. Its
/// armour is already counted in the fight's stat (`worn_gear` takes the item's own value out
/// before the base is set), so the gear never counts twice.
pub fn gear(host: &mut dyn ServerHost, id: &str, name: &str, glint: bool) -> Option<mod_api::ItemStack> {
    let id = mod_api::Identifier::parse(id).ok()?;
    let mut stack = mod_api::ItemStack::of(host.item_key(&id)?);
    let name = mod_api::Text::literal(name.to_owned());
    let _ = stack.set_display(&*host, Some(&name), &[]);
    if glint {
        let Tag::Compound(patch) = fx::compound(vec![(
            "minecraft:enchantment_glint_override",
            Tag::Byte(1),
        )]) else {
            return Some(stack);
        };
        let _ = stack.set_components(patch);
    }
    Some(stack)
}

// The generic phase transition: a ring of the boss's icon spirals into its spot while the
// silence holds, then bursts. Display entities only, removed by `clean_up` as the phase rises.

struct Transition {
    icon: &'static str,
    glow: i32,
    sound: &'static str,
    pieces: Vec<u32>,
}

impl Transition {
    fn new(icon: &'static str, glow: i32, sound: &'static str) -> Self {
        Self {
            icon,
            glow,
            sound,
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
        let Some(particles) = fx::particles() else {
            return;
        };
        if t == 0 {
            for index in 0..12 {
                let angle = index as f64 / 12.0 * std::f64::consts::TAU;
                let spot = [
                    at[0] + angle.cos() * 4.0,
                    at[1] + 0.5 + (index % 3) as f64 * 0.8,
                    at[2] + angle.sin() * 4.0,
                ];
                let nbt = fx::item_display(self.icon, 1.1, self.glow, 4);
                if let Some(id) =
                    fx::summon_helper(host, dimension, "minecraft:item_display", spot, nbt)
                {
                    self.pieces.push(id);
                }
            }
            fx::sound(host, level, self.sound, at, 5.0, 0.6);
            fx::burst(host, level, particles.large_smoke, at, [1.5; 3], 0.05, 40);
        }
        let p = (t as f64 / self.ticks() as f64).min(1.0);
        let radius = 4.0 * (1.0 - p) + 0.3;
        for (index, id) in self.pieces.iter().enumerate() {
            let angle = index as f64 / 12.0 * std::f64::consts::TAU + t as f64 * 0.18;
            let spot = [
                at[0] + angle.cos() * radius,
                at[1] + 0.5 + (index % 3) as f64 * 0.8 + p * 2.0,
                at[2] + angle.sin() * radius,
            ];
            if let Some(display) = host.entity(*id) {
                display.teleport_to(host, spot, Some([t as f32 * 20.0 + index as f32 * 30.0, 0.0]));
            }
        }
        if t % 5 == 0 {
            let ring = fx::ring([at[0], at[1] + 0.1, at[2]], radius, 12, -t as f64 * 0.2);
            fx::points(host, level, particles.soul, &ring);
        }
        if t + 1 >= self.ticks() {
            fx::burst(host, level, particles.explosion, at, [1.0; 3], 0.0, 3);
            fx::burst(host, level, particles.large_smoke, at, [1.8; 3], 0.1, 60);
            fx::sound(host, level, self.sound, at, 4.0, 0.5);
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for id in self.pieces.drain(..) {
            fx::discard_helper(host, id);
        }
    }
}

// The death burst: the boss's icon tears inward, then scatters. Ticked from the server tick
// (the boss's own tick is gone once it dies).

struct Death {
    dimension: String,
    center: [f64; 3],
    sound: &'static str,
    tick: i32,
    pieces: Vec<u32>,
}

const DEATH_IMPLODE: i32 = 14;
const DEATH_SCATTER: i32 = 26;

static DEATHS: Mutex<Vec<Death>> = Mutex::new(Vec::new());

fn death_burst(cx: &mut Ctx<'_>, spec: &VariantSpec) {
    let Some(at) = cx.position() else {
        return;
    };
    let center = [at[0], at[1] + 1.5, at[2]];
    let mut pieces = Vec::new();
    for index in 0..14 {
        let angle = index as f64 / 14.0 * std::f64::consts::TAU;
        let spot = [
            center[0] + angle.cos() * 3.0,
            center[1] + (index % 4) as f64 * 0.7,
            center[2] + angle.sin() * 3.0,
        ];
        let nbt = fx::item_display(spec.icon, 0.9, spec.glow, 0);
        if let Some(id) = fx::summon_helper(cx.host, cx.dimension, "minecraft:item_display", spot, nbt)
        {
            pieces.push(id);
        }
    }
    if let Some(particles) = fx::particles() {
        fx::burst(cx.host, cx.level, particles.soul, center, [1.6; 3], 0.1, 40);
        fx::sound(cx.host, cx.level, spec.death_sound, center, 4.0, 0.6);
    }
    DEATHS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .push(Death {
            dimension: cx.dimension.to_owned(),
            center,
            sound: spec.death_sound,
            tick: 0,
            pieces,
        });
}

/// One server tick of the the `common::summoned` brain death bursts.
pub fn tick(host: &mut dyn ServerHost) {
    let deaths = {
        let mut deaths = DEATHS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        std::mem::take(&mut *deaths)
    };
    if deaths.is_empty() {
        return;
    }
    let mut keep = Vec::new();
    for mut death in deaths {
        death.tick += 1;
        let t = death.tick;
        for (index, id) in death.pieces.iter().enumerate() {
            let angle = index as f64 / 14.0 * std::f64::consts::TAU;
            let at = if t <= DEATH_IMPLODE {
                let p = t as f64 / DEATH_IMPLODE as f64;
                [
                    death.center[0] + angle.cos() * 3.0 * (1.0 - p),
                    death.center[1] + (index % 4) as f64 * 0.7 * (1.0 - p),
                    death.center[2] + angle.sin() * 3.0 * (1.0 - p),
                ]
            } else {
                let e = (t - DEATH_IMPLODE) as f64;
                let speed = 0.22 + (index % 4) as f64 * 0.1;
                [
                    death.center[0] + angle.cos() * speed * e,
                    death.center[1] + 0.14 * e - 0.012 * e * e,
                    death.center[2] + angle.sin() * speed * e,
                ]
            };
            if let Some(display) = host.entity(*id) {
                display.teleport_to(host, at, Some([t as f32 * 25.0 + index as f32 * 17.0, 0.0]));
            }
        }
        if t == DEATH_IMPLODE
            && let Some(level) = host.level(&death.dimension)
            && let Some(particles) = fx::particles()
        {
            fx::burst(host, level, particles.explosion, death.center, [1.0; 3], 0.0, 3);
            fx::burst(host, level, particles.large_smoke, death.center, [2.0; 3], 0.1, 60);
            fx::sound(host, level, death.sound, death.center, 4.0, 0.5);
        }
        if t >= DEATH_IMPLODE + DEATH_SCATTER {
            for id in death.pieces.drain(..) {
                fx::discard_helper(host, id);
            }
            continue;
        }
        keep.push(death);
    }
    DEATHS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .extend(keep);
}

/// The server is stopping: remove every death burst's displays.
pub fn forget(host: &mut dyn ServerHost) {
    let deaths = {
        let mut deaths = DEATHS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        std::mem::take(&mut *deaths)
    };
    for mut death in deaths {
        for id in death.pieces.drain(..) {
            fx::discard_helper(host, id);
        }
    }
}
