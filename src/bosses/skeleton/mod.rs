//! The Bonewright: a skeleton lord in old diamond armor, with a bow it never let fall.
//!
//! Only a summoned skeleton is a boss: the summon tags it with [`MARKER_TAG`], so ordinary
//! skeletons are left alone. Its **Endless Quiver** (`quiver`) is its signature: every arrow that
//! misses sticks into the ground as a breakable, glowing arrow with an `interaction` hitbox and
//! looses itself again a few seconds later along a lane drawn toward the nearest player — unless
//! a player breaks it first. Its own moves are its own (`volley`, `shot`, `knock`, `wheel`):
//! - `Stuck Arrow Volley`: a fan of marked circles; missed arrows stick.
//! - `Bone Shot`: a long, narrow lane that stops at cover; a miss sticks.
//! - `Knockback Shot`: a wide shove that throws you back; a miss sticks.
//! - `Wheel`: a spinning wheel of arrow spokes around itself (second wind: a second, rotated
//!   turn) that stops at cover.
//! Between moves its own vanilla bow (Power V, Punch II, Flame I, Infinity, Unbreaking III)
//! keeps shooting, and its armor (5–15% durability per piece, Protection V, Unbreaking I) wears
//! down as it is hit; the hide beneath is 10 armor / 4 toughness.
//!
//! Two phases:
//! - **The Bonewright** (35% of the fight): Stuck Arrow Volley, Bone Shot and Knockback Shot.
//! - **The Bonewright Ascendant** (65%, rising out of a rift in the floor): Wheel joins the
//!   moveset, the quiver refires faster and holds more arrows, and its rhythm quickens.
//!
//! Its rite: bone blocks at the corners, diamond blocks at the edges, and 16 spectral arrows
//! offered in the middle. A command can also summon one directly:
//! `/summon minecraft:skeleton ~ ~ ~ {Tags:["just_another_bosses.bonewright"]}`
use crate::common::altar::{Altar, Trigger};
use std::sync::Arc;

use mod_api::{ActiveEffect, EquipmentSlot, Host, Identifier, ItemStack, ServerHost, Tag};

use crate::common::advancements::{self, BossAdvancement, Encounter, Tier};
use crate::common::boss::{Attack, Boss, Ctx, Progress};
use crate::common::cadence::{self, Cadence};
use crate::common::config;
use crate::common::fx;
use crate::common::health;
use crate::common::phases::{self, Bar, Phase, PhaseSpec, Rise};
use crate::common::rite::RiteSpec;
use crate::common::rng::Rng;
use crate::common::speech;

mod hit;
mod knock;
mod quiver;
mod rite;
mod shot;
mod volley;
mod wheel;

pub const KIND: &str = "minecraft:skeleton";
/// Its config file's name: `config/just_another_bosses/skeleton.toml`.
pub const NAME: &str = "skeleton";

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["B.B.B", ".D.D.", "B.@.B", ".D.D.", "B.B.B"],
    key: &[('B', "minecraft:bone_block"), ('D', "minecraft:deepslate_diamond_ore")],
    trigger: Trigger::Offering("minecraft:spectral_arrow", 16),
};

/// Its entry in the mod's advancement tab (`common::advancements`).
pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "bonewright",
    title: "The Last Archer",
    description: "Lay the Bonewright's bow to rest",
    icon: "minecraft:bow",
    head: Some("minecraft:skeleton_skull"),
    tier: Tier::MobBoss,
    encounter: Encounter::Altar(&ALTAR),
};

/// The Bonewright's rite, using the shared altar ritual.
pub const RITE: RiteSpec = RiteSpec {
    name: NAME,
    kind: KIND,
    marker: MARKER_TAG,
    altar: &ALTAR,
    icon: "minecraft:bow",
    glow: 0xE8E4D8,
    sound: "minecraft:entity.skeleton.ambient",
    show: Some(rite::quiver_fills),
};

