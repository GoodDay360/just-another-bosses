//! The Wither's overhaul: a two-phase fight. Vanilla behaviour (skull volleys, the armored
//! half) keeps running between signature attacks.
//!
//! Below half health (both phases) it wears armor (`common::armor`), and sheds it if healed.
//!
//! A player its own blow kills is drunk down: `kill_heal_percent` of its maximum health, souls
//! streaming in (`common::kills`). Killing a mob heals nothing extra.
//!
//! The fight's health is `[boss] health_scale` (3 times vanilla); phase 1 gets 25% of it,
//! phase 2 the other 75%.
//!
//! **Phase 1, "Wither"**: looks like the vanilla Wither, with little health. Meant to feel
//! easy. Its signature attack:
//! - [`soul_meteor_barrage`]: giant soul skulls rain onto telegraphed spots around every
//!   player in the fight.
//!
//! **The false end**: phase 1 really dies: the vanilla death, its bar gone, no Nether Star, no
//! experience. Silence (`phase_2.delay_seconds`). In its last seconds the Wither rebuilds itself
//! where it fell, out of soul sand and skulls ([`rebirth`]). Then a roar: it rises with its
//! new name, its health bar refilling from empty, souls drawn in and a shockwave that throws
//! everyone back. It can't be hurt while it rises (`common::phases`).
//!
//! **Phase 2, "Wither: Devourer of Souls"**: the vanilla bar shows the new name (the API can't
//! recolour or hide a mob's own bar; `bar_color` adds a second one). Far more health. Its
//! attacks:
//! - the [`soul_meteor_barrage`] again, a little more often (`phase_2_attack_rate`);
//! - [`soul_blade`], below half health: a giant sword cleaves along marked strips, then shatters;
//! - [`soul_whirl`], below half health: it spins its sword around itself, inside a marked ring;
//! - [`soul_rend`], below half health (armored, arrows no longer hurt it) with a player close:
//!   a telegraphed lunge and crash, then an opening;
//! - [`soul_tether`], once, at 60% health: a shield and wither skeletons that heal it, bound
//!   to it by soul fire. It can't be hurt until they're dead; then it reels, open.
//! - [`soul_rift`], once, at 25% health: it panics and tears a rift open, can't be hurt until
//!   it's sealed, and feeds on what comes out of it; sealed, it reels.
//!
//! The rhythm of a phase with attacks (see "Design direction" in `CLAUDE.md`):
//! 1. **Idle**: vanilla Wither, until a random cooldown runs out (sometimes almost none: a
//!    chained follow-up, at most `max_chain` in a row).
//! 2. **Attack**: it channels a signature attack: its AI is paused, so no vanilla skulls pile
//!    on top and the attack is the one threat to read.
//! 3. **Recover**: the opening. It sags, smoking, for a moment: punish it.
//!
//! Its config file is `config/just_another_bosses/wither.toml`: `[boss]` for the whole fight,
//! `[phase_1]` and `[phase_2]`, then one section per attack.
use mod_api::{ExplosionCalculator, ExplosionInteraction, ExplosionSettings, ServerHost};

use std::sync::Arc;

use crate::common::advancements::{self, BossAdvancement};
use crate::common::armor::{self, Armor};
use crate::common::boss::{Attack, Boss, Ctx, Progress, lift};
use crate::common::cadence::{self, Cadence};
use crate::common::config;
use crate::common::cue::{Cue, Playing, layer};
use crate::common::fx;
use crate::common::health;
use crate::common::kills;
use crate::common::phases::{self, Bar, Phase, PhaseSpec, Rise};
use crate::common::rng::Rng;
use crate::common::souls::Souls;
use crate::common::speech;

mod rebirth;
mod soul_blade;
mod soul_meteor_barrage;
mod soul_rend;
mod soul_rift;
mod soul_tether;
mod soul_whirl;

pub const KIND: &str = "minecraft:wither";

/// Its config file's name: `config/just_another_bosses/wither.toml`.
pub const NAME: &str = "wither";

/// The name it speaks under while it keeps the entity's own.
const OWN_NAME: &str = "Wither";

/// On a Wither whose soul tether is over (`Wither::tether_done`).
const TETHER_DONE_TAG: &str = "just_another_bosses.soul_tether_done";
/// On a Wither whose soul rift was sealed (`Wither::rift_done`).
const RIFT_DONE_TAG: &str = "just_another_bosses.soul_rift_done";
/// What it cries as it tears the rift open (chat only): it panics.
const RIFT_LINE: &str = "I will not fall here! Open the Rift — I need more souls!";

