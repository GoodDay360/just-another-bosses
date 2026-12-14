//! The Warden's overhaul. Phase 1 fights with its vanilla AI (sonic boom, melee); killed, it
//! falls for real and phase 2 rises after a silence: larger, with its own bar, and hungry.
//!
//! On rising, phase 2 roars: the sculk answers, and Wardens tear out of the ground around it.
//! Below 60% health it can drink those Wardens — a 1–5 s wind-up, then it kills each one nearby
//! and heals a quarter of its maximum health for every soul taken.
//!
//! It cannot be cheesed from inside blocks: every other tick it breaks any solid block its body
//! is inside (`break_blocks`), and `living_incoming_damage` refuses suffocation meanwhile. A
//! wall it merely leans against stays: only a block its hitbox overlaps is broken.
use std::sync::Arc;

use mod_api::{
    AttributeModifier, AttributeOperation, HostBlockStates, Identifier, ModifierLifetime,
    ServerHost, Tag,
};

use crate::common::advancements::{self, BossAdvancement};
use crate::common::boss::{Attack, Boss, Ctx, Progress, distance};
use crate::common::cadence::{self, Cadence};
use crate::common::config;
use crate::common::fx;
use crate::common::health;
use crate::common::minis;
use crate::common::phases::{self, Bar, Phase, PhaseSpec, Rise};
use crate::common::rng::Rng;
use crate::common::souls;
use crate::common::speech;

mod rebirth;
mod sonic_wave;

pub const KIND: &str = "minecraft:warden";

/// Its config file's name: `config/just_another_bosses/warden.toml`.
pub const NAME: &str = "warden";

const OWN_NAME: &str = "Warden";
const REACH: f64 = 40.0;
/// Ticks after it settles into a phase before its first wave.
const FIRST_COOLDOWN: i32 = 60;
/// The opening after a wave: long enough to punish it.
const RECOVERY: i32 = 40;
/// The fight's health, in times vanilla's. Its armor carries the early fight, then breaks off
/// at 60% health in either phase; 1.5 keeps the hunt from dragging.
const FIGHT_SCALE: f64 = 1.5;

/// Phase 1 is the easy half; phase 2 is the real fight, and larger.
const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: "Warden",
        bar_color: "blue",
        health_percent: 25.0,
        delay_seconds: None,
        death_line: "",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "",
        text_color: "dark_aqua",
        size: 1.0,
    },
    PhaseSpec {
        key: "phase_2",
        name: "Warden, Keeper of the Deep",
        bar_color: "purple",
        health_percent: 75.0,
        delay_seconds: Some(6.0),
        death_line: "The dark is quiet again.",
        rise_title: "The Shell Breaks",
        rise_subtitle: "",
        rise_line: "You broke the shell. Now the dark beneath it is awake.",
        text_color: "dark_purple",
        size: 1.5,
    },
];

/// Its entry in the mod's advancement tab (`common::advancements`).
pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "warden",
    title: "Keeper of the Deep",
    description: "End the Warden's watch in the deep dark",
    icon: "minecraft:echo_shard",
    head: None,
    tier: advancements::Tier::MajorBoss,
    encounter: advancements::Encounter::Lingering(
        "The Corrupted lingers where the deep dark listens",
    ),
};

/// The rise: its length, the ticks its health takes to refill, and the tick its shockwave goes
/// off.
const RISE: i32 = 60;
/// Ticks between the tethers' heals (one second).
const TETHER_HEAL: i32 = 20;
/// Ticks between the tethers' strands (a quarter second).
const TETHER_PULSE: i32 = 5;
/// Ticks between the tethers' sounds.
const TETHER_SOUND: i32 = 40;
const SHOCKWAVE_AT: i32 = 44;
/// Ticks between checks for blocks inside its body.
const BREAK_EVERY: i32 = 2;
/// How far inside the hitbox a block must be: one the Warden only leans against stays.
const BREAK_INSET: f64 = 1.0 / 64.0;
/// Where the summoned Wardens rise, how many at least, and when they tear out.
const SUMMON_RADIUS: f64 = 6.0;
const EMERGE_AT: i32 = 30;
const FADE_AT: i32 = 50;
const SUMMON_END: i32 = 60;
/// How far away a Warden can be drunk from.
const ABSORB_REACH: f64 = 24.0;
/// A summoned Warden is a mini: this much of the Warden's health and armor, and this size.
const MINI_HEALTH_SHARE: f64 = 0.15;
const MINI_ARMOR_SHARE: f64 = 0.25;
const MINI_SCALE: f64 = 0.65;

