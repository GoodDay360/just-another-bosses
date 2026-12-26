//! The Devouring Slime: a slime that has eaten too much and kept all of it. Two phases.
//!
//! Its fight is growth management. **Devour**: its attacks pop slime morsels onto the arena
//! (real dropped slime balls that players can grab to deny it); every morsel the Slime eats is
//! a stack — it grows bigger and its blows hit harder, up to five. Absorb Pull drags players
//! and morsels toward its mouth, Body Slam leaps onto a marked circle and scatters more
//! morsels, Mire splashes a slowing patch and hides one, Slime Wave bursts all around it, and
//! below half health Split pinches off little slimes (clear them before it splits again).
use mod_api::{
    AttributeModifier, AttributeOperation, Compound, Host, Identifier, ModifierLifetime, ServerHost,
    Tag,
};

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::altar::{Altar, Trigger};
use crate::common::boss::{Attack, Boss, Ctx};
use crate::common::cine::budget::Tier as ShowTier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape;
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Debris, Rain, Shockwave};
use crate::common::config;
use crate::common::fx;
use crate::common::phases::PhaseSpec;
use crate::common::rite::RiteSpec;
use crate::common::rng::Rng;
use crate::common::variant::{self, Brain, Variant, VariantSpec};

mod absorb_pull;
mod aim;
mod body_slam;
mod devour;
mod mire;
mod second_wind;
mod slime_wave;
mod split;
mod rite;

use aim::AddList;
use devour::Devour;

pub const KIND: &str = "minecraft:slime";
pub const NAME: &str = "slime";
pub const MARKER_TAG: &str = "just_another_bosses.slime";

const OWN_NAME: &str = "The Devouring Slime";
const REACH: f64 = 32.0;
/// 20 x a zombie's 20 HP = 400 effective HP. Its max health is set by `[slime] max_health`.
const FIGHT_SCALE: f64 = 20.0;
const MAX_HEALTH: f64 = 20.0;

const SLIME_BLOCK: &str = "minecraft:slime_block";
const SLIME_BALL: &str = "minecraft:slime_ball";
/// The growth scale modifier's id (`[namespace:]path`), kept apart from the phase's size.
const GROWTH_ID: &str = "just_another_bosses:slime_growth";

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["..M..", ".MBM.", "MB@BM", ".MBM.", "..M.."],
    key: &[('M', "minecraft:mud"), ('B', "minecraft:bone_block")],
    trigger: Trigger::Keystone("minecraft:slime_block"),
};

const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: OWN_NAME,
        bar_color: "green",
        health_percent: 35.0,
        delay_seconds: None,
        death_line: "It splits apart, and the Rift pulls it back together.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "Everything that touches the ground is mine to keep.",
        text_color: "green",
        size: 2.8,
    },
    PhaseSpec {
        key: "phase_2",
        name: "The Bottomless Hunger",
        bar_color: "yellow",
        health_percent: 65.0,
        delay_seconds: Some(7.0),
        death_line: "What it swallowed is finally free.",
        rise_title: "The Rift Opens",
        rise_subtitle: "The Bottomless Hunger",
        rise_line: "The Rift spills open where it fell, and it eats what comes out.",
        text_color: "green",
        size: 2.8,
    },
];

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "slime",
    title: "The Devouring Slime",
    description: "Leave nothing of the slime behind",
    icon: SLIME_BALL,
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Altar(&ALTAR),
};

pub const RITE: RiteSpec = RiteSpec {
    name: NAME,
    kind: KIND,
    marker: MARKER_TAG,
    altar: &ALTAR,
    icon: SLIME_BALL,
    glow: 0x6FA85F,
    sound: "minecraft:entity.slime.squish",
    show: Some(rite::hunger_wakes),
};

static SPEC: VariantSpec = VariantSpec {
    name: NAME,
    kind: KIND,
    own_name: OWN_NAME,
    reach: REACH,
    phases: &PHASES,
    advancement: &ADVANCEMENT,
    fight_scale: FIGHT_SCALE,
    vanilla_melee: 1.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    first_cooldown: 32,
    recovery_seconds: 1.1,
    base_armor: 4.0,
    base_toughness: 2.0,
    melee_damage: 13.0,
    knockback: 0.3,
    fire_resistance: false,
    icon: SLIME_BALL,
    glow: 0x6FA85F,
    transition_sound: "minecraft:entity.slime.squish",
    death_sound: "minecraft:entity.slime.death",
};

pub fn is_marked(host: &dyn Host, id: u32) -> bool {
    crate::common::phases::is_marked(host, id, MARKER_TAG)
}

pub fn new(id: u32) -> Box<dyn Boss> {
    Box::new(Variant::new(id, &SPEC, Sludge::new(id)))
}

