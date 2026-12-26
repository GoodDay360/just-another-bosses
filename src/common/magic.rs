//! Anime magic circles: the arcane sigil language every boss speaks.
//!
//! A circle is layers of vanilla dust particles drawn on the ground: a double outer ring, a band
//! of rune marks, an inscribed star polygon (`sides` corners joined by `step`, so 5/2 is a
//! pentagram and 6/2 a hexagram) counter-rotating inside it, a ring of compass spokes, and a
//! central sigil. Every boss has its own [`CircleStyle`] (its palette, polygon, rune count,
//! spokes, spin and glyphs), so no two circles read alike.
//!
//! Three pieces build from that:
//! - [`draw`] / [`MagicCircle`]: the particle circle as a stage effect, with the arcane
//!   [`OPEN`] score;
//! - [`Sigil`]: the same circle carried by display entities — a flat `text_display` rune ring
//!   that turns over the ground with glowing item motes riding the polygon's corners;
//! - [`cast_sound`]: the [`CAST`] score at the moment the boss arrives.
use mod_api::{Compound, LevelRef, ServerHost, Tag};

use crate::FX_TAG;
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look};
use crate::common::cine::shape::P;
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Effect, Sound as StageSound};
use crate::common::fx;
use crate::common::rng::Rng;

/// One boss's circle: palette, geometry, motion and the glyphs it carries.
pub struct CircleStyle {
    pub key: &'static str,
    /// The bright centre colour, the rim colour and the dim wide halo.
    pub core: u32,
    pub edge: u32,
    pub deep: u32,
    /// Corners of the inscribed star polygon (3 to 12).
    pub sides: u8,
    /// Which corner each edge joins (1 plain polygon, 2 pentagram/hexagram, 3 octagram...).
    pub step: u8,
    /// Rune marks around the outer band.
    pub runes: u8,
    /// Compass spokes inside the inner ring.
    pub spokes: u8,
    /// Degrees the outer ring turns per tick.
    pub spin: f64,
    /// The vanilla item the display motes show.
    pub item: &'static str,
    /// The glyphs written around the text ring.
    pub glyphs: &'static str,
}

macro_rules! style {
    ($key:literal, $core:expr, $edge:expr, $deep:expr, $sides:expr, $step:expr, $runes:expr, $spokes:expr, $spin:expr, $item:literal, $glyphs:literal) => {
        CircleStyle {
            key: $key,
            core: $core,
            edge: $edge,
            deep: $deep,
            sides: $sides,
            step: $step,
            runes: $runes,
            spokes: $spokes,
            spin: $spin,
            item: $item,
            glyphs: $glyphs,
        }
    };
}