/// Its config file's default text.
pub fn config_text() -> String {
    let mut text = String::from("# The Warden. Saved changes apply within a second.\n\n[boss]\n");
    text.push_str(&health::config(FIGHT_SCALE));
    text.push_str(&cadence::CONFIG);
    text.push_str(
        "# Phase 2: the share of its maximum health its summoned mini Wardens heal it\n\
         # each second while they tether to it.\n\
         tether_heal_percent = 7.5\n",
    );
    for phase in &PHASES {
        text.push('\n');
        text.push_str(&phase.config());
    }
    text.push_str("\n[sonic_wave]\n");
    text.push_str(sonic_wave::CONFIG);
    text
}

/// The NBT of a summoned Warden: tagged as the mod's helper, and persistent so it never digs
/// away while it fights.
fn helper_nbt() -> Option<mod_api::Compound> {
    let Tag::Compound(nbt) = fx::compound(vec![
        ("Tags", Tag::List(vec![fx::string(crate::FX_TAG)])),
        ("PersistenceRequired", Tag::Byte(1)),
        ("Glowing", Tag::Byte(1)),
        ("Brain", fx::warden_dig_cooldown()),
    ]) else {
        return None;
    };
    Some(nbt)
}

enum State {
    /// Fighting; after `cooldown` ticks it may begin its wave.
    Idle {
        cooldown: i32,
    },
    /// The Resonant Wave is running.
    Attacking(Box<dyn Attack>),
    /// The opening after a wave: it stands still, and can't act.
    Recovering {
        left: i32,
    },
    /// Rising into this phase: its health refills and it can't be hurt.
    Rising {
        tick: i32,
    },
    Dead,
}

/// The roar's answer: Wardens tearing out of the ground around it.
struct Summon {
    tick: i32,
    spots: Vec<[f64; 3]>,
}

/// Drinking the Wardens it summoned: the wind-up, then their souls.
struct Absorb {
    left: i32,
    targets: Vec<u32>,
}

/// Phase 2's opening: the summoned mini Wardens tethered to it, healing it.
struct Tether {
    heal_in: i32,
    pulse: i32,
    sound_in: i32,
}

/// The `[boss]` values the Warden's rhythm needs.
struct Settings {
    cadence: cadence::Settings,
    /// Phase 2: the share of its maximum health the tethers heal each second.
    tether_heal: f32,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(NAME);
        Self {
            cadence: cadence::Settings::load(&values),
            tether_heal: (values.ranged("boss.tether_heal_percent", 7.5, 0.0, 100.0) / 100.0)
                as f32,
        }
    }
}

pub struct Warden {
    id: u32,
    rng: Rng,
    state: State,
    settings: Settings,
    cadence: Cadence,
    /// Its damage scale, from the phase and the players in the fight (`common::health`).
    scaling: health::Scaling,
    /// The mod's own bar.
    bar: Bar,
    /// Its vanilla armor broke off at 60% health (once per phase).
    armor_off: bool,
    /// The first tick is still to come: restore the saved phase.
    loaded: bool,
    phase: usize,
    /// The current phase's settings, and ticks to reading them again.
    cached: Option<(usize, Arc<Phase>)>,
    cache_in: i32,
    /// Ticks to setting its phase's size again.
    size_in: i32,
    /// Ticks to the next check for blocks inside its body.
    break_in: i32,
    /// Whether we paused its AI (a rise, a summon, an absorb).
    paused: bool,
    /// Phase 2's summon happened (this session).
    summoned: bool,
    /// Phase 2's opening is over: the tether drank its fill or was broken.
    opened: bool,
    tether: Option<Tether>,
    summon: Option<Summon>,
    /// Block displays of the summon, and the Wardens it brought.
    displays: Vec<u32>,
    summons: Vec<u32>,
    absorb: Option<Absorb>,
    /// Ticks until it may try to absorb again.
    absorb_in: i32,
}

