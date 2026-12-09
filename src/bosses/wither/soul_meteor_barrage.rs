//! ## Soul Meteor Barrage
//! The Wither marks spots around everyone fighting it with rings of soul fire, each target's own
//! spot included and hit last, then calls down a giant glowing wither skull on each. Skulls fall
//! in waves, one per target per wave, so the barrage grows with the number of players and still
//! takes the same time.
//!
//! Fairness rules (see "Design direction" in `CLAUDE.md`):
//! - The ring is exactly the blast: outside it, nothing touches you.
//! - A ring turns from blue soul fire to orange flame when its skull is on the way.
//! - Extra spots never land on you: they're at least `SPREAD_MIN` away. Only your own spot,
//!   last, punishes standing still.
//! - Its own damage, not a vanilla blast's (36 at the centre): `damage` at the centre down to
//!   `damage_edge`, soul damage (`common::damage::Kind::Soul`): armor doesn't help, Protection
//!   and the difficulty do, and no shield stops it. Hits landing together count once (vanilla's damage cooldown).
//! - Rhythm breakers: wave timing jitters, and some waves are *delayed*: the skull hangs at the
//!   top, rumbling, then slams down fast. The hang is visible and audible.
//!
//! Enraged (below half health): more spots, faster waves, more delayed skulls, Wither II.
use mod_api::{
    ActiveEffect, ExplosionCalculator, ExplosionInteraction, ExplosionSettings, ServerHost,
};

use crate::common::boss::{Attack, Ctx, Progress, lift};
use crate::common::config;
use crate::common::damage;
use crate::common::fx;
use crate::common::rng::Rng;
use crate::common::souls;

/// Ticks the rings show before the first skull appears.
const CHARGE: i32 = 40;
/// Ticks between waves, give or take `JITTER`.
const STAGGER: i32 = 7;
const JITTER: i32 = 2;
/// Ticks a skull takes to fall, how high above its spot it starts, and a delayed skull's hang
/// before its fast drop.
const FALL: i32 = 16;
const FALL_DELAYED: i32 = 7;
const HANG: i32 = 18;
const DROP_HEIGHT: f64 = 18.0;
/// The fewest spots per target: one near it and its own.
const MIN_SPOTS: usize = 2;
/// The danger zone: the ring, the damage and the Wither effect all use it.
const RADIUS: f64 = 2.5;
/// How far around the target the extra spots go: never within reach of where it stood.
const SPREAD_MIN: f64 = RADIUS + 2.0;
const SPREAD_MAX: f64 = 12.0;
const _: () = assert!(
    SPREAD_MIN > RADIUS,
    "extra spots must never reach where the target stood"
);
/// How far above and below a spot (where a target is, or around it) the ground is looked for.
const GROUND_UP: f64 = 4.0;
const GROUND_DOWN: f64 = 32.0;
/// How far around the falling skull's centre (up and down) it hits on its way down.
const SKULL_REACH: f64 = 1.0;
/// How far above and below a spot the blast reaches.
const REACH_DOWN: f64 = 1.0;
const REACH_UP: f64 = 3.0;
/// The blast's push, as a share of vanilla's. It breaks blocks only when the config allows it
/// (and `mobGriefing` does).
const KNOCKBACK: f32 = 0.6;
const BLOCK_BLAST_RADIUS: f32 = 1.8;
/// Ring look: particles per ring, and fewer when the barrage has more spots than `CROWDED`.
const RING_POINTS: usize = 16;
const RING_POINTS_CROWDED: usize = 10;
const CROWDED: usize = 20;
/// Ticks between redraws of a crowded barrage's waiting rings.
const WAITING_EVERY_CROWDED: i32 = 4;
/// The falling skull: the item shown, its scale and glow colour (soul-fire cyan).
const METEOR_ITEM: &str = "minecraft:wither_skeleton_skull";
const METEOR_SCALE: f32 = 4.0;
const METEOR_GLOW: i32 = 0x3FE0FF;
/// Soul magic: armor doesn't help (Protection does), a shield can't stop it. Dodge it.
const KIND: damage::Kind = damage::Kind::Soul;

