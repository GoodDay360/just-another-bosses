//! the common::mob brain's shared boss profile: one data description per hostile mob, read by the one
//! generic brain in [`super::boss`] and the reusable attacks in [`super::attacks`].
//!
//! A boss is a [`Profile`] (kind, name, phases, ability list, gear, visuals) plus its own
//! config file default text. Every fight number lives in that text and is read back with a
//! code default, so a server owner can retune any boss without a rebuild.
use mod_api::EquipmentSlot;

use crate::common::advancements::BossAdvancement;
use crate::common::config::Values;
use crate::common::cue::Cue;
use crate::common::damage::Kind;
use crate::common::phases::PhaseSpec;

/// The eight blocks of a boss's rite, around the center where its offering is dropped.
pub const fn rite_grid(block: &'static str) -> [[Option<&'static str>; 3]; 3] {
    [
        [Some(block), Some(block), Some(block)],
        [Some(block), None, Some(block)],
        [Some(block), Some(block), Some(block)],
    ]
}

/// A boss's deterministic encounter: the shape is the same for every boss, so the player only
/// has to learn the theme.
#[derive(Clone, Copy)]
pub struct RiteDef {
    /// The block laid in the eight cells around the center.
    pub block: &'static str,
    /// The item dropped into the center.
    pub offering: &'static str,
    /// How many of it.
    pub count: u32,
}

/// The two lines every rite page shows under its pattern.
pub const RITE_NOTE: &[&str] = &[
    "Lay it flat on the ground",
    "Drop the offering in the center",
];

/// One hostile mob's boss version.
pub struct Profile {
    /// Its vanilla entity kind.
    pub kind: &'static str,
    /// Its config file's name: `config/just_another_bosses/<name>.toml`.
    pub name: &'static str,
    /// The name it speaks under and shows on the bar.
    pub title: &'static str,
    pub advancement: BossAdvancement,
    /// Its phases (`common::phases`); one for a normal boss, two for a mini-boss.
    pub phases: &'static [PhaseSpec],
    /// How far it looks for a target and for the players in its fight.
    pub reach: f64,
    /// Ticks before its first signature attack.
    pub first_cooldown: i32,
    /// Chance a world-spawned mob of this kind becomes the boss (0 to 1). 0 disables it.
    pub spawn_chance: f64,
    /// True to promote only `mob_spawned(natural = true)`; false also allows pearls and the
    /// like (Endermite).
    pub natural_only: bool,
    /// The tag that marks a promoted or summoned boss of this kind.
    pub marker: &'static str,
    /// The deterministic rite that also calls it (None: met only in the world).
    pub rite: Option<RiteDef>,
    /// Its hide beneath any gear, put back to vanilla in `clean_up`.
    pub base_armor: f64,
    pub base_toughness: f64,
    /// Its own blows between signature attacks.
    pub melee_damage: f64,
    pub knockback: f64,
    /// The whole fight's health, in times vanilla's ([boss] health_scale).
    pub health_scale: f64,
    /// What its attributes go back to in `clean_up`.
    pub vanilla_armor: f64,
    pub vanilla_toughness: f64,
    pub vanilla_knockback: f64,
    pub vanilla_melee: f64,
    /// Effects it keeps on itself for the fight (fire resistance and the like).
    pub effects: &'static [&'static str],
    /// Keeps a vanilla self-destruct from firing (the Creeper's fuse): reset every tick.
    pub defuse: bool,
    /// Its signature attacks: 4 to 6.
    pub abilities: &'static [Ability],
    /// The ability indices it uses above 50% health (empty: all of them).
    pub half_pool: &'static [usize],
    /// The few abilities its first mini-boss phase may use (empty: `half_pool`).
    pub phase1_pool: &'static [usize],
    /// Vanilla gear that renders on this mob (humanoids only); none for the rest.
    pub gear: &'static [GearPiece],
    /// An item shown in its offhand, when it carries one.
    pub offhand: Option<&'static str>,
    /// The name of that offhand item.
    pub offhand_name: Option<&'static str>,
    /// A slow ambient ring, for a body with a visible aura (optional).
    pub aura: Option<Aura>,
    /// The sound of its arrival.
    pub spawn_sound: &'static str,
    /// What the below-50% turn looks and sounds like.
    pub enrage_sound: &'static str,
    pub enrage_particle: P,
    /// What its final death looks and sounds like.
    pub death: DeathFx,
    /// Its signature orbiting display props, present for the whole fight (without a kit).
    pub showpiece: Showpiece,
    /// Its own moves, look, turn, death and rite (`common::kit`). Without one, the shared
    /// patterns above are used.
    pub kit: Option<&'static dyn crate::common::kit::Kit>,
}

