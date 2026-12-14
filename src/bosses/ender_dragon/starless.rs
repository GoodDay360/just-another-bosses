//! Starless Barrage: the dragon keeps flying and the End rains in waves that hunt the players.
//!
//! Each wave, a star hangs over every player and its ring chases them for a moment before it
//! locks: the ring follows until `track_seconds` are up, then turns pale and stays where the
//! player was. The wave also seeds fixed rings beside each player, so standing still between
//! waves is punished. Each star is a falling display that drops once its ring is locked. Soul
//! damage; a shield does not stop it. The rings are the danger, not the falling star.
use std::collections::HashSet;

use crate::common::boss::{Attack, Ctx, Progress, lift};
use crate::common::config;
use crate::common::damage;
use crate::common::fx;
use crate::common::rng::Rng;

use super::art;
use super::effects;

const FALL: i32 = 9;
const DROP_HEIGHT: f64 = 18.0;
const RADIUS: f64 = 2.4;
const SPREAD_MIN: f64 = RADIUS + 1.5;
const SPREAD_MAX: f64 = 9.0;
const AFTER: i32 = 14;
const STAR_ITEM: &str = "minecraft:nether_star";
const STAR_SCALE: f32 = 2.8;
const STAR_GLOW: i32 = 0xF2E9FF;
const KIND: damage::Kind = damage::Kind::Soul;

pub const CONFIG: &str = "\
[starless_barrage]
# How likely it is picked against its other attacks (their weights add up; 0 turns it off).
weight = 1.0
# Seconds before the first wave.
charge_seconds = 1.3
# Waves, and the seconds between them.
waves = 4
wave_seconds = 0.9
# Shards per wave for each player: the first hunts them, the rest fall around them.
per_wave = 2
# Seconds a hunting ring follows its player before it locks.
track_seconds = 1.0
# Damage at a star's ring.
damage = 8.0
";

struct Settings {
    charge: i32,
    waves: i32,
    wave_every: i32,
    per_wave: usize,
    track: i32,
    damage: f32,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(super::NAME);
        let key = |name: &str| format!("starless_barrage.{name}");
        Self {
            charge: (values.ranged(&key("charge_seconds"), 1.3, 0.0, 30.0) * 20.0) as i32,
            waves: values.count(&key("waves"), 4, 1, 16) as i32,
            wave_every: (values.ranged(&key("wave_seconds"), 0.9, 0.2, 20.0) * 20.0) as i32,
            per_wave: values.count(&key("per_wave"), 2, 1, 12),
            track: (values.ranged(&key("track_seconds"), 1.0, 0.0, 10.0) * 20.0) as i32,
            damage: values.ranged(&key("damage"), 8.0, 0.0, 1000.0) as f32,
        }
    }
}

struct Spot {
    at: [f64; 3],
    /// The player a hunting ring follows, until it locks.
    target: Option<u32>,
    lock_at: i32,
    land_at: i32,
    star: Option<u32>,
    landed: bool,
    hit: HashSet<u32>,
}

pub struct Starless {
    tick: i32,
    settings: Settings,
    waves_left: i32,
    next_wave: i32,
    done_at: i32,
    spots: Vec<Spot>,
}

