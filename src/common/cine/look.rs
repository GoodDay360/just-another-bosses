//! What a particle effect looks like, and drawing it within the tick's [`budget`].
//!
//! [`Pt`] names a wide set of vanilla particles (requested once at startup); a [`Look`] is one
//! of them with its colour, size or block, and how each spot scatters. Shapes go out through
//! `send_particles_at`: a whole ring or strip is one host call.
//!
//! Vanilla sends particles to players within 32 blocks of each spot.
use std::sync::OnceLock;

use mod_api::{BlockState, LevelRef, ParticleKey, ParticleOptions, Registrar, ServerHost};

use super::budget::{self, Tier};
use super::shape::P;

macro_rules! particles {
    ($($name:ident = $id:literal,)*) => {
        /// A vanilla particle.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[repr(usize)]
        pub enum Pt { $($name,)* }
        const IDS: &[&str] = &[$($id,)*];
    };
}

particles! {
    // Light and blasts.
    Flash = "minecraft:flash",
    Explosion = "minecraft:explosion",
    ExplosionEmitter = "minecraft:explosion_emitter",
    Gust = "minecraft:gust",
    GustEmitter = "minecraft:gust_emitter_large",
    SonicBoom = "minecraft:sonic_boom",
    SweepAttack = "minecraft:sweep_attack",
    Crit = "minecraft:crit",
    EnchantedHit = "minecraft:enchanted_hit",
    EndRod = "minecraft:end_rod",
    Firework = "minecraft:firework",
    Totem = "minecraft:totem_of_undying",
    ElectricSpark = "minecraft:electric_spark",
    Glow = "minecraft:glow",
    Enchant = "minecraft:enchant",
    // Fire.
    Flame = "minecraft:flame",
    SmallFlame = "minecraft:small_flame",
    SoulFlame = "minecraft:soul_fire_flame",
    CopperFlame = "minecraft:copper_fire_flame",
    Lava = "minecraft:lava",
    DrippingLava = "minecraft:dripping_lava",
    FallingLava = "minecraft:falling_lava",
    LandingLava = "minecraft:landing_lava",
    // Smoke, ash and dust.
    Smoke = "minecraft:smoke",
    LargeSmoke = "minecraft:large_smoke",
    SignalSmoke = "minecraft:campfire_signal_smoke",
    CosySmoke = "minecraft:campfire_cosy_smoke",
    Cloud = "minecraft:cloud",
    Poof = "minecraft:poof",
    Ash = "minecraft:ash",
    WhiteAsh = "minecraft:white_ash",
    DustPlume = "minecraft:dust_plume",
    // Souls, the void and the End.
    Soul = "minecraft:soul",
    SculkSoul = "minecraft:sculk_soul",
    SculkPop = "minecraft:sculk_charge_pop",
    Portal = "minecraft:portal",
    ReversePortal = "minecraft:reverse_portal",
    DragonBreath = "minecraft:dragon_breath",
    SquidInk = "minecraft:squid_ink",
    GlowInk = "minecraft:glow_squid_ink",
    TrialOmen = "minecraft:trial_omen",
    RaidOmen = "minecraft:raid_omen",
    OminousSpawning = "minecraft:ominous_spawning",
    VaultConnection = "minecraft:vault_connection",
    Witch = "minecraft:witch",
    Effect = "minecraft:effect",
    InstantEffect = "minecraft:instant_effect",
    // Water and cold.
    Splash = "minecraft:splash",
    FallingWater = "minecraft:falling_water",
    Bubble = "minecraft:bubble",
    BubbleColumn = "minecraft:bubble_column_up",
    BubblePop = "minecraft:bubble_pop",
    Nautilus = "minecraft:nautilus",
    Dolphin = "minecraft:dolphin",
    Snowflake = "minecraft:snowflake",
    ItemSnowball = "minecraft:item_snowball",
    // Life and rot.
    Spore = "minecraft:falling_spore_blossom",
    SporeAir = "minecraft:spore_blossom_air",
    Mycelium = "minecraft:mycelium",
    Composter = "minecraft:composter",
    CherryLeaves = "minecraft:cherry_leaves",
    PaleLeaves = "minecraft:pale_oak_leaves",
    ItemSlime = "minecraft:item_slime",
    Infested = "minecraft:infested",
    Angry = "minecraft:angry_villager",
    Scrape = "minecraft:scrape",
    WaxOn = "minecraft:wax_on",
    WaxOff = "minecraft:wax_off",
    // Coloured: dust (`Look::dust`), dust fading to a second colour, blocks.
    Dust = "minecraft:dust",
    DustFade = "minecraft:dust_color_transition",
    Block = "minecraft:block",
    BlockCrumble = "minecraft:block_crumble",
    DustPillar = "minecraft:dust_pillar",
    FallingDust = "minecraft:falling_dust",
}