impl Warden {
    pub fn new(id: u32) -> Self {
        Self {
            id,
            rng: Rng::new(id as u64),
            state: State::Idle {
                cooldown: FIRST_COOLDOWN,
            },
            settings: Settings::load(),
            cadence: Cadence::default(),
            scaling: health::Scaling::with_scale(NAME, REACH, FIGHT_SCALE),
            bar: Bar::default(),
            armor_off: false,
            loaded: false,
            phase: 0,
            cached: None,
            cache_in: 0,
            size_in: 0,
            break_in: 0,
            paused: false,
            summoned: false,
            opened: false,
            tether: None,
            summon: None,
            displays: Vec::new(),
            summons: Vec::new(),
            absorb: None,
            absorb_in: 0,
        }
    }

    fn current_phase(&mut self) -> Arc<Phase> {
        self.cache_in -= 1;
        match &self.cached {
            Some((index, phase)) if *index == self.phase && self.cache_in > 0 => phase.clone(),
            _ => {
                let phase = Arc::new(
                    phases::load_all(&PHASES, NAME).swap_remove(self.phase.min(PHASES.len() - 1)),
                );
                self.cached = Some((self.phase, phase.clone()));
                self.cache_in = 20;
                phase
            }
        }
    }

    /// The first tick: pick up the phase saved on the entity (a reload, or a phase that just
    /// rose), and whether it is still rising.
    fn load(&mut self, cx: &mut Ctx<'_>) {
        self.loaded = true;
        // The Warden digs itself away when it has been calm: a boss never may.
        self.make_persistent(cx);
        if let Some(saved) = phases::saved_phase(&*cx.host, cx.entity) {
            self.phase = saved.min(PHASES.len() - 1);
        } else {
            phases::mark_phase(cx.host, cx.entity, 0);
        }
        if phases::take_rising(cx.host, cx.entity) {
            cx.living.set_health(cx.host, 1.0);
            self.state = State::Rising { tick: 0 };
            self.set_paused(cx.host, true);
        }
    }

    /// Keeps it from digging away: a persistent Warden has its dig cooldown set every tick
    /// (`Warden.tick`), so the calm Dig activity never runs.
    fn make_persistent(&mut self, cx: &mut Ctx<'_>) {
        cx.entity.merge_nbt(cx.host, fx::persistent());
    }

    /// Ticks to the next wave, from the rhythm in `[boss]`.
    fn next_cooldown(&mut self) -> i32 {
        self.cadence
            .next(&mut self.rng, &self.settings.cadence, 1.0)
    }

    /// Phase 2's opening: the summoned mini Wardens stay tethered to it, healing it while it
    /// can neither move nor fight.
    fn tick_tether(&mut self, cx: &mut Ctx<'_>) {
        let Some(mut tether) = self.tether.take() else {
            return;
        };
        let mut alive: Vec<(u32, [f64; 3])> = Vec::new();
        for &id in &self.summons {
            let Some(entity) = cx.host.entity(id) else {
                continue;
            };
            let living = cx
                .host
                .living(entity)
                .and_then(|living| living.health(&*cx.host))
                .is_some_and(|health| health > 0.0);
            if !living {
                continue;
            }
            let Some(pos) = entity
                .eye_position(&*cx.host)
                .or_else(|| entity.position(&*cx.host))
            else {
                continue;
            };
            alive.push((id, pos));
        }
        if alive.is_empty() {
            // The players broke the tether: from here it can be hurt, and it fights.
            self.finish_tether(cx, false);
            return;
        }
        // A strand of souls from each mini into it.
        tether.pulse -= 1;
        if tether.pulse <= 0 {
            tether.pulse = TETHER_PULSE;
            if let (Some(particles), Some(to)) = (fx::particles(), cx.eyes()) {
                for (_, from) in &alive {
                    let strand = fx::line(*from, to, 6);
                    fx::points(cx.host, cx.level, particles.soul, &strand);
                    fx::burst(
                        cx.host,
                        cx.level,
                        particles.sculk_soul,
                        *from,
                        [0.3; 3],
                        0.02,
                        2,
                    );
                }
            }
        }
        // The tether's sound: a heartbeat from each, a sculk click at its heart.
        tether.sound_in -= 1;
        if tether.sound_in <= 0 {
            tether.sound_in = TETHER_SOUND;
            for (_, from) in &alive {
                fx::sound(
                    cx.host,
                    cx.level,
                    "minecraft:entity.warden.heartbeat",
                    *from,
                    1.2,
                    0.5,
                );
            }
            if let Some(at) = cx.eyes() {
                fx::sound(
                    cx.host,
                    cx.level,
                    "minecraft:block.sculk_sensor.clicking",
                    at,
                    1.2,
                    0.9,
                );
            }
        }
        // Its health climbs by the share each second; at full it has drunk its fill.
        tether.heal_in -= 1;
        if tether.heal_in <= 0 {
            tether.heal_in = TETHER_HEAL;
            let max = cx.living.max_health(&*cx.host).unwrap_or(1.0);
            let health = cx.living.health(&*cx.host).unwrap_or(0.0);
            let healed = (health + max * self.settings.tether_heal).min(max);
            if healed > health {
                cx.living.set_health(cx.host, healed);
                if let (Some(particles), Some(at)) = (fx::particles(), cx.eyes()) {
                    fx::burst(
                        cx.host,
                        cx.level,
                        particles.sculk_soul,
                        at,
                        [0.8; 3],
                        0.05,
                        10,
                    );
                }
            }
            if healed >= max - 0.01 {
                self.finish_tether(cx, true);
                return;
            }
        }
        self.tether = Some(tether);
    }