/// Its phases, in order. Health grows phase by phase: the first should feel easy.
const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: "",
        bar_color: "none",
        health_percent: 25.0,
        delay_seconds: None,
        death_line: "The body breaks... but the souls inside it do not let go.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "You built me from soul sand and the skulls of the dead. Now every soul you used is awake, and hungry.",
        text_color: "dark_purple",
        size: 1.0,
    },
    PhaseSpec {
        key: "phase_2",
        name: "Wither: Devourer of Souls",
        bar_color: "none",
        health_percent: 75.0,
        delay_seconds: Some(19.0),
        death_line: "The souls... are free... at last...",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "Not Yet|You only broke the shell. Every soul in that sand still answers me.",
        text_color: "red",
        size: 1.5,
    },
];

/// Its config file's default text.
pub fn config_text() -> String {
    let mut text = String::from("# The Wither. Saved changes apply within a second.\n\n[boss]\n");
    text.push_str(health::CONFIG);
    text.push_str(cadence::CONFIG);
    text.push_str(armor::CONFIG);
    text.push_str(BOSS_CONFIG);
    for phase in &PHASES {
        text.push('\n');
        text.push_str(&phase.config());
    }
    text.push('\n');
    text.push_str(soul_meteor_barrage::CONFIG);
    text.push('\n');
    text.push_str(soul_rend::CONFIG);
    text.push('\n');
    text.push_str(soul_blade::CONFIG);
    text.push('\n');
    text.push_str(soul_whirl::CONFIG);
    text.push('\n');
    text.push_str(soul_tether::CONFIG);
    text.push('\n');
    text.push_str(soul_rift::CONFIG);
    text.push('\n');
    text.push_str(rebirth::CONFIG);
    text
}

/// The rest of its `[boss]` section, after the health lines every boss has.
const BOSS_CONFIG: &str = "\
# How much more often it attacks in phase 2, in percent (2.5: the cooldown is divided by 1.025).
phase_2_attack_rate = 2.5
# Longest seconds the Wither stays open after a signature attack (it varies, down to 40%
# shorter), and after its soul shield breaks. The barrage has its own.
recovery_seconds = 3
shield_break_recovery_seconds = 3
# Share of its maximum health (percent) it drinks back when its killing blow takes a player.
# Kills of anything else heal nothing extra.
kill_heal_percent = 25
";

/// Ticks from spawning (or rising) to the first signature attack.
const FIRST_COOLDOWN: i32 = 200;

/// Its entry in the mod's advancement tab (`common::advancements`).
pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "wither",
    title: "Devourer of Souls",
    description: "Set its stolen souls free",
    icon: "minecraft:nether_star",
    head: Some("minecraft:wither_skeleton_skull"),
    tier: advancements::Tier::MajorBoss,
    encounter: advancements::Encounter::Rite {
        // Top row first: three skulls over a T of soul sand.
        grid: [
            [Some("minecraft:wither_skeleton_skull"); 3],
            [Some("minecraft:soul_sand"); 3],
            [None, Some("minecraft:soul_sand"), None],
        ],
        note: &["Build it upright", "Set the skulls last"],
        offering: None,
    },
};

/// Its attacks, to choose between.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Move {
    Barrage,
    Blade,
    Whirl,
    Rend,
}
/// Ticks it steadies after breaking off a move it healed out of.
const BREAK_OFF: i32 = 20;
/// How much a recovery varies, as a share of `recovery_seconds`.
const RECOVERY_SPREAD: f64 = 0.4;
/// Each ability's signature (`common::cue`), played as it starts: what's coming, by ear.
/// EPIC and cinematic: layered horns, roars, thunder and steel, low and heavy.
/// Barrage: a war horn as the sky opens, then thunder rolling in.
const BARRAGE_CUE: Cue = &[
    layer(0, "item.goat_horn.sound.7", 0.7, 5.0),
    layer(0, "block.end_portal.spawn", 0.6, 2.5),
    layer(14, "entity.lightning_bolt.thunder", 0.5, 3.0),
];
/// Soul Blade: an ominous surge, steel ringing, the blade charging.
const BLADE_CUE: Cue = &[
    layer(0, "block.trial_spawner.ominous_activate", 0.7, 3.0),
    layer(4, "block.anvil.use", 0.5, 2.5),
    layer(8, "entity.warden.sonic_charge", 1.3, 2.5),
];
/// Soul Whirl: a low horn, then the wind winding up to a spin.
const WHIRL_CUE: Cue = &[
    layer(0, "item.goat_horn.sound.1", 0.9, 5.0),
    layer(4, "entity.breeze.charge", 0.5, 3.0),
    layer(10, "item.trident.riptide_3", 0.6, 3.0),
];
/// Soul Rend: a beast's roar over a heartbeat, gathering to spring.
const REND_CUE: Cue = &[
    layer(0, "entity.ravager.roar", 0.6, 4.0),
    layer(0, "entity.warden.heartbeat", 0.7, 4.0),
    layer(8, "entity.warden.sonic_charge", 0.8, 3.0),
];
/// Soul Tether: a summoning chant over a dark hum, answered by a tolling bell.
const TETHER_CUE: Cue = &[
    layer(0, "entity.evoker.prepare_summon", 0.5, 4.0),
    layer(0, "block.conduit.activate", 0.5, 3.0),
    layer(16, "block.bell.resonate", 0.5, 3.0),
    layer(24, "block.respawn_anchor.deplete", 0.5, 3.0),
];

