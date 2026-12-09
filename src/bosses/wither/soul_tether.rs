//! Soul Tether: once, at half health in phase 2, the Wither stops, raises a soul shield and
//! calls up wither skeletons around it. Each one is bound to it by a line of soul fire and
//! feeds it health; while any of them stands, the Wither can't be hurt. Killing the last one
//! breaks the shield, and the Wither reels: an opening.
//!
//! Fair by design: the spots glow as soul columns before anything rises, the skeletons glow
//! through walls, and every tether is drawn, so it's plain what to kill. They carry shields and
//! raise them in turn (3 seconds up, 2 down, staggered): strike when one is down, or flank it. Its count grows with
//! the players in the fight. They drop nothing (no skull farm). A skeleton that wanders off
//! too far, or is gone, no longer counts, so the fight can't stall.
use std::f64::consts::TAU;

use mod_api::{Hand, ServerHost, Tag};

use crate::FX_TAG;
use crate::common::boss::{Attack, Ctx, Progress, distance, lift};
use crate::common::config;
use crate::common::fx;
use crate::common::health;
use crate::common::rng::Rng;

/// Ticks of the opening: the roar and the soul columns marking where the skeletons rise.
const CALL: i32 = 40;
/// How far from the Wither (horizontally) the skeletons rise.
const RING_MIN: f64 = 6.0;
const RING_MAX: f64 = 10.0;
/// Seconds of Slow Falling they rise with, so a Wither high in the air doesn't kill them.
const SLOW_FALL_TICKS: i32 = 200;
/// A skeleton farther than this from the Wither no longer counts (and is removed).
const LEASH: f64 = 48.0;
/// Tries for a spot on open ground around the Wither, before falling back to one by a player.
const TRIES: usize = 6;
/// How far up and down from the Wither's height a spot's ground is looked for.
const GROUND_ABOVE: i32 = 4;
const GROUND_BELOW: i32 = 32;
/// The room a wither skeleton needs: half its width, its height.
const HALF_WIDTH: f64 = 0.4;
const HEIGHT: f64 = 2.5;

/// The three shields circling the Wither while it's shielded.
const SHIELD: &str = "minecraft:shield";
const SHIELD_SCALE: f32 = 2.5;
const SHIELD_GLOW: i32 = 0x3FE0FF;
const SHIELD_RADIUS: f64 = 5.0;
/// Radians per tick they circle.
const SHIELD_SPEED: f64 = 0.15;

/// A skeleton's guard: its shield is up this many ticks of every `GUARD_CYCLE`.
const GUARD_UP: i32 = 60;
const GUARD_CYCLE: i32 = 100;

/// Ticks between heals (and the pulses along the tethers that show them).
const HEAL_EVERY: i32 = 10;

const SKELETON: &str = "minecraft:wither_skeleton";
/// What they fight with (and the black-banner shield in the other hand).
const WEAPON: &str = "minecraft:diamond_axe";

pub const CONFIG: &str = "\
[soul_tether]
# At this share of its health in phase 2 (0 to 1), once, the Wither raises a shield and calls
# wither skeletons; it can't be hurt until they're all dead. 0 turns it off.
at_health = 0.6
# Skeletons it calls with one player.
skeletons = 5
# Added per extra player in the fight, as a share of `skeletons` (players count up to
# [boss] max_scaled_players).
extra_player_rate = 0.3
# The most skeletons, however many players.
max_skeletons = 16
# Health each living skeleton gives back to the Wither every second, in percent of its max.
heal_percent_per_second = 0.4
";

/// The values `CONFIG` holds.
pub struct Settings {
    pub at_health: f32,
    skeletons: f64,
    extra_player_rate: f64,
    max_skeletons: usize,
    heal: f32,
}

impl Settings {
    pub fn load() -> Self {
        let values = config::current(super::NAME);
        let key = |name: &str| format!("soul_tether.{name}");
        Self {
            at_health: values.ranged(&key("at_health"), 0.6, 0.0, 1.0) as f32,
            skeletons: values.ranged(&key("skeletons"), 5.0, 1.0, 64.0),
            extra_player_rate: values.ranged(&key("extra_player_rate"), 0.3, 0.0, 10.0),
            max_skeletons: values.count(&key("max_skeletons"), 16, 1, 64),
            heal: values.ranged(&key("heal_percent_per_second"), 0.4, 0.0, 100.0) as f32 / 100.0,
        }
    }