    /// Ends the tether: either it drank its fill and kills the mini Wardens, or they all fell
    /// and it broke. Either way it is free to fight again, and can be hurt.
    fn finish_tether(&mut self, cx: &mut Ctx<'_>, kill: bool) {
        self.tether = None;
        self.opened = true;
        if kill {
            for id in std::mem::take(&mut self.summons) {
                let Some(entity) = cx.host.entity(id) else {
                    continue;
                };
                let alive = cx
                    .host
                    .living(entity)
                    .and_then(|living| living.health(&*cx.host))
                    .is_some_and(|health| health > 0.0);
                if alive {
                    let _ = entity.hurt(
                        cx.host,
                        "minecraft:generic_kill",
                        1000.0,
                        None,
                        Some(cx.entity),
                    );
                }
            }
        } else {
            self.summons.clear();
        }
        self.set_paused(cx.host, false);
        self.scaling.refresh();
        self.absorb_in = 40;
        if let (Some(particles), Some(at)) = (fx::particles(), cx.eyes()) {
            fx::burst(cx.host, cx.level, particles.soul, at, [1.5; 3], 0.1, 50);
            fx::burst(
                cx.host,
                cx.level,
                particles.sculk_soul,
                at,
                [1.0; 3],
                0.1,
                50,
            );
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.warden.sonic_boom",
                at,
                4.0,
                0.7,
            );
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.warden.roar",
                at,
                3.0,
                0.8,
            );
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