const OWN_NAME: &str = "The Bonewright";
const REACH: f64 = 40.0;
/// Ticks before its first move.
const FIRST_COOLDOWN: i32 = 50;
/// The sound its rift arrival plays (the voice of the dead archer).
const VOICE: &str = "minecraft:entity.skeleton.ambient";
/// The fight's health, in times vanilla's: 25 x a skeleton's 20 HP = 500 effective HP for one
/// player, split over two phases (35% / 65%).
const FIGHT_SCALE: f64 = 25.0;
/// A vanilla skeleton's attributes, put back in `clean_up`.
const VANILLA_ARMOR: f64 = 2.0;
const VANILLA_TOUGHNESS: f64 = 0.0;
const VANILLA_KNOCKBACK: f64 = 0.0;
/// The tag a summon puts on the skeleton: only these are the boss, never a natural skeleton.
pub const MARKER_TAG: &str = "just_another_bosses.bonewright";
/// The diamond set it wears, with Protection V and Unbreaking I on every piece.
const ARMOR: [(&str, EquipmentSlot); 4] = [
    ("minecraft:diamond_helmet", EquipmentSlot::Head),
    ("minecraft:diamond_chestplate", EquipmentSlot::Chest),
    ("minecraft:diamond_leggings", EquipmentSlot::Legs),
    ("minecraft:diamond_boots", EquipmentSlot::Feet),
];
/// How long its armor lasts: 5–15% of a fresh piece, random per piece, as the Hollow's.
const ARMOR_REMAINING_MIN: f64 = 0.05;
const ARMOR_REMAINING_MAX: f64 = 0.15;
/// Durability every worn armor piece loses when it is hurt.
const ARMOR_WEAR: u32 = 4;
/// What each breaking piece says in chat.
const BREAK_LINES: [&str; 4] = [
    "The helm breaks. It was borrowed from another dead man.",
    "The chestplate splits. There is no heart left to wound.",
    "The leggings fail. The dead do not need them to stand guard.",
    "The boots crumble. I will not leave my post.",
];
/// The bow's enchantments: every one a bow takes, at its highest level (Infinity and Mending
/// cannot share a bow; the lord keeps the endless quiver).
const BOW_ENCHANTMENTS: [(&str, i32); 5] = [
    ("minecraft:power", 5),
    ("minecraft:punch", 2),
    ("minecraft:flame", 1),
    ("minecraft:infinity", 1),
    ("minecraft:unbreaking", 3),
];

/// Two phases: the Bonewright, then the Bonewright Ascendant out of the rift.
const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: OWN_NAME,
        bar_color: "white",
        health_percent: 35.0,
        delay_seconds: None,
        death_line: "The Watch Ends|The bow is still. I can put it down at last.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "Still on Watch|The Rift will not let me rest, so I keep my watch. You will not pass it either.",
        text_color: "gray",
        size: 2.11,
    },
    PhaseSpec {
        key: "phase_2",
        name: "The Bonewright Ascendant",
        bar_color: "yellow",
        health_percent: 65.0,
        delay_seconds: Some(7.0),
        death_line: "The Watch Is Kept|Then let the quiver empty. I have held the line long enough.",
        rise_title: "The Rift Opens",
        rise_subtitle: "The Bonewright Ascendant",
        rise_line: "The Rift splits wide, and every arrow of every watch it ever kept answers the call.",
        text_color: "gray",
        size: 2.11,
    },
];

/// Its config file's default text.
pub fn config_text() -> String {
    let mut text = String::from(
        "# The Bonewright, a skeleton lord in old diamond armor.\n\
         # Saved changes apply within a second.\n\n[boss]\n",
    );
    text.push_str(&health::config(FIGHT_SCALE));
    text.push_str(&cadence::CONFIG);
    text.push_str(Tuning::BOSS_TEXT);
    for phase in &PHASES {
        text.push('\n');
        text.push_str(&phase.config());
    }
    for section in [
        quiver::CONFIG,
        volley::CONFIG,
        shot::CONFIG,
        knock::CONFIG,
        wheel::CONFIG,
    ] {
        text.push('\n');
        text.push_str(section);
    }
    text.push_str(
        "\n[rite]\n\
         # How many spectral arrows the altar's offering needs.\n\
         offerings = 16\n",
    );
    text
}

