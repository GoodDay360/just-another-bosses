//! the common::passive brain's shared boss profile (adapted from the common::mob brain's framework, with summon rites in
//! place of natural promotion): one data description per mob, read by the one generic brain in
//! [`super::boss`] and the reusable attacks in [`super::attacks`].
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

/// How a rite calls a boss: a 3x3 altar (top row first, `None` in the middle) and the offering
/// dropped into the middle. Both the `/boss` page and the rite's check read this.
pub struct RiteDef {
    /// The blocks to place, as a flat 3x3 altar. The middle stays empty for the offering.
    pub grid: [[Option<&'static str>; 3]; 3],
    /// The offering item dropped in the middle.
    pub offering: &'static str,
    /// How many of it.
    pub count: u32,
    /// The rite page's note lines: how to lay it, and what to place last.
    pub note: &'static [&'static str],
    /// The display piece the ritual gathers and raises (an item id).
    pub display: &'static str,
    /// The ritual's particle.
    pub particle: P,
    /// The sound the ritual opens with.
    pub sound: &'static str,
}

/// One mob's boss version.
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
    /// The tag that marks a summoned boss of this kind.
    pub marker: &'static str,
    /// Its rite: the altar and offering that call it (shown in `/boss`).
    pub rite: RiteDef,
    /// Its hide beneath any gear, put back to vanilla in `clean_up`.
    pub base_armor: f64,
    pub base_toughness: f64,
    /// Its own blows between signature attacks.
    pub melee_damage: f64,
    pub knockback: f64,
    /// The whole fight's health, in times vanilla's ([boss] health_scale).
    pub health_scale: f64,
    /// The extra armor it puts on below a share of its health (`common::armor`), and the
    /// toughness that comes with it. Written into its default config, read back at runtime.
    pub armor_below: f64,
    pub armor_bonus: f64,
    pub toughness_bonus: f64,
    /// A copper golem's weathering is frozen, so the boss never turns into a statue.
    pub no_weathering: bool,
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
    /// A cage of props closing on marked ground.
    Cage(CageSpec),
    /// Radial lanes from the boss, with safe wedges between them.
    Spokes(SpokesSpec),
    /// A visible chain to one target that hauls them toward the boss.
    Tether(TetherSpec),
    /// Spectral blades circling the boss, then diving at marked ground in turn.
    Blades(BladesSpec),
    /// A leap over a marked landing circle, ending in a crash.
    Leap(LeapSpec),
    /// An aimed fan in front of the boss.
    Cone(ConeSpec),
    /// A wide wall that rolls outward from the boss.
    Wall(WallSpec),
    /// A clock hand sweeping an arc around the boss.
    Sweep(SweepSpec),
    /// Marked zones that strike one after another.
    Clock(ClockSpec),
    /// Props rising at marked spots, then bursting.
    Construct(ConstructSpec),
    /// A rolling construct travelling down a lane.
    Roll(RollSpec),
    /// Lobbed pods that sprout and burst on marked ground.
    Pod(PodSpec),
    /// A fissure racing down a lane from the boss.
    Fissure(FissureSpec),
    /// A burrowing mound racing down a lane, then the boss erupting at the end.
    Burrow(BurrowSpec),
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
    Crit,
    Enchanted,
    Glow,
    Snowflake,
    Snowball,
    Witch,
    Poof,
    Mycelium,
    Composter,
    WaxOn,
    WaxOff,
    DustPlume,
    CopperFire,
    Spore,
}