    /// It died: its next phase comes after a silence, where it fell; the last is the real end.
    fn die(&mut self, cx: &mut Ctx<'_>, rises: bool) {
        self.clear_helpers(cx.host);
        self.set_paused(cx.host, false);
        if let State::Attacking(mut attack) = std::mem::replace(&mut self.state, State::Dead) {
            attack.clean_up(cx.host);
        }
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
        let next = self.phase + 1;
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

    /// One tick of the rise: a roar, its health refilling from empty, then a sonic shockwave.
    fn rise(&mut self, cx: &mut Ctx<'_>, tick: i32, phase: &Phase) {
        // The refill and the name never depend on the visuals: a missing particle or eye
        // position must not leave phase 2 at 1 health.
        if tick == 0 {
            phases::apply_name(cx.host, cx.entity, phase);
        }
        let (Some(particles), Some(at)) = (fx::particles(), cx.eyes()) else {
            return;
        };
        if tick == 0 {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.warden.roar",
                at,
                5.0,
                0.7,
            );
            fx::burst(
                cx.host,
                cx.level,
                particles.sculk_soul,
                at,
                [1.5; 3],
                0.1,
                60,
            );
            fx::burst(cx.host, cx.level, particles.soul, at, [1.0; 3], 0.05, 30);
        }
        if tick < SHOCKWAVE_AT {
            let r = 6.0 * (1.0 - tick as f64 / SHOCKWAVE_AT as f64) + 0.5;
            let ring = fx::ring(at, r, 14, tick as f64 * 0.3);
            fx::points(cx.host, cx.level, particles.sculk_soul, &ring);
        }
        if tick == SHOCKWAVE_AT {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.warden.sonic_boom",
                at,
                4.0,
                0.6,
            );
            fx::burst(cx.host, cx.level, particles.soul, at, [1.5; 3], 0.1, 50);
        }
    }

    /// Phase 2's greeting: a roar the sculk answers, then Wardens tear out around it.
    fn start_summon(&mut self, cx: &mut Ctx<'_>) {
        let Some(at) = cx.position() else {
            return;
        };
        // Three mini Wardens, whatever the crowd.
        let count = 3;
        let spots = (0..count)
            .map(|i| {
                let angle = i as f64 / count as f64 * std::f64::consts::TAU;
                let spot = [
                    at[0] + angle.cos() * SUMMON_RADIUS,
                    at[1],
                    at[2] + angle.sin() * SUMMON_RADIUS,
                ];
                cx.ground_below(spot, 4.0, 8.0).unwrap_or(spot)
            })
            .collect();
        self.summon = Some(Summon { tick: 0, spots });
        self.set_paused(cx.host, true);
    }

    fn tick_summon(&mut self, cx: &mut Ctx<'_>) {
        let Some(mut summon) = self.summon.take() else {
            return;
        };
        let t = summon.tick;
        let particles = fx::particles();
        if t == 0 {
            if let Some(at) = cx.eyes() {
                fx::sound(
                    cx.host,
                    cx.level,
                    "minecraft:entity.warden.roar",
                    at,
                    6.0,
                    0.8,
                );
                fx::sound(
                    cx.host,
                    cx.level,
                    "minecraft:block.sculk_sensor.clicking",
                    at,
                    3.0,
                    0.7,
                );
                if let Some(particles) = particles {
                    fx::burst(
                        cx.host,
                        cx.level,
                        particles.sculk_soul,
                        at,
                        [2.0; 3],
                        0.05,
                        40,
                    );
                }
            }
            for spot in &summon.spots {
                let nbt = fx::block_display("minecraft:sculk_shrieker", 0x0a5a5a, 3);
                if let Some(id) =
                    fx::summon_helper(cx.host, cx.dimension, "minecraft:block_display", *spot, nbt)
                {
                    self.displays.push(id);
                }
                fx::sound(
                    cx.host,
                    cx.level,
                    "minecraft:block.sculk_shrieker.shriek",
                    *spot,
                    2.5,
                    0.8,
                );
            }
        }
        if t == EMERGE_AT {
            for spot in &summon.spots {
                let Some(nbt) = helper_nbt() else {
                    continue;
                };
                if let Some(id) =
                    fx::summon_helper(cx.host, cx.dimension, "minecraft:warden", *spot, nbt)
                {
                    self.make_mini(cx, id);
                    self.summons.push(id);
                }
                if let Some(particles) = particles {
                    fx::burst(
                        cx.host,
                        cx.level,
                        particles.sculk_soul,
                        *spot,
                        [0.5; 3],
                        0.05,
                        30,
                    );
                }
                fx::sound(
                    cx.host,
                    cx.level,
                    "minecraft:block.sculk_shrieker.shriek",
                    *spot,
                    3.0,
                    1.1,
                );
            }
        }
        if t == FADE_AT {
            for id in std::mem::take(&mut self.displays) {
                fx::discard_helper(cx.host, id);
            }
        }
        if t + 1 >= SUMMON_END {
            self.summoned = true;
            // They tether to it: it stays still (and harmless) until it has drunk its fill,
            // or until every one of them falls.
            self.tether = Some(Tether {
                heal_in: TETHER_HEAL,
                pulse: 0,
                sound_in: 0,
            });
            self.set_paused(cx.host, true);
            self.absorb_in = 200;
        } else {
            summon.tick = t + 1;
            self.summon = Some(summon);
        }
    }

    /// Below 60%: begin a 1–5 s drink on the nearest Warden near it — one it summoned, or any
    /// other Warden the sculk shriekers woke. One at a time; the others keep fighting.
    fn try_absorb(&mut self, cx: &mut Ctx<'_>) {
        if cx.health_fraction() > 0.6 {
            self.absorb_in = 20;
            return;
        }
        let Some(at) = cx.position() else {
            self.absorb_in = 40;
            return;
        };
        let reach = ABSORB_REACH;
        let min = [at[0] - reach, at[1] - reach, at[2] - reach];
        let max = [at[0] + reach, at[1] + reach, at[2] + reach];
        let mut nearest: Option<(f64, u32)> = None;
        for entity in cx
            .level
            .entities_in(&*cx.host, min, max)
            .unwrap_or_default()
        {
            if entity.id() == self.id {
                continue;
            }
            let warden = entity
                .kind(&*cx.host)
                .is_some_and(|kind| kind.id(&*cx.host).as_str() == KIND);
            if !warden {
                continue;
            }
            let alive = cx
                .host
                .living(entity)
                .and_then(|living| living.health(&*cx.host))
                .is_some_and(|health| health > 0.0);
            let Some(pos) = entity.position(&*cx.host) else {
                continue;
            };
            let dist = distance(at, pos);
            if alive && dist <= reach && nearest.is_none_or(|(best, _)| dist < best) {
                nearest = Some((dist, entity.id()));
            }
        }
        let Some((_, target)) = nearest else {
            self.absorb_in = 40;
            return;
        };
        let left = self.rng.range(20.0, 100.0) as i32;
        self.absorb = Some(Absorb {
            left,
            targets: vec![target],
        });
        self.set_paused(cx.host, true);
        if let Some(at) = cx.eyes() {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.warden.heartbeat",
                at,
                3.0,
                0.6,
            );
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.warden.sonic_charge",
                at,
                2.0,
                0.7,
            );
        }
    }

    /// One tick of the drink: souls stream in, then every nearby Warden dies and heals it.
    fn tick_absorb(&mut self, cx: &mut Ctx<'_>) {
        let Some(mut absorb) = self.absorb.take() else {
            return;
        };
        if absorb.left > 0 {
            absorb.left -= 1;
            if absorb.left % 2 == 0
                && let (Some(particles), Some(to)) = (fx::particles(), cx.eyes())
            {
                for id in &absorb.targets {
                    if let Some(from) = cx
                        .host
                        .entity(*id)
                        .and_then(|entity| entity.eye_position(&*cx.host))
                    {
                        let stream = fx::line(from, to, 8);
                        fx::points(cx.host, cx.level, particles.soul, &stream);
                        fx::burst(
                            cx.host,
                            cx.level,
                            particles.sculk_soul,
                            from,
                            [0.2; 3],
                            0.02,
                            3,
                        );
                    }
                }
            }
            self.absorb = Some(absorb);
            return;
        }
        let mut killed = 0;
        for id in absorb.targets {
            let Some(entity) = cx.host.entity(id) else {
                continue;
            };
            let alive = cx
                .host
                .living(entity)
                .and_then(|living| living.health(&*cx.host))
                .is_some_and(|health| health > 0.0);
            if alive {
                let _ = entity.hurt(
                    cx.host,
                    "minecraft:generic_kill",
                    1000.0,
                    None,
                    Some(cx.entity),
                );
                killed += 1;
            }
        }
        if killed > 0
            && let Some(max) = cx.living.max_health(&*cx.host)
        {
            cx.living.heal(cx.host, max * 0.25 * killed as f32);
        }
        self.set_paused(cx.host, false);
        self.absorb_in = self.rng.range(200.0, 400.0) as i32;
        if let (Some(particles), Some(at)) = (fx::particles(), cx.eyes()) {
            fx::burst(
                cx.host,
                cx.level,
                particles.sculk_soul,
                at,
                [1.0; 3],
                0.1,
                80,
            );
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.warden.sonic_boom",
                at,
                4.0,
                0.7,
            );
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.warden.roar",
                at,
                3.0,
                0.8,
            );
        }
    }

    /// Breaks every solid block its hitbox is inside. A block it only touches (a wall it stands
    /// against) is one block over, because the hitbox is pulled in by `BREAK_INSET`.
    fn break_blocks(&mut self, cx: &mut Ctx<'_>) {
        let Some([min, max]) = cx.entity.bounding_box(&*cx.host) else {
            return;
        };
        let x0 = (min[0] + BREAK_INSET).floor() as i32;
        let x1 = (max[0] - BREAK_INSET).floor() as i32;
        let y0 = (min[1] + BREAK_INSET).floor() as i32;
        let y1 = (max[1] - BREAK_INSET).floor() as i32;
        let z0 = (min[2] + BREAK_INSET).floor() as i32;
        let z1 = (max[2] - BREAK_INSET).floor() as i32;
        for x in x0..=x1 {
            for y in y0..=y1 {
                for z in z0..=z1 {
                    let at = [x, y, z];
                    let Some(state) = cx.level.block_state(&*cx.host, at) else {
                        continue;
                    };
                    let states = cx.host.block_states();
                    // Air, water, grass and the like are replaceable: not what traps it.
                    if states.replaceable(state) != Some(false) {
                        continue;
                    }
                    // Bedrock, barriers, portal frames, command blocks: never. It may have to
                    // stay stuck inside one, but it may not delete the world's protections.
                    if states.destroy_speed(state).is_some_and(|speed| speed < 0.0) {
                        continue;
                    }
                    // No drops: the Warden eats the block, not the world's loot.
                    let _ = cx.level.destroy_block(cx.host, at, false, None, false);
                }
            }
        }
    }

    /// A summoned Warden is a mini: 15% of this Warden's health and smaller than a vanilla
    /// one. Its attributes are set as base values, so they survive the helper's own reloads.
    fn make_mini(&self, cx: &mut Ctx<'_>, id: u32) {
        let Some(entity) = cx.host.entity(id) else {
            return;
        };
        // The summon's own NBT may be cleared by the game's mob finalization; set it again.
        entity.merge_nbt(cx.host, fx::persistent());
        let Some(living) = cx.host.living(entity) else {
            return;
        };
        let health = cx
            .living
            .max_health(&*cx.host)
            .map(|max| f64::from(max) * MINI_HEALTH_SHARE)
            .unwrap_or(75.0);
        let armor = cx
            .living
            .attribute_base(&*cx.host, "minecraft:armor")
            .unwrap_or(30.0)
            * MINI_ARMOR_SHARE;
        living.set_attribute_base(cx.host, "minecraft:max_health", health);
        living.set_attribute_base(cx.host, "minecraft:armor", armor);
        living.set_attribute_base(cx.host, "minecraft:scale", MINI_SCALE);
        living.set_health(cx.host, health as f32);
        minis::note(id);
    }

    /// Removes what the summon brought and the drinks in progress.
    fn clear_helpers(&mut self, host: &mut dyn ServerHost) {
        for id in std::mem::take(&mut self.summons) {
            minis::forget(id);
            fx::discard_helper(host, id);
        }
        for id in std::mem::take(&mut self.displays) {
            fx::discard_helper(host, id);
        }
        self.summon = None;
        self.absorb = None;
    }
}