/// Whether `id` is the summoned skeleton (the marker tag), not a natural one.
pub fn is_marked(host: &dyn Host, id: u32) -> bool {
    crate::common::phases::is_marked(host, id, MARKER_TAG)
}

/// The `[boss]` values its rhythm and its body need.
struct Settings {
    cadence: cadence::Settings,
    tuning: Tuning,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(NAME);
        Self {
            cadence: cadence::Settings::load(&values),
            tuning: Tuning::load(&values),
        }
    }
}

/// Every number that shapes the fight, loaded from the boss file so it can be retuned without
/// a rebuild.
#[derive(Clone)]
pub struct Tuning {
    pub base_armor: f64,
    pub base_toughness: f64,
    pub knockback: f64,
    pub recovery_seconds: f64,
}

impl Tuning {
    const BOSS_TEXT: &str = "# The lord's own hide, beneath the plates.
base_armor = 10
base_toughness = 4
knockback_resistance = 1.0
# Seconds it stands open after a move: the window to close in and punish it.
recovery_seconds = 1.25
";

    fn load(values: &config::Values) -> Self {
        Self {
            base_armor: values.ranged("boss.base_armor", 10.0, 0.0, 30.0),
            base_toughness: values.ranged("boss.base_toughness", 4.0, 0.0, 20.0),
            knockback: values.ranged("boss.knockback_resistance", 1.0, 0.0, 1.0),
            recovery_seconds: values.ranged("boss.recovery_seconds", 1.25, 0.0, 30.0),
        }
    }

    fn recovery_ticks(&self) -> i32 {
        (self.recovery_seconds * 20.0).round().max(1.0) as i32
    }
}

enum State {
    /// The vanilla bow; waiting for the next move.
    Idle {
        cooldown: i32,
    },
    /// A signature move is running; it stands still while it plays.
    Attacking(Box<dyn Attack>),
    /// The opening after a move.
    Recovering {
        left: i32,
    },
    /// Arriving into the second phase out of the rift: invulnerable, no moves.
    Rising {
        tick: i32,
    },
    Dead,
}

pub struct Skeleton {
    id: u32,
    /// The first tick is still to come: make it persistent and mark its phase.
    loaded: bool,
    /// It died; its bar is gone, and no more ticking is needed.
    dead: bool,
    /// Which phase the fight is in (0: The Bonewright, 1: The Bonewright Ascendant).
    phase: usize,
    /// Its phase, read from the config again every so often so edits apply.
    cached: Option<(usize, Arc<Phase>)>,
    cache_in: i32,
    bar: Bar,
    /// Its damage scale, from the phase and the players in the fight (`common::health`).
    scaling: health::Scaling,
    /// Which armor slots were still worn at the last check.
    worn: [bool; 4],
    /// Its health last tick, to see a hit land and wear the armor.
    last_health: f32,
    /// The gear's own randomness (the initial wear and Unbreaking).
    rng: Rng,
    settings: Settings,
    /// Ticks to reloading the config and setting its name again.
    refresh_in: i32,
    state: State,
    /// Ticks the current ability has run (watchdog).
    attack_ticks: i32,
    cadence: Cadence,
    /// The last player the moves went for, less likely next time.
    last_target: Option<u32>,
    /// The last move's index, less likely to repeat.
    last_ability: Option<usize>,
    /// Whether we paused its vanilla bow AI.
    paused: bool,
    /// The Endless Quiver: stuck arrows lying in wait, re-firing, or broken by a player.
    quiver: quiver::Quiver,
}