impl Starless {
    pub fn start(cx: &mut Ctx<'_>, _rng: &mut Rng) -> Option<Self> {
        if cx.fighter_entities(super::REACH).is_empty() {
            return None;
        }
        if let Some(eyes) = cx.eyes() {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:item.goat_horn.sound.2",
                eyes,
                1.0,
                0.8,
            );
        }
        let settings = Settings::load();
        Some(Self {
            tick: 0,
            waves_left: settings.waves,
            next_wave: settings.charge,
            done_at: 0,
            settings,
            spots: Vec::new(),
        })
    }

    /// Adds one wave: a hunting ring on each player and the rest around where they stand now.
    fn wave(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, t: i32) {
        let players: Vec<(u32, [f64; 3])> = cx
            .fighter_entities(super::REACH)
            .into_iter()
            .filter_map(|entity| {
                let pos = entity.position(&*cx.host)?;
                Some((entity.id(), pos))
            })
            .collect();
        for (id, target) in players {
            for k in 0..self.settings.per_wave {
                let (at, hunter) = if k == 0 {
                    (target, Some(id))
                } else {
                    let a = rng.range(0.0, std::f64::consts::TAU);
                    let r = rng.range(SPREAD_MIN, SPREAD_MAX);
                    (
                        [target[0] + r * a.cos(), target[1], target[2] + r * a.sin()],
                        None,
                    )
                };
                let at = art::ground(cx, at);
                let lock_at = t + self.settings.track;
                let land_at = lock_at + FALL;
                self.done_at = self.done_at.max(land_at);
                self.spots.push(Spot {
                    at,
                    target: hunter,
                    lock_at,
                    land_at,
                    star: None,
                    landed: false,
                    hit: HashSet::new(),
                });
            }
        }
    }
}

impl Attack for Starless {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        let t = self.tick;
        self.tick += 1;
        if self.waves_left > 0 && t >= self.next_wave {
            self.wave(cx, rng, t);
            self.waves_left -= 1;
            self.next_wave += self.settings.wave_every;
        }
        // The hunting rings chase their players until they lock.
        for spot in self.spots.iter_mut() {
            if spot.landed || t >= spot.lock_at {
                continue;
            }
            let Some(id) = spot.target else {
                continue;
            };
            if let Some(pos) = cx.host.entity(id).and_then(|e| e.position(&*cx.host)) {
                spot.at = art::ground(cx, pos);
            }
        }
        if t % 3 == 0 {
            for spot in &self.spots {
                if spot.landed {
                    continue;
                }
                let armed = t >= spot.lock_at;
                art::mark_disc(cx, spot.at, RADIUS, armed, t);
            }
        }
        let settings = &self.settings;
        for spot in self.spots.iter_mut() {
            if spot.landed || t < spot.lock_at {
                continue;
            }
            if spot.star.is_none() {
                spot.star = art::display(
                    cx,
                    STAR_ITEM,
                    STAR_SCALE,
                    STAR_GLOW,
                    lift(spot.at, DROP_HEIGHT),
                    1,
                );
                fx::sound(
                    cx.host,
                    cx.level,
                    "minecraft:block.amethyst_block.chime",
                    lift(spot.at, 2.0),
                    1.5,
                    1.1,
                );
            }
            if t < spot.land_at {
                let p = (t - spot.lock_at + 1) as f64 / FALL as f64;
                let height = DROP_HEIGHT * (1.0 - p * p);
                if let Some(id) = spot.star {
                    art::place(cx, id, lift(spot.at, height), (t * 31 % 360) as f32, 0.0);
                }
                if let Some(sparks) = super::effects::sparks() {
                    effects::burst(
                        cx.host,
                        cx.level,
                        sparks.dragon_breath,
                        lift(spot.at, height + 0.5),
                        [0.3; 3],
                        0.0,
                        2,
                    );
                }
            } else {
                spot.landed = true;
                if let Some(id) = spot.star.take() {
                    fx::discard_helper(cx.host, id);
                }
                art::impact(cx, spot.at, false);
                art::disc(
                    cx,
                    spot.at,
                    RADIUS,
                    4.0,
                    KIND,
                    settings.damage,
                    settings.damage,
                    &mut spot.hit,
                );
            }
        }
        if self.waves_left <= 0
            && self.spots.iter().all(|spot| spot.landed)
            && t >= self.done_at + AFTER
        {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, host: &mut dyn mod_api::ServerHost) {
        for id in self.spots.iter_mut().filter_map(|spot| spot.star.take()) {
            fx::discard_helper(host, id);
        }
    }
}