static STYLES: &[CircleStyle] = &[
    style!("blaze", 0xFF8A2A, 0xFFD070, 0x7A2A08, 6, 2, 8, 6, 4.2, "minecraft:blaze_powder", "ᚠᛁᚱᛖ✦ᚱᛟᛞ"),
    style!("bogged", 0x7CC850, 0xD8E04A, 0x3A5A22, 5, 2, 9, 5, 3.4, "minecraft:vine", "ᚱᛟᛟᛏ✦ᚠᛖᚾ"),
    style!("breeze", 0x7FC8FF, 0xC8E8FF, 0x2A4A88, 8, 3, 12, 8, 6.0, "minecraft:wind_charge", "ᚷᚨᛚᛖ✦ᚺᛁᚷᚺ"),
    style!("cave_spider", 0x3FA890, 0x8CFF4A, 0x123A30, 7, 3, 10, 7, 4.8, "minecraft:fermented_spider_eye", "ᚹᛖᚾᛟᛗ✦ᛒᚱᛟᛟᛞ"),
    style!("copper_golem", 0xD87840, 0xFFD860, 0x5A2A10, 12, 5, 12, 12, 2.6, "minecraft:copper_ingot", "ᛏᛁᛗᛖ✦ᛒᛖᛚᛚ✦ᚺᛟᚢᚱ"),
    style!("creaking", 0xE8E0C8, 0xFF9A2A, 0x4A4636, 4, 1, 8, 4, 1.8, "minecraft:resin_clump", "ᚹᚨᛏᚲᚺ✦ᛏᚱᛖᛖ"),
    style!("creeper", 0x5BD85B, 0xF0FFF0, 0x1A4A1A, 6, 1, 6, 6, 5.4, "minecraft:gunpowder", "ᚠᚢᛊᛖ✦ᛒᛚᚨᛊᛏ"),
    style!("drowned", 0x3FA890, 0xE0B040, 0x123A44, 8, 2, 11, 8, 3.2, "minecraft:prismarine_shard", "ᛏᛁᛞᛖ✦ᚨᚾᚲᚺᛟᚱ"),
    style!("elder_guardian", 0x2A6AC0, 0x9A5CFF, 0x0A1A44, 9, 4, 14, 9, 2.2, "minecraft:heart_of_the_sea", "ᚦᛖ✦ᚺᚨᛚᛚ✦ᚹᚨᚲᛖᛊ"),
    style!("enderman", 0x9A5CFF, 0xFF9CC8, 0x2A1048, 10, 3, 13, 10, 5.2, "minecraft:ender_pearl", "ᛊᛖᛖᚱ✦ᚷᚨᛉᛖ✦ᚱᛁᚠᛏ"),
    style!("endermite", 0x3FE0C0, 0xA8FFE0, 0x0A3A34, 6, 2, 9, 6, 6.4, "minecraft:ender_eye", "ᛈᛖᚨᚱᛚ✦ᚷᚨᛏᛖ"),
    style!("evoker", 0x7CC8A0, 0xF0F0E0, 0x244A38, 7, 2, 10, 7, 3.8, "minecraft:totem_of_undying", "ᚱᚢᚾᛖ✦ᚹᛟᛚᛟᛚᛟ"),
    style!("ghast", 0x6FD0FF, 0xFFFFFF, 0x1A3A5A, 5, 1, 8, 5, 2.0, "minecraft:ghast_tear", "ᚹᚨᛁᛚ✦ᛏᛖᚨᚱ✦ᚲᚱᛃ"),
    style!("guardian", 0x3FD0D0, 0xFF7A6A, 0x0A3A4A, 8, 2, 10, 8, 4.4, "minecraft:prismarine_crystals", "ᚨᛖᚷᛁᛊ✦ᛖᛃᛖ"),
    style!("hoglin", 0xC04050, 0xFFD8D0, 0x4A1018, 5, 2, 7, 5, 5.8, "minecraft:crimson_fungus", "ᚺᛖᚱᛞ✦ᚱᚢᚾ"),
    style!("husk", 0xD8A860, 0xFFF0D0, 0x6A4A20, 4, 1, 6, 4, 2.4, "minecraft:sandstone", "ᚦᛁᚱᛊᛏ✦ᛞᚢᚾᛖ"),
    style!("iron_golem", 0xB8C0C8, 0xE8F0F8, 0x3A4048, 4, 1, 8, 4, 1.4, "minecraft:iron_block", "ᚹᚨᚱᛞᛖᚾ✦ᚠᛟᚱᚷᛖ"),
    style!("magma_cube", 0xFFA020, 0xFF5A1A, 0x5A2008, 6, 2, 8, 6, 3.0, "minecraft:magma_cream", "ᚲᚱᚢᛊᛏ✦ᚲᛟᚱᛖ"),
    style!("parched", 0xF2C14E, 0xC03A2A, 0x5A2A10, 7, 3, 9, 7, 3.6, "minecraft:bone_meal", "ᛞᛖᛒᛏ✦ᛊᚢᚾ✦ᛞᚱᛃ"),
    style!("phantom", 0x7A5CFF, 0xF0F4FF, 0x1A1640, 9, 2, 11, 9, 4.0, "minecraft:phantom_membrane", "ᚾᛁᚷᚺᛏ✦ᛊᚲᛃ✦ᚲᚱᛃ"),
    style!("piglin", 0xF2C14E, 0xFFF0C0, 0x6A4A10, 10, 4, 12, 10, 2.8, "minecraft:gold_nugget", "ᚺᛟᚨᚱᛞ✦ᛏᛟᛚᛚ✦ᚷᛟᛚᛞ"),
    style!("piglin_brute", 0xD8A040, 0xFFF0C0, 0x5A3A10, 8, 3, 10, 8, 2.6, "minecraft:gilded_blackstone", "ᚲᚱᛟᚹᚾ✦ᚷᛁᛚᛞ✦ᚹᚨᚱᛞ"),
    style!("pillager", 0xB03028, 0xF2C14E, 0x3A0A08, 6, 2, 8, 6, 3.5, "minecraft:crossbow", "ᚱᚨᛁᛞ✦ᚺᛟᚱᚾ✦ᚹᛟᛚᛚᛖᛃ"),
    style!("polar_bear", 0xCFE8FF, 0x4A8AD0, 0x1A3A5A, 5, 1, 7, 5, 1.6, "minecraft:snowball", "ᚹᛁᚾᛏᛖᚱ✦ᚲᛟᛚᛞ✦ᚠᚱᛟᛊᛏ"),
    style!("ravager", 0x9C7B4A, 0xFFE0B0, 0x3A2A18, 4, 1, 6, 4, 2.2, "minecraft:leather_horse_armor", "ᚱᚨᛗᛈᚨᚷᛖ✦ᛊᛏᛟᛗᛈ"),
    style!("silverfish", 0x8E8A84, 0xB0562A, 0x3A3A36, 6, 3, 7, 6, 6.8, "minecraft:cracked_stone_bricks", "ᚾᛖᛊᛏ✦ᚺᛁᛞᛖ✦ᛒᚢᚱᛊᛏ"),
    style!("skeleton", 0xE8E4D8, 0xC8D4E0, 0x4A4636, 8, 1, 8, 8, 3.6, "minecraft:bone", "ᚲᚢᛁᚹᛖᚱ✦ᛒᛟᚾᛖ✦ᛊᚺᛟᛏ"),
    style!("slime", 0xB8F0C0, 0x6EE04A, 0x1A4A1A, 6, 1, 7, 6, 3.2, "minecraft:slime_ball", "ᚺᚢᚾᚷᛖᚱ✦ᛞᛖᚹᛟᚢᚱ"),
    style!("sniffer", 0xB08050, 0x7CC850, 0x3A2A10, 7, 1, 9, 7, 1.2, "minecraft:pitcher_pod", "ᚱᛟᛟᛏ✦ᛊᛖᛖᛞ✦ᛖᚨᚱᚦ"),
    style!("snow_golem", 0xE8F4FF, 0x8FD0FF, 0x2A4A6A, 6, 2, 8, 6, 2.0, "minecraft:snowball", "ᛊᚾᛟᚹ✦ᚹᚺᛁᛏᛖᛟᚢᛏ"),
    style!("spider", 0xE8E4D8, 0x7CE06A, 0x3A3A30, 8, 3, 10, 8, 4.6, "minecraft:string", "ᚹᛖᛒ✦ᛊᛁᛚᚲ✦ᛊᚾᚨᚱᛖ"),
    style!("stray", 0x7FB8FF, 0xE8F6FF, 0x1A3A6A, 6, 2, 7, 6, 3.0, "minecraft:blue_ice", "ᚱᛁᛗᛖ✦ᚠᚱᛟᛊᛏ✦ᛊᚺᛟᛏ"),
    style!("vex", 0x4EA8FF, 0xFFB020, 0x101A44, 5, 2, 9, 5, 6.2, "minecraft:gold_nugget", "ᚷᚱᚢᛞᚷᛖ✦ᚷᛚᛁᚾᛏ✦ᚹᚨᛁᛚ"),
    style!("vindicator", 0xA84030, 0xFFE2C8, 0x3A0E0A, 6, 2, 9, 6, 3.4, "minecraft:iron_axe", "ᛚᛁᛊᛏ✦ᚢᛖᚱᛞᛁᚲᛏ✦ᚨᚲᛊᛖ"),
    style!("witch", 0x8A3FD0, 0x7CE04A, 0x2A1050, 7, 2, 11, 7, 3.9, "minecraft:glass_bottle", "ᛒᚱᛖᚹ✦ᚲᚨᚢᛚᛞᚱᛟᚾ✦ᚺᛖᛪ"),
    style!("wither_skeleton", 0x7ED957, 0xE8F0D8, 0x1A2A18, 8, 3, 10, 8, 3.1, "minecraft:wither_skeleton_skull", "ᛟᚨᚦ✦ᛚᛁᚾᛖ✦ᛒᛚᛁᚷᚺᛏ"),
    style!("wolf", 0xCFE0FF, 0xFF8A3A, 0x2A2A3A, 5, 2, 8, 5, 4.9, "minecraft:rabbit_foot", "ᛈᚨᚲᚲ✦ᛗᛟᛟᚾ✦ᚺᚢᚾᛏ"),
    style!("zoglin", 0xFF7A1A, 0x8A1F1F, 0x4A1408, 6, 3, 8, 6, 5.6, "minecraft:warped_fungus", "ᚲᚺᚨᚱᚷᛖ✦ᚹᚨᛚᛚ✦ᛒᛟᚢᚾᚲᛖ"),
    style!("zombie", 0x9A6BFF, 0xBFE8FF, 0x2A2040, 10, 3, 12, 10, 2.8, "minecraft:crying_obsidian", "ᛖᚲᚺᛟ✦ᛚᛟᚱᛞ✦ᚲᛟᚢᚱᛏ"),
    style!("zombie_villager", 0x7CE86A, 0x4C7A3C, 0x1A3A18, 4, 1, 6, 4, 5.0, "minecraft:emerald", "ᛏᚱᚨᛞᛖ✦ᚱᛟᛏ✦ᛊᛏᚨᛚᛚ"),
    style!("zombified_piglin", 0xD83A2A, 0xFFD8B0, 0x4A0E0A, 7, 3, 12, 7, 4.3, "minecraft:golden_sword", "ᚹᚱᚨᚦ✦ᛖᛗᛒᛖᚱ✦ᚱᚨᚷᛖ"),
];