    /// Skeletons for `players` players in the fight, counting at most `max_players` (0: all).
    fn count(&self, players: usize, max_players: usize) -> usize {
        let players = if max_players > 0 {
            players.min(max_players)
        } else {
            players
        }
        .max(1);
        let n = self.skeletons * (1.0 + self.extra_player_rate * (players - 1) as f64);
        (n.round() as usize).clamp(1, self.max_skeletons)
    }
}

pub struct SoulTether {
    tick: i32,
    settings: Settings,
    /// Where each skeleton rises.
    spots: Vec<[f64; 3]>,
    /// The skeletons, while they stand.
    skeletons: Vec<u32>,
    /// The shields circling the Wither, while it's shielded.
    shields: [Option<u32>; 3],
    /// Each skeleton and where it starts in its guard cycle.
    guards: Vec<(u32, i32)>,
}

impl SoulTether {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng) -> Self {
        let settings = Settings::load();
        let values = config::current(super::NAME);
        let max_players = values.count(
            "boss.max_scaled_players",
            health::MAX_SCALED_PLAYERS,
            0,
            1000,
        );
        let count = settings.count(cx.fighters(super::REACH).len(), max_players);
        let center = cx.position().unwrap_or_default();
        let fighters = cx.fighters(super::REACH);
        let turn = rng.range(0.0, TAU);
        let mut spots = Vec::with_capacity(count);
        for i in 0..count {
            // Its place on the ring, or a nearby one, on open ground; failing that, beside a
            // player (they stand somewhere a skeleton can), so none rises inside a wall.
            let spot = (0..TRIES)
                .find_map(|try_| {
                    let angle = turn
                        + i as f64 * TAU / count as f64
                        + rng.range(-0.25, 0.25)
                        + try_ as f64 * 0.7;
                    let r = rng.range(RING_MIN, RING_MAX);
                    let x = center[0] + r * angle.cos();
                    let z = center[2] + r * angle.sin();
                    ground(cx, x, center[1], z)
                })
                .or_else(|| {
                    let near = *fighters.get(i % fighters.len().max(1))?;
                    let angle = rng.range(0.0, TAU);
                    ground(
                        cx,
                        near[0] + 2.0 * angle.cos(),
                        near[1],
                        near[2] + 2.0 * angle.sin(),
                    )
                    .or_else(|| ground(cx, near[0], near[1], near[2]))
                });
            spots.extend(spot);
        }
        if let (Some(particles), Some(at)) = (fx::particles(), cx.eyes()) {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.wither.spawn",
                at,
                4.0,
                1.4,
            );
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:block.beacon.activate",
                at,
                3.0,
                0.5,
            );
            fx::burst(cx.host, cx.level, particles.soul, at, [1.5; 3], 0.1, 50);
        }
        Self {
            tick: 0,
            settings,
            spots,
            skeletons: Vec::new(),
            shields: [None; 3],
            guards: Vec::new(),
        }
    }

    /// The skeletons raise their shields and lower them in turn: up for `GUARD_UP` ticks,
    /// blocking hits from the front as a player's does, then down, open, for the rest of the
    /// cycle. From the side or behind, a hit always lands.
    fn guard(&mut self, cx: &mut Ctx<'_>, t: i32) {
        self.guards.retain(|(id, _)| self.skeletons.contains(id));
        for &(id, offset) in &self.guards {
            let at = (t - CALL + offset).rem_euclid(GUARD_CYCLE);
            if at != 0 && at != GUARD_UP {
                continue;
            }
            let Some(entity) = cx.host.entity(id) else {
                continue;
            };
            let Some(living) = cx.host.living(entity) else {
                continue;
            };
            let pos = entity.position(&*cx.host).unwrap_or_default();
            if at == 0 {
                living.start_using_item(cx.host, Hand::Off);
                fx::sound(
                    cx.host,
                    cx.level,
                    "minecraft:item.armor.equip_generic",
                    pos,
                    1.0,
                    0.7,
                );
            } else {
                living.release_using_item(cx.host);
            }
        }
    }

    /// The shields: summoned on the first tick, then circling its eyes.
    fn turn_shields(&mut self, cx: &mut Ctx<'_>, eyes: [f64; 3], t: i32) {
        for (i, shield) in self.shields.iter_mut().enumerate() {
            let angle = t as f64 * SHIELD_SPEED + i as f64 * TAU / 3.0;
            let at = [
                eyes[0] + SHIELD_RADIUS * angle.cos(),
                eyes[1] - 0.5 + (t as f64 * 0.1 + i as f64 * 2.0).sin() * 0.3,
                eyes[2] + SHIELD_RADIUS * angle.sin(),
            ];
            // Its face outward.
            let yaw = (angle.to_degrees() + 90.0) as f32;
            match shield.and_then(|id| cx.host.entity(id)) {
                Some(entity) => {
                    entity.teleport_to(cx.host, at, Some([yaw, 0.0]));
                }
                None if shield.is_none() => {
                    let nbt = fx::item_display_of(shield_stack(), SHIELD_SCALE, SHIELD_GLOW, 2);
                    *shield =
                        fx::summon_helper(cx.host, cx.dimension, "minecraft:item_display", at, nbt);
                }
                None => {}
            }
        }
    }

    fn drop_shields(&mut self, host: &mut dyn ServerHost) {
        for id in self.shields.iter_mut().filter_map(Option::take) {
            fx::discard_helper(host, id);
        }
    }

    fn summon(&mut self, cx: &mut Ctx<'_>) {
        let Some(particles) = fx::particles() else {
            return;
        };
        for &at in &self.spots {
            let Tag::Compound(nbt) = fx::compound(vec![
                ("Tags", Tag::List(vec![fx::string(FX_TAG)])),
                ("Glowing", Tag::Byte(1)),
                ("PersistenceRequired", Tag::Byte(1)),
                (
                    "equipment",
                    fx::compound(vec![
                        (
                            "mainhand",
                            fx::compound(vec![("id", fx::string(WEAPON)), ("count", Tag::Int(1))]),
                        ),
                        ("offhand", shield_stack()),
                    ]),
                ),
                (
                    "active_effects",
                    Tag::List(vec![fx::compound(vec![
                        ("id", fx::string("minecraft:slow_falling")),
                        ("duration", Tag::Int(SLOW_FALL_TICKS)),
                        ("show_particles", Tag::Byte(0)),
                    ])]),
                ),
            ]) else {
                continue;
            };
            if let Some(id) = fx::summon_helper(cx.host, cx.dimension, SKELETON, at, nbt) {
                // Staggered, so they don't all lower their guard at once.
                let n = self.spots.len().max(1) as i32;
                let offset = self.skeletons.len() as i32 * GUARD_CYCLE / n;
                self.guards.push((id, offset));
                self.skeletons.push(id);
            }
            fx::burst(
                cx.host,
                cx.level,
                particles.soul_fire_flame,
                lift(at, 1.0),
                [0.4, 1.0, 0.4],
                0.05,
                25,
            );
            fx::burst(
                cx.host,
                cx.level,
                particles.large_smoke,
                at,
                [0.5; 3],
                0.02,
                8,
            );
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.wither_skeleton.ambient",
                at,
                2.5,
                0.7,
            );
        }
        if let Some(&first) = self.spots.first() {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:particle.soul_escape",
                first,
                3.0,
                0.6,
            );
        }
    }

    /// The skeletons still standing near enough: the others are dropped (and a far one removed).
    fn standing(&mut self, cx: &mut Ctx<'_>) -> Vec<[f64; 3]> {
        let from = cx.position().unwrap_or_default();
        let mut chests = Vec::new();
        let mut gone = Vec::new();
        for &id in &self.skeletons {
            let host = &*cx.host;
            let alive = host.entity(id).and_then(|entity| {
                let health = host.living(entity)?.health(host)?;
                let at = entity.position(host)?;
                (health > 0.0).then_some(at)
            });
            match alive {
                Some(at) if distance(at, from) <= LEASH => chests.push(lift(at, 1.4)),
                _ => gone.push(id),
            }
        }
        for id in gone {
            self.skeletons.retain(|&s| s != id);
            fx::discard_helper(cx.host, id);
        }
        chests
    }
}