/// An orbiting prop that gives a boss its silhouette: display entities circling its body.
#[derive(Clone, Copy)]
pub struct Showpiece {
    pub display: Display,
    pub count: usize,
    pub radius: f64,
    pub height: f64,
    pub scale: f32,
    pub glow: i32,
    /// Glow colour the props switch to below half health.
    pub enrage_glow: i32,
    /// Radians each prop moves every two ticks.
    pub spin: f64,
}

/// One signature attack: its config-driven pattern and its own sound cue.
pub struct Ability {
    /// Its config section (`[cinder_nova]`).
    pub name: &'static str,
    /// The short cinematic layering that announces it.
    pub cue: Cue,
    pub pattern: Pattern,
}

/// What an attack does, as one of the shared, parameterised shapes.
#[allow(dead_code)] // Nova, Wave and Pull remain supported in configs though no boss uses them now.
pub enum Pattern {
    /// A ring of ruin around the boss, once or in pulses.
    Nova(NovaSpec),
    /// Ground marks that a falling display strikes, a few at a time.
    Mark(MarkSpec),
    /// A strip from the boss to its target that locks, then cuts or dashes.
    Line(LineSpec),
    /// A ring that expands; its edge is the danger.
    Wave(WaveSpec),
    /// Projectiles thrown from the boss to marked spots.
    Volley(VolleySpec),
    /// Helpers called to the fight for a while.
    Summon(SummonSpec),
    /// A marked area that leaves a vanilla effect, with little or no damage.
    Debuff(DebuffSpec),
    /// A marked area that drags victims toward the boss or throws them away.
    Pull(PullSpec),
    /// Display props orbiting the boss; the ring band they sweep is the danger.
    Orbit(OrbitSpec),
    /// A ring of props closing in around the boss: run to the center or stay outside.
    Cage(CageSpec),
    /// Ground pillars rising around the target and erupting.
    Pillar(PillarSpec),
    /// A rotating ray sweeping a sector from the boss.
    Sweep(SweepSpec),
    /// A wall of props marching forward along a lane.
    Wall(WallSpec),
    /// A lingering ground pool that hurts and may apply an effect while you stand in it.
    Pool(PoolSpec),
    /// Ground bursts that detonate one after another, linked in sequence.
    Chain(ChainSpec),
}

/// A vanilla particle choice, so every boss can pick its own look without new registries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum P {
    Flame,
    Soul,
    SoulFire,
    Sculk,
    Smoke,
    LargeSmoke,
    Explosion,
    Sonic,
    Electric,
    Portal,
    ReversePortal,
}

impl P {
    pub fn key(self) -> Option<mod_api::ParticleKey> {
        let p = crate::common::fx::particles()?;
        Some(match self {
            P::Flame => p.flame,
            P::Soul => p.soul,
            P::SoulFire => p.soul_fire_flame,
            P::Sculk => p.sculk_soul,
            P::Smoke => p.smoke,
            P::LargeSmoke => p.large_smoke,
            P::Explosion => p.explosion,
            P::Sonic => p.sonic_boom,
            P::Electric => p.electric_spark,
            P::Portal => p.reverse_portal,
            P::ReversePortal => p.reverse_portal,
        })
    }
}

/// A display to carry or drop: an item id (`minecraft:blaze_rod`) or, with a `block:` prefix,
/// a vanilla block (`block:minecraft:magma_block`).
pub type Display = &'static str;

pub fn is_block(display: Display) -> bool {
    display.starts_with("block:")
}

pub fn display_id(display: Display) -> &'static str {
    display.strip_prefix("block:").unwrap_or(display)
}

/// A boss's signature ring blast.
#[derive(Clone, Copy)]
pub struct NovaSpec {
    pub damage: f32,
    pub radius: f64,
    pub windup: i32,
    pub warn: i32,
    pub pulses: i32,
    pub pulse_every: i32,
    pub kind: Kind,
    pub particle: P,
    pub display: Option<Display>,
    pub display_scale: f32,
    pub glow: i32,
}

/// A falling strike on marked ground.
#[derive(Clone, Copy)]
pub struct MarkSpec {
    pub damage: f32,
    pub radius: f64,
    pub count: i32,
    pub aim: i32,
    pub lock: i32,
    pub fall: i32,
    pub height: f64,
    pub spacing: i32,
    pub kind: Kind,
    pub particle: P,
    pub display: Option<Display>,
    pub display_scale: f32,
    pub glow: i32,
}