/// The circle of boss `key` (its config name); the first style when unknown.
pub fn style(key: &str) -> &'static CircleStyle {
    STYLES
        .iter()
        .find(|s| s.key == key)
        .unwrap_or(&STYLES[0])
}

/// How large boss `key`'s circle is, in blocks of radius: large, scaled to the boss's own size
/// (a duelist's is 7.5 across — 15 blocks — and a giant's 12.5 — 25 blocks).
pub fn radius(key: &str) -> f64 {
    let height = crate::common::sizes::ROWS
        .iter()
        .find(|row| row.boss == key)
        .map(|row| row.height)
        .unwrap_or(4.0);
    (height * 2.0).clamp(7.5, 12.5)
}

// --- The arcane sounds -----------------------------------------------------------------------

/// A circle opening: a low resonant hum, crystal resonance climbing, a spoken word.
pub const OPEN: Score = &[
    hit(0, "block.conduit.activate", 0.5, 3.5),
    hit(0, "block.beacon.activate", 0.5, 3.0),
    roll(2, "block.amethyst_block.resonate", 0.6, 3.0, 3, 4, 0.08),
    hit(8, "entity.evoker.cast_spell", 0.55, 4.0),
    roll(12, "block.amethyst_block.chime", 0.65, 2.5, 3, 4, 0.07),
];