impl Attack for SoulTether {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let Some(particles) = fx::particles() else {
            return Progress::Done;
        };
        let t = self.tick;
        self.tick += 1;
        let Some(eyes) = cx.eyes() else {
            return Progress::Done;
        };

        // The shield: three shields and souls turning around it.
        self.turn_shields(cx, eyes, t);
        if t % 2 == 0 {
            let ring = fx::ring(eyes, 2.2, 12, t as f64 * 0.25);
            fx::points(cx.host, cx.level, particles.soul, &ring);
        }

        if t < CALL {
            // Soul columns where they'll rise.
            for &at in &self.spots {
                fx::burst(
                    cx.host,
                    cx.level,
                    particles.soul_fire_flame,
                    lift(at, 0.2),
                    [0.2, 0.0, 0.2],
                    0.02,
                    2,
                );
                if t % 4 == 0 {
                    fx::points(
                        cx.host,
                        cx.level,
                        particles.soul,
                        &fx::line(at, lift(at, 3.0), 6),
                    );
                }
            }
            return Progress::Running;
        }
        if t == CALL {
            self.summon(cx);
        }

        let chests = self.standing(cx);
        self.guard(cx, t);
        if chests.is_empty() {
            // The shield breaks: the Wither reels (the boss's recovery follows).
            self.drop_shields(cx.host);
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:block.glass.break",
                eyes,
                4.0,
                0.5,
            );
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.wither.hurt",
                eyes,
                4.0,
                0.6,
            );
            fx::burst(cx.host, cx.level, particles.soul, eyes, [1.2; 3], 0.25, 60);
            let ring = fx::ring(eyes, 3.0, 24, 0.0);
            fx::points(cx.host, cx.level, particles.soul_fire_flame, &ring);
            return Progress::Done;
        }

        // The tethers, with a pulse running down each toward the Wither as it heals.
        let pulse = (t % HEAL_EVERY) as f64 / HEAL_EVERY as f64;
        for &chest in &chests {
            let n = (distance(chest, eyes) * 0.8).clamp(5.0, 24.0) as usize;
            if t % 3 == 0 {
                fx::points(
                    cx.host,
                    cx.level,
                    particles.soul_fire_flame,
                    &fx::line(chest, eyes, n),
                );
            }
            let at = [
                chest[0] + (eyes[0] - chest[0]) * pulse,
                chest[1] + (eyes[1] - chest[1]) * pulse,
                chest[2] + (eyes[2] - chest[2]) * pulse,
            ];
            fx::burst(cx.host, cx.level, particles.soul, at, [0.1; 3], 0.0, 2);
        }

        if t % HEAL_EVERY == 0 && self.settings.heal > 0.0 {
            let host = &*cx.host;
            if let (Some(health), Some(max)) = (cx.living.health(host), cx.living.max_health(host))
            {
                let gain =
                    max * self.settings.heal * chests.len() as f32 * HEAL_EVERY as f32 / 20.0;
                cx.living.set_health(cx.host, (health + gain).min(max));
                fx::burst(
                    cx.host,
                    cx.level,
                    particles.sculk_soul,
                    eyes,
                    [0.6; 3],
                    0.02,
                    3,
                );
            }
        }
        Progress::Running
    }

    fn shields(&self) -> bool {
        true
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for id in self.skeletons.drain(..) {
            fx::discard_helper(host, id);
        }
        self.drop_shields(host);
    }
}

