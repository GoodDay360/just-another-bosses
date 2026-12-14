//! The Ender Dragon, the final boss: the last guardian of the Rift (`LORE.md`).
//!
//! It is the vanilla dragon, upgraded rather than replaced. Its own fight stays in charge:
//! the crystals at its pillars, the perch and the breathing, the strike, the death runs and the
//! exit portal, egg and experience that follow it. The mod adds three phases around that frame
//! and a set of abilities of its own, each telegraphed, each with its own sound.
//!
//! ## Three phases, one body
//! The dragon's real death is the end of the fight (vanilla's `setDragonKilled`), so its phases
//! are worn in place instead of the false end the other bosses use. The whole fight's health is
//! `[boss] health_scale` times vanilla's 200 (`6.0`: 1200 with one player, above the Wither's
//! 900); its phases take 20%, 35% and 45% of it. A phase's bar is emptied to
//! `guard::KEEP_ALIVE` (a hit can never take the last sliver: `guard::clamp_damage`), and then a
//! transition begins.
//!
//! **The change** ([`transition`]): the dragon is invulnerable and does not fight. It is drawn
//! to the fountain, hangs there with its wings spread, the sky cracks and its light gathers,
//! its health bar refills, and the next phase begins with a roar and a push. The length varies
//! by a little (`transition_seconds`), so players cannot count it out. Its line is shown as a
//! title and in chat; the first phase's line greets the first players to come near.
//!
//! ## End crystals
//! At the start of phases 2 and 3 the dragon rekindles crystals above the fountain
//! (`crystals_phase_2`, `crystals_phase_3`). Each beams end-rod light to it and feeds it
//! `crystal_heal_per_second` health while it lives: the players must shoot them down, as they
//! have always shot down the dragon's crystals. They go with the phase, and with the fight.
//! The vanilla four-crystal respawn is untouched.
//!
//! ## Flavour only
//! Nothing here explains a moveset in player-facing text (see "Keep it a mystery" in
//! `CLAUDE.md`); the numbers live in `ender_dragon.toml` and this module.
use std::sync::Arc;

use mod_api::{Registrar, ServerHost, Tag};

use crate::common::advancements::{self, BossAdvancement};
use crate::common::boss::{Boss, Ctx};
use crate::common::cadence::{self, Cadence};
use crate::common::config;
use crate::common::fx;
use crate::common::health;
use crate::common::phases::{self, Phase, PhaseSpec};
use crate::common::rng::Rng;
use crate::common::speech;

mod effects;
pub mod guard;
mod transition;

pub use guard::{clamp_damage, holds_death, note_damage};

pub const KIND: &str = "minecraft:ender_dragon";

/// Its config file's name: `config/just_another_bosses/ender_dragon.toml`.
pub const NAME: &str = "ender_dragon";

/// The name it speaks under.
const OWN_NAME: &str = "Ender Dragon";

/// How far its fight reaches: the whole central island, for player counting and its words.
const REACH: f64 = 100.0;
/// Ticks from a phase starting to its first signature attack.
const FIRST_COOLDOWN: i32 = 180;
/// The tag that keeps a reload from greeting the players again.
const GREETED_TAG: &str = "just_another_bosses.dragon_greeted";
/// The rekindled crystals: where they hang above the fountain, and how often they heal.
const CRYSTAL_RADIUS: f64 = 13.0;
const CRYSTAL_HEIGHT: f64 = 76.0;
const CRYSTAL_HEAL_EVERY: i32 = 10;