static KEYS: OnceLock<Vec<ParticleKey>> = OnceLock::new();

/// Requests every [`Pt`] from the game, once at startup.
pub fn register(r: &mut dyn Registrar) {
    let _ = KEYS.set(IDS.iter().map(|id| r.particle_key(id)).collect());
}

fn key(pt: Pt) -> Option<ParticleKey> {
    KEYS.get().and_then(|keys| keys.get(pt as usize).copied())
}

/// How a particle effect looks.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub pt: Pt,
    pub color: [f32; 3],
    pub to_color: [f32; 3],
    pub scale: f32,
    /// For [`Pt::Block`], [`Pt::BlockCrumble`], [`Pt::DustPillar`], [`Pt::FallingDust`]: the block.
    pub block: Option<&'static str>,
    /// Each spot's Gaussian scatter, its motion, and particles per spot.
    pub spread: P,
    pub speed: f64,
    pub count: i32,
}

impl Look {
    pub const fn of(pt: Pt) -> Self {
        Self {
            pt,
            color: [1.0, 1.0, 1.0],
            to_color: [1.0, 1.0, 1.0],
            scale: 1.0,
            block: None,
            spread: [0.0; 3],
            speed: 0.0,
            count: 1,
        }
    }

    /// Dust of `rgb` (0xRRGGBB) at `scale` (up to 4).
    pub const fn dust(rgb: u32, scale: f32) -> Self {
        Self {
            color: rgb_f(rgb),
            scale,
            ..Self::of(Pt::Dust)
        }
    }

    /// Dust that fades from `from` to `to`.
    pub const fn fade(from: u32, to: u32, scale: f32) -> Self {
        Self {
            color: rgb_f(from),
            to_color: rgb_f(to),
            scale,
            ..Self::of(Pt::DustFade)
        }
    }

    /// Bits of `block` (`minecraft:deepslate`) breaking off: [`Pt::Block`].
    pub const fn block(block: &'static str) -> Self {
        Self {
            block: Some(block),
            ..Self::of(Pt::Block)
        }
    }

    /// A [`Pt`] that takes a colour (flash, entity effects, tinted leaves).
    pub const fn tinted(pt: Pt, rgb: u32) -> Self {
        Self {
            color: rgb_f(rgb),
            ..Self::of(pt)
        }
    }

    pub const fn spread(self, x: f64, y: f64, z: f64) -> Self {
        Self {
            spread: [x, y, z],
            ..self
        }
    }

    pub const fn speed(self, speed: f64) -> Self {
        Self { speed, ..self }
    }

    pub const fn count(self, count: i32) -> Self {
        Self { count, ..self }
    }

    pub const fn sized(self, scale: f32) -> Self {
        Self { scale, ..self }
    }

    fn options(&self) -> Option<ParticleOptions> {
        let ty = key(self.pt)?;
        Some(ParticleOptions {
            color: [self.color[0], self.color[1], self.color[2], 1.0],
            to_color: self.to_color,
            scale: self.scale,
            ..ParticleOptions::simple(ty)
        })
    }

    fn state(&self, host: &dyn ServerHost) -> Option<BlockState> {
        self.block.and_then(|name| host.block_state_id(name))
    }
}

pub const fn rgb_f(rgb: u32) -> [f32; 3] {
    [
        ((rgb >> 16) & 0xFF) as f32 / 255.0,
        ((rgb >> 8) & 0xFF) as f32 / 255.0,
        (rgb & 0xFF) as f32 / 255.0,
    ]
}

/// Draws `look` at every one of `points` in one call, if `tier`'s pool covers it. A shape too
/// big for what's left is thinned (every other point, and so on) rather than dropped, unless
/// even a quarter of it won't fit.
pub fn draw(host: &mut dyn ServerHost, level: LevelRef, look: &Look, points: &[P], tier: Tier) {
    if points.is_empty() {
        return;
    }
    let Some(options) = look.options() else {
        return;
    };
    let state = look.state(&*host);
    if look.block.is_some() && state.is_none() {
        return;
    }
    let per = look.count.max(1) as usize;
    let mut step = 1;
    while step <= 4 {
        let n = points.len().div_ceil(step);
        if budget::spend(tier, n * per) {
            if step == 1 {
                level.send_particles_at(host, &options, state, points, look.spread, look.speed, look.count);
            } else {
                let thinned: Vec<P> = points.iter().step_by(step).copied().collect();
                level.send_particles_at(host, &options, state, &thinned, look.spread, look.speed, look.count);
            }
            return;
        }
        step *= 2;
    }
}

/// Draws `look` once around `at` (its `count` particles, scattered by its `spread`).
pub fn puff(host: &mut dyn ServerHost, level: LevelRef, look: &Look, at: P, tier: Tier) {
    draw(host, level, look, &[at], tier);
}
