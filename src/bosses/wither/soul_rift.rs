//! Soul Rift: phase 2's last stand. Once, at `at_health` (25%), the Wither panics: it pays
//! `health_cost_percent` of its health to tear a rift open on the ground near it, and can't be
//! hurt while the rift stays open. The rift never closes on its own.
//!
//! - **The feast**: the rift lets out the dead (zombies, zombie villagers, husks, skeletons;
//!   fire-resistant, so daylight doesn't burn them): a wave as it
//!   opens, then one every `wave_seconds`, or soon after the last of them dies. They hunt the
//!   players; the Wither hunts *them* (its vanilla target is set to the nearest), and vanilla
//!   heals a Wither for every kill of its skulls. A soul feast while it's untouchable.
//! - **The seal**: soul anchors (a spinning nether star over an `interaction` entity, its
//!   blows noted by the `attack_entity` hook, `common::strikes`) circle the rift at sword
//!   height. Only the one to hit next glows (a star is summoned again when that changes:
//!   displays can't be changed once summoned). Each one right binds the rift with a beam; a
//!   wrong one breaks every beam (start again) and lets a mob out. Every anchor bound: the rift collapses
//!   in a shockwave, its mobs are dragged back in, and the Wither reels (`stun_seconds`).
//! - **Sated**: if the Wither feeds back to full health, the rift closes the same way, with no
//!   opening. Either way it never opens again.
//!
//! Everything it summons is a helper (`fx::summon_helper`): it drops nothing and is removed
//! with the rift (`clean_up`) or by the sweep.
use mod_api::{ExplosionCalculator, ExplosionInteraction, ExplosionSettings, ServerHost, Tag};

use crate::FX_TAG;
use crate::common::boss::{Ctx, distance, lift};
use crate::common::config;
use crate::common::fx;
use crate::common::rng::Rng;
use crate::common::strikes;

pub const CONFIG: &str = "\
[soul_rift]
# At this share of its health in phase 2 (0 to 1), once, the Wither tears a soul rift open. It
# can't be hurt until the rift is sealed. 0 turns it off.
at_health = 0.25
# Share of its health (percent) it spends opening the rift.
health_cost_percent = 5.0
# Soul anchors around the rift.
anchors = 3
# Mobs it lets out as it opens, then in each wave; added per extra player in the fight (players
# count up to [boss] max_scaled_players).
first_wave = 2
mobs_per_wave = 1
extra_mobs_per_player = 1
# Seconds between waves (a wave also comes soon after the last mob dies), and the most alive
# at once (plus `extra_mobs_per_player` for each extra player).
wave_seconds = 7.5
max_mobs = 4
# Seconds the Wither reels once the rift is sealed.
stun_seconds = 4
";

/// Ticks the rift takes to tear open.
const TEAR: i32 = 40;
/// Its size: height and widest half-width (blocks).
const HEIGHT: f64 = 4.5;
const HALF_WIDTH: f64 = 1.1;
/// How far from the Wither it opens, the anchors' orbit around it (radians a tick) and their
/// bobbing.
const RIFT_FROM: (f64, f64) = (5.0, 8.0);
const ANCHOR_RING: f64 = 5.5;
const ORBIT_SPEED: f64 = 0.025;
const BOB: f64 = 0.3;
/// An anchor's star height over the ground, and its hitbox.
const ANCHOR_UP: f64 = 1.3;
const HITBOX: (f32, f32) = (1.2, 1.9);
const STAR: &str = "minecraft:nether_star";
const STAR_SCALE: f32 = 1.3;
const STAR_GLOW: i32 = 0x3FE0FF;
/// Degrees the star turns every other tick.
const STAR_SPIN: f32 = 14.0;
/// Ticks to the next wave once every mob is dead.
const CLEARED: i32 = 60;
/// Ticks between turning the Wither (and the mobs) on their targets.
const RETARGET: i32 = 10;
/// How far the Wither looks for something to eat, and the mobs for a player.
const HUNT: f64 = 32.0;
/// What it lets out, by weight, and the weapon each carries. Undead: the Wither ignores them on
/// its own, so the rift turns it on them (`hunt`); its skulls kill them like anything else.
const MOBS: &[(&str, Option<&str>, f64)] = &[
    ("minecraft:zombie", Some("minecraft:iron_sword"), 0.3),
    ("minecraft:zombie_villager", None, 0.25),
    ("minecraft:husk", Some("minecraft:stone_axe"), 0.2),
    ("minecraft:skeleton", Some("minecraft:bow"), 0.25),
];