impl Skeleton {
    pub fn new(id: u32) -> Self {
        Self {
            id,
            loaded: false,
            dead: false,
            phase: 0,
            cached: None,
            cache_in: 0,
            bar: Bar::default(),
            scaling: health::Scaling::with_scale(NAME, REACH, FIGHT_SCALE),
            worn: [false; 4],
            last_health: 0.0,
            rng: Rng::new(u64::from(id)),
            settings: Settings::load(),
            refresh_in: 0,
            attack_ticks: 0,
            state: State::Idle {
                cooldown: FIRST_COOLDOWN,
            },
            cadence: Cadence::default(),
            last_target: None,
            last_ability: None,
            paused: false,
            quiver: quiver::Quiver::new(),
        }
    }

    fn next_cooldown(&mut self, fraction: f32) -> i32 {
        let rate = if fraction <= 0.5 {
            1.35
        } else if self.phase > 0 {
            1.15
        } else {
            1.0
        };
        self.cadence
            .next(&mut self.rng, &self.settings.cadence, rate)
    }

    /// Pauses or resumes its vanilla bow (the signature moves).
    fn set_paused(&mut self, host: &mut dyn ServerHost, paused: bool) {
        if self.paused == paused {
            return;
        }
        if let Some(mob) = host.entity(self.id).and_then(|entity| host.mob(entity)) {
            let _ = mob.set_ai_paused(host, paused);
        }
        self.paused = paused;
    }

    /// Picks the next move. Phase 1: Stuck Arrow Volley, Bone Shot, Knockback Shot; phase 2
    /// (the Bonewright Ascendant): Wheel joins them. Weighted, never the same move twice in a
    /// row if it can help it.
    fn start_attack(&mut self, cx: &mut Ctx<'_>) -> Option<Box<dyn Attack>> {
        let target = cx.pick_target(&mut self.rng, REACH, self.last_target)?;
        self.last_target = Some(target.id());
        let low = cx.health_fraction() <= 0.5;
        let mut options: Vec<(usize, f64)> = vec![(0, 1.0), (1, 1.0), (2, 0.9)];
        if self.phase > 0 {
            options.push((3, 1.0));
        }
        if self.quiver.count() == 0 {
            // Seed the quiver: a volley that misses leaves arrows in the ground.
            options[0].1 *= 1.3;
        }
        if let Some(last) = self.last_ability {
            for (index, weight) in options.iter_mut() {
                if *index == last {
                    *weight *= 0.35;
                }
            }
        }
        let total: f64 = options.iter().map(|(_, w)| *w).sum();
        let mut roll = self.rng.unit() * total;
        let mut pick = options.last().map(|(index, _)| *index).unwrap_or(0);
        for (index, weight) in &options {
            roll -= *weight;
            if roll < 0.0 {
                pick = *index;
                break;
            }
        }
        let board = self.quiver.board();
        let attack: Option<Box<dyn Attack>> = match pick {
            0 => volley::StuckVolley::start(cx, &mut self.rng, Some(target.id()), board)
                .map(|m| Box::new(m) as Box<dyn Attack>),
            1 => shot::BoneShot::start(cx, &mut self.rng, Some(target.id()), board)
                .map(|m| Box::new(m) as Box<dyn Attack>),
            2 => knock::KnockbackShot::start(cx, &mut self.rng, Some(target.id()), board)
                .map(|m| Box::new(m) as Box<dyn Attack>),
            3 => wheel::Wheel::start(cx, &mut self.rng, low)
                .map(|m| Box::new(m) as Box<dyn Attack>),
            _ => None,
        };
        if attack.is_some() {
            self.last_ability = Some(pick);
        }
        attack
    }