impl Boss for Warden {
    fn tick(&mut self, cx: &mut Ctx<'_>) {
        if !self.loaded {
            self.load(cx);
        }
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
        let rising = matches!(self.state, State::Rising { .. });
        // While a next phase is left, its death brings it (not mid-rise: it can't be hurt).
        phases::guard(self.id, self.phase + 1 < PHASES.len() && !rising);
        let phase = self.current_phase();
        self.bar.tick(cx, &phase);
        let rising_tick = if let State::Rising { tick } = &self.state {
            Some(*tick)
        } else {
            None
        };
        if let Some(tick) = rising_tick {
            health::set_invulnerable(self.id);
            self.scaling.refresh();
            self.rise(cx, tick, &phase);
            if tick + 1 >= RISE {
                self.set_paused(cx.host, false);
                self.state = State::Idle {
                    cooldown: FIRST_COOLDOWN,
                };
                self.scaling.refresh();
                phases::apply_size(cx.host, cx.living, &phase);
            } else {
                self.state = State::Rising { tick: tick + 1 };
            }
            return;
        }
        self.scaling.tick(cx, phase.health_share);
        // Phase 2's opening: while the tethers hold and it is below half, nothing can hurt
        // it (`shrugs_off` refuses every damage type but `/kill` and the void).
        if self.phase == 1 && !self.opened && cx.health_fraction() < 0.5 {
            health::set_invulnerable(self.id);
        }
        // Its shell breaks off at 60% health, in either phase: armor and toughness drop to 0.
        if !self.armor_off && cx.health_fraction() <= 0.6 {
            self.armor_off = true;
            cx.living
                .set_attribute_base(cx.host, "minecraft:armor", 0.0);
            cx.living
                .set_attribute_base(cx.host, "minecraft:armor_toughness", 0.0);
            // A build may refuse the base write: cancel whatever is left with a modifier.
            for (attribute, id) in [
                ("minecraft:armor", "just_another_bosses:armor_broken"),
                (
                    "minecraft:armor_toughness",
                    "just_another_bosses:toughness_broken",
                ),
            ] {
                let left = cx
                    .living
                    .attribute_base(&*cx.host, attribute)
                    .unwrap_or(0.0);
                if left <= 0.0 {
                    continue;
                }
                let Ok(id) = Identifier::parse(id) else {
                    continue;
                };
                let modifier = AttributeModifier::new(id, -left, AttributeOperation::AddValue);
                cx.living.add_attribute_modifier(
                    cx.host,
                    attribute,
                    modifier,
                    ModifierLifetime::Transient,
                );
            }
            if let (Some(particles), Some(at)) = (fx::particles(), cx.eyes()) {
                fx::sound(
                    cx.host,
                    cx.level,
                    "minecraft:block.deepslate.break",
                    at,
                    2.0,
                    0.6,
                );
                fx::sound(
                    cx.host,
                    cx.level,
                    "minecraft:item.armor.equip_netherite",
                    at,
                    1.5,
                    0.7,
                );
                fx::burst(
                    cx.host,
                    cx.level,
                    particles.sculk_soul,
                    at,
                    [1.0; 3],
                    0.05,
                    30,
                );
            }
        }
        // Its size, set again every second (it's never saved, and the file may change).
        self.size_in -= 1;
        if self.size_in <= 0 {
            self.size_in = 20;
            phases::apply_size(cx.host, cx.living, &phase);
        }
        // No suffocation traps: break the blocks its body is inside.
        self.break_in -= 1;
        if self.break_in <= 0 {
            self.break_in = BREAK_EVERY;
            self.break_blocks(cx);
        }
        // The tethers: the mini Wardens heal it and hold it still.
        if self.tether.is_some() {
            self.tick_tether(cx);
            return;
        }
        // The Resonant Wave, and the opening after it.
        let state = std::mem::replace(&mut self.state, State::Dead);
        self.state = match state {
            State::Attacking(mut attack) => {
                self.set_paused(cx.host, true);
                if attack.tick(cx, &mut self.rng) == Progress::Done {
                    attack.clean_up(cx.host);
                    State::Recovering { left: RECOVERY }
                } else {
                    State::Attacking(attack)
                }
            }
            State::Recovering { left } => {
                if left > 1 {
                    self.set_paused(cx.host, true);
                    State::Recovering { left: left - 1 }
                } else {
                    self.set_paused(cx.host, false);
                    State::Idle {
                        cooldown: self.next_cooldown(),
                    }
                }
            }
            other => other,
        };
        if matches!(self.state, State::Attacking(_) | State::Recovering { .. }) {
            return;
        }
        if self.phase == 1 {
            if !self.summoned {
                if self.summon.is_none() {
                    self.start_summon(cx);
                } else {
                    self.tick_summon(cx);
                }
                return;
            }
            self.absorb_in -= 1;
            if self.absorb.is_some() {
                self.tick_absorb(cx);
                return;
            }
            if self.absorb_in <= 0 {
                self.try_absorb(cx);
                if self.absorb.is_some() {
                    return;
                }
            }
        }
        // The idle: count down to the next wave.
        let cooldown = match &mut self.state {
            State::Idle { cooldown } => {
                *cooldown -= 1;
                *cooldown
            }
            _ => i32::MAX,
        };
        // Phase 2 only, and only once the opening is over: the first phase is the vanilla hunt.
        if self.phase == 1
            && self.summoned
            && self.tether.is_none()
            && cooldown <= 0
            && !cx.victims(REACH).is_empty()
        {
            if let Some(wave) = sonic_wave::SonicWave::start(cx) {
                self.state = State::Attacking(Box::new(wave));
                self.set_paused(cx.host, true);
            } else if let State::Idle { cooldown } = &mut self.state {
                // Too low on health to pay for the wave: wait, then try again.
                *cooldown = 20;
            }
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let State::Attacking(mut attack) = std::mem::replace(&mut self.state, State::Dead) {
            attack.clean_up(host);
        }
        self.clear_helpers(host);
        self.set_paused(host, false);
        self.bar.remove(host);
        health::clear(self.id);
        phases::forget(self.id);
        phases::clear_size(host, self.id);
        souls::forget(self.id);
    }
}