/// This attack's section of the Wither's config file (`common::config`).
pub const CONFIG: &str = "\
[soul_meteor_barrage]
# How likely it is picked against its other attacks (their weights add up). Its only attack
# in phase 1 and while the others can't be used.
weight = 1.0
# Seconds it rests after a barrage before it can call another (give or take a quarter): its
# big move, rarer than the rest.
min_interval_seconds = 14
# Seconds it stays open after a barrage (give or take 40%), instead of [boss] recovery_seconds.
recovery_seconds = 1.2
# Share of its health (percent) it spends calling a barrage: its own souls, torn out to bring
# the sky down. Power over souls has its price. Never its last health. 0 for free.
health_cost_percent = 0.5
# Skull spots marked for one player, their own spot included.
spots_per_player = 10
# Skulls that fall together for each player in every wave (their own spot always falls alone,
# last). More makes a denser rain over the same time.
meteors_per_wave = 2
# How much each extra player in the fight adds, as a fraction of one player's spots.
# 1.0: every player gets a full set. 0.5: each extra player adds half a set.
# 0.0: the same number of skulls however many fight, shared out among them.
extra_player_rate = 1.0
# The most spots in one barrage, however many players.
max_spots = 72
# Damage at the centre of a landing, and at the edge of its ring. Armor, shields and the
# world's difficulty apply on top, as for a wither skull.
damage = 9.0
damage_edge = 4.0
# Seconds of Wither on whatever a landing hits. 0 for none.
wither_seconds = 4
# Chance (0 to 1) that a wave of skulls is delayed.
delayed_chance = 0.2
# Whether landings break blocks (only where the mobGriefing rule allows it too).
break_blocks = true
";

/// The values `CONFIG` holds, as read from the file.
struct Settings {
    spots: usize,
    per_wave: usize,
    extra_player_rate: f64,
    max_spots: usize,
    damage: f32,
    damage_edge: f32,
    wither_ticks: i32,
    delayed_chance: f64,
    break_blocks: bool,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(super::NAME);
        let key = |name: &str| format!("soul_meteor_barrage.{name}");
        Self {
            spots: values.count(&key("spots_per_player"), 10, MIN_SPOTS, 64),
            per_wave: values.count(&key("meteors_per_wave"), 2, 1, 8),
            extra_player_rate: values.ranged(&key("extra_player_rate"), 1.0, 0.0, 10.0),
            max_spots: values.count(&key("max_spots"), 72, MIN_SPOTS, 256),
            damage: values.ranged(&key("damage"), 9.0, 0.0, 1000.0) as f32,
            damage_edge: values.ranged(&key("damage_edge"), 4.0, 0.0, 1000.0) as f32,
            wither_ticks: (values.ranged(&key("wither_seconds"), 4.0, 0.0, 60.0) * 20.0) as i32,
            delayed_chance: values.ranged(&key("delayed_chance"), 0.2, 0.0, 1.0),
            break_blocks: values.flag(&key("break_blocks"), true),
        }
    }

    /// Spots for each of `targets` targets: one target's share, grown by the rate for each
    /// extra target, split among them and capped.
    fn per_target(&self, targets: usize) -> usize {
        let one = self.spots as f64;
        let n = targets.max(1);
        let total = one * (1.0 + self.extra_player_rate * (n - 1) as f64);
        let total = (total.round() as usize).min(self.max_spots);
        total.div_ceil(n).max(MIN_SPOTS)
    }

    /// The damage `distance` blocks from the centre: `damage` there, `damage_edge` at `RADIUS`.
    fn damage_at(&self, distance: f64) -> f32 {
        let t = (distance / RADIUS).clamp(0.0, 1.0) as f32;
        self.damage + (self.damage_edge - self.damage) * t
    }
}

pub struct SoulMeteorBarrage {
    tick: i32,
    settings: Settings,
    spots: Vec<Spot>,
    /// Its soul cost, earned back by each target it hurts.
    refund: souls::Refund,
}