/// Its phases. Its health grows phase by phase, and each after the first has a title.
const PHASES: [PhaseSpec; 3] = [
    PhaseSpec {
        key: "phase_1",
        name: OWN_NAME,
        bar_color: "none",
        health_percent: 20.0,
        delay_seconds: None,
        death_line: "",
        rise_title: "",
        rise_subtitle: "",
        // The fight's greeting: chat only, once, when the first players come near.
        rise_line:
            "I have kept the door shut since before your kind had words. Turn back, and it stays shut.",
        text_color: "dark_purple",
        size: 1.0,
    },
    PhaseSpec {
        key: "phase_2",
        name: OWN_NAME,
        bar_color: "none",
        health_percent: 35.0,
        delay_seconds: Some(0.0),
        death_line: "",
        rise_title: "The Vigil",
        rise_subtitle: "It does not end.",
        rise_line:
            "You have felt what leaks through the cracks. What comes when the door itself gives way?",
        text_color: "light_purple",
        size: 1.0,
    },
    PhaseSpec {
        key: "phase_3",
        name: OWN_NAME,
        bar_color: "none",
        health_percent: 45.0,
        delay_seconds: Some(0.0),
        death_line: "The door is open. Keep them from it... if you can.",
        rise_title: "The Last Flight",
        rise_subtitle: "At the edge of everything.",
        rise_line: "I have carried this door long enough. If you would take it, then take it.",
        text_color: "light_purple",
        size: 1.0,
    },
];

/// Its entry in the mod's advancement tab (`common::advancements`), the last one.
pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "ender_dragon",
    title: "The Last Flight",
    description: "Grant the last guardian its rest",
    icon: "minecraft:dragon_head",
    head: Some("minecraft:dragon_head"),
    tier: advancements::Tier::FinalBoss,
    encounter: advancements::Encounter::Lingering("The Corrupted lingers beyond the sealed sky"),
};

/// The rest of its `[boss]` section, after the health and cadence lines every boss has.
const BOSS_CONFIG: &str = "\
# Seconds a phase change takes, give or take 15%: the dragon is invulnerable and does not
# fight while it remakes itself.
transition_seconds = 8
# End crystals rekindled above the fountain when phase 2 begins, and when phase 3 begins.
# Each beams to the dragon and heals it until it is shot down. 0 for none.
crystals_phase_2 = 2
crystals_phase_3 = 4
# Health per second each rekindled crystal feeds the dragon.
crystal_heal_per_second = 2
# Longest seconds it stays open after a signature attack (it varies, down to 40% shorter).
recovery_seconds = 2.5
# How much faster it attacks in phase 3, in percent (40: its cooldowns are divided by 1.4).
phase_3_attack_rate = 40
";

/// Its config file's default text.
pub fn config_text() -> String {
    let mut text =
        String::from("# The Ender Dragon, the final boss. Saved changes apply within a second.\n\n[boss]\n");
    text.push_str(&health::config(6.0));
    text.push_str(cadence::CONFIG);
    text.push_str(BOSS_CONFIG);
    for phase in &PHASES {
        text.push('\n');
        text.push_str(&phase.config());
    }
    text
}

/// Requests its vanilla particle keys (`src/lib.rs`'s `register`).
pub fn register(r: &mut dyn Registrar) {
    effects::register(r);
}

/// The values `BOSS_CONFIG` holds.
struct Settings {
    cadence: cadence::Settings,
    transition: i32,
    crystals_phase_2: usize,
    crystals_phase_3: usize,
    crystal_heal: f32,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(NAME);
        let ticks = |name: &str, default: f64| {
            (values.ranged(&format!("boss.{name}"), default, 0.0, 600.0) * 20.0).round() as i32
        };
        Self {
            cadence: cadence::Settings::load(&values),
            transition: ticks("transition_seconds", 8.0),
            crystals_phase_2: values.count("boss.crystals_phase_2", 2, 0, 8),
            crystals_phase_3: values.count("boss.crystals_phase_3", 4, 0, 8),
            crystal_heal: values.ranged("boss.crystal_heal_per_second", 2.0, 0.0, 100.0) as f32,
        }
    }
}

/// A rekindled crystal, while it lives.
struct Anchor {
    id: u32,
}

enum State {
    Idle {
        cooldown: i32,
    },
    /// The dragon is remaking itself (`transition`).
    Transition(transition::Transition),
    /// Gone: the vanilla death is running, or the fight is over.
    Dead,
}