pub fn config_text() -> String {
    let mut text = String::from(
        "# The Devouring Slime, a slime that kept everything it ate. Saved changes apply within\n\
         # a second.\n",
    );
    text.push_str(&variant::config_text(&SPEC));
    for phase in &PHASES {
        text.push('\n');
        text.push_str(&phase.config());
    }
    text.push_str(
        "\n[slime]\n\
         # Its real max health, kept low enough that a slime's death cannot split it.\n\
         max_health = 20.0\n",
    );
    text.push_str(
        "\n[devour]\n\
         # Devour: slime morsels it eats are stacks; it grows and hits harder with each.\n\
         max_stacks = 5\n\
         # Scale added per stack, and damage multiplier added per stack (0.06 = +6% a stack).\n\
         growth_per_stack = 0.07\n\
         damage_per_stack = 0.06\n\
         # Seconds a morsel lasts before spoiling, and how close it must be to eat one.\n\
         morsel_seconds = 12.0\n\
         eat_radius = 2.0\n",
    );
    text.push_str(body_slam::CONFIG);
    text.push_str(absorb_pull::CONFIG);
    text.push_str(mire::CONFIG);
    text.push_str(slime_wave::CONFIG);
    text.push_str(split::CONFIG);
    text
}

struct Settings {
    brood: usize,
    max_health: f64,
    split_cooldown: i32,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(NAME);
        Self {
            brood: values.count("split.count", 3, 0, 8),
            max_health: values.ranged("slime.max_health", MAX_HEALTH, 1.0, 1024.0),
            split_cooldown: (values.ranged("split.cooldown_seconds", 15.0, 3.0, 120.0) * 20.0).round() as i32,
        }
    }
}

/// A size-1 slime never splits on death, and its model is scaled by the phase's size instead.
fn size_one() -> Compound {
    let Tag::Compound(nbt) = fx::compound(vec![("Size", Tag::Int(1))]) else {
        unreachable!()
    };
    nbt
}

const ARRIVE: Score = &[
    hit(0, "entity.slime.squish", 0.5, 4.5),
    hit(0, "block.slime_block.place", 0.55, 3.5),
    roll(4, "entity.slime.squish", 0.6, 3.0, 5, 3, 0.07),
    hit(14, "item.goat_horn.sound.1", 0.55, 4.0),
];
const DEATH: Score = &[
    hit(0, "entity.slime.death", 0.5, 5.0),
    hit(0, "block.slime_block.break", 0.55, 4.5),
    roll(2, "entity.slime.squish", 0.55, 3.5, 5, 3, -0.03),
    hit(18, "item.goat_horn.sound.3", 0.6, 4.0),
];

const DEATH_BLAST: Blast = Blast {
    radius: 3.2,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:item_slime", 5), ("minecraft:poof", 2)],
    sound: "minecraft:block.slime_block.break",
};

pub struct Sludge {
    id: u32,
    last: Option<u32>,
    adds: AddList,
    devour: Devour,
    applied_stacks: u8,
    growth_id: Option<Identifier>,
    summon_in: i32,
    reset_in: i32,
    tick: i32,
    enraged: bool,
    second_wind: bool,
    intro_sound: Option<sound::Playing>,
}

impl Sludge {
    fn new(id: u32) -> Self {
        Self {
            id,
            last: None,
            adds: AddList::default(),
            devour: Devour::default(),
            applied_stacks: 0,
            growth_id: Identifier::parse(GROWTH_ID).ok(),
            summon_in: 0,
            reset_in: 0,
            tick: 0,
            enraged: false,
            second_wind: false,
            intro_sound: None,
        }
    }

    fn alive(cx: &Ctx<'_>, id: u32) -> bool {
        cx.host
            .entity(id)
            .and_then(|entity| cx.host.living(entity))
            .and_then(|living| living.health(&*cx.host))
            .is_some_and(|health| health > 0.0)
    }

    fn prune_adds(&mut self, cx: &Ctx<'_>) {
        let ids: Vec<u32> = match self.adds.lock() {
            Ok(list) => list.clone(),
            Err(_) => return,
        };
        let keep: Vec<u32> = ids.into_iter().filter(|id| Self::alive(cx, *id)).collect();
        if let Ok(mut list) = self.adds.lock() {
            *list = keep;
        }
    }

    fn has_adds(&self, cx: &Ctx<'_>) -> bool {
        let ids: Vec<u32> = match self.adds.lock() {
            Ok(list) => list.clone(),
            Err(_) => return false,
        };
        ids.iter().any(|id| Self::alive(cx, *id))
    }

    fn fix_size(cx: &mut Ctx<'_>) {
        cx.entity.merge_nbt(cx.host, size_one());
        let settings = Settings::load();
        cx.living
            .set_attribute_base(cx.host, "minecraft:max_health", settings.max_health);
    }