/// A line/strip attack, optionally with the boss dashing along it.
#[derive(Clone, Copy)]
pub struct LineSpec {
    pub damage: f32,
    pub length: f64,
    pub width: f64,
    pub windup: i32,
    pub lock: i32,
    pub kind: Kind,
    pub particle: P,
    pub display: Option<Display>,
    pub display_scale: f32,
    pub glow: i32,
    pub dash: bool,
    pub dash_speed: f64,
    pub crash_damage: f32,
    pub crash_radius: f64,
    /// Whether a raised shield facing the lane start blocks the hit (only for Physical hits;
    /// the crash at the end is always an area hit).
    pub blockable: bool,
}

/// An expanding ring whose edge hurts.
#[derive(Clone, Copy)]
pub struct WaveSpec {
    pub damage: f32,
    pub radius: f64,
    pub speed: f64,
    pub band: f64,
    pub height: f64,
    pub charge: i32,
    pub lock: i32,
    pub kind: Kind,
    pub particle: P,
    pub inner_particle: P,
}

/// Projectiles from the boss to marked spots.
#[derive(Clone, Copy)]
pub struct VolleySpec {
    pub damage: f32,
    pub radius: f64,
    pub count: i32,
    pub interval: i32,
    pub speed: f64,
    pub kind: Kind,
    pub particle: P,
    pub display: Option<Display>,
    pub display_scale: f32,
    pub glow: i32,
    /// Whether a raised shield facing the launch point blocks the shot (only for Physical
    /// shots, like arrows).
    pub blockable: bool,
}

/// Helpers called into the fight.
#[derive(Clone, Copy)]
pub struct SummonSpec {
    pub kind: &'static str,
    pub count: i32,
    pub lifetime: i32,
    pub ring: f64,
}

/// A marked area that applies a vanilla effect.
#[derive(Clone, Copy)]
pub struct DebuffSpec {
    pub effect: &'static str,
    pub duration: i32,
    pub amplifier: i32,
    pub radius: f64,
    pub windup: i32,
    pub damage: f32,
    pub kind: Kind,
    pub particle: P,
}

/// A marked area that pulls or pushes.
#[derive(Clone, Copy)]
pub struct PullSpec {
    pub radius: f64,
    pub windup: i32,
    pub strength: f64,
    pub upward: f64,
    pub damage: f32,
    pub kind: Kind,
    pub particle: P,
    pub toward: bool,
}

/// Orbiting display props; the band at `radius` hurts while they spin.
#[derive(Clone, Copy)]
pub struct OrbitSpec {
    pub damage: f32,
    pub radius: f64,
    pub width: f64,
    pub height: f64,
    pub orbit_y: f64,
    pub blades: i32,
    pub windup: i32,
    pub lock: i32,
    pub spin_ticks: i32,
    pub kind: Kind,
    pub particle: P,
    pub display: Option<Display>,
    pub display_scale: f32,
    pub glow: i32,
}

/// A ring of display pillars around the boss that closes from `radius` to `inner`.
#[derive(Clone, Copy)]
pub struct CageSpec {
    pub damage: f32,
    pub radius: f64,
    pub inner: f64,
    pub width: f64,
    pub height: f64,
    pub pillars: i32,
    pub windup: i32,
    pub lock: i32,
    pub shrink_ticks: i32,
    pub kind: Kind,
    pub particle: P,
    pub display: Option<Display>,
    pub display_scale: f32,
    pub glow: i32,
}

/// Ground pillars rising at marked spots, then erupting.
#[derive(Clone, Copy)]
pub struct PillarSpec {
    pub damage: f32,
    pub radius: f64,
    pub rise: f64,
    pub height: f64,
    pub count: i32,
    pub aim: i32,
    pub lock: i32,
    pub rise_ticks: i32,
    pub spacing: i32,
    pub kind: Kind,
    pub particle: P,
    pub display: Option<Display>,
    pub display_scale: f32,
    pub glow: i32,
}

/// A ray rotating through an arc of `arc_degrees`.
#[derive(Clone, Copy)]
pub struct SweepSpec {
    pub damage: f32,
    pub length: f64,
    pub width: f64,
    pub arc_degrees: f64,
    pub height: f64,
    pub windup: i32,
    pub lock: i32,
    pub sweep_ticks: i32,
    pub kind: Kind,
    pub particle: P,
    pub display: Option<Display>,
    pub display_scale: f32,
    pub glow: i32,
}