/// Soul Rift: a panicked shriek as reality tears, the void groaning open beneath it.
const RIFT_CUE: Cue = &[
    layer(0, "entity.wither.hurt", 0.5, 4.0),
    layer(0, "entity.elder_guardian.curse", 0.5, 4.0),
    layer(6, "block.portal.trigger", 0.5, 4.0),
    layer(20, "block.end_portal.spawn", 0.5, 3.0),
];

/// How much less likely its last attack is picked again.
const REPEAT_WEIGHT: f64 = 0.4;
/// The farthest target (in blocks) the Wither starts an attack on, and the reach of its fight.
const REACH: f64 = 40.0;
/// A phase's rise: its length; the ticks its health bar takes to refill; the tick its
/// shockwave goes off.
const RISE: i32 = 60;
const REFILL: i32 = 40;
const SHOCKWAVE_AT: i32 = 44;
const SHOCKWAVE_RADIUS: f32 = 7.0;
const SHOCKWAVE_KNOCKBACK: f32 = 1.6;

/// The values `BOSS_CONFIG` holds, in ticks.
struct Settings {
    cadence: cadence::Settings,
    armor: armor::Settings,
    /// Phase 2's attack rate: its cooldown is divided by this.
    phase_2_rate: f64,
    recovery: i32,
    shield_break_recovery: i32,
    /// Share of its health it regains per player its own blow killed (`kill_heal_percent`).
    kill_heal: f32,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(NAME);
        let ticks = |name: &str, default: f64| {
            (values.ranged(&format!("boss.{name}"), default, 0.0, 600.0) * 20.0).round() as i32
        };
        Self {
            cadence: cadence::Settings::load(&values),
            armor: armor::Settings::load(&values),
            phase_2_rate: 1.0 + values.ranged("boss.phase_2_attack_rate", 2.5, 0.0, 1000.0) / 100.0,
            recovery: ticks("recovery_seconds", 3.0),
            shield_break_recovery: ticks("shield_break_recovery_seconds", 3.0),
            kill_heal: values.ranged("boss.kill_heal_percent", 25.0, 0.0, 100.0) as f32 / 100.0,
        }
    }
}

enum State {
    Idle {
        cooldown: i32,
    },
    Attacking(Box<dyn Attack>),
    Recovering {
        left: i32,
    },
    /// Rising into this phase.
    Rising {
        tick: i32,
    },
    /// Dead; its next phase is on its way (or the fight is over).
    Dead,
}

pub struct Wither {
    id: u32,
    rng: Rng,
    state: State,
    /// The phase index (0 is phase 1). Read from the entity on the first tick.
    phase: usize,
    /// The first tick is still to come: restore the saved phase, clear a saved AI pause.
    loaded: bool,
    /// Its damage scale, from the phase and the players in the fight (`common::health`).
    scaling: health::Scaling,
    /// The mod's own boss bar, in phases that have one.
    bar: Bar,
    /// Phase 2's soul tether ran to the end (killed every skeleton): it doesn't come again.
    /// Kept in a tag, so a reload mid-tether runs it again but one after doesn't.
    tether_done: bool,
    /// Phase 2's soul rift, while it's open, and whether it was sealed (a tag, as the tether's).
    rift: Option<soul_rift::SoulRift>,
    rift_done: bool,
    rift_at: f32,
    /// Ticks to setting its phase's size again (0: at once).
    size_in: i32,
    /// Its rhythm between attacks.
    cadence: Cadence,
    /// The armor it wears below half health.
    armor: Armor,
    /// Its soul drain: souls streaming in from what it hurts, spiralling in as it heals.
    souls: Souls,
    /// Its last attack, made less likely next.
    last_move: Option<Move>,
    /// Who its last attack went after, made less likely next.
    last_focus: Option<u32>,
    /// The signature tune of the ability it just started, while it plays.
    cue: Option<Playing>,
    /// Ticks until the barrage can be called again.
    barrage_in: i32,
    /// The current phase's settings and the soul tether's mark, and ticks to reading them
    /// again (`current_phase`).
    cached: Option<(usize, Arc<Phase>)>,
    tether_at: f32,
    cache_in: i32,
    /// Whether we paused its AI. Starts true, so the first tick clears a pause that was saved
    /// with the entity (a crash mid-attack).
    paused: bool,
}