pub struct EnderDragon {
    id: u32,
    rng: Rng,
    state: State,
    /// The phase index (0 is phase 1), read from the entity on the first tick.
    phase: usize,
    /// The first tick is still to come: read the saved phase.
    loaded: bool,
    /// It has greeted the players of this fight (kept in a tag).
    greeted: bool,
    /// Its damage scale, from the phase and the players in the fight (`common::health`).
    scaling: health::Scaling,
    /// Its rhythm between attacks.
    cadence: Cadence,
    /// The crystals it rekindled for this phase.
    crystals: Vec<Anchor>,
    /// Ticks to their next feeding.
    crystal_clock: i32,
    /// The current phase's settings, read once a second.
    cached: Option<(usize, Arc<Phase>)>,
    cache_in: i32,
}

impl EnderDragon {
    pub fn new(id: u32) -> Self {
        Self {
            id,
            rng: Rng::new(id as u64),
            state: State::Idle {
                cooldown: FIRST_COOLDOWN,
            },
            phase: 0,
            loaded: false,
            greeted: false,
            scaling: health::Scaling::new(NAME, REACH),
            cadence: Cadence::default(),
            crystals: Vec::new(),
            crystal_clock: 0,
            cached: None,
            cache_in: 0,
        }
    }

    fn phase(&self) -> Phase {
        phases::load_all(&PHASES, NAME).swap_remove(self.phase.min(PHASES.len() - 1))
    }

    /// The current phase's settings, read from the config file once a second (or when the
    /// phase changes) rather than every tick.
    fn current_phase(&mut self) -> Arc<Phase> {
        self.cache_in -= 1;
        match &self.cached {
            Some((index, phase)) if *index == self.phase && self.cache_in > 0 => phase.clone(),
            _ => {
                let phase = Arc::new(self.phase());
                self.cached = Some((self.phase, phase.clone()));
                self.cache_in = 20;
                phase
            }
        }
    }

    /// The first tick: pick up the phase saved on the entity (a reload mid-fight).
    fn load(&mut self, cx: &mut Ctx<'_>) {
        self.loaded = true;
        self.greeted = cx.entity.tags(&*cx.host).is_some_and(|tags| {
            tags.iter().any(|tag| tag == GREETED_TAG)
        });
        match phases::saved_phase(&*cx.host, cx.entity) {
            Some(saved) => self.phase = saved.min(PHASES.len() - 1),
            None => phases::mark_phase(cx.host, cx.entity, 0),
        }
    }

    /// The fight's greeting: once, in chat, when the first players come near.
    fn greet(&mut self, cx: &mut Ctx<'_>) {
        if self.greeted {
            return;
        }
        if self.phase > 0 || cx.fighters(REACH).is_empty() {
            // A fight resumed past its first phase has already begun; don't greet into it.
            if self.phase > 0 {
                self.greeted = true;
                cx.entity.add_tag(cx.host, GREETED_TAG);
            }
            return;
        }
        self.greeted = true;
        cx.entity.add_tag(cx.host, GREETED_TAG);
        let phase = self.current_phase();
        speech::say(
            cx.host,
            cx.entity,
            REACH,
            phase.speaker(OWN_NAME),
            &phase.rise_line,
            &phase.text_color,
        );
    }

    /// Its rhythm: the next attack's wait, faster in the last phase.
    fn cooldown(&mut self) -> i32 {
        let settings = Settings::load();
        let rate = if self.phase + 1 >= PHASES.len() {
            let percent = config::current(NAME)
                .ranged("boss.phase_3_attack_rate", 40.0, 0.0, 1000.0);
            1.0 + percent / 100.0
        } else {
            1.0
        };
        self.cadence.next(&mut self.rng, &settings.cadence, rate)
    }