struct Spot {
    at: [f64; 3],
    /// The tick its skull appears.
    drop_at: i32,
    /// Hangs at the top before a fast drop.
    delayed: bool,
    /// The falling skull's entity id, while it falls.
    meteor: Option<u32>,
    landed: bool,
    /// Who the skull hit on its way down (in the air over the ring): spared by the landing.
    struck: Vec<u32>,
    /// Who it hurt this tick, for the refund.
    hurt: Vec<u32>,
}

impl Spot {
    /// Ticks from the skull appearing to its landing.
    fn flight(&self) -> i32 {
        if self.delayed {
            HANG + FALL_DELAYED
        } else {
            FALL
        }
    }
}

impl SoulMeteorBarrage {
    /// Starts a barrage on `targets` (where each one stands). Needs at least one target.
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, targets: &[[f64; 3]]) -> Self {
        let settings = Settings::load();
        let refund = spend_souls(cx);
        let per_target = settings.per_target(targets.len());
        let stagger = STAGGER;
        let delayed_chance = settings.delayed_chance;

        // Each target's spots: the extras around it in waves of `per_wave`, then its own spot,
        // alone, as the last wave. Waves drop for every target at once. A delayed wave's skulls
        // appear on time and land late, so the next wave waits for it.
        let per_wave = settings.per_wave;
        let extra = per_target - 1;
        let waves = extra.div_ceil(per_wave) + 1;
        let mut spots = Vec::with_capacity(per_target * targets.len());
        let mut drop_at = CHARGE;
        for wave in 0..waves {
            let delayed = rng.unit() < delayed_chance;
            let last = wave + 1 == waves;
            let in_wave = if last {
                1
            } else {
                per_wave.min(extra - wave * per_wave)
            };
            for &target in targets {
                // Spread a wave's skulls around the target: evenly apart, each turned a little.
                let start = rng.range(0.0, std::f64::consts::TAU);
                for k in 0..in_wave {
                    let at = if last {
                        target
                    } else {
                        let slice = std::f64::consts::TAU / in_wave as f64;
                        let angle = start + k as f64 * slice + rng.range(-0.3, 0.3) * slice;
                        let r = rng.range(SPREAD_MIN, SPREAD_MAX);
                        [
                            target[0] + r * angle.cos(),
                            target[1],
                            target[2] + r * angle.sin(),
                        ]
                    };
                    // On the ground under it (a target in the air, a spot on a slope).
                    let at = cx.ground_below(at, GROUND_UP, GROUND_DOWN).unwrap_or(at);
                    spots.push(Spot {
                        at,
                        drop_at,
                        delayed,
                        meteor: None,
                        landed: false,
                        struck: Vec::new(),
                        hurt: Vec::new(),
                    });
                }
            }
            let jitter = (rng.range(-1.0, 1.0) * JITTER as f64).round() as i32;
            drop_at += stagger + jitter + if delayed { HANG / 2 } else { 0 };
        }

        if let Some(at) = cx.position() {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.wither.ambient",
                at,
                4.0,
                0.5,
            );
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:block.respawn_anchor.charge",
                at,
                4.0,
                0.6,
            );
        }
        Self {
            tick: 0,
            settings,
            spots,
            refund,
        }
    }
}

impl Attack for SoulMeteorBarrage {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let Some(particles) = fx::particles() else {
            return Progress::Done;
        };
        let t = self.tick;
        let eyes = cx.eyes();