    fn current_phase(&mut self) -> Arc<Phase> {
        self.cache_in -= 1;
        match &self.cached {
            Some((index, phase)) if *index == self.phase && self.cache_in > 0 => phase.clone(),
            _ => {
                let index = self.phase.min(PHASES.len() - 1);
                let phase = Arc::new(phases::load_all(&PHASES, NAME).swap_remove(index));
                self.cached = Some((self.phase, phase.clone()));
                self.cache_in = 20;
                phase
            }
        }
    }

    /// The first tick: persistence, the saved phase a reload resumes (or phase 0 and its
    /// greeting), fresh gear for a phase that rose out of the rift, and the ward.
    fn load(&mut self, cx: &mut Ctx<'_>) {
        self.loaded = true;
        let rising = phases::take_rising(cx.host, cx.entity);
        cx.entity.merge_nbt(cx.host, fx::persistent());
        let saved = phases::saved_phase(&*cx.host, cx.entity);
        match saved {
            Some(index) => self.phase = index.min(PHASES.len() - 1),
            None => {
                self.phase = 0;
                phases::mark_phase(cx.host, cx.entity, 0);
            }
        }
        // A phase entity summoned by the false end is fresh: its gear must go on again.
        if rising || saved.is_none() {
            self.dress(cx);
            if saved.is_none() {
                // Just summoned: its greeting, once (the phase tag keeps a reload from greeting
                // again).
                self.greet(cx);
            }
        } else {
            self.adopt_gear(cx);
        }
        self.resistance(cx);
        let phase = self.current_phase();
        phases::apply_name(cx.host, cx.entity, &phase);
        phases::apply_size(cx.host, cx.living, &phase);
        if rising {
            self.state = State::Rising { tick: 0 };
            self.set_paused(cx.host, true);
        }
        self.last_health = cx.living.health(&*cx.host).unwrap_or(0.0);
    }

    /// A fresh lord: the armor it was buried in, each piece at its own low durability (5–15%),
    /// and its bow.
    fn dress(&mut self, cx: &mut Ctx<'_>) {
        for (index, &(id, slot)) in ARMOR.iter().enumerate() {
            let remaining =
                ARMOR_REMAINING_MIN + self.rng.unit() * (ARMOR_REMAINING_MAX - ARMOR_REMAINING_MIN);
            if let Some(piece) = armored(cx.host, id, remaining) {
                let _ = cx.living.set_equipment(cx.host, slot, Some(piece));
                self.worn[index] = true;
            }
        }
        if let Some(bow) = bow(cx.host) {
            let _ = cx
                .living
                .set_equipment(cx.host, EquipmentSlot::MainHand, Some(bow));
        }
    }

    /// A reload: whatever survived the fight is still worn; nothing is re-fitted but the bow.
    fn adopt_gear(&mut self, cx: &mut Ctx<'_>) {
        for (index, &(id, slot)) in ARMOR.iter().enumerate() {
            self.worn[index] = cx
                .living
                .equipment(&*cx.host, slot)
                .is_some_and(|item| item.item().id(&*cx.host) == id);
        }
        let has_bow = cx
            .living
            .equipment(&*cx.host, EquipmentSlot::MainHand)
            .is_some_and(|item| item.item().id(&*cx.host) == "minecraft:bow");
        if !has_bow && let Some(bow) = bow(cx.host) {
            let _ = cx
                .living
                .set_equipment(cx.host, EquipmentSlot::MainHand, Some(bow));
        }
    }

    /// The hide beneath the plates, and the ward: fire resistance, so neither fire nor lava can
    /// burn the dead.
    fn resistance(&mut self, cx: &mut Ctx<'_>) {
        let (armor, toughness) = crate::common::health::boss_hide(
            NAME,
            self.settings.tuning.base_armor,
            self.settings.tuning.base_toughness,
        );
        cx.living
            .set_attribute_base(cx.host, "minecraft:armor", armor);
        cx.living.set_attribute_base(
            cx.host,
            "minecraft:armor_toughness",
            toughness,
        );
        cx.living.set_attribute_base(
            cx.host,
            "minecraft:knockback_resistance",
            self.settings.tuning.knockback,
        );
        let Some(effect) = cx.host.effect_key("minecraft:fire_resistance") else {
            return;
        };
        let resistance = ActiveEffect::new(effect, -1, 0, true, false, false);
        cx.living.add_effect(cx.host, &resistance);
    }