/// A shield bearing a plain black banner.
fn shield_stack() -> Tag {
    fx::compound(vec![
        ("id", fx::string(SHIELD)),
        ("count", Tag::Int(1)),
        (
            "components",
            fx::compound(vec![("minecraft:base_color", fx::string("black"))]),
        ),
    ])
}

/// The spot at column `x`, `z` where a wither skeleton can stand: open room for its body on
/// solid ground, the highest such near `y` (from a little above it down). None when the column
/// has no such spot near, or isn't loaded.
fn ground(cx: &Ctx<'_>, x: f64, y: f64, z: f64) -> Option<[f64; 3]> {
    let host = &*cx.host;
    let (x, z) = (x.floor() + 0.5, z.floor() + 0.5);
    let top = y.floor() as i32 + GROUND_ABOVE;
    (0..=GROUND_ABOVE + GROUND_BELOW)
        .map(|down| top - down)
        .find_map(|feet| {
            let feet = feet as f64;
            let body = [
                x - HALF_WIDTH,
                feet + 0.01,
                z - HALF_WIDTH,
                x + HALF_WIDTH,
                feet + HEIGHT,
                z + HALF_WIDTH,
            ];
            let floor = [x - 0.3, feet - 0.5, z - 0.3, x + 0.3, feet - 0.01, z + 0.3];
            let open = !cx.level.has_collisions(host, body)?;
            let solid = cx.level.has_collisions(host, floor)?;
            (open && solid).then_some([x, feet, z])
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> Settings {
        Settings {
            at_health: 0.5,
            skeletons: 5.0,
            extra_player_rate: 0.3,
            max_skeletons: 16,
            heal: 0.004,
        }
    }

    #[test]
    fn more_skeletons_per_extra_player_up_to_the_caps() {
        let s = settings();
        assert_eq!(s.count(0, 6), 5);
        assert_eq!(s.count(1, 6), 5);
        assert_eq!(s.count(2, 6), 7); // 6.5
        assert_eq!(s.count(4, 6), 10); // 9.5
        assert_eq!(s.count(6, 6), 13); // 12.5
        assert_eq!(s.count(30, 6), 13); // players capped at 6
        assert_eq!(s.count(100, 0), 16); // max_skeletons
    }
}