/// The moment a circle fires / the boss arrives: a sub hit, a resonance run, thunder.
pub const CAST: Score = &[
    hit(0, "entity.warden.sonic_boom", 0.4, 3.5),
    hit(0, "block.respawn_anchor.deplete", 0.5, 4.5),
    roll(1, "block.amethyst_block.resonate", 0.5, 4.0, 4, 2, 0.09),
    hit(6, "entity.evoker.cast_spell", 0.5, 5.0),
    hit(10, "item.trident.thunder", 0.6, 4.0),
];

/// A circle fading: a last chime and a breath out.
pub const FADE: Score = &[
    roll(0, "block.enchantment_table.use", 0.5, 2.5, 2, 8, 0.05),
    hit(4, "block.amethyst_block.chime", 0.6, 3.0),
    hit(10, "block.beacon.deactivate", 0.5, 3.0),
];

/// Plays the arrival of a boss out of its circle at `at`.
pub fn cast_sound(host: &mut dyn ServerHost, dimension: &str, at: P) {
    stage::play(host, dimension, StageSound::new(at, CAST));
}

// --- The particle circle ---------------------------------------------------------------------

/// The ground point `dy` above `at`, so circles sit just over the floor.
pub fn ground(at: P, dy: f64) -> P {
    [at[0], at[1] + dy, at[2]]
}