impl P {
    pub fn key(self) -> Option<mod_api::ParticleKey> {
        let p = super::fx::particles()?;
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
            P::Portal | P::ReversePortal => p.reverse_portal,
            P::Crit => p.crit,
            P::Enchanted => p.enchanted_hit,
            P::Glow => p.glow,
            P::Snowflake => p.snowflake,
            P::Snowball => p.snowball,
            P::Witch => p.witch,
            P::Poof => p.poof,
            P::Mycelium => p.mycelium,
            P::Composter => p.composter,
            P::WaxOn => p.wax_on,
            P::WaxOff => p.wax_off,
            P::DustPlume => p.dust_plume,
            P::CopperFire => p.copper_fire_flame,
            P::Spore => p.spore,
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
    /// Whether a raised shield facing the lane can block it.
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

/// A cage of props closing on marked ground.
#[derive(Clone, Copy)]
pub struct CageSpec {
    pub damage: f32,
    pub radius: f64,
    pub windup: i32,
    pub lock: i32,
    pub bars: i32,
    pub kind: Kind,
    pub particle: P,
    pub display: Display,
    pub glow: i32,
}

/// Radial lanes from the boss, safe between them.
#[derive(Clone, Copy)]
pub struct SpokesSpec {
    pub damage: f32,
    pub radius: f64,
    pub spokes: i32,
    pub width: f64,
    pub windup: i32,
    pub lock: i32,
    pub kind: Kind,
    pub particle: P,
    pub display: Option<Display>,
    pub display_scale: f32,
    pub glow: i32,
}

/// A visible chain to one target that hauls them toward the boss.
#[derive(Clone, Copy)]
pub struct TetherSpec {
    pub damage: f32,
    pub windup: i32,
    pub lock: i32,
    pub range: f64,
    pub strength: f64,
    pub upward: f64,
    pub kind: Kind,
    pub particle: P,
    pub display: Display,
    pub links: i32,
    pub glow: i32,
}

/// Spectral blades circling the boss, then diving at marked ground in turn.
#[derive(Clone, Copy)]
pub struct BladesSpec {
    pub damage: f32,
    pub radius: f64,
    pub count: i32,
    pub aim: i32,
    pub lock: i32,
    pub fall: i32,
    pub spacing: i32,
    pub kind: Kind,
    pub particle: P,
    pub display: Display,
    pub display_scale: f32,
    pub glow: i32,
}

/// A leap over a marked landing circle, ending in a crash.
#[derive(Clone, Copy)]
pub struct LeapSpec {
    pub damage: f32,
    pub radius: f64,
    pub windup: i32,
    pub lock: i32,
    pub flight: i32,
    pub height: f64,
    pub kind: Kind,
    pub particle: P,
}

/// An aimed fan in front of the boss.
#[derive(Clone, Copy)]
pub struct ConeSpec {
    pub damage: f32,
    pub radius: f64,
    pub half_angle: f64,
    pub windup: i32,
    pub lock: i32,
    pub kind: Kind,
    pub particle: P,
    pub blockable: bool,
}

/// A wide wall that rolls outward from the boss.
#[derive(Clone, Copy)]
pub struct WallSpec {
    pub damage: f32,
    pub length: f64,
    pub width: f64,
    pub windup: i32,
    pub lock: i32,
    pub kind: Kind,
    pub particle: P,
    pub display: Display,
    pub display_scale: f32,
    pub glow: i32,
}

/// A clock hand sweeping an arc around the boss.
#[derive(Clone, Copy)]
pub struct SweepSpec {
    pub damage: f32,
    pub radius: f64,
    pub width: f64,
    pub windup: i32,
    pub lock: i32,
    pub sweep: i32,
    pub arc: f64,
    pub kind: Kind,
    pub particle: P,
    pub blockable: bool,
}

/// Marked zones that strike one after another.
#[derive(Clone, Copy)]
pub struct ClockSpec {
    pub damage: f32,
    pub radius: f64,
    pub count: i32,
    pub windup: i32,
    pub lock: i32,
    pub interval: i32,
    pub kind: Kind,
    pub particle: P,
    pub display: Display,
    pub display_scale: f32,
    pub glow: i32,
}

/// Props rising at marked spots, then bursting.
#[derive(Clone, Copy)]
pub struct ConstructSpec {
    pub damage: f32,
    pub radius: f64,
    pub ring: f64,
    pub count: i32,
    pub windup: i32,
    pub lock: i32,
    pub kind: Kind,
    pub particle: P,
    pub display: Display,
    /// The piece on top, when the prop has a head or cap of its own.
    pub top: Option<Display>,
    pub pieces: i32,
    pub stack: f64,
    pub display_scale: f32,
    pub glow: i32,
}

/// A rolling construct travelling down a lane.
#[derive(Clone, Copy)]
pub struct RollSpec {
    pub damage: f32,
    pub crash_damage: f32,
    pub radius: f64,
    pub length: f64,
    pub width: f64,
    pub windup: i32,
    pub lock: i32,
    pub speed: f64,
    pub kind: Kind,
    pub particle: P,
    pub display: Display,
    pub display_scale: f32,
    pub glow: i32,
    pub blockable: bool,
}

/// Lobbed pods that sprout and burst on marked ground.
#[derive(Clone, Copy)]
pub struct PodSpec {
    pub damage: f32,
    pub radius: f64,
    pub count: i32,
    pub aim: i32,
    pub lock: i32,
    pub travel: i32,
    pub grow: i32,
    pub spacing: i32,
    pub kind: Kind,
    pub particle: P,
    pub display: Display,
    pub display_scale: f32,
    pub glow: i32,
}

/// A fissure racing down a lane from the boss.
#[derive(Clone, Copy)]
pub struct FissureSpec {
    pub damage: f32,
    pub length: f64,
    pub width: f64,
    pub windup: i32,
    pub lock: i32,
    pub travel: i32,
    pub kind: Kind,
    pub particle: P,
    pub display: Option<Display>,
    pub display_scale: f32,
    pub glow: i32,
}

/// A burrowing mound racing down a lane, then the boss erupting at the end.
#[derive(Clone, Copy)]
pub struct BurrowSpec {
    pub damage: f32,
    pub crash_damage: f32,
    pub radius: f64,
    pub length: f64,
    pub width: f64,
    pub windup: i32,
    pub lock: i32,
    pub travel: i32,
    pub kind: Kind,
    pub particle: P,
    pub display: Display,
    pub display_scale: f32,
    pub glow: i32,
    pub blockable: bool,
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
                    "# The strip's damage, reach and width.\nkind = \"{}\"\ndamage = {}\nlength = {}\nhalf_width = {}\nwindup_ticks = {}\nlock_ticks = {}\ndash = {}\ndash_speed = {}\ncrash_damage = {}\ncrash_radius = {}\n",
                    kind_name(s.kind), s.damage, s.length, s.width, s.windup, s.lock, s.dash,
                    s.dash_speed, s.crash_damage, s.crash_radius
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
                    "# The thrown shots.\nkind = \"{}\"\ndamage = {}\nradius = {}\ncount = {}\ninterval_ticks = {}\nspeed = {}\n",
                    kind_name(s.kind), s.damage, s.radius, s.count, s.interval, s.speed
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
            Pattern::Cage(s) => {
                text.push_str(&format!(
                    "# The closing cage's damage, zone, wind-up and bar count.\nkind = \"{}\"\ndamage = {}\nradius = {}\nwindup_ticks = {}\nlock_ticks = {}\nbars = {}\n",
                    kind_name(s.kind), s.damage, s.radius, s.windup, s.lock, s.bars
                ));
            }
            Pattern::Spokes(s) => {
                text.push_str(&format!(
                    "# The radial lanes' damage, reach, count, half-width, wind-up and lock.\nkind = \"{}\"\ndamage = {}\nradius = {}\nspokes = {}\nhalf_width = {}\nwindup_ticks = {}\nlock_ticks = {}\n",
                    kind_name(s.kind), s.damage, s.radius, s.spokes, s.width, s.windup, s.lock
                ));
            }
            Pattern::Tether(s) => {
                text.push_str(&format!(
                    "# The tether's damage, wind-up, lock, reach and haul.\nkind = \"{}\"\ndamage = {}\nwindup_ticks = {}\nlock_ticks = {}\nrange = {}\nstrength = {}\nupward = {}\n",
                    kind_name(s.kind), s.damage, s.windup, s.lock, s.range, s.strength, s.upward
                ));
            }
            Pattern::Blades(s) => {
                text.push_str(&format!(
                    "# The blades' damage, zone, count, aim, lock, fall and spacing.\nkind = \"{}\"\ndamage = {}\nradius = {}\ncount = {}\naim_ticks = {}\nlock_ticks = {}\nfall_ticks = {}\nspacing_ticks = {}\n",
                    kind_name(s.kind), s.damage, s.radius, s.count, s.aim, s.lock, s.fall, s.spacing
                ));
            }
            Pattern::Leap(s) => {
                text.push_str(&format!(
                    "# The leap's damage, landing zone, wind-up, lock, flight and arc height.\nkind = \"{}\"\ndamage = {}\nradius = {}\nwindup_ticks = {}\nlock_ticks = {}\nflight_ticks = {}\nheight = {}\n",
                    kind_name(s.kind), s.damage, s.radius, s.windup, s.lock, s.flight, s.height
                ));
            }
            Pattern::Cone(s) => {
                text.push_str(&format!(
                    "# The fan's damage, reach, half-angle, wind-up and lock.\nkind = \"{}\"\ndamage = {}\nradius = {}\nhalf_angle_degrees = {}\nwindup_ticks = {}\nlock_ticks = {}\n",
                    kind_name(s.kind), s.damage, s.radius, s.half_angle, s.windup, s.lock
                ));
            }
            Pattern::Wall(s) => {
                text.push_str(&format!(
                    "# The wall's damage, reach, half-width, wind-up and lock.\nkind = \"{}\"\ndamage = {}\nlength = {}\nhalf_width = {}\nwindup_ticks = {}\nlock_ticks = {}\n",
                    kind_name(s.kind), s.damage, s.length, s.width, s.windup, s.lock
                ));
            }
            Pattern::Sweep(s) => {
                text.push_str(&format!(
                    "# The clock hand's damage, reach, half-width, arc, sweep, wind-up and lock.\nkind = \"{}\"\ndamage = {}\nradius = {}\nhalf_width = {}\narc_degrees = {}\nsweep_ticks = {}\nwindup_ticks = {}\nlock_ticks = {}\n",
                    kind_name(s.kind), s.damage, s.radius, s.width, s.arc, s.sweep, s.windup, s.lock
                ));
            }
            Pattern::Clock(s) => {
                text.push_str(&format!(
                    "# The zone sequence's damage, zone, count, interval, wind-up and lock.\nkind = \"{}\"\ndamage = {}\nradius = {}\ncount = {}\ninterval_ticks = {}\nwindup_ticks = {}\nlock_ticks = {}\n",
                    kind_name(s.kind), s.damage, s.radius, s.count, s.interval, s.windup, s.lock
                ));
            }
            Pattern::Construct(s) => {
                text.push_str(&format!(
                    "# The risen props' damage, zone, ring, count, wind-up and lock.\nkind = \"{}\"\ndamage = {}\nradius = {}\nring = {}\ncount = {}\nwindup_ticks = {}\nlock_ticks = {}\n",
                    kind_name(s.kind), s.damage, s.radius, s.ring, s.count, s.windup, s.lock
                ));
            }
            Pattern::Roll(s) => {
                text.push_str(&format!(
                    "# The rolling construct's path and crash damage, lane, wind-up, lock and speed.\nkind = \"{}\"\ndamage = {}\ncrash_damage = {}\nlength = {}\nhalf_width = {}\nradius = {}\nspeed = {}\nwindup_ticks = {}\nlock_ticks = {}\n",
                    kind_name(s.kind), s.damage, s.crash_damage, s.length, s.width, s.radius, s.speed, s.windup, s.lock
                ));
            }
            Pattern::Pod(s) => {
                text.push_str(&format!(
                    "# The pods' damage, zone, count, aim, lock, travel, grow and spacing.\nkind = \"{}\"\ndamage = {}\nradius = {}\ncount = {}\naim_ticks = {}\nlock_ticks = {}\ntravel_ticks = {}\ngrow_ticks = {}\nspacing_ticks = {}\n",
                    kind_name(s.kind), s.damage, s.radius, s.count, s.aim, s.lock, s.travel, s.grow, s.spacing
                ));
            }
            Pattern::Fissure(s) => {
                text.push_str(&format!(
                    "# The fissure's damage, lane, travel, wind-up and lock.\nkind = \"{}\"\ndamage = {}\nlength = {}\nhalf_width = {}\ntravel_ticks = {}\nwindup_ticks = {}\nlock_ticks = {}\n",
                    kind_name(s.kind), s.damage, s.length, s.width, s.travel, s.windup, s.lock
                ));
            }
            Pattern::Burrow(s) => {
                text.push_str(&format!(
                    "# The burrow's path and crash damage, lane, wind-up, lock and travel.\nkind = \"{}\"\ndamage = {}\ncrash_damage = {}\nlength = {}\nhalf_width = {}\nradius = {}\ntravel_ticks = {}\nwindup_ticks = {}\nlock_ticks = {}\n",
                    kind_name(s.kind), s.damage, s.crash_damage, s.length, s.width, s.radius, s.travel, s.windup, s.lock
                ));
            }
        }
        text
    }