        // The telegraph: a turning ring on every spot not hit yet, the exact size of the blast.
        // Orange once its skull is on the way, every other tick; blue while waiting, every
        // other tick too, or every fourth in a crowded barrage (the flames linger, and that's
        // hundreds of particles a tick saved).
        let crowded = self.spots.len() > CROWDED;
        let waiting_now = t % if crowded { WAITING_EVERY_CROWDED } else { 2 } == 0;
        if t % 2 == 0 {
            let phase = t as f64 * 0.15;
            let n = if crowded {
                RING_POINTS_CROWDED
            } else {
                RING_POINTS
            };
            let (mut waiting, mut armed) = (Vec::new(), Vec::new());
            for spot in self.spots.iter().filter(|spot| !spot.landed) {
                if t >= spot.drop_at {
                    armed.extend(fx::ring(lift(spot.at, 0.1), RADIUS, n, phase));
                } else if waiting_now {
                    waiting.extend(fx::ring(lift(spot.at, 0.1), RADIUS, n, phase));
                }
            }
            fx::points(cx.host, cx.level, particles.soul_fire_flame, &waiting);
            fx::points(cx.host, cx.level, particles.flame, &armed);
        }
        // The Wither gathers souls while it charges.
        if t < CHARGE
            && let Some(at) = eyes
        {
            fx::burst(
                cx.host,
                cx.level,
                particles.sculk_soul,
                at,
                [1.2; 3],
                0.02,
                3,
            );
            if t == CHARGE - 10 {
                fx::sound(
                    cx.host,
                    cx.level,
                    "minecraft:entity.warden.sonic_charge",
                    at,
                    4.0,
                    1.2,
                );
            }
        }

        let settings = &self.settings;
        for spot in self.spots.iter_mut() {
            let elapsed = t - spot.drop_at;
            if spot.landed || elapsed < 0 {
                continue;
            }
            if elapsed == 0 {
                summon_meteor(cx, spot, eyes, particles);
            }
            if elapsed < spot.flight() {
                fly(cx, spot, elapsed, settings, particles);
            } else {
                land(cx, spot, settings, particles);
            }
            for victim in spot.hurt.drain(..) {
                self.refund.pay(cx, victim);
            }
        }

        self.tick += 1;
        if self.spots.iter().all(|spot| spot.landed) {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for id in self.spots.iter_mut().filter_map(|spot| spot.meteor.take()) {
            fx::discard_helper(host, id);
        }
    }
}

/// The skull appears high above its spot, with a soul beam from the Wither to it.
fn summon_meteor(
    cx: &mut Ctx<'_>,
    spot: &mut Spot,
    eyes: Option<[f64; 3]>,
    particles: &fx::Particles,
) {
    let top = lift(spot.at, DROP_HEIGHT);
    if let Some(from) = eyes {
        fx::points(cx.host, cx.level, particles.soul, &fx::line(from, top, 16));
    }
    fx::sound(
        cx.host,
        cx.level,
        "minecraft:entity.wither.shoot",
        top,
        3.0,
        0.6,
    );
    if spot.delayed {
        // The delayed tell: a deep rumble at the spot itself, where the player hears it.
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.warden.heartbeat",
            spot.at,
            2.5,
            0.6,
        );
    }
    let nbt = fx::item_display(METEOR_ITEM, METEOR_SCALE, METEOR_GLOW, 1);
    spot.meteor = fx::summon_helper(cx.host, cx.dimension, "minecraft:item_display", top, nbt);
}

/// One tick of the skull's flight: a delayed one hangs and shudders, then drops fast; a normal
/// one falls with gravity, slow at first. It spins, trailing soul fire.
/// It pays for the barrage with its own souls (`health_cost_percent`, `common::souls::spend`),
/// and flings them up into the sky the skulls will fall from.
fn spend_souls(cx: &mut Ctx<'_>) -> souls::Refund {
    let percent = config::current(super::NAME).ranged(
        "soul_meteor_barrage.health_cost_percent",
        0.5,
        0.0,
        50.0,
    );
    let Some((chest, refund)) = souls::spend(cx, percent) else {
        return souls::Refund::default();
    };
    if let Some(particles) = fx::particles() {
        let column = fx::line(chest, lift(chest, DROP_HEIGHT), 24);
        fx::points(cx.host, cx.level, particles.soul_fire_flame, &column);
        fx::points(cx.host, cx.level, particles.sculk_soul, &column);
    }
    refund
}

/// The skull's height over its spot `elapsed` ticks after it appeared, and how fast it spins.
fn height(spot: &Spot, elapsed: i32) -> (f64, i32) {
    if spot.delayed && elapsed < HANG {
        let shudder = if elapsed % 2 == 0 { 0.15 } else { -0.15 };
        (DROP_HEIGHT + shudder, 10)
    } else {
        let (since, fall) = if spot.delayed {
            (elapsed - HANG, FALL_DELAYED)
        } else {
            (elapsed, FALL)
        };
        let p = ((since + 1) as f64 / fall as f64).max(0.0);
        (DROP_HEIGHT * (1.0 - p * p), 35)
    }
}