/// The values `CONFIG` holds.
pub struct Settings {
    pub at_health: f32,
    pub cost: f64,
    anchors: usize,
    first_wave: usize,
    per_wave: usize,
    extra_per_player: usize,
    wave: i32,
    max_mobs: usize,
    pub stun: i32,
}

impl Settings {
    pub fn load() -> Self {
        let values = config::current(super::NAME);
        let key = |name: &str| format!("soul_rift.{name}");
        Self {
            at_health: values.ranged(&key("at_health"), 0.25, 0.0, 1.0) as f32,
            cost: values.ranged(&key("health_cost_percent"), 5.0, 0.0, 50.0),
            anchors: values.count(&key("anchors"), 3, 2, 6),
            first_wave: values.count(&key("first_wave"), 2, 0, 32),
            per_wave: values.count(&key("mobs_per_wave"), 1, 0, 32),
            extra_per_player: values.count(&key("extra_mobs_per_player"), 1, 0, 32),
            wave: (values.ranged(&key("wave_seconds"), 7.5, 1.0, 600.0) * 20.0) as i32,
            max_mobs: values.count(&key("max_mobs"), 4, 1, 64),
            stun: (values.ranged(&key("stun_seconds"), 4.0, 0.0, 60.0) * 20.0) as i32,
        }
    }
}

/// How the rift stands after a tick.
#[derive(PartialEq, Eq)]
pub enum Outcome {
    Open,
    /// Every anchor bound: it collapsed. The Wither reels.
    Sealed,
    /// The Wither fed back to full health: the rift closes, its work done. No opening.
    Sated,
}

struct Anchor {
    /// Its place on the orbit (radians), and its star's centre now.
    angle: f64,
    at: [f64; 3],
    star: Option<u32>,
    /// Whether its star is the glowing one (the one to hit next).
    glowing: bool,
    hitbox: Option<u32>,
    bound: bool,
}

pub struct SoulRift {
    settings: Settings,
    /// The ground at its foot, and the way its slit runs.
    at: [f64; 3],
    axis: [f64; 2],
    tick: i32,
    anchors: Vec<Anchor>,
    /// The order to hit them in (anchor indices), and how many are bound.
    order: Vec<usize>,
    bound: usize,
    mobs: Vec<u32>,
    wave_in: i32,
    /// Players in the fight, for the wave size.
    players: usize,
}