    /// The bar is empty and a phase is left: the dragon is drawn to the fountain and begins to
    /// remake itself. It can't be hurt until it is done.
    fn begin_transition(&mut self, cx: &mut Ctx<'_>, health: f32) {
        if matches!(self.state, State::Transition(_)) {
            return;
        }
        // A hit can no longer empty the bar (`guard`), but if it somehow did, the body is kept
        // from going with it before the transition's refill.
        if health <= 0.0 {
            effects::set_health(cx.host, cx.entity, guard::KEEP_ALIVE);
        }
        health::set_invulnerable(self.id);
        self.scaling.refresh();
        self.clear_crystals(cx.host);
        let next = self.phase + 1;
        let phase = PHASES[next].load(NAME);
        let settings = Settings::load();
        let length = (settings.transition as f64 * self.rng.range(0.85, 1.15)) as i32;
        let transition =
            transition::Transition::start(cx, next, &phase, length, REACH, &mut self.rng);
        self.state = State::Transition(transition);
    }

    /// The next phase: hits count again, its crystals are rekindled, and its tag is written.
    fn after_transition(&mut self, cx: &mut Ctx<'_>) {
        self.scaling.refresh();
        phases::mark_phase(cx.host, cx.entity, self.phase);
        let settings = Settings::load();
        let count = match self.phase {
            1 => settings.crystals_phase_2,
            2 => settings.crystals_phase_3,
            _ => 0,
        };
        self.summon_crystals(cx, count);
    }

    /// Rekindles `count` end crystals in a ring above the fountain.
    fn summon_crystals(&mut self, cx: &mut Ctx<'_>, count: usize) {
        for i in 0..count {
            let a = i as f64 / count.max(1) as f64 * std::f64::consts::TAU
                + self.rng.range(0.0, std::f64::consts::TAU);
            let at = [
                CRYSTAL_RADIUS * a.cos(),
                CRYSTAL_HEIGHT,
                CRYSTAL_RADIUS * a.sin(),
            ];
            let mut nbt = effects::tagged();
            // No bedrock base: a shard of the End's own light, hanging in the air.
            nbt.insert("ShowBottom".into(), Tag::Byte(0));
            if let Some(id) = fx::summon_helper(
                cx.host,
                cx.dimension,
                "minecraft:end_crystal",
                at,
                nbt,
            ) {
                self.crystals.push(Anchor { id });
            }
            if let Some(sparks) = effects::sparks() {
                effects::burst(cx.host, cx.level, sparks.end_rod, at, [1.0; 3], 0.1, 30);
                effects::dust(
                    cx.host,
                    cx.level,
                    at,
                    [1.5; 3],
                    0.05,
                    20,
                    effects::LIGHT,
                    1.4,
                );
            }
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:block.respawn_anchor.charge",
                at,
                2.0,
                1.2,
            );
        }
    }

    /// Removes the crystals still standing, and forgets them.
    fn clear_crystals(&mut self, host: &mut dyn ServerHost) {
        for anchor in self.crystals.drain(..) {
            fx::discard_helper(host, anchor.id);
        }
        self.crystal_clock = 0;
    }

    /// The rekindled crystals while they live: beams to the dragon, a trickle of its health
    /// back, and the ones shot down forgotten.
    fn crystals_tick(&mut self, cx: &mut Ctx<'_>) {
        self.crystals.retain(|anchor| {
            if cx.host.entity(anchor.id).is_some() {
                true
            } else {
                // Shot down (it exploded): it is no helper of ours any more.
                fx::discard_helper(cx.host, anchor.id);
                false
            }
        });
        if self.crystals.is_empty() {
            return;
        }
        let Some(eyes) = cx.eyes() else {
            return;
        };
        let settings = Settings::load();
        let alive = self.crystals.len() as f32;
        self.crystal_clock += 1;
        if self.crystal_clock % 2 == 0
            && let Some(sparks) = effects::sparks()
        {
            for anchor in &self.crystals {
                if let Some(at) = cx.host.entity(anchor.id).and_then(|c| c.position(&*cx.host)) {
                    let mut from = at;
                    from[1] += 1.0;
                    effects::points(
                        cx.host,
                        cx.level,
                        sparks.end_rod,
                        &fx::line(from, eyes, 18),
                    );
                }
            }
        }
        if self.crystal_clock % CRYSTAL_HEAL_EVERY == 0 {
            let Some(current) = cx.living.health(&*cx.host) else {
                return;
            };
            let max = cx.living.max_health(&*cx.host).unwrap_or(200.0);
            if current < max {
                let amount = settings.crystal_heal * alive * CRYSTAL_HEAL_EVERY as f32 / 20.0;
                effects::set_health(cx.host, cx.entity, (current + amount).min(max));
            }
        }
    }

    /// It is dead for good: its last words, the advancement when it was a fair fight, and the
    /// death the vanilla fight runs (beams, experience, exit portal, egg). Our extras follow
    /// from the dead body's tick until the game takes it away.
    fn die(&mut self, cx: &mut Ctx<'_>) {
        if let State::Transition(transition) = &mut self.state {
            transition.clean_up(cx.host);
        }
        self.clear_crystals(cx.host);
        self.state = State::Dead;
        health::clear(self.id);
        guard::forget(self.id);
        let phase = self.current_phase();
        speech::say(
            cx.host,
            cx.entity,
            REACH,
            phase.speaker(OWN_NAME),
            &phase.death_line,
            &phase.text_color,
        );
        let fair = phases::take_fair(self.id);
        if fair {
            let earned = advancements::grant(cx.host, cx.entity, REACH, &ADVANCEMENT);
            crate::common::souls_power::granted(cx.host, &earned, crate::bosses::ADVANCEMENTS);
            crate::common::souls_power::announce(cx.host, &earned, &ADVANCEMENT);
        } else {
            advancements::forget(ADVANCEMENT.key);
        }
    }
}