/// A wall of props marching forward along the lane toward the target.
#[derive(Clone, Copy)]
pub struct WallSpec {
    pub damage: f32,
    pub width: f64,
    pub length: f64,
    pub height: f64,
    pub columns: i32,
    pub windup: i32,
    pub lock: i32,
    pub travel_ticks: i32,
    pub kind: Kind,
    pub particle: P,
    pub display: Option<Display>,
    pub display_scale: f32,
    pub glow: i32,
}

/// A lingering ground pool that pulses damage (and an optional effect) while you stand in it.
#[derive(Clone, Copy)]
pub struct PoolSpec {
    pub damage: f32,
    pub radius: f64,
    pub at_target: bool,
    pub windup: i32,
    pub duration: i32,
    pub interval: i32,
    pub kind: Kind,
    pub particle: P,
    pub effect: &'static str,
    pub effect_duration: i32,
    pub effect_amplifier: i32,
    pub display: Option<Display>,
    pub display_scale: f32,
    pub glow: i32,
}

/// Ground bursts detonating in sequence.
#[derive(Clone, Copy)]
pub struct ChainSpec {
    pub damage: f32,
    pub radius: f64,
    pub count: i32,
    pub step_ticks: i32,
    pub warn: i32,
    pub kind: Kind,
    pub particle: P,
    pub display: Option<Display>,
    pub display_scale: f32,
    pub glow: i32,
}