impl Wither {
    pub fn new(id: u32) -> Self {
        Self {
            id,
            rng: Rng::new(id as u64),
            state: State::Idle {
                cooldown: FIRST_COOLDOWN,
            },
            phase: 0,
            loaded: false,
            scaling: health::Scaling::new(NAME, REACH),
            bar: Bar::default(),
            tether_done: false,
            rift: None,
            rift_done: false,
            rift_at: 0.0,
            size_in: 0,
            cadence: Cadence::default(),
            armor: Armor::default(),
            souls: Souls::default(),
            last_move: None,
            last_focus: None,
            cue: None,
            barrage_in: 0,
            cached: None,
            tether_at: 0.0,
            cache_in: 0,
            paused: true,
        }
    }

    fn phase(&self) -> Phase {
        phases::load_all(&PHASES, NAME).swap_remove(self.phase.min(PHASES.len() - 1))
    }

    /// Players its blows killed since the last tick: it drinks `kill_heal_percent` of its
    /// health back for each, up to its maximum. The souls it gains stream in and play on their
    /// own (`common::souls`, fed by the heal hook).
    fn drink(&mut self, cx: &mut Ctx<'_>, killed: u32) {
        let share = Settings::load().kill_heal;
        if share <= 0.0 {
            return;
        }
        let (health, max) = {
            let host = &*cx.host;
            (cx.living.health(host), cx.living.max_health(host))
        };
        let (Some(health), Some(max)) = (health, max) else {
            return;
        };
        // Never past the maximum: several kills at once, or a kill while already high.
        let gain = (max * share * killed as f32).min((max - health).max(0.0));
        if gain > 0.0 {
            cx.living.heal(cx.host, gain);
        }
    }

    /// Phase 2's soul tether, when its health has fallen to the mark and it hasn't run yet.
    fn tether_due(&self, cx: &Ctx<'_>) -> bool {
        let at = self.tether_at;
        self.phase == 1 && !self.tether_done && at > 0.0 && cx.health_fraction() <= at
    }

    /// Phase 2's soul rift, when its health has fallen to the mark and it hasn't run yet.
    fn rift_due(&self, cx: &Ctx<'_>) -> bool {
        let at = self.rift_at;
        self.phase == 1
            && !self.rift_done
            && self.rift.is_none()
            && at > 0.0
            && cx.health_fraction() <= at
    }

    /// The current phase's settings, read from the config file once a second (or when the
    /// phase changes) rather than every tick. Call once per tick.
    fn current_phase(&mut self) -> Arc<Phase> {
        self.cache_in -= 1;
        match &self.cached {
            Some((index, phase)) if *index == self.phase && self.cache_in > 0 => phase.clone(),
            _ => {
                let phase = Arc::new(self.phase());
                self.cached = Some((self.phase, phase.clone()));
                self.cache_in = 20;
                self.tether_at = soul_tether::Settings::load().at_health;
                self.rift_at = soul_rift::Settings::load().at_health;
                phase
            }
        }
    }