fn ring_points(center: P, radius: f64, count: usize, phase: f64) -> Vec<P> {
    let n = count.max(8);
    (0..n)
        .map(|i| {
            let a = phase + i as f64 / n as f64 * std::f64::consts::TAU;
            [
                center[0] + a.cos() * radius,
                center[1],
                center[2] + a.sin() * radius,
            ]
        })
        .collect()
}

/// Points along the edges of an `{sides/step}` star polygon inscribed in `radius`.
fn star_points(center: P, radius: f64, sides: u8, step: u8, phase: f64) -> Vec<P> {
    let sides = sides.max(3) as usize;
    let step = (step.max(1) as usize) % sides;
    let step = if step == 0 { 1 } else { step };
    let corner = |i: usize| -> P {
        let a = phase + i as f64 / sides as f64 * std::f64::consts::TAU;
        [
            center[0] + a.cos() * radius,
            center[1],
            center[2] + a.sin() * radius,
        ]
    };
    let samples = ((radius * 1.25) as usize).clamp(5, 14);
    let mut pts = Vec::with_capacity(sides * samples);
    for i in 0..sides {
        let a = corner(i);
        let b = corner((i + step) % sides);
        for s in 0..samples {
            let k = s as f64 / samples as f64;
            pts.push([
                a[0] + (b[0] - a[0]) * k,
                center[1],
                a[2] + (b[2] - a[2]) * k,
            ]);
        }
    }
    pts
}

/// One frame of the circle `style` on the ground at `at`, `radius` blocks across: `t` of
/// `total` ticks (it blooms in over the first fifth and fades over the last fifth).
pub fn draw(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: P,
    style: &CircleStyle,
    radius: f64,
    t: i32,
    total: i32,
) {
    let life = (t as f64 / total.max(1) as f64).clamp(0.0, 1.0);
    let grow = (life / 0.18).clamp(0.0, 1.0);
    let fade = if life > 0.82 {
        ((1.0 - life) / 0.18).clamp(0.0, 1.0)
    } else {
        1.0
    };
    if fade < 0.2 {
        return;
    }
    let pulse = 1.0 + 0.03 * (t as f64 * 0.24).sin();
    let r = radius * (0.15 + 0.85 * grow) * pulse;
    let ground = ground(at, 0.06);
    let spin = style.spin * t as f64;
    let core = Look::fade(style.core, style.edge, 1.25);
    let edge = Look::fade(style.edge, style.core, 1.1);
    let halo = Look::dust(style.deep, 1.7);

    let density = |scale: f64| -> usize { ((r * 10.0 * scale).round() as usize).clamp(24, 96) };
    // Outer double ring.
    let outer = ring_points(ground, r, density(1.0), spin.to_radians());
    look::draw(host, level, &core, &outer, Tier::Show);
    let outer_in = ring_points(ground, r * 0.93, density(0.85), spin.to_radians() + 0.02);
    look::draw(host, level, &halo, &outer_in, Tier::Show);
    // Rune band: a small diamond mark at each rune angle.
    let runes = style.runes.max(4) as usize;
    let mut marks = Vec::with_capacity(runes * 4);
    for i in 0..runes {
        let a = spin.to_radians() + i as f64 / runes as f64 * std::f64::consts::TAU;
        let rr = r * 0.84;
        let w = r * 0.04;
        let h = r * 0.065;
        let (s, c) = a.sin_cos();
        let centre = [ground[0] + c * rr, ground[1], ground[2] + s * rr];
        // diamond: out, side, in, other side
        marks.push([centre[0] + c * h, ground[1], centre[2] + s * h]);
        marks.push([centre[0] - s * w, ground[1], centre[2] + c * w]);
        marks.push([centre[0] - c * h, ground[1], centre[2] - s * h]);
        marks.push([centre[0] + s * w, ground[1], centre[2] - c * w]);
    }
    look::draw(host, level, &edge, &marks, Tier::Show);
    // Counter-rotating star polygon.
    let star = star_points(ground, r * 0.69, style.sides, style.step, -(spin * 0.75).to_radians());
    look::draw(host, level, &edge, &star, Tier::Show);
    // Inner double ring.
    let inner = ring_points(ground, r * 0.47, density(0.55), -(spin * 1.1).to_radians());
    look::draw(host, level, &core, &inner, Tier::Show);
    let inner_in = ring_points(ground, r * 0.42, density(0.5), -(spin * 1.1).to_radians());
    look::draw(host, level, &halo, &inner_in, Tier::Show);
    // Compass spokes.
    let spokes = style.spokes.max(2) as usize;
    let mut ticks = Vec::with_capacity(spokes * 3);
    for i in 0..spokes {
        let a = (spin * 1.6).to_radians() + i as f64 / spokes as f64 * std::f64::consts::TAU;
        let (s, c) = a.sin_cos();
        for k in 0..3 {
            let rr = r * (0.24 + 0.18 * k as f64 / 2.0);
            ticks.push([ground[0] + c * rr, ground[1], ground[2] + s * rr]);
        }
    }
    look::draw(host, level, &edge, &ticks, Tier::Show);
    // Central sigil.
    let centre_ring = ring_points(ground, r * 0.14, 10, spin.to_radians() * 2.0);
    look::draw(host, level, &core, &centre_ring, Tier::Show);
    let cross = [
        [ground[0] + r * 0.14, ground[1], ground[2]],
        [ground[0] - r * 0.14, ground[1], ground[2]],
        [ground[0], ground[1], ground[2] + r * 0.14],
        [ground[0], ground[1], ground[2] - r * 0.14],
    ];
    look::draw(host, level, &edge, &cross, Tier::Show);
}