impl Pattern {
    /// Its `[section]` config text, with these values as defaults.
    pub fn config(&self, section: &str) -> String {
        let mut text = format!("[{section}]\n");
        match self {
            Pattern::Nova(s) => {
                text.push_str(&format!(
                    "# The ring's physical or soul damage.\nkind = \"{}\"\ndamage = {}\nradius = {}\nwindup_ticks = {}\nwarn_ticks = {}\npulses = {}\npulse_every_ticks = {}\n",
                    kind_name(s.kind), s.damage, s.radius, s.windup, s.warn, s.pulses,
                    s.pulse_every
                ));
            }
            Pattern::Mark(s) => {
                text.push_str(&format!(
                    "# The falling strike's damage and zone.\nkind = \"{}\"\ndamage = {}\nradius = {}\ncount = {}\naim_ticks = {}\nlock_ticks = {}\nfall_ticks = {}\nheight = {}\nspacing_ticks = {}\n",
                    kind_name(s.kind), s.damage, s.radius, s.count, s.aim, s.lock, s.fall,
                    s.height, s.spacing
                ));
            }
            Pattern::Line(s) => {
                text.push_str(&format!(
                    "# The strip's damage, reach and width.\nkind = \"{}\"\ndamage = {}\nlength = {}\nhalf_width = {}\nwindup_ticks = {}\nlock_ticks = {}\ndash = {}\ndash_speed = {}\ncrash_damage = {}\ncrash_radius = {}\n# Physical lane hits can be stopped by a shield facing the lane start; the crash cannot.\nblockable = {}\n",
                    kind_name(s.kind), s.damage, s.length, s.width, s.windup, s.lock, s.dash,
                    s.dash_speed, s.crash_damage, s.crash_radius, s.blockable
                ));
            }
            Pattern::Wave(s) => {
                text.push_str(&format!(
                    "# The expanding edge.\nkind = \"{}\"\ndamage = {}\nradius = {}\nspeed = {}\nband = {}\nheight = {}\ncharge_ticks = {}\nlock_ticks = {}\n",
                    kind_name(s.kind), s.damage, s.radius, s.speed, s.band, s.height, s.charge,
                    s.lock
                ));
            }
            Pattern::Volley(s) => {
                text.push_str(&format!(
                    "# The thrown shots.\nkind = \"{}\"\ndamage = {}\nradius = {}\ncount = {}\ninterval_ticks = {}\nspeed = {}\n# Physical shots can be stopped by a shield facing the launch point.\nblockable = {}\n",
                    kind_name(s.kind), s.damage, s.radius, s.count, s.interval, s.speed,
                    s.blockable
                ));
            }
            Pattern::Summon(s) => {
                text.push_str(&format!(
                    "# Helpers called to the fight, and how long they stay.\ncount = {}\nlifetime_ticks = {}\nring = {}\n",
                    s.count, s.lifetime, s.ring
                ));
            }
            Pattern::Debuff(s) => {
                text.push_str(&format!(
                    "# The marked area's effect.\neffect = \"{}\"\nduration_ticks = {}\namplifier = {}\nradius = {}\nwindup_ticks = {}\ndamage = {}\nkind = \"{}\"\n",
                    s.effect, s.duration, s.amplifier, s.radius, s.windup, s.damage,
                    kind_name(s.kind)
                ));
            }
            Pattern::Pull(s) => {
                text.push_str(&format!(
                    "# The area's pull (or push), and its hit.\nradius = {}\nwindup_ticks = {}\nstrength = {}\nupward = {}\ndamage = {}\nkind = \"{}\"\ntoward = {}\n",
                    s.radius, s.windup, s.strength, s.upward, s.damage, kind_name(s.kind),
                    s.toward
                ));
            }
            Pattern::Orbit(s) => {
                text.push_str(&format!(
                    "# Orbiting props: the band at radius hurts while they spin.\nkind = \"{}\"\ndamage = {}\nradius = {}\nhalf_width = {}\nheight = {}\norbit_y = {}\nblades = {}\nwindup_ticks = {}\nlock_ticks = {}\nspin_ticks = {}\n",
                    kind_name(s.kind), s.damage, s.radius, s.width, s.height, s.orbit_y,
                    s.blades, s.windup, s.lock, s.spin_ticks
                ));
            }
            Pattern::Cage(s) => {
                text.push_str(&format!(
                    "# A closing ring of pillars: run inside inner_radius or outside radius.\nkind = \"{}\"\ndamage = {}\nradius = {}\ninner_radius = {}\nband = {}\nheight = {}\npillars = {}\nwindup_ticks = {}\nlock_ticks = {}\nshrink_ticks = {}\n",
                    kind_name(s.kind), s.damage, s.radius, s.inner, s.width, s.height,
                    s.pillars, s.windup, s.lock, s.shrink_ticks
                ));
            }
            Pattern::Pillar(s) => {
                text.push_str(&format!(
                    "# Ground pillars rising at marked spots, then erupting.\nkind = \"{}\"\ndamage = {}\nradius = {}\nrise = {}\nheight = {}\ncount = {}\naim_ticks = {}\nlock_ticks = {}\nrise_ticks = {}\nspacing_ticks = {}\n",
                    kind_name(s.kind), s.damage, s.radius, s.rise, s.height, s.count, s.aim,
                    s.lock, s.rise_ticks, s.spacing
                ));
            }
            Pattern::Sweep(s) => {
                text.push_str(&format!(
                    "# A rotating ray sweeping an arc from the boss.\nkind = \"{}\"\ndamage = {}\nlength = {}\nhalf_width = {}\narc_degrees = {}\nheight = {}\nwindup_ticks = {}\nlock_ticks = {}\nsweep_ticks = {}\n",
                    kind_name(s.kind), s.damage, s.length, s.width, s.arc_degrees, s.height,
                    s.windup, s.lock, s.sweep_ticks
                ));
            }
            Pattern::Wall(s) => {
                text.push_str(&format!(
                    "# A wall of props marching forward along the lane.\nkind = \"{}\"\ndamage = {}\nhalf_width = {}\nlength = {}\nheight = {}\ncolumns = {}\nwindup_ticks = {}\nlock_ticks = {}\ntravel_ticks = {}\n",
                    kind_name(s.kind), s.damage, s.width, s.length, s.height, s.columns,
                    s.windup, s.lock, s.travel_ticks
                ));
            }
            Pattern::Pool(s) => {
                text.push_str(&format!(
                    "# A lingering pool: it hurts (and may apply an effect) every interval while you\n# stand inside it. at_target attacks the current target's ground instead of the boss's.\nkind = \"{}\"\ndamage = {}\nradius = {}\nat_target = {}\nwindup_ticks = {}\nduration_ticks = {}\ninterval_ticks = {}\neffect = \"{}\"\neffect_duration_ticks = {}\neffect_amplifier = {}\n",
                    kind_name(s.kind), s.damage, s.radius, s.at_target, s.windup, s.duration,
                    s.interval, s.effect, s.effect_duration, s.effect_amplifier
                ));
            }
            Pattern::Chain(s) => {
                text.push_str(&format!(
                    "# Ground bursts detonating one after another, every step_ticks.\nkind = \"{}\"\ndamage = {}\nradius = {}\ncount = {}\nstep_ticks = {}\nwarn_ticks = {}\n",
                    kind_name(s.kind), s.damage, s.radius, s.count, s.step_ticks, s.warn
                ));
            }
        }
        text
    }