    /// The next attack of the current phase, or None when it has nothing to aim at. In phase 2,
    /// below half health with a player close, it often closes in with Soul Rend instead.
    fn choose_attack(&mut self, cx: &mut Ctx<'_>) -> Option<Box<dyn Attack>> {
        // What it can use now, by weight. In phase 2 below half health (checked at every pick:
        // healed above it, it goes back to the barrage) the close-range moves join in.
        let health = cx.health_fraction();
        let rend = soul_rend::Settings::load();
        let blade = soul_blade::Settings::load();
        let whirl = soul_whirl::Settings::load();
        let barrage = config::current(NAME).ranged("soul_meteor_barrage.weight", 1.0, 0.0, 100.0);
        let armored = |below: f32| self.phase == 1 && below > 0.0 && health <= below;
        let mut options = Vec::new();
        if self.barrage_in <= 0 {
            options.push((Move::Barrage, barrage));
        }
        if armored(blade.below_health) {
            options.push((Move::Blade, blade.weight));
        }
        if armored(whirl.below_health) {
            options.push((Move::Whirl, whirl.weight));
        }
        if armored(rend.below_health) {
            options.push((Move::Rend, rend.weight));
        }
        // Less likely to repeat itself.
        for (choice, weight) in &mut options {
            if Some(*choice) == self.last_move {
                *weight *= REPEAT_WEIGHT;
            }
        }
        // Who it goes after this time: it turns from one to another.
        let focus = cx
            .pick_target(&mut self.rng, REACH, self.last_focus)
            .map(|e| e.id());
        if focus.is_some() {
            self.last_focus = focus;
        }
        // Tried in drawn order; one that can't start (nobody in range) passes to the next.
        while !options.is_empty() {
            let total: f64 = options.iter().map(|(_, w)| w).sum();
            let mut pick = self.rng.unit() * total;
            let index = options
                .iter()
                .position(|(_, w)| {
                    pick -= w;
                    pick < 0.0
                })
                .unwrap_or(options.len() - 1);
            let (choice, _) = options.remove(index);
            let attack: Option<Box<dyn Attack>> = match choice {
                Move::Rend => soul_rend::SoulRend::start(cx, &mut self.rng, focus)
                    .map(|a| Box::new(a) as Box<dyn Attack>),
                Move::Blade => soul_blade::SoulBlade::start(cx, &mut self.rng, focus)
                    .map(|a| Box::new(a) as Box<dyn Attack>),
                Move::Whirl => soul_whirl::SoulWhirl::start(cx, &mut self.rng, focus)
                    .map(|a| Box::new(a) as Box<dyn Attack>),
                Move::Barrage => {
                    // Every player in the fight; with none, whatever the Wither is after.
                    let targets: Vec<[f64; 3]> = cx
                        .victims(REACH)
                        .into_iter()
                        .filter_map(|entity| entity.position(&*cx.host))
                        .collect();
                    (!targets.is_empty()).then(|| {
                        Box::new(soul_meteor_barrage::SoulMeteorBarrage::start(
                            cx,
                            &mut self.rng,
                            &targets,
                        )) as Box<dyn Attack>
                    })
                }
            };
            if attack.is_some() {
                self.last_move = Some(choice);
                self.cue = Some(Playing::new(match choice {
                    Move::Barrage => BARRAGE_CUE,
                    Move::Blade => BLADE_CUE,
                    Move::Whirl => WHIRL_CUE,
                    Move::Rend => REND_CUE,
                }));
                return attack;
            }
        }
        None
    }

    /// Whether its current move is one only allowed below a share of its health, and it has
    /// healed back above that.
    fn healed_past(&self, cx: &Ctx<'_>) -> bool {
        let below = match self.last_move {
            Some(Move::Blade) => soul_blade::Settings::load().below_health,
            Some(Move::Whirl) => soul_whirl::Settings::load().below_health,
            Some(Move::Rend) => soul_rend::Settings::load().below_health,
            _ => return false,
        };
        cx.health_fraction() > below
    }