    /// Applies the Devour growth: a small, permanent-while-fighting scale boost per stack.
    fn apply_growth(&mut self, cx: &mut Ctx<'_>) {
        let stacks = self.devour.stacks();
        if stacks == self.applied_stacks {
            return;
        }
        self.applied_stacks = stacks;
        let Some(id) = self.growth_id.clone() else { return };
        if stacks == 0 {
            cx.living.remove_attribute_modifier(cx.host, "minecraft:scale", &id);
            return;
        }
        let per = config::current(NAME).ranged("devour.growth_per_stack", 0.07, 0.0, 0.5);
        let modifier = AttributeModifier::new(id, per * stacks as f64, AttributeOperation::AddMultipliedBase);
        cx.living
            .replace_attribute_modifier(cx.host, "minecraft:scale", modifier, ModifierLifetime::Transient);
    }

    fn start_move(&self, choice: u8, cx: &mut Ctx<'_>, rng: &mut Rng, target: u32, low: bool) -> Option<Box<dyn Attack>> {
        match choice {
            0 => body_slam::BodySlam::start(cx, rng, Some(target), low, self.devour.clone())
                .map(|a| Box::new(a) as Box<dyn Attack>),
            1 => absorb_pull::AbsorbPull::start(cx, rng, Some(target), self.devour.clone())
                .map(|a| Box::new(a) as Box<dyn Attack>),
            2 => mire::Mire::start(cx, rng, Some(target), low, self.devour.clone())
                .map(|a| Box::new(a) as Box<dyn Attack>),
            3 => slime_wave::SlimeWave::start(cx, rng, Some(target), self.devour.clone()).map(|a| Box::new(a) as Box<dyn Attack>),
            4 => {
                let settings = Settings::load();
                if settings.brood == 0 {
                    return None;
                }
                split::Split::start(cx, rng, settings.brood, self.adds.clone()).map(|a| Box::new(a) as Box<dyn Attack>)
            }
            _ => None,
        }
    }
}

impl Brain for Sludge {
    fn transition(
        &mut self,
        _from: usize,
    ) -> Option<Box<dyn crate::common::phases::Prelude>> {
        Some(Box::new(rite::BottomlessHunger::new()))
    }