/// The circle as a staged effect: draws every tick, plays [`OPEN`] as it blooms and [`FADE`]
/// as it closes.
pub struct MagicCircle {
    at: P,
    style: &'static CircleStyle,
    radius: f64,
    ticks: i32,
    t: i32,
    sound: Option<Playing>,
    fading: bool,
}

impl MagicCircle {
    pub fn new(at: P, style: &'static CircleStyle, ticks: i32) -> Self {
        Self {
            at,
            style,
            radius: 8.0,
            ticks: ticks.max(1),
            t: 0,
            sound: None,
            fading: false,
        }
    }

    pub fn with_sound(mut self) -> Self {
        self.sound = Some(Playing::new(OPEN));
        self
    }

    pub fn sized(mut self, radius: f64) -> Self {
        self.radius = radius;
        self
    }
}

impl Effect for MagicCircle {
    fn tick(
        &mut self,
        host: &mut dyn ServerHost,
        level: LevelRef,
        _dimension: &str,
        _rng: &mut Rng,
    ) -> bool {
        draw(host, level, self.at, self.style, self.radius, self.t, self.ticks);
        if self.t as f64 / self.ticks as f64 >= 0.82 && !self.fading {
            self.fading = true;
            self.sound = Some(Playing::new(FADE));
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, self.at)
        {
            self.sound = None;
        }
        self.t += 1;
        self.t < self.ticks
    }
}

// --- The display circle: a flat rune ring and orbiting motes ---------------------------------

/// Repeats the style's glyphs to at least `target` chars (a full turn of the ring).
fn glyph_ring(glyphs: &str, target: usize) -> String {
    let mut out = String::new();
    while out.chars().count() < target {
        if !out.is_empty() {
            out.push('　');
        }
        out.push_str(glyphs);
    }
    out
}