impl SoulRift {
    /// Tears a rift open on the ground near the Wither. None with no ground to open it on.
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, players: usize) -> Option<Self> {
        let settings = Settings::load();
        let from = cx.position()?;
        // Somewhere on the ground beside it; under it when nowhere else.
        let at = (0..8)
            .find_map(|_| {
                let angle = rng.range(0.0, std::f64::consts::TAU);
                let d = rng.range(RIFT_FROM.0, RIFT_FROM.1);
                let spot = [
                    from[0] + angle.cos() * d,
                    from[1],
                    from[2] + angle.sin() * d,
                ];
                cx.ground_below(spot, 6.0, 32.0)
            })
            .or_else(|| cx.ground_below(from, 2.0, 48.0))?;
        let turn = rng.range(0.0, std::f64::consts::TAU);
        let n = settings.anchors;
        let anchors = (0..n)
            .map(|k| {
                let angle = turn + k as f64 * std::f64::consts::TAU / n as f64;
                Anchor {
                    angle,
                    at: orbit(at, angle, 0),
                    star: None,
                    glowing: false,
                    hitbox: None,
                    bound: false,
                }
            })
            .collect();
        // A shuffled order.
        let mut order: Vec<usize> = (0..n).collect();
        for i in (1..n).rev() {
            let j = (rng.unit() * (i + 1) as f64) as usize;
            order.swap(i, j.min(i));
        }
        let axis_angle = rng.range(0.0, std::f64::consts::TAU);
        Some(Self {
            settings,
            at,
            axis: [axis_angle.cos(), axis_angle.sin()],
            tick: 0,
            anchors,
            order,
            bound: 0,
            mobs: Vec::new(),
            wave_in: 0,
            players: players.max(1),
        })
    }

    pub fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Outcome {
        let t = self.tick;
        self.tick += 1;
        let grow = (t as f64 / TEAR as f64).min(1.0);
        self.draw(cx, grow, t);
        self.sound(cx, t);
        if t < TEAR {
            return Outcome::Open;
        }
        if t == TEAR {
            self.raise_anchors(cx);
            self.wave(cx, rng, self.settings.first_wave);
            self.wave_in = self.settings.wave;
        }

        // Fed back to full: it closes, its work done.
        if cx.health_fraction() >= 1.0 {
            self.seal(cx);
            return Outcome::Sated;
        }

        // Waves: on time, or soon after the last mob falls.
        self.mobs.retain(|&id| {
            cx.host
                .entity(id)
                .and_then(|e| cx.host.living(e))
                .and_then(|l| l.health(&*cx.host))
                .is_some_and(|h| h > 0.0)
        });
        if self.mobs.is_empty() {
            self.wave_in = self.wave_in.min(CLEARED);
        }
        self.wave_in -= 1;
        if self.wave_in <= 0 {
            let extra = self.settings.extra_per_player * (self.players - 1);
            self.wave(cx, rng, self.settings.per_wave + extra);
            self.wave_in = self.settings.wave;
        }
        if t % RETARGET == 0 {
            self.hunt(cx);
        }
        if t % 2 == 0 {
            self.float(cx, t);
        }
        if t % 2 == 0
            && let Some(outcome) = self.read_hits(cx, rng)
        {
            return outcome;
        }
        Outcome::Open
    }

    /// Its sound, EPIC: the ground grinding and the void groaning as it tears (`TEAR`), a
    /// thunderclap and a roar from beyond as it bursts open, then a deep hum while it stays.
    fn sound(&self, cx: &mut Ctx<'_>, t: i32) {
        let at = self.middle();
        let play: &[(&str, f32, f32)] = match t {
            0 => &[
                ("block.portal.trigger", 4.0, 0.5),
                ("entity.warden.dig", 4.0, 0.6),
            ],
            12 => &[("block.sculk_shrieker.shriek", 3.0, 0.5)],
            24 => &[("entity.warden.dig", 4.0, 0.5)],
            TEAR => &[
                ("entity.lightning_bolt.thunder", 5.0, 0.5),
                ("block.end_portal.spawn", 5.0, 0.6),
                ("entity.warden.roar", 4.0, 0.5),
                ("entity.ender_dragon.growl", 4.0, 0.5),
            ],
            t if t > TEAR && (t - TEAR) % 80 == 0 => &[
                ("block.portal.ambient", 3.0, 0.5),
                ("block.respawn_anchor.ambient", 3.0, 0.5),
            ],
            _ => &[],
        };
        for &(sound, volume, pitch) in play {
            fx::sound(
                cx.host,
                cx.level,
                &format!("minecraft:{sound}"),
                at,
                volume,
                pitch,
            );
        }
    }

    /// The middle of the slit.
    fn middle(&self) -> [f64; 3] {
        lift(self.at, HEIGHT / 2.0 + 0.3)
    }

    /// The slit: thick edges of soul fire bulging apart, a churning void between, cracks of
    /// soul fire at its foot; beams from the bound anchors.
    fn draw(&self, cx: &mut Ctx<'_>, grow: f64, t: i32) {
        let Some(particles) = fx::particles() else {
            return;
        };
        let [ax, az] = self.axis;
        let tall = HEIGHT * grow.max(0.2);
        let steps = 20;
        let mut edges = Vec::with_capacity(steps * 2 + 2);
        let mut inner = Vec::with_capacity(steps * 2 + 2);
        for k in 0..=steps {
            let f = k as f64 / steps as f64;
            let w = HALF_WIDTH * (f * std::f64::consts::PI).sin() * grow;
            let y = self.at[1] + 0.3 + f * tall;
            edges.push([self.at[0] + ax * w, y, self.at[2] + az * w]);
            edges.push([self.at[0] - ax * w, y, self.at[2] - az * w]);
            let v = w * 0.6;
            inner.push([self.at[0] + ax * v, y, self.at[2] + az * v]);
            inner.push([self.at[0] - ax * v, y, self.at[2] - az * v]);
        }
        fx::points(cx.host, cx.level, particles.soul_fire_flame, &edges);
        if t % 2 == 0 {
            fx::points(cx.host, cx.level, particles.sculk_soul, &inner);
        }
        // The void: rows of churning portal motes, a dark core.
        let rows = 8;
        for k in 0..rows {
            let f = (k as f64 + 0.5) / rows as f64;
            let w = HALF_WIDTH * (f * std::f64::consts::PI).sin() * grow * 0.5;
            let at = lift(self.at, 0.3 + f * tall);
            let spread = [w * ax.abs() + 0.05, 0.2, w * az.abs() + 0.05];
            fx::burst(
                cx.host,
                cx.level,
                particles.reverse_portal,
                at,
                spread,
                0.02,
                5,
            );
        }
        let middle = lift(self.at, 0.3 + tall / 2.0);
        fx::burst(
            cx.host,
            cx.level,
            particles.large_smoke,
            middle,
            [0.15, tall * 0.25, 0.15],
            0.0,
            3,
        );
        fx::burst(
            cx.host,
            cx.level,
            particles.soul,
            middle,
            [0.3, tall * 0.3, 0.3],
            0.02,
            2,
        );
        // Its foot: soul fire cracking the ground around it.
        if t % 4 == 0 {
            let ring = fx::ring(lift(self.at, 0.1), 1.8 * grow, 16, t as f64 * 0.05);
            fx::points(cx.host, cx.level, particles.soul_fire_flame, &ring);
            fx::burst(
                cx.host,
                cx.level,
                particles.large_smoke,
                lift(self.at, 0.2),
                [0.8, 0.05, 0.8],
                0.01,
                4,
            );
        }
        for anchor in self.anchors.iter().filter(|a| a.bound) {
            let beam = fx::line(anchor.at, middle, 12);
            fx::points(cx.host, cx.level, particles.soul_fire_flame, &beam);
        }
    }

    /// The anchors drift round the rift, bobbing; the stars spin. The glowing one sheds soul
    /// fire.
    fn float(&mut self, cx: &mut Ctx<'_>, t: i32) {
        let yaw = (t / 2) as f32 * STAR_SPIN % 360.0;
        let particles = fx::particles();
        for anchor in &mut self.anchors {
            anchor.at = orbit(self.at, anchor.angle, t);
            if let Some(star) = anchor.star.and_then(|id| cx.host.entity(id)) {
                star.teleport_to(cx.host, anchor.at, Some([yaw, 0.0]));
            }
            if let Some(hitbox) = anchor.hitbox.and_then(|id| cx.host.entity(id)) {
                hitbox.teleport_to(cx.host, lift(anchor.at, -HITBOX.1 as f64 / 2.0), None);
            }
            if anchor.glowing
                && t % 6 == 0
                && let Some(particles) = particles
            {
                fx::burst(
                    cx.host,
                    cx.level,
                    particles.soul_fire_flame,
                    anchor.at,
                    [0.25; 3],
                    0.02,
                    4,
                );
            }
        }
    }

    /// Only the star to hit next glows: a star whose glow is wrong is summoned again.
    fn dress(&mut self, cx: &mut Ctx<'_>) {
        let next = self.order.get(self.bound).copied();
        for (index, anchor) in self.anchors.iter_mut().enumerate() {
            let glow = next == Some(index);
            if anchor.star.is_some() && anchor.glowing == glow {
                continue;
            }
            if let Some(old) = anchor.star.take() {
                fx::discard_helper(cx.host, old);
            }
            anchor.star = fx::summon_helper(
                cx.host,
                cx.dimension,
                "minecraft:item_display",
                anchor.at,
                star_nbt(glow),
            );
            anchor.glowing = glow;
        }
    }

    /// The anchors: a star to see, a hitbox to strike.
    fn raise_anchors(&mut self, cx: &mut Ctx<'_>) {
        let particles = fx::particles();
        for anchor in &mut self.anchors {
            let Tag::Compound(hitbox) = fx::compound(vec![
                ("width", fx::float(HITBOX.0)),
                ("height", fx::float(HITBOX.1)),
                ("response", Tag::Byte(1)),
                ("Tags", Tag::List(vec![fx::string(FX_TAG)])),
            ]) else {
                continue;
            };
            let foot = lift(anchor.at, -HITBOX.1 as f64 / 2.0);
            anchor.hitbox =
                fx::summon_helper(cx.host, cx.dimension, "minecraft:interaction", foot, hitbox);
            if let Some(id) = anchor.hitbox {
                strikes::watch(id);
            }
            if let Some(particles) = particles {
                fx::burst(
                    cx.host,
                    cx.level,
                    particles.soul_fire_flame,
                    anchor.at,
                    [0.3, 0.8, 0.3],
                    0.04,
                    20,
                );
            }
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:block.respawn_anchor.charge",
                anchor.at,
                2.0,
                0.6,
            );
        }
        self.dress(cx);
    }

    /// Lets `count` mobs out (the cap allowing).
    fn wave(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, count: usize) {
        let cap = self.settings.max_mobs + self.settings.extra_per_player * (self.players - 1);
        let room = cap.saturating_sub(self.mobs.len());
        let count = count.min(room);
        if count == 0 {
            return;
        }
        let particles = fx::particles();
        let total: f64 = MOBS.iter().map(|(_, _, w)| w).sum();
        for _ in 0..count {
            let mut pick = rng.unit() * total;
            let &(kind, weapon, _) = MOBS
                .iter()
                .find(|(_, _, w)| {
                    pick -= w;
                    pick < 0.0
                })
                .unwrap_or(&MOBS[0]);
            let mut entries = vec![
                ("Tags", Tag::List(vec![fx::string(FX_TAG)])),
                ("PersistenceRequired", Tag::Byte(1)),
                ("IsBaby", Tag::Byte(0)),
                (
                    "active_effects",
                    Tag::List(vec![fx::compound(vec![
                        ("id", fx::string("minecraft:fire_resistance")),
                        ("duration", Tag::Int(-1)),
                        ("show_particles", Tag::Byte(0)),
                    ])]),
                ),
            ];
            if let Some(weapon) = weapon {
                entries.push((
                    "equipment",
                    fx::compound(vec![(
                        "mainhand",
                        fx::compound(vec![("id", fx::string(weapon)), ("count", Tag::Int(1))]),
                    )]),
                ));
            }
            let Tag::Compound(nbt) = fx::compound(entries) else {
                continue;
            };
            // Out of the slit, a step to either side.
            let side = rng.range(-1.0, 1.0);
            let at = [
                self.at[0] + self.axis[1] * side,
                self.at[1],
                self.at[2] - self.axis[0] * side,
            ];
            if let Some(id) = fx::summon_helper(cx.host, cx.dimension, kind, at, nbt) {
                self.mobs.push(id);
            }
            if let Some(particles) = particles {
                fx::burst(
                    cx.host,
                    cx.level,
                    particles.reverse_portal,
                    lift(at, 1.0),
                    [0.4, 0.9, 0.4],
                    0.3,
                    25,
                );
            }
        }
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.evoker.prepare_summon",
            self.middle(),
            3.0,
            0.6,
        );
    }

    /// The mobs go after the nearest player; the Wither after the nearest of them (or another
    /// mob near it): to eat.
    fn hunt(&self, cx: &mut Ctx<'_>) {
        let players = cx.fighter_entities(HUNT * 2.0);
        for &id in &self.mobs {
            let Some(mob) = cx.host.entity(id) else {
                continue;
            };
            let Some(at) = mob.position(&*cx.host) else {
                continue;
            };
            let nearest = players
                .iter()
                .filter_map(|p| Some((*p, distance(p.position(&*cx.host)?, at))))
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((player, _)) = nearest
                && let (Some(brain), Some(living)) = (cx.host.mob(mob), cx.host.living(player))
            {
                brain.set_target(cx.host, Some(living));
            }
        }
        let Some(from) = cx.position() else {
            return;
        };
        let rift_mob = self
            .mobs
            .iter()
            .filter_map(|&id| cx.host.entity(id))
            .filter_map(|e| Some((e, distance(e.position(&*cx.host)?, from))))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(e, _)| e);
        // None of its own: any other mob near it (not a player, not itself).
        let prey = rift_mob.or_else(|| {
            let min = [from[0] - HUNT, from[1] - HUNT, from[2] - HUNT];
            let max = [from[0] + HUNT, from[1] + HUNT, from[2] + HUNT];
            cx.level
                .entities_in(&*cx.host, min, max)
                .unwrap_or_default()
                .into_iter()
                .filter(|&e| e != cx.entity && cx.host.mob(e).is_some() && !fx::is_helper(e.id()))
                .filter(|&e| {
                    cx.host
                        .living(e)
                        .and_then(|l| l.health(&*cx.host))
                        .is_some_and(|h| h > 0.0)
                })
                .filter_map(|e| Some((e, distance(e.position(&*cx.host)?, from))))
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(e, _)| e)
        });
        if let Some(prey) = prey
            && let (Some(wither), Some(living)) = (cx.host.mob(cx.entity), cx.host.living(prey))
        {
            wither.set_target(cx.host, Some(living));
        }
    }

    /// Checks each anchor for a new hit; Some when the rift is sealed.
    fn read_hits(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Option<Outcome> {
        for index in 0..self.anchors.len() {
            let Some(id) = self.anchors[index].hitbox else {
                continue;
            };
            if !strikes::take(id) {
                continue;
            }
            if self.anchors[index].bound {
                continue;
            }
            if self.order.get(self.bound) == Some(&index) {
                self.bind(cx, index);
                if self.bound >= self.order.len() {
                    self.seal(cx);
                    return Some(Outcome::Sealed);
                }
            } else {
                self.miss(cx, rng, index);
            }
        }
        None
    }

    /// A right hit: the anchor binds the rift.
    fn bind(&mut self, cx: &mut Ctx<'_>, index: usize) {
        self.anchors[index].bound = true;
        self.bound += 1;
        // The glow moves on to the next star.
        self.dress(cx);
        let at = self.anchors[index].at;
        if let Some(particles) = fx::particles() {
            let beam = fx::line(at, self.middle(), 20);
            fx::points(cx.host, cx.level, particles.sculk_soul, &beam);
            fx::burst(
                cx.host,
                cx.level,
                particles.soul_fire_flame,
                at,
                [0.4; 3],
                0.1,
                25,
            );
        }
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:block.end_portal_frame.fill",
            at,
            3.0,
            0.6,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:block.beacon.power_select",
            at,
            2.5,
            0.5,
        );
    }

    /// A wrong hit: every beam breaks, and the rift spits out a mob.
    fn miss(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, index: usize) {
        for anchor in &mut self.anchors {
            anchor.bound = false;
        }
        self.bound = 0;
        let at = self.anchors[index].at;
        if let Some(particles) = fx::particles() {
            fx::burst(
                cx.host,
                cx.level,
                particles.large_smoke,
                at,
                [0.4; 3],
                0.05,
                20,
            );
        }
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:block.beacon.deactivate",
            at,
            3.0,
            0.5,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.elder_guardian.curse",
            self.middle(),
            2.0,
            0.7,
        );
        self.wave(cx, rng, 1);
        self.dress(cx);
    }

    /// Every anchor bound: the rift collapses, dragging its mobs back in, in a shockwave.
    fn seal(&mut self, cx: &mut Ctx<'_>) {
        let middle = self.middle();
        if let Some(particles) = fx::particles() {
            for &id in &self.mobs {
                if let Some(at) = cx.host.entity(id).and_then(|e| e.position(&*cx.host)) {
                    let drag = fx::line(lift(at, 1.0), middle, 12);
                    fx::points(cx.host, cx.level, particles.sculk_soul, &drag);
                }
            }
            fx::burst(
                cx.host,
                cx.level,
                particles.soul_fire_flame,
                middle,
                [0.8, 1.5, 0.8],
                0.25,
                80,
            );
            fx::burst(
                cx.host,
                cx.level,
                particles.reverse_portal,
                middle,
                [0.5, 1.5, 0.5],
                1.0,
                80,
            );
            fx::burst(
                cx.host,
                cx.level,
                particles.explosion,
                middle,
                [0.5; 3],
                0.0,
                4,
            );
        }
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:block.respawn_anchor.deplete",
            middle,
            4.0,
            0.5,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.warden.sonic_boom",
            middle,
            4.0,
            0.6,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:block.end_portal.spawn",
            middle,
            3.0,
            0.7,
        );
        let blast = ExplosionSettings {
            calculator: Some(ExplosionCalculator {
                explodes_blocks: false,
                damages_entities: false,
                knockback_multiplier: Some(1.2),
                immune_blocks: None,
            }),
            ..ExplosionSettings::default()
        };
        let _ = cx.level.explode(
            cx.host,
            Some(cx.entity),
            middle,
            5.0,
            false,
            ExplosionInteraction::None,
            blast,
        );
        self.clean_up(cx.host);
    }

    /// Removes its anchors and mobs.
    pub fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for anchor in &mut self.anchors {
            if let Some(id) = anchor.hitbox {
                strikes::forget(id);
            }
            for id in [anchor.star.take(), anchor.hitbox.take()]
                .into_iter()
                .flatten()
            {
                fx::discard_helper(host, id);
            }
        }
        for id in self.mobs.drain(..) {
            fx::discard_helper(host, id);
        }
    }
}

/// Where an anchor at `angle` on its orbit around the rift (its foot `at`) is at tick `t`.
fn orbit(at: [f64; 3], angle: f64, t: i32) -> [f64; 3] {
    let a = angle + t as f64 * ORBIT_SPEED;
    [
        at[0] + a.cos() * ANCHOR_RING,
        at[1] + ANCHOR_UP + BOB * (t as f64 * 0.08 + angle).sin(),
        at[2] + a.sin() * ANCHOR_RING,
    ]
}

/// A star's display, glowing or not.
fn star_nbt(glow: bool) -> mod_api::Compound {
    let mut nbt = fx::item_display(STAR, STAR_SCALE, STAR_GLOW, 2);
    if !glow {
        for (key, value) in nbt.iter_mut() {
            if key.to_string_lossy() == "Glowing" {
                *value = Tag::Byte(0);
            }
        }
    }
    nbt
}