fn fly(
    cx: &mut Ctx<'_>,
    spot: &mut Spot,
    elapsed: i32,
    settings: &Settings,
    particles: &fx::Particles,
) {
    let (height, spin) = height(spot, elapsed);
    let (before, _) = if elapsed > 0 {
        self::height(spot, elapsed - 1)
    } else {
        (DROP_HEIGHT, 0)
    };
    // On its way down it hits whoever is in the air over the ring, as it passes them (the
    // landing hits those near the ground).
    if height < before {
        strike_in_air(cx, spot, height, before, settings);
    }
    let at = lift(spot.at, height);
    if let Some(meteor) = spot.meteor.and_then(|id| cx.host.entity(id)) {
        let yaw = (elapsed * spin % 360) as f32;
        meteor.teleport_to(cx.host, at, Some([yaw, 0.0]));
    }
    fx::burst(
        cx.host,
        cx.level,
        particles.soul_fire_flame,
        lift(at, 1.0),
        [0.3; 3],
        0.01,
        4,
    );
    fx::burst(
        cx.host,
        cx.level,
        particles.large_smoke,
        lift(at, 1.5),
        [0.2; 3],
        0.0,
        1,
    );
}

/// The skull hits its spot.
fn land(cx: &mut Ctx<'_>, spot: &mut Spot, settings: &Settings, particles: &fx::Particles) {
    spot.landed = true;
    if let Some(id) = spot.meteor.take() {
        fx::discard_helper(cx.host, id);
    }
    let at = spot.at;

    // The blast's look, sound, push and (when allowed) block damage; never its damage, which
    // is ours below, sized to the ring.
    let calculator = ExplosionCalculator {
        explodes_blocks: settings.break_blocks,
        damages_entities: false,
        knockback_multiplier: Some(KNOCKBACK),
        immune_blocks: None,
    };
    let blast = ExplosionSettings {
        calculator: Some(calculator),
        ..ExplosionSettings::default()
    };
    let interaction = if settings.break_blocks {
        ExplosionInteraction::Mob
    } else {
        ExplosionInteraction::None
    };
    let _ = cx.level.explode(
        cx.host,
        Some(cx.entity),
        lift(at, 0.5),
        BLOCK_BLAST_RADIUS,
        false,
        interaction,
        blast,
    );

    fx::burst(
        cx.host,
        cx.level,
        particles.soul,
        lift(at, 0.5),
        [1.0, 0.4, 1.0],
        0.08,
        30,
    );
    fx::burst(
        cx.host,
        cx.level,
        particles.sculk_soul,
        lift(at, 1.0),
        [0.6, 1.5, 0.6],
        0.05,
        20,
    );
    fx::burst(
        cx.host,
        cx.level,
        particles.explosion,
        lift(at, 0.5),
        [0.5, 0.2, 0.5],
        0.0,
        2,
    );
    cx.level.strike_lightning(cx.host, at, true);

    // Damage and Wither, inside the ring only.
    let effect = cx.host.effect_key("minecraft:wither");
    let min = [at[0] - RADIUS, at[1] - REACH_DOWN, at[2] - RADIUS];
    let max = [at[0] + RADIUS, at[1] + REACH_UP, at[2] + RADIUS];
    for entity in cx
        .level
        .entities_in(&*cx.host, min, max)
        .unwrap_or_default()
    {
        if entity == cx.entity {
            continue;
        }
        let Some(living) = cx.host.living(entity) else {
            continue;
        };
        let Some(pos) = entity.position(&*cx.host) else {
            continue;
        };
        let distance = ((pos[0] - at[0]).powi(2) + (pos[2] - at[2]).powi(2)).sqrt();
        if distance > RADIUS {
            continue;
        }
        if spot.struck.contains(&entity.id()) {
            continue;
        }
        if hit(cx, entity, living, distance, settings, effect) {
            spot.hurt.push(entity.id());
        }
    }
}