    /// Reads its `[section]` back, falling back to its default struct for missing keys.
    pub fn load(&self, values: &Values, section: &str) -> Self {
        match self {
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
            Pattern::Cage(d) => Pattern::Cage(CageSpec {
                damage: num(values, section, "damage", d.damage as f64, 0.0, 500.0) as f32,
                radius: num(values, section, "radius", d.radius, 0.5, 64.0),
                windup: ticks(values, section, "windup_ticks", d.windup as f64),
                lock: ticks(values, section, "lock_ticks", d.lock as f64),
                bars: num(values, section, "bars", d.bars as f64, 3.0, 24.0) as i32,
                kind: kind(values, section, d.kind),
                ..*d
            }),
            Pattern::Spokes(d) => Pattern::Spokes(SpokesSpec {
                damage: num(values, section, "damage", d.damage as f64, 0.0, 500.0) as f32,
                radius: num(values, section, "radius", d.radius, 0.5, 64.0),
                spokes: num(values, section, "spokes", d.spokes as f64, 2.0, 20.0) as i32,
                width: num(values, section, "half_width", d.width, 0.05, 8.0),
                windup: ticks(values, section, "windup_ticks", d.windup as f64),
                lock: ticks(values, section, "lock_ticks", d.lock as f64),
                kind: kind(values, section, d.kind),
                ..*d
            }),
            Pattern::Tether(d) => Pattern::Tether(TetherSpec {
                damage: num(values, section, "damage", d.damage as f64, 0.0, 500.0) as f32,
                windup: ticks(values, section, "windup_ticks", d.windup as f64),
                lock: ticks(values, section, "lock_ticks", d.lock as f64),
                range: num(values, section, "range", d.range, 1.0, 64.0),
                strength: num(values, section, "strength", d.strength, 0.0, 20.0),
                upward: num(values, section, "upward", d.upward, 0.0, 20.0),
                kind: kind(values, section, d.kind),
                ..*d
            }),
            Pattern::Blades(d) => Pattern::Blades(BladesSpec {
                damage: num(values, section, "damage", d.damage as f64, 0.0, 500.0) as f32,
                radius: num(values, section, "radius", d.radius, 0.5, 64.0),
                count: num(values, section, "count", d.count as f64, 1.0, 8.0) as i32,
                aim: ticks(values, section, "aim_ticks", d.aim as f64),
                lock: ticks(values, section, "lock_ticks", d.lock as f64),
                fall: ticks(values, section, "fall_ticks", d.fall as f64),
                spacing: ticks(values, section, "spacing_ticks", d.spacing as f64),
                kind: kind(values, section, d.kind),
                ..*d
            }),
            Pattern::Leap(d) => Pattern::Leap(LeapSpec {
                damage: num(values, section, "damage", d.damage as f64, 0.0, 500.0) as f32,
                radius: num(values, section, "radius", d.radius, 0.5, 64.0),
                windup: ticks(values, section, "windup_ticks", d.windup as f64),
                lock: ticks(values, section, "lock_ticks", d.lock as f64),
                flight: ticks(values, section, "flight_ticks", d.flight as f64),
                height: num(values, section, "height", d.height, 0.0, 64.0),
                kind: kind(values, section, d.kind),
                ..*d
            }),
            Pattern::Cone(d) => Pattern::Cone(ConeSpec {
                damage: num(values, section, "damage", d.damage as f64, 0.0, 500.0) as f32,
                radius: num(values, section, "radius", d.radius, 0.5, 64.0),
                half_angle: num(values, section, "half_angle_degrees", d.half_angle, 5.0, 180.0),
                windup: ticks(values, section, "windup_ticks", d.windup as f64),
                lock: ticks(values, section, "lock_ticks", d.lock as f64),
                kind: kind(values, section, d.kind),
                ..*d
            }),
            Pattern::Wall(d) => Pattern::Wall(WallSpec {
                damage: num(values, section, "damage", d.damage as f64, 0.0, 500.0) as f32,
                length: num(values, section, "length", d.length, 1.0, 64.0),
                width: num(values, section, "half_width", d.width, 0.5, 32.0),
                windup: ticks(values, section, "windup_ticks", d.windup as f64),
                lock: ticks(values, section, "lock_ticks", d.lock as f64),
                kind: kind(values, section, d.kind),
                ..*d
            }),
            Pattern::Sweep(d) => Pattern::Sweep(SweepSpec {
                damage: num(values, section, "damage", d.damage as f64, 0.0, 500.0) as f32,
                radius: num(values, section, "radius", d.radius, 1.0, 64.0),
                width: num(values, section, "half_width", d.width, 0.1, 8.0),
                windup: ticks(values, section, "windup_ticks", d.windup as f64),
                lock: ticks(values, section, "lock_ticks", d.lock as f64),
                sweep: ticks(values, section, "sweep_ticks", d.sweep as f64),
                arc: num(values, section, "arc_degrees", d.arc, 10.0, 360.0),
                kind: kind(values, section, d.kind),
                ..*d
            }),
            Pattern::Clock(d) => Pattern::Clock(ClockSpec {
                damage: num(values, section, "damage", d.damage as f64, 0.0, 500.0) as f32,
                radius: num(values, section, "radius", d.radius, 0.5, 64.0),
                count: num(values, section, "count", d.count as f64, 1.0, 8.0) as i32,
                windup: ticks(values, section, "windup_ticks", d.windup as f64),
                lock: ticks(values, section, "lock_ticks", d.lock as f64),
                interval: ticks(values, section, "interval_ticks", d.interval as f64),
                kind: kind(values, section, d.kind),
                ..*d
            }),
            Pattern::Construct(d) => Pattern::Construct(ConstructSpec {
                damage: num(values, section, "damage", d.damage as f64, 0.0, 500.0) as f32,
                radius: num(values, section, "radius", d.radius, 0.5, 64.0),
                ring: num(values, section, "ring", d.ring, 0.0, 32.0),
                count: num(values, section, "count", d.count as f64, 1.0, 6.0) as i32,
                windup: ticks(values, section, "windup_ticks", d.windup as f64),
                lock: ticks(values, section, "lock_ticks", d.lock as f64),
                kind: kind(values, section, d.kind),
                ..*d
            }),
            Pattern::Roll(d) => Pattern::Roll(RollSpec {
                damage: num(values, section, "damage", d.damage as f64, 0.0, 500.0) as f32,
                crash_damage: num(values, section, "crash_damage", d.crash_damage as f64, 0.0, 500.0) as f32,
                radius: num(values, section, "radius", d.radius, 0.5, 32.0),
                length: num(values, section, "length", d.length, 1.0, 64.0),
                width: num(values, section, "half_width", d.width, 0.2, 16.0),
                windup: ticks(values, section, "windup_ticks", d.windup as f64),
                lock: ticks(values, section, "lock_ticks", d.lock as f64),
                speed: num(values, section, "speed", d.speed, 0.1, 20.0),
                kind: kind(values, section, d.kind),
                ..*d
            }),
            Pattern::Pod(d) => Pattern::Pod(PodSpec {
                damage: num(values, section, "damage", d.damage as f64, 0.0, 500.0) as f32,
                radius: num(values, section, "radius", d.radius, 0.5, 32.0),
                count: num(values, section, "count", d.count as f64, 1.0, 8.0) as i32,
                aim: ticks(values, section, "aim_ticks", d.aim as f64),
                lock: ticks(values, section, "lock_ticks", d.lock as f64),
                travel: ticks(values, section, "travel_ticks", d.travel as f64),
                grow: ticks(values, section, "grow_ticks", d.grow as f64),
                spacing: ticks(values, section, "spacing_ticks", d.spacing as f64),
                kind: kind(values, section, d.kind),
                ..*d
            }),
            Pattern::Fissure(d) => Pattern::Fissure(FissureSpec {
                damage: num(values, section, "damage", d.damage as f64, 0.0, 500.0) as f32,
                length: num(values, section, "length", d.length, 1.0, 64.0),
                width: num(values, section, "half_width", d.width, 0.2, 16.0),
                windup: ticks(values, section, "windup_ticks", d.windup as f64),
                lock: ticks(values, section, "lock_ticks", d.lock as f64),
                travel: ticks(values, section, "travel_ticks", d.travel as f64),
                kind: kind(values, section, d.kind),
                ..*d
            }),
            Pattern::Burrow(d) => Pattern::Burrow(BurrowSpec {
                damage: num(values, section, "damage", d.damage as f64, 0.0, 500.0) as f32,
                crash_damage: num(values, section, "crash_damage", d.crash_damage as f64, 0.0, 500.0) as f32,
                radius: num(values, section, "radius", d.radius, 0.5, 32.0),
                length: num(values, section, "length", d.length, 1.0, 64.0),
                width: num(values, section, "half_width", d.width, 0.2, 16.0),
                windup: ticks(values, section, "windup_ticks", d.windup as f64),
                lock: ticks(values, section, "lock_ticks", d.lock as f64),
                travel: ticks(values, section, "travel_ticks", d.travel as f64),
                kind: kind(values, section, d.kind),
                ..*d
            }),
        }
    }

    /// The section's default text, for testing and generation.
    pub fn defaults(&self, section: &str) -> String {
        self.config(section)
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