    /// Reads its `[section]` back, falling back to its default struct for missing keys.
    pub fn load(&self, values: &Values, section: &str) -> Self {        match self {
            Pattern::Nova(d) => Pattern::Nova(NovaSpec {
                damage: num(values, section, "damage", d.damage as f64, 0.0, 500.0) as f32,
                radius: num(values, section, "radius", d.radius, 0.5, 64.0),
                windup: ticks(values, section, "windup_ticks", d.windup as f64),
                warn: ticks(values, section, "warn_ticks", d.warn as f64),
                pulses: num(values, section, "pulses", d.pulses as f64, 1.0, 20.0) as i32,
                pulse_every: ticks(
                    values,
                    section,
                    "pulse_every_ticks",
                    d.pulse_every as f64,
                ),
                kind: kind(values, section, d.kind),
                ..*d
            }),
            Pattern::Mark(d) => Pattern::Mark(MarkSpec {
                damage: num(values, section, "damage", d.damage as f64, 0.0, 500.0) as f32,
                radius: num(values, section, "radius", d.radius, 0.5, 64.0),
                count: num(values, section, "count", d.count as f64, 1.0, 20.0) as i32,
                aim: ticks(values, section, "aim_ticks", d.aim as f64),
                lock: ticks(values, section, "lock_ticks", d.lock as f64),
                fall: ticks(values, section, "fall_ticks", d.fall as f64),
                height: num(values, section, "height", d.height, 2.0, 256.0),
                spacing: ticks(
                    values,
                    section,
                    "spacing_ticks",
                    d.spacing as f64,
                ),
                kind: kind(values, section, d.kind),
                ..*d
            }),
            Pattern::Line(d) => Pattern::Line(LineSpec {
                damage: num(values, section, "damage", d.damage as f64, 0.0, 500.0) as f32,
                length: num(values, section, "length", d.length, 1.0, 64.0),
                width: num(values, section, "half_width", d.width, 0.2, 16.0),
                windup: ticks(values, section, "windup_ticks", d.windup as f64),
                lock: ticks(values, section, "lock_ticks", d.lock as f64),
                kind: kind(values, section, d.kind),
                dash_speed: num(values, section, "dash_speed", d.dash_speed, 0.1, 20.0),
                crash_damage: num(
                    values,
                    section,
                    "crash_damage",
                    d.crash_damage as f64,
                    0.0,
                    500.0,
                ) as f32,
                crash_radius: num(values, section, "crash_radius", d.crash_radius, 0.0, 32.0),
                blockable: flag(values, section, "blockable", d.blockable),
                ..*d
            }),
            Pattern::Wave(d) => Pattern::Wave(WaveSpec {
                damage: num(values, section, "damage", d.damage as f64, 0.0, 500.0) as f32,
                radius: num(values, section, "radius", d.radius, 1.0, 64.0),
                speed: num(values, section, "speed", d.speed, 0.05, 10.0),
                band: num(values, section, "band", d.band, 0.0, 8.0),
                height: num(values, section, "height", d.height, 0.0, 8.0),
                charge: ticks(values, section, "charge_ticks", d.charge as f64),
                lock: ticks(values, section, "lock_ticks", d.lock as f64),
                kind: kind(values, section, d.kind),
                ..*d
            }),
            Pattern::Volley(d) => Pattern::Volley(VolleySpec {
                damage: num(values, section, "damage", d.damage as f64, 0.0, 500.0) as f32,
                radius: num(values, section, "radius", d.radius, 0.5, 64.0),
                count: num(values, section, "count", d.count as f64, 1.0, 32.0) as i32,
                interval: ticks(values, section, "interval_ticks", d.interval as f64),
                speed: num(values, section, "speed", d.speed, 0.05, 10.0),
                kind: kind(values, section, d.kind),
                blockable: flag(values, section, "blockable", d.blockable),
                ..*d
            }),
            Pattern::Summon(d) => Pattern::Summon(SummonSpec {
                count: num(values, section, "count", d.count as f64, 1.0, 16.0) as i32,
                lifetime: ticks(values, section, "lifetime_ticks", d.lifetime as f64),
                ring: num(values, section, "ring", d.ring, 0.0, 16.0),
                ..*d
            }),
            Pattern::Debuff(d) => Pattern::Debuff(DebuffSpec {
                effect: effect(values, section, d.effect),
                duration: ticks(values, section, "duration_ticks", d.duration as f64),
                amplifier: num(values, section, "amplifier", d.amplifier as f64, 0.0, 9.0)
                    as i32,
                radius: num(values, section, "radius", d.radius, 0.5, 64.0),
                windup: ticks(values, section, "windup_ticks", d.windup as f64),
                damage: num(values, section, "damage", d.damage as f64, 0.0, 500.0) as f32,
                kind: kind(values, section, d.kind),
                particle: d.particle,
            }),
            Pattern::Pull(d) => Pattern::Pull(PullSpec {
                radius: num(values, section, "radius", d.radius, 0.5, 64.0),
                windup: ticks(values, section, "windup_ticks", d.windup as f64),
                strength: num(values, section, "strength", d.strength, 0.0, 20.0),
                upward: num(values, section, "upward", d.upward, 0.0, 20.0),
                damage: num(values, section, "damage", d.damage as f64, 0.0, 500.0) as f32,
                kind: kind(values, section, d.kind),
                toward: flag(values, section, "toward", d.toward),
                particle: d.particle,
            }),
            Pattern::Orbit(d) => Pattern::Orbit(OrbitSpec {
                damage: num(values, section, "damage", d.damage as f64, 0.0, 500.0) as f32,
                radius: num(values, section, "radius", d.radius, 0.5, 64.0),
                width: num(values, section, "half_width", d.width, 0.2, 16.0),
                height: num(values, section, "height", d.height, 0.0, 16.0),
                orbit_y: num(values, section, "orbit_y", d.orbit_y, 0.0, 16.0),
                blades: num(values, section, "blades", d.blades as f64, 1.0, 8.0) as i32,
                windup: ticks(values, section, "windup_ticks", d.windup as f64),
                lock: ticks(values, section, "lock_ticks", d.lock as f64),
                spin_ticks: ticks(values, section, "spin_ticks", d.spin_ticks as f64).max(1),
                kind: kind(values, section, d.kind),
                ..*d
            }),
            Pattern::Cage(d) => Pattern::Cage(CageSpec {
                damage: num(values, section, "damage", d.damage as f64, 0.0, 500.0) as f32,
                radius: num(values, section, "radius", d.radius, 0.5, 64.0),
                inner: num(values, section, "inner_radius", d.inner, 0.0, 64.0),
                width: num(values, section, "band", d.width, 0.2, 16.0),
                height: num(values, section, "height", d.height, 0.0, 16.0),
                pillars: num(values, section, "pillars", d.pillars as f64, 1.0, 16.0) as i32,
                windup: ticks(values, section, "windup_ticks", d.windup as f64),
                lock: ticks(values, section, "lock_ticks", d.lock as f64),
                shrink_ticks: ticks(values, section, "shrink_ticks", d.shrink_ticks as f64)
                    .max(1),
                kind: kind(values, section, d.kind),
                ..*d
            }),
            Pattern::Pillar(d) => Pattern::Pillar(PillarSpec {
                damage: num(values, section, "damage", d.damage as f64, 0.0, 500.0) as f32,
                radius: num(values, section, "radius", d.radius, 0.5, 64.0),
                rise: num(values, section, "rise", d.rise, 0.0, 64.0),
                height: num(values, section, "height", d.height, 0.0, 64.0),
                count: num(values, section, "count", d.count as f64, 1.0, 20.0) as i32,
                aim: ticks(values, section, "aim_ticks", d.aim as f64),
                lock: ticks(values, section, "lock_ticks", d.lock as f64),
                rise_ticks: ticks(values, section, "rise_ticks", d.rise_ticks as f64).max(1),
                spacing: ticks(values, section, "spacing_ticks", d.spacing as f64),
                kind: kind(values, section, d.kind),
                ..*d
            }),
            Pattern::Sweep(d) => Pattern::Sweep(SweepSpec {
                damage: num(values, section, "damage", d.damage as f64, 0.0, 500.0) as f32,
                length: num(values, section, "length", d.length, 1.0, 64.0),
                width: num(values, section, "half_width", d.width, 0.2, 16.0),
                arc_degrees: num(values, section, "arc_degrees", d.arc_degrees, 10.0, 360.0),
                height: num(values, section, "height", d.height, 0.0, 16.0),
                windup: ticks(values, section, "windup_ticks", d.windup as f64),
                lock: ticks(values, section, "lock_ticks", d.lock as f64),
                sweep_ticks: ticks(values, section, "sweep_ticks", d.sweep_ticks as f64).max(1),
                kind: kind(values, section, d.kind),
                ..*d
            }),
            Pattern::Wall(d) => Pattern::Wall(WallSpec {
                damage: num(values, section, "damage", d.damage as f64, 0.0, 500.0) as f32,
                width: num(values, section, "half_width", d.width, 0.5, 16.0),
                length: num(values, section, "length", d.length, 1.0, 64.0),
                height: num(values, section, "height", d.height, 0.0, 16.0),
                columns: num(values, section, "columns", d.columns as f64, 1.0, 9.0) as i32,
                windup: ticks(values, section, "windup_ticks", d.windup as f64),
                lock: ticks(values, section, "lock_ticks", d.lock as f64),
                travel_ticks: ticks(values, section, "travel_ticks", d.travel_ticks as f64)
                    .max(1),
                kind: kind(values, section, d.kind),
                ..*d
            }),
            Pattern::Pool(d) => Pattern::Pool(PoolSpec {
                damage: num(values, section, "damage", d.damage as f64, 0.0, 500.0) as f32,
                radius: num(values, section, "radius", d.radius, 0.5, 64.0),
                at_target: flag(values, section, "at_target", d.at_target),
                windup: ticks(values, section, "windup_ticks", d.windup as f64),
                duration: ticks(values, section, "duration_ticks", d.duration as f64).max(1),
                interval: ticks(values, section, "interval_ticks", d.interval as f64).max(1),
                kind: kind(values, section, d.kind),
                effect: effect(values, section, d.effect),
                effect_duration: ticks(
                    values,
                    section,
                    "effect_duration_ticks",
                    d.effect_duration as f64,
                ),
                effect_amplifier: num(
                    values,
                    section,
                    "effect_amplifier",
                    d.effect_amplifier as f64,
                    0.0,
                    9.0,
                ) as i32,
                ..*d
            }),
            Pattern::Chain(d) => Pattern::Chain(ChainSpec {
                damage: num(values, section, "damage", d.damage as f64, 0.0, 500.0) as f32,
                radius: num(values, section, "radius", d.radius, 0.5, 64.0),
                count: num(values, section, "count", d.count as f64, 1.0, 16.0) as i32,
                step_ticks: ticks(values, section, "step_ticks", d.step_ticks as f64).max(1),
                warn: ticks(values, section, "warn_ticks", d.warn as f64),
                kind: kind(values, section, d.kind),
                ..*d
            }),
        }
    }
}