    /// An armor piece that was worn and is now gone broke; say its line.
    fn check_breaks(&mut self, cx: &mut Ctx<'_>) {
        for (index, &(_, slot)) in ARMOR.iter().enumerate() {
            if !self.worn[index] {
                continue;
            }
            if cx.living.equipment(&*cx.host, slot).is_none() {
                self.worn[index] = false;
                self.say(cx, BREAK_LINES[index]);
            }
        }
    }

    /// A hit landed: every worn armor piece loses some of what little durability it has left.
    fn wear_armor(&mut self, cx: &mut Ctx<'_>) {
        for (index, &(_, slot)) in ARMOR.iter().enumerate() {
            if !self.worn[index] {
                continue;
            }
            let Some(mut piece) = cx.living.equipment(&*cx.host, slot) else {
                self.worn[index] = false;
                self.say(cx, BREAK_LINES[index]);
                continue;
            };
            // Unbreaking I turns aside half of the wear.
            if self.rng.unit() < 0.5 {
                continue;
            }
            let Some(max) = cx.host.max_damage(piece.item()) else {
                continue;
            };
            let damage = piece.damage().saturating_add(ARMOR_WEAR);
            if damage >= max {
                let _ = cx.living.set_equipment(cx.host, slot, None);
                self.worn[index] = false;
                self.say(cx, BREAK_LINES[index]);
            } else {
                piece.set_damage(damage);
                let _ = cx.living.set_equipment(cx.host, slot, Some(piece));
            }
        }
    }

    fn say(&self, cx: &mut Ctx<'_>, line: &str) {
        speech::say(cx.host, cx.entity, REACH, OWN_NAME, line, "gray");
    }

    /// The arrival: an old string and settling plates, and its first words.
    fn greet(&mut self, cx: &mut Ctx<'_>) {
        let phase = self.current_phase();
        speech::say(
            cx.host,
            cx.entity,
            REACH,
            phase.speaker(OWN_NAME),
            &phase.rise_line,
            &phase.text_color,
        );
        let Some(at) = cx.eyes() else {
            return;
        };
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.skeleton.ambient",
            at,
            3.0,
            0.6,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:item.armor.equip_diamond",
            at,
            2.0,
            0.7,
        );
        if let Some(particles) = fx::particles() {
            fx::burst(cx.host, cx.level, particles.soul, at, [1.2; 3], 0.05, 30);
        }
    }

    /// Schedules the next phase's rise out of a rift at the spot it fell.
    fn schedule_next(&mut self, cx: &mut Ctx<'_>) {
        let Some(at) = cx.position() else { return };
        let next = self.phase + 1;
        let all = phases::load_all(&PHASES, NAME);
        let Some(next_phase) = all.get(next) else {
            return;
        };
        // The silence is never the same length twice: 80% to 120% of its configured delay.
        let delay = (next_phase.delay as f64 * self.rng.range(0.8, 1.2)).round() as i32;
        phases::schedule(Rise {
            dimension: cx.dimension.to_owned(),
            kind: KIND,
            at,
            phase: next,
            delay: delay.max(40),
            title: next_phase.rise_title.clone(),
            subtitle: next_phase.rise_subtitle.clone(),
            color: next_phase.text_color.clone(),
            reach: REACH,
            titled: false,
            speaker: next_phase.speaker(OWN_NAME).to_owned(),
            line: next_phase.rise_line.clone(),
            spoke: false,
            prelude: Some(Box::new(rite::BonewrightAscendant::new())),
        });
    }

    /// It died: its last words, its bar, and its stuck arrows. In phase 1 the false end spends
    /// the fair death and summons the next phase after the rift's silence; in the last phase it
    /// grants its advancement when the kill was fair.
    fn die(&mut self, cx: &mut Ctx<'_>, rises: bool) {
        self.dead = true;
        if let State::Attacking(mut attack) = std::mem::replace(&mut self.state, State::Dead) {
            attack.clean_up(cx.host);
        }
        self.quiver.clean_up(cx.host);
        self.set_paused(cx.host, false);
        self.bar.remove(cx.host);
        health::clear(self.id);
        let phase = self.current_phase();
        speech::say(
            cx.host,
            cx.entity,
            REACH,
            phase.speaker(OWN_NAME),
            &phase.death_line,
            &phase.text_color,
        );
        let next = self.phase + 1 < PHASES.len() && rises;
        let fair = phases::take_fair(self.id);
        if next {
            // A false end: the fair death is spent here; the Rift opens and it rises again.
            let _ = fair;
            self.schedule_next(cx);
        } else if fair {
            let earned = advancements::grant(cx.host, cx.entity, REACH, &ADVANCEMENT);
            crate::common::souls_power::granted(cx.host, &earned, crate::bosses::ADVANCEMENTS);
            crate::common::souls_power::announce(cx.host, &earned, &ADVANCEMENT);
        } else {
            advancements::forget(ADVANCEMENT.key);
        }
    }
}