    /// Ticks to its next attack (`common::cadence`); phase 2's full waits are a little
    /// shorter.
    fn cooldown(&mut self) -> i32 {
        let settings = Settings::load();
        let rate = if self.phase == 1 {
            settings.phase_2_rate
        } else {
            1.0
        };
        self.cadence.next(&mut self.rng, &settings.cadence, rate)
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

    /// The first tick: pick up the phase saved on the entity (a reload mid-fight, or a phase
    /// that just rose).
    fn load(&mut self, cx: &mut Ctx<'_>) {
        self.loaded = true;
        self.tether_done = cx
            .entity
            .tags(&*cx.host)
            .is_some_and(|tags| tags.iter().any(|tag| tag == TETHER_DONE_TAG));
        self.rift_done = cx
            .entity
            .tags(&*cx.host)
            .is_some_and(|tags| tags.iter().any(|tag| tag == RIFT_DONE_TAG));
        if let Some(saved) = phases::saved_phase(&*cx.host, cx.entity) {
            self.phase = saved.min(PHASES.len() - 1);
        } else {
            // Just summoned: its greeting, once (the tag keeps a reload from greeting again).
            let phase = self.phase();
            speech::say(
                cx.host,
                cx.entity,
                REACH,
                phase.speaker(OWN_NAME),
                &phase.rise_line,
                &phase.text_color,
            );
            phases::mark_phase(cx.host, cx.entity, 0);
        }
        if phases::take_rising(cx.host, cx.entity) {
            // Its health starts empty and refills as it rises.
            cx.living.set_health(cx.host, 1.0);
            self.state = State::Rising { tick: 0 };
        } else if self.phase > 0 {
            self.state = State::Idle {
                cooldown: FIRST_COOLDOWN / 2,
            };
        }
    }

    /// It died: its last words. When `rises`, its next phase comes after a silence, where it
    /// fell; otherwise the fight is over.
    fn die(&mut self, cx: &mut Ctx<'_>, rises: bool) {
        if let State::Attacking(attack) = &mut self.state {
            attack.clean_up(cx.host);
        }
        if let Some(mut rift) = self.rift.take() {
            rift.clean_up(cx.host);
        }
        self.state = State::Dead;
        self.bar.remove(cx.host);
        health::clear(self.id);
        let phase = self.phase();
        speech::say(
            cx.host,
            cx.entity,
            REACH,
            phase.speaker(OWN_NAME),
            &phase.death_line,
            &phase.text_color,
        );
        let next = self.phase + 1;
        // Its last body breaks apart: the stars it kept implode, then scatter.
        if !rises || next >= PHASES.len() {
            crate::bosses::session_d::effects::start_look(
                cx,
                crate::bosses::session_d::effects::DeathLook {
                    display: "minecraft:nether_star",
                    glow: 0xcc99ff,
                    particle: crate::bosses::session_d::profile::P::Soul,
                    burst: crate::bosses::session_d::profile::P::Explosion,
                    sound: "minecraft:entity.wither.death",
                    pieces: 24,
                },
            );
        }
        // Beaten for good: the last phase, a fair death. Everyone who hurt it earns its
        // advancement, and those near its fall too.
        let fair = phases::take_fair(self.id);
        if fair && next >= PHASES.len() {
            let earned = advancements::grant(cx.host, cx.entity, REACH, &ADVANCEMENT);
            crate::common::souls_power::granted(cx.host, &earned, crate::bosses::ADVANCEMENTS);
            crate::common::souls_power::announce(cx.host, &earned, &ADVANCEMENT);
        } else if !fair {
            advancements::forget(ADVANCEMENT.key);
        }
        if rises
            && next < PHASES.len()
            && let Some(at) = cx.position()
        {
            let next = PHASES[next].load(NAME);
            let speaker = next.speaker(OWN_NAME).to_owned();
            phases::schedule(Rise {
                dimension: cx.dimension.to_owned(),
                kind: KIND,
                at,
                phase: self.phase + 1,
                delay: next.delay,
                title: next.rise_title,
                subtitle: next.rise_subtitle,
                color: next.text_color,
                reach: REACH,
                titled: false,
                speaker,
                line: next.rise_line,
                spoke: false,
                prelude: Some(Box::new(rebirth::Rebirth::new())),
            });
        }
    }
}

impl Boss for Wither {
    fn tick(&mut self, cx: &mut Ctx<'_>) {
        if !self.loaded {
            self.load(cx);
        }
        // A death into the next phase, or the real end (the last phase, `/kill`).
        let rises = phases::take_died(self.id);
        let dead = cx
            .living
            .health(&*cx.host)
            .is_some_and(|health| health <= 0.0);
        if (rises || dead) && !matches!(self.state, State::Dead) {
            self.die(cx, rises);
        }
        if matches!(self.state, State::Dead) {
            return;
        }
        // Players its blows killed since the last tick: it drinks the share back.
        let killed = kills::take(self.id);
        if killed > 0 {
            self.drink(cx, killed);
        }
        let rising = matches!(self.state, State::Rising { .. });
        // While a next phase is left, its death brings it (not mid-rise: it can't be hurt).
        phases::guard(self.id, self.phase + 1 < PHASES.len() && !rising);

        let phase = self.current_phase();
        let shielded = matches!(&self.state, State::Attacking(attack) if attack.shields());
        if rising || shielded || self.rift.is_some() {
            health::set_invulnerable(self.id);
            // Hits count again as soon as it's over.
            self.scaling.refresh();
        } else {
            self.scaling.tick(cx, phase.health_share);
        }

        self.barrage_in -= 1;
        let state = std::mem::replace(&mut self.state, State::Dead);
        self.state = match state {
            State::Attacking(mut attack) if self.healed_past(cx) => {
                // Healed back above the mark its move needs (it regenerates, and its skulls heal
                // it): it breaks off, the sword gone, and steadies for a moment.
                attack.clean_up(cx.host);
                if let Some(eyes) = cx.eyes() {
                    fx::sound(
                        cx.host,
                        cx.level,
                        "minecraft:entity.wither.ambient",
                        eyes,
                        2.0,
                        1.2,
                    );
                }
                State::Recovering { left: BREAK_OFF }
            }
            State::Attacking(mut attack) => {
                self.set_paused(cx.host, true);
                if attack.tick(cx, &mut self.rng) == Progress::Done {
                    let settings = Settings::load();
                    // Soul Rend leaves no opening: straight on to the next attack's wait.
                    let rested = self.last_move == Some(Move::Rend) && !attack.shields();
                    if !rested {
                        exhausted(cx, true);
                    }
                    let left = if attack.shields() {
                        // The soul tether broke: it reels longer, and won't call them again.
                        self.tether_done = true;
                        cx.entity.add_tag(cx.host, TETHER_DONE_TAG);
                        settings.shield_break_recovery
                    } else {
                        // The barrage leaves only a short opening (its own setting, give or
                        // take); the rest at most `recovery_seconds`, often less.
                        let barrage = self.last_move == Some(Move::Barrage);
                        let spread = if barrage {
                            self.rng.range(1.0 - RECOVERY_SPREAD, 1.0 + RECOVERY_SPREAD)
                        } else {
                            self.rng.range(1.0 - RECOVERY_SPREAD, 1.0)
                        };
                        let base = if barrage {
                            config::current(NAME).ranged(
                                "soul_meteor_barrage.recovery_seconds",
                                1.2,
                                0.0,
                                60.0,
                            ) * 20.0
                        } else {
                            settings.recovery as f64
                        };
                        (base * spread).round() as i32
                    };
                    if self.last_move == Some(Move::Barrage) {
                        // Its big move rests longer than the rest (`min_interval_seconds`).
                        let interval = config::current(NAME).ranged(
                            "soul_meteor_barrage.min_interval_seconds",
                            14.0,
                            0.0,
                            600.0,
                        );
                        self.barrage_in = (interval * 20.0 * self.rng.range(0.75, 1.25)) as i32;
                    }
                    if rested {
                        State::Idle {
                            cooldown: self.cooldown(),
                        }
                    } else {
                        State::Recovering { left }
                    }
                } else {
                    State::Attacking(attack)
                }
            }
            State::Rising { tick } => {
                self.set_paused(cx.host, true);
                rise(cx, tick, &phase);
                if tick + 1 >= RISE {
                    // Hits count again from the next tick.
                    self.scaling.refresh();
                    State::Idle {
                        cooldown: FIRST_COOLDOWN / 2,
                    }
                } else {
                    State::Rising { tick: tick + 1 }
                }
            }
            State::Recovering { left } => {
                self.set_paused(cx.host, true);
                exhausted(cx, false);
                if left <= 0 {
                    State::Idle {
                        cooldown: self.cooldown(),
                    }
                } else {
                    State::Recovering { left: left - 1 }
                }
            }
            State::Idle { cooldown } => {
                self.set_paused(cx.host, false);
                if self.rift.is_some() {
                    // The rift is open: no attacks, it hunts what comes out instead.
                    State::Idle { cooldown }
                } else if self.tether_due(cx) {
                    // Not a move that breaks off when it heals (it heals it).
                    self.last_move = None;
                    self.cue = Some(Playing::new(TETHER_CUE));
                    State::Attacking(Box::new(soul_tether::SoulTether::start(cx, &mut self.rng)))
                } else if self.rift_due(cx) {
                    let players = cx.fighter_entities(REACH).len();
                    if let Some(rift) = soul_rift::SoulRift::start(cx, &mut self.rng, players) {
                        let cost = soul_rift::Settings::load().cost;
                        crate::common::souls::spend(cx, cost);
                        speech::say(
                            cx.host,
                            cx.entity,
                            REACH,
                            phase.speaker(OWN_NAME),
                            RIFT_LINE,
                            &phase.text_color,
                        );
                        self.cue = Some(Playing::new(RIFT_CUE));
                        self.last_move = None;
                        self.rift = Some(rift);
                    }
                    State::Idle { cooldown }
                } else if cooldown > 0 {
                    State::Idle {
                        cooldown: cooldown - 1,
                    }
                } else if let Some(attack) = self.choose_attack(cx) {
                    State::Attacking(attack)
                } else {
                    State::Idle { cooldown: 20 }
                }
            }
            State::Dead => State::Dead,
        };
        if let Some(mut rift) = self.rift.take() {
            let outcome = rift.tick(cx, &mut self.rng);
            if outcome == soul_rift::Outcome::Open {
                self.rift = Some(rift);
            } else {
                // Closed: it won't open another. Sealed by the players, it reels.
                self.rift_done = true;
                cx.entity.add_tag(cx.host, RIFT_DONE_TAG);
                // Back to the players: drop the mob it was eating, turn on one of them.
                if let Some(mob) = cx.host.mob(cx.entity) {
                    mob.set_target(cx.host, None);
                }
                self.last_focus = cx
                    .pick_target(&mut self.rng, REACH, None)
                    .map(|e| e.id())
                    .or(self.last_focus);
                if outcome == soul_rift::Outcome::Sealed {
                    exhausted(cx, true);
                    self.state = State::Recovering {
                        left: soul_rift::Settings::load().stun,
                    };
                }
            }
        }
        self.bar.tick(cx, &phase);
        self.souls.tick(cx);
        if let Some(mut cue) = self.cue.take()
            && let Some(eyes) = cx.eyes()
            && cue.tick(cx.host, cx.level, eyes)
        {
            self.cue = Some(cue);
        }
        // Armor below half health, every few ticks (not while it rises: its health refills).
        if self.size_in % 5 == 0 && !matches!(self.state, State::Rising { .. } | State::Dead) {
            let settings = Settings::load();
            self.armor.tick(cx, &settings.armor);
        }
        // Its size, set again every second (it's never saved, and the file may change).
        self.size_in -= 1;
        if self.size_in <= 0 {
            self.size_in = 20;
            phases::apply_size(cx.host, cx.living, &phase);
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        let state = std::mem::replace(
            &mut self.state,
            State::Idle {
                cooldown: FIRST_COOLDOWN,
            },
        );
        if let State::Attacking(mut attack) = state {
            attack.clean_up(host);
        }
        if let Some(mut rift) = self.rift.take() {
            rift.clean_up(host);
        }
        self.bar.remove(host);
        health::clear(self.id);
        phases::forget(self.id);
        phases::clear_size(host, self.id);
        self.armor.clear(host, self.id);
        self.souls.clear(self.id);
        kills::forget(self.id);
        self.size_in = 0;
        // The pause is saved with the entity: undo it while the entity can still be reached.
        self.set_paused(host, false);
        // Next time it loads, read its phase again.
        self.loaded = false;
    }
}

/// The opening after an attack: it sags, smoking. `start` plays the sound once.
fn exhausted(cx: &mut Ctx<'_>, start: bool) {
    let (Some(particles), Some(at)) = (fx::particles(), cx.eyes()) else {
        return;
    };
    if start {
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.wither.ambient",
            at,
            3.0,
            0.35,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:block.fire.extinguish",
            at,
            2.0,
            0.6,
        );
    }
    fx::burst(
        cx.host,
        cx.level,
        particles.large_smoke,
        at,
        [0.6, 0.3, 0.6],
        0.01,
        2,
    );
    fx::burst(
        cx.host,
        cx.level,
        particles.smoke,
        lift(at, 0.4),
        [0.8, 0.2, 0.8],
        0.02,
        3,
    );
}

/// One tick of the rise into `phase`: a roar and its new name, its health refilling from
/// empty, souls drawn in, then a shockwave.
fn rise(cx: &mut Ctx<'_>, tick: i32, phase: &Phase) {
    let (Some(particles), Some(at)) = (fx::particles(), cx.eyes()) else {
        return;
    };
    if tick == 0 {
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.wither.spawn",
            at,
            5.0,
            0.8,
        );
        fx::burst(cx.host, cx.level, particles.soul, at, [1.5; 3], 0.1, 60);
        fx::burst(
            cx.host,
            cx.level,
            particles.large_smoke,
            at,
            [1.0; 3],
            0.05,
            30,
        );
        // Its line was said as the rebirth began (`phases::Rise`).
        phases::apply_name(cx.host, cx.entity, phase);
    }
    // The health bar refills from empty.
    if tick <= REFILL {
        let max = cx.living.max_health(&*cx.host).unwrap_or(300.0);
        let health = max * (tick as f32 / REFILL as f32).max(1.0 / max);
        cx.living.set_health(cx.host, health);
    }
    if tick < SHOCKWAVE_AT {
        // Souls drawn in on a shrinking ring.
        let r = 6.0 * (1.0 - tick as f64 / SHOCKWAVE_AT as f64) + 0.5;
        let ring = fx::ring(at, r, 14, tick as f64 * 0.3);
        fx::points(cx.host, cx.level, particles.soul, &ring);
        fx::burst(
            cx.host,
            cx.level,
            particles.sculk_soul,
            at,
            [0.5; 3],
            0.01,
            2,
        );
    } else if tick == SHOCKWAVE_AT {
        // A push, not a hit: no damage, no blocks broken.
        let calculator = ExplosionCalculator {
            explodes_blocks: false,
            damages_entities: false,
            knockback_multiplier: Some(SHOCKWAVE_KNOCKBACK),
            immune_blocks: None,
        };
        let blast = ExplosionSettings {
            calculator: Some(calculator),
            ..ExplosionSettings::default()
        };
        let interaction = ExplosionInteraction::None;
        let source = Some(cx.entity);
        let _ = cx.level.explode(
            cx.host,
            source,
            at,
            SHOCKWAVE_RADIUS,
            false,
            interaction,
            blast,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.warden.sonic_boom",
            at,
            4.0,
            0.7,
        );
    } else {
        // The wave rolls outward.
        let r = 1.5 + (tick - SHOCKWAVE_AT) as f64 * 1.2;
        let ring = fx::ring(lift(at, -1.0), r, 32, 0.0);
        fx::points(cx.host, cx.level, particles.soul_fire_flame, &ring);
    }
}