fn num(values: &Values, section: &str, key: &str, default: f64, min: f64, max: f64) -> f64 {
    values.ranged(&format!("{section}.{key}"), default, min, max)
}

fn ticks(values: &Values, section: &str, key: &str, default: f64) -> i32 {
    (num(values, section, key, default, 0.0, 2400.0)).round() as i32
}

fn effect(values: &Values, section: &str, default: &'static str) -> &'static str {
    let name = values.text(&format!("{section}.effect"), default);
    const KNOWN: [&str; 23] = [
        "minecraft:poison",
        "minecraft:weakness",
        "minecraft:slowness",
        "minecraft:blindness",
        "minecraft:darkness",
        "minecraft:hunger",
        "minecraft:nausea",
        "minecraft:levitation",
        "minecraft:glowing",
        "minecraft:mining_fatigue",
        "minecraft:wither",
        "minecraft:instant_damage",
        "minecraft:instant_health",
        "minecraft:regeneration",
        "minecraft:resistance",
        "minecraft:absorption",
        "minecraft:strength",
        "minecraft:speed",
        "minecraft:jump_boost",
        "minecraft:fire_resistance",
        "minecraft:water_breathing",
        "minecraft:invisibility",
        "minecraft:slow_falling",
    ];
    KNOWN
        .iter()
        .copied()
        .find(|known| *known == name.trim())
        .unwrap_or(default)
}

fn flag(values: &Values, section: &str, key: &str, default: bool) -> bool {
    values.flag(&format!("{section}.{key}"), default)
}

fn kind(values: &Values, section: &str, default: Kind) -> Kind {
    match values
        .text(&format!("{section}.kind"), kind_name(default))
        .trim()
        .to_ascii_lowercase()
        .as_str()
    {
        "soul" => Kind::Soul,
        _ => Kind::Physical,
    }
}

pub fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Physical => "physical",
        Kind::Soul => "soul",
    }
}

/// A vanilla armor or weapon piece, made the boss's own with vanilla components only.
#[derive(Clone, Copy)]
pub struct GearPiece {
    pub slot: EquipmentSlot,
    pub item: &'static str,
    pub name: &'static str,
    pub lore: &'static [&'static str],
    pub enchants: &'static [(&'static str, i32)],
    /// A dyed-leather color (0xRRGGBB), when the item takes one.
    pub color: Option<i32>,
}

/// A slow ambient ring around the body.
#[derive(Clone, Copy)]
pub struct Aura {
    pub particle: P,
    pub radius: f64,
    pub height: f64,
    pub every: i32,
}

/// What a boss's final death looks and sounds like.
#[derive(Clone, Copy)]
pub struct DeathFx {
    pub particle: P,
    pub burst: P,
    pub display: Option<Display>,
    pub pieces: usize,
    pub sound: &'static str,
    pub glow: i32,
}