impl Boss for Skeleton {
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
        // While a next phase is left, its death brings it.
        phases::guard(self.id, self.phase + 1 < PHASES.len());
        let phase = self.current_phase();
        // Arriving out of the rift as the Bonewright Ascendant: invulnerable, no moves, no wear.
        if let State::Rising { tick } = self.state {
            self.set_paused(cx.host, true);
            health::set_invulnerable(self.id);
            self.scaling.refresh();
            crate::common::rise::play_rise(cx, tick, &phase, VOICE, NAME);
            if tick + 1 >= crate::common::rise::RISE_TICKS {
                self.set_paused(cx.host, false);
                self.state = State::Idle {
                    cooldown: FIRST_COOLDOWN / 2,
                };
                self.scaling.refresh();
                phases::apply_size(cx.host, cx.living, &phase);
            } else {
                self.state = State::Rising { tick: tick + 1 };
            }
            self.bar.tick(cx, &phase);
            return;
        }
        // A hit landed: the old armor takes its share of the wear.
        let health = cx.living.health(&*cx.host).unwrap_or(0.0);
        if health < self.last_health - 1e-4 {
            self.wear_armor(cx);
        }
        self.last_health = health;
        self.bar.tick(cx, &phase);
        // A gimmick attack that shields the boss (its `Attack::shields`): untouchable until it ends.
        if matches!(&self.state, State::Attacking(attack) if attack.shields()) {
            health::set_invulnerable(self.id);
            self.scaling.refresh();
        } else {
            self.scaling.tick(cx, phase.health_share);
        }
        self.refresh_in -= 1;
        if self.refresh_in <= 0 {
            self.refresh_in = 20;
            // Saved config edits apply within a second, like every other boss.
            self.settings = Settings::load();
            self.resistance(cx);
            phases::apply_name(cx.host, cx.entity, &phase);
            phases::apply_size(cx.host, cx.living, &phase);
        }
        self.check_breaks(cx);
        // The sun never burns through a helm, and the ward keeps what is left of it from fire.
        cx.entity.extinguish_fire(cx.host);
        // The Endless Quiver lies in wait whether the Bonewright is attacking or not; as the
        // Ascendant it waits shorter and holds more arrows.
        self.quiver.tick(cx, &mut self.rng, self.phase > 0);
        // The vanilla bow between moves, still while a move of its own runs.
        let state = std::mem::replace(&mut self.state, State::Dead);
        self.state = match state {
            State::Attacking(mut attack) => {
                self.set_paused(cx.host, true);
                self.attack_ticks = self.attack_ticks.saturating_add(1);
                let stuck = self.attack_ticks > crate::common::boss::ATTACK_WATCHDOG;
                if stuck || attack.tick(cx, &mut self.rng) == Progress::Done {
                    self.attack_ticks = 0;
                    if stuck {
                        attack.clean_up(cx.host);
                    }
                    attack.clean_up(cx.host);
                    self.set_paused(cx.host, false);
                    State::Recovering {
                        left: self.settings.tuning.recovery_ticks(),
                    }
                } else {
                    State::Attacking(attack)
                }
            }
            State::Recovering { left } => {
                self.set_paused(cx.host, true);
                if left <= 1 {
                    self.set_paused(cx.host, false);
                    let fraction = cx.health_fraction();
                    State::Idle {
                        cooldown: self.next_cooldown(fraction),
                    }
                } else {
                    State::Recovering { left: left - 1 }
                }
            }
            State::Idle { cooldown } => {
                self.set_paused(cx.host, false);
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
            State::Rising { .. } | State::Dead => State::Dead,
        };
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let State::Attacking(mut attack) = std::mem::replace(&mut self.state, State::Dead) {
            attack.clean_up(host);
        }
        self.quiver.clean_up(host);
        self.set_paused(host, false);
        self.bar.remove(host);
        health::clear(self.id);
        phases::forget(self.id);
        phases::clear_size(host, self.id);
        // The armor and bow stay with it: they are its, and what is left of them is part of the
        // fight across a reload. Only the transient fire resistance is undone.
        if let Some(living) = host.entity(self.id).and_then(|entity| host.living(entity)) {
            if let Some(effect) = host.effect_key("minecraft:fire_resistance") {
                living.remove_effect(host, effect);
            }
            living.set_attribute_base(host, "minecraft:armor", VANILLA_ARMOR);
            living.set_attribute_base(host, "minecraft:armor_toughness", VANILLA_TOUGHNESS);
            living.set_attribute_base(host, "minecraft:knockback_resistance", VANILLA_KNOCKBACK);
        }
    }
}