/// Hits what's in the air over `spot`'s ring (feet above the landing's reach) between the
/// skull's heights `from` (last tick) and `to` (now): its body overlapping the skull's path.
fn strike_in_air(cx: &mut Ctx<'_>, spot: &mut Spot, to: f64, from: f64, settings: &Settings) {
    let at = spot.at;
    let min = [at[0] - RADIUS, at[1] + REACH_UP - 2.0, at[2] - RADIUS];
    let max = [at[0] + RADIUS, at[1] + from + SKULL_REACH, at[2] + RADIUS];
    let effect = cx.host.effect_key("minecraft:wither");
    for entity in cx
        .level
        .entities_in(&*cx.host, min, max)
        .unwrap_or_default()
    {
        if entity == cx.entity || spot.struck.contains(&entity.id()) || fx::is_helper(entity.id()) {
            continue;
        }
        let (Some(living), Some(pos)) = (cx.host.living(entity), entity.position(&*cx.host)) else {
            continue;
        };
        let distance = ((pos[0] - at[0]).powi(2) + (pos[2] - at[2]).powi(2)).sqrt();
        let feet = pos[1] - at[1];
        let height = entity.dimensions(&*cx.host).map_or(1.8, |[_, h]| h);
        let crossed = feet <= from + SKULL_REACH && feet + height >= to - SKULL_REACH;
        if distance > RADIUS || feet <= REACH_UP || !crossed {
            continue;
        }
        spot.struck.push(entity.id());
        if hit(cx, entity, living, distance, settings, effect) {
            spot.hurt.push(entity.id());
        }
    }
}

/// A meteor's blow on `entity`, `distance` from its spot's centre: damage, then Wither. True
/// when it hurt.
fn hit(
    cx: &mut Ctx<'_>,
    entity: mod_api::EntityRef,
    living: mod_api::LivingRef,
    distance: f64,
    settings: &Settings,
    effect: Option<mod_api::EffectKey>,
) -> bool {
    let hurt = KIND.hurt(
        cx.host,
        entity,
        settings.damage_at(distance),
        None,
        Some(cx.entity),
    );
    if hurt
        && settings.wither_ticks > 0
        && let Some(effect) = effect
    {
        let wither = ActiveEffect::new(effect, settings.wither_ticks, 0, false, true, true);
        living.add_effect(cx.host, &wither);
    }
    hurt
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(rate: f64, max_spots: usize) -> Settings {
        Settings {
            spots: 5,
            per_wave: 2,
            extra_player_rate: rate,
            max_spots,
            damage: 9.0,
            damage_edge: 4.0,
            wither_ticks: 80,
            delayed_chance: 0.2,
            break_blocks: true,
        }
    }

    #[test]
    fn full_rate_gives_every_player_a_full_set() {
        let s = settings(1.0, 40);
        assert_eq!(s.per_target(1), 5);
        assert_eq!(s.per_target(3), 5);
    }

    #[test]
    fn half_rate_shares_out_the_extra() {
        // 5 * (1 + 0.5 * 3) = 12.5 -> 13 spots over 4 players -> 4 each.
        assert_eq!(settings(0.5, 40).per_target(4), 4);
    }

    #[test]
    fn zero_rate_keeps_the_total_but_never_below_the_minimum() {
        assert_eq!(settings(0.0, 40).per_target(2), 3);
        assert_eq!(settings(0.0, 40).per_target(10), MIN_SPOTS);
    }

    #[test]
    fn the_cap_holds_in_a_crowd() {
        // 20 players at 5 each would be 100: the cap of 40 leaves 2 each.
        assert_eq!(settings(1.0, 40).per_target(20), 2);
    }

    #[test]
    fn damage_falls_off_to_the_edge() {
        let s = settings(1.0, 40);
        assert_eq!(s.damage_at(0.0), 9.0);
        assert_eq!(s.damage_at(RADIUS), 4.0);
        assert_eq!(s.damage_at(RADIUS * 2.0), 4.0);
        assert!((s.damage_at(RADIUS / 2.0) - 6.5).abs() < 1e-5);
    }
}