    fn dress(&mut self, _cx: &mut Ctx<'_>) {}

    fn pick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, phase: usize) -> Option<Box<dyn Attack>> {
        if self.second_wind
            && let Some(attack) = second_wind::SecondWind::start(cx, rng)
        {
            self.second_wind = false;
            return Some(Box::new(attack));
        }
        let target = cx.pick_target(rng, REACH, self.last)?;
        let target_id = target.id();
        self.last = Some(target_id);
        // Phase 2 fights with the full kit from the very start.
        let low = phase > 0;
        let roll = rng.unit();
        let mut choice: u8 = if phase == 0 {
            // Phase 1: body slam, pull and mire only.
            if roll < 0.40 {
                0
            } else if roll < 0.68 {
                1
            } else {
                2
            }
        } else if !low {
            if roll < 0.34 {
                0
            } else if roll < 0.58 {
                1
            } else if roll < 0.80 {
                2
            } else {
                3
            }
        } else if roll < 0.24 {
            0
        } else if roll < 0.40 {
            1
        } else if roll < 0.58 {
            2
        } else if roll < 0.74 {
            3
        } else {
            4
        };
        let settings = Settings::load();
        let split_ready = phase > 0 && settings.brood > 0 && self.summon_in <= 0 && !self.has_adds(cx);
        if choice == 4 && (!low || !split_ready) {
            choice = if low && !split_ready { 0 } else if phase > 0 { 3 } else { 2 };
        }
        if choice == 4 {
            self.summon_in = settings.split_cooldown;
        }
        if let Some(attack) = self.start_move(choice, cx, rng, target_id, low) {
            return Some(attack);
        }
        let fallbacks: &[u8] = if phase == 0 { &[0, 2, 1] } else { &[0, 3, 2, 1] };
        for &fallback in fallbacks {
            if fallback == choice {
                continue;
            }
            if let Some(attack) = self.start_move(fallback, cx, rng, target_id, low) {
                return Some(attack);
            }
        }
        None
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng, phase: usize) {
        self.tick += 1;
        if self.summon_in > 0 {
            self.summon_in -= 1;
        }
        self.prune_adds(cx);
        self.reset_in -= 1;
        if self.reset_in <= 0 {
            self.reset_in = 20;
            Self::fix_size(cx);
        }
        // Devour: eat any morsel that has come within reach.
        if let Some(me) = cx.position() {
            let radius = config::current(NAME).ranged("devour.eat_radius", 2.0, 0.6, 5.0);
            let eaten = devour::tick_morsels(cx, &self.devour, me, radius);
            if eaten > 0 {
                self.devour.add_stacks(eaten);
            }
            self.apply_growth(cx);
            // A ring on the ground shows how big it has grown.
            if self.tick % 4 == 0 {
                let stacks = self.devour.stacks();
                if stacks > 0 {
                    let pts = shape::ring(shape::up(me, 0.12), 1.1 + 0.22 * stacks as f64, 16, self.tick as f64 * 0.08);
                    look::draw(cx.host, cx.level, &Look::dust(aim::LOCKED, 1.2), &pts, ShowTier::Ambient);
                }
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::ItemSlime).spread(0.7, 0.1, 0.7).count(2),
                    shape::up(me, 0.15),
                    ShowTier::Ambient,
                );
            }
        }
        if !self.enraged && phase > 0 {
            self.enraged = true;
            self.second_wind = true;
        }
        if let Some(playing) = &mut self.intro_sound
            && let Some(eyes) = cx.eyes()
            && !playing.tick(cx.host, cx.level, eyes)
        {
            self.intro_sound = None;
        }
    }

    fn enter(&mut self, cx: &mut Ctx<'_>, _phase: usize) {
        Self::fix_size(cx);
        let settings = Settings::load();
        cx.living.set_health(cx.host, settings.max_health as f32);
        self.intro_sound = Some(sound::Playing::new(ARRIVE));
        if let Some(at) = cx.position() {
            let ground = aim::ground(cx, at);
            stage::play(cx.host, cx.dimension, Shockwave::new(ground, 6.0, 12, Look::of(Pt::ItemSlime).count(2)).trail(Look::dust(aim::AIM, 1.2)));
            stage::play(cx.host, cx.dimension, Column::new(ground, 7.0, 0.8, 8, 10, Look::of(Pt::ItemSlime).spread(0.25, 0.4, 0.25).count(3)));
            stage::play(cx.host, cx.dimension, Rain { center: shape::up(ground, 0.0), radius: 5.0, height: 5.0, rate: 4, ticks: 40, look: Look::of(Pt::ItemSlime).count(2), t: 0 });
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(ground, 0.5), &DEATH_BLAST, ShowTier::Show);
        }
    }

    fn rate(&self, phase: usize, health: f32) -> f64 {
        if phase == 0 {
            0.75
        } else if health > 0.5 {
            1.0
        } else {
            1.5
        }
    }

    fn death(&mut self, cx: &mut Ctx<'_>) {
        let Some(at) = cx.position() else { return };
        let ground = aim::ground(cx, at);
        let mut rng = Rng::new(self.tick as u64 + 17);
        Debris::burst(cx.host, cx.dimension, SLIME_BLOCK, shape::up(ground, 0.6), 8, 0.6, 0.3, &mut rng);
        stage::play(cx.host, cx.dimension, stage::Sound::new(shape::up(ground, 0.6), DEATH));
        stage::play(cx.host, cx.dimension, Shockwave::new(ground, 7.0, 12, Look::of(Pt::ItemSlime).count(2)).trail(Look::dust(aim::AIM, 1.2)));
        stage::play(cx.host, cx.dimension, Column::new(ground, 10.0, 0.8, 10, 12, Look::of(Pt::ItemSlime).spread(0.25, 0.4, 0.25).count(3)));
        stage::play(cx.host, cx.dimension, Rain { center: shape::up(ground, 0.0), radius: 6.0, height: 6.0, rate: 5, ticks: 60, look: Look::of(Pt::ItemSlime).count(2), t: 0 });
        impact::blast(cx.host, cx.level, None, shape::up(ground, 0.5), &DEATH_BLAST, ShowTier::Show);
    }

    fn clean(&mut self, host: &mut dyn ServerHost) {
        moves_discard(host, &mut self.adds);
        for id in self.devour.take_morsels() {
            crate::common::fx::discard_helper(host, id);
        }
        if let Some(living) = host.entity(self.id).and_then(|entity| host.living(entity)) {
            if let Some(id) = &self.growth_id {
                living.remove_attribute_modifier(host, "minecraft:scale", id);
            }
            // A size-1 slime's vanilla max health, so nothing outlives the fight.
            living.set_attribute_base(host, "minecraft:max_health", 1.0);
        }
        self.applied_stacks = 0;
    }
}

/// Removes the split's small slimes.
fn moves_discard(host: &mut dyn ServerHost, adds: &mut AddList) {
    let mut ids: Vec<u32> = match adds.lock() {
        Ok(mut list) => std::mem::take(&mut *list),
        Err(_) => Vec::new(),
    };
    crate::common::summoned::moves::discard(host, &mut ids);
}