/// A piece of the diamond set, with Protection V and Unbreaking I, worn down to `remaining`.
fn armored(host: &mut dyn ServerHost, id: &str, remaining: f64) -> Option<ItemStack> {
    let id = Identifier::parse(id).ok()?;
    let mut piece = ItemStack::of(host.item_key(&id)?);
    let enchantments = fx::compound(vec![
        ("minecraft:protection", Tag::Int(5)),
        ("minecraft:unbreaking", Tag::Int(1)),
    ]);
    let Tag::Compound(patch) = fx::compound(vec![("minecraft:enchantments", enchantments)]) else {
        unreachable!()
    };
    let _ = piece.set_components(patch);
    worn_down(host, &mut piece, remaining);
    Some(piece)
}

/// The bow: every bow enchantment at its highest level, at full durability.
fn bow(host: &mut dyn ServerHost) -> Option<ItemStack> {
    let id = Identifier::parse("minecraft:bow").ok()?;
    let mut bow = ItemStack::of(host.item_key(&id)?);
    let enchantments = fx::compound(
        BOW_ENCHANTMENTS
            .iter()
            .map(|&(id, level)| (id, Tag::Int(level)))
            .collect(),
    );
    let Tag::Compound(patch) = fx::compound(vec![("minecraft:enchantments", enchantments)]) else {
        unreachable!()
    };
    let _ = bow.set_components(patch);
    Some(bow)
}

/// Sets `stack`'s damage so `remaining` of its maximum durability is left.
fn worn_down(host: &mut dyn ServerHost, stack: &mut ItemStack, remaining: f64) {
    let Some(max) = host.max_damage(stack.item()) else {
        return;
    };
    if max == 0 {
        return;
    }
    let damage = ((1.0 - remaining.clamp(0.0, 1.0)) * f64::from(max)).round() as u32;
    stack.set_damage(damage.min(max - 1));
}