impl Boss for EnderDragon {
    fn tick(&mut self, cx: &mut Ctx<'_>) {
        if !self.loaded {
            self.load(cx);
        }
        let Some(health) = cx.living.health(&*cx.host) else {
            return;
        };
        let last = self.phase + 1 >= PHASES.len();
        // The last phase's death is the real one: the vanilla fight takes it from here.
        if health <= 0.0 && last {
            if !matches!(self.state, State::Dead) {
                self.die(cx);
            }
            return;
        }
        if matches!(self.state, State::Dead) {
            return;
        }
        guard::observe(self.id, health);
        guard::hold(self.id, !last);
        self.greet(cx);
        // A phase's bar is empty: the change begins. (A phase change already running is left
        // alone; so is one whose body was somehow emptied, which the guard has already held.)
        if !last
            && health <= guard::KEEP_ALIVE
            && !matches!(self.state, State::Transition(_))
        {
            self.begin_transition(cx, health);
        }
        let mut entering = None;
        if let State::Transition(transition) = &mut self.state
            && transition.tick(cx)
        {
            entering = Some(transition.entering());
        }
        if let Some(entering) = entering {
            self.phase = entering;
            self.state = State::Idle {
                cooldown: FIRST_COOLDOWN,
            };
            self.after_transition(cx);
        }
        if matches!(self.state, State::Transition(_)) {
            // Invulnerable and silent until it is done.
            return;
        }
        let phase = self.current_phase();
        self.scaling.tick(cx, phase.health_share);
        self.crystals_tick(cx);
        if let State::Idle { cooldown } = &mut self.state {
            *cooldown -= 1;
        }
        let expired = matches!(self.state, State::Idle { cooldown } if cooldown <= 0);
        if expired {
            // No abilities yet: it keeps its vanilla flight until the rest are built.
            let next = self.cooldown();
            self.state = State::Idle { cooldown: next };
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let State::Transition(transition) = &mut self.state {
            transition.clean_up(host);
        }
        self.clear_crystals(host);
        health::clear(self.id);
        guard::forget(self.id);
        phases::forget(self.id);
        self.cached = None;
        self.cache_in = 0;
        // Next time it loads, read its phase again.
        self.loaded = false;
    }
}