fn text_display_nbt(style: &CircleStyle, scale: f32, yaw: f32) -> Compound {
    let ring = glyph_ring(style.glyphs, 14);
    let colour = format!("#{:06X}", style.core & 0xFFFFFF);
    let text = Tag::compound(vec![
        ("text", fx::string(&ring)),
        ("color", fx::string(&colour)),
        ("bold", Tag::Byte(1)),
    ]);
    let Tag::Compound(nbt) = fx::compound(vec![
        ("text", text),
        ("line_width", Tag::Int(1000)),
        ("background", Tag::Int(0)),
        ("alignment", fx::string("center")),
        ("billboard", fx::string("fixed")),
        ("Rotation", fx::floats(&[yaw, 90.0])),
        (
            "transformation",
            fx::compound(vec![
                ("left_rotation", fx::floats(&[0.0, 0.0, 0.0, 1.0])),
                ("right_rotation", fx::floats(&[0.0, 0.0, 0.0, 1.0])),
                ("translation", fx::floats(&[0.0, 0.0, 0.0])),
                ("scale", fx::floats(&[scale, scale, scale])),
            ]),
        ),
        ("teleport_duration", Tag::Int(2)),
        ("view_range", fx::float(2.0)),
        (
            "brightness",
            fx::compound(vec![("sky", Tag::Int(15)), ("block", Tag::Int(15))]),
        ),
        ("Glowing", Tag::Byte(1)),
        ("glow_color_override", Tag::Int(style.core as i32)),
        ("Tags", Tag::List(vec![fx::string(FX_TAG)])),
    ]) else {
        unreachable!()
    };
    nbt
}

/// The circle carried by display entities: a flat glowing `text_display` ring of runes that
/// turns above the ground, and glowing item motes orbiting its rim. Spawns its helpers on its
/// first tick and removes them when done (or the server stops: they are tracked `fx` helpers).
pub struct Sigil {
    at: P,
    style: &'static CircleStyle,
    radius: f64,
    ticks: i32,
    t: i32,
    yaw: f32,
    text: Option<u32>,
    motes: Vec<u32>,
    spawned: bool,
}

impl Sigil {
    pub fn new(at: P, style: &'static CircleStyle, ticks: i32, radius: f64) -> Self {
        Self {
            at,
            style,
            radius,
            ticks: ticks.max(1),
            t: 0,
            yaw: 0.0,
            text: None,
            motes: Vec::new(),
            spawned: false,
        }
    }

    fn spawn(&mut self, host: &mut dyn ServerHost, dimension: &str) {
        self.spawned = true;
        let ground = ground(self.at, 0.07);
        let scale = (self.radius * 0.27) as f32;
        self.text = fx::summon_helper(
            host,
            dimension,
            "minecraft:text_display",
            ground,
            text_display_nbt(self.style, scale, 0.0),
        );
        let motes = (self.style.sides as usize).clamp(4, 10);
        for _ in 0..motes {
            let scale = (self.radius * 0.14) as f32;
            let nbt = fx::item_display(self.style.item, scale, self.style.core as i32, 2);
            if let Some(id) =
                fx::summon_helper(host, dimension, "minecraft:item_display", ground, nbt)
            {
                self.motes.push(id);
            }
        }
    }

    fn discard(&mut self, host: &mut dyn ServerHost) {
        if let Some(id) = self.text.take() {
            fx::discard_helper(host, id);
        }
        for id in self.motes.drain(..) {
            fx::discard_helper(host, id);
        }
    }
}

impl Effect for Sigil {
    fn tick(
        &mut self,
        host: &mut dyn ServerHost,
        _level: LevelRef,
        dimension: &str,
        _rng: &mut Rng,
    ) -> bool {
        if !self.spawned {
            self.spawn(host, dimension);
        }
        if self.t >= self.ticks {
            self.discard(host);
            return false;
        }
        self.yaw = (self.yaw + self.style.spin as f32) % 360.0;
        let ground = ground(self.at, 0.07);
        if let Some(id) = self.text
            && let Some(entity) = host.entity(id)
        {
            entity.teleport_to(host, ground, Some([self.yaw, 90.0]));
        }
        let n = self.motes.len().max(1);
        let spin = (self.t as f32 * 0.08).sin();
        for (i, id) in self.motes.iter().enumerate() {
            if let Some(entity) = host.entity(*id) {
                let a = self.yaw.to_radians() + i as f32 / n as f32 * std::f32::consts::TAU;
                let r = self.radius * 0.82;
                let at = [
                    self.at[0] + f64::from(a.cos()) * r,
                    self.at[1] + 1.1 + f64::from(spin + i as f32) * 0.08,
                    self.at[2] + f64::from(a.sin()) * r,
                ];
                entity.teleport_to(host, at, Some([-self.yaw * 2.0, 0.0]));
            }
        }
        self.t += 1;
        true
    }
}
