//! Crystal Lance: the dragon marks a line to every player and drives a lance of crystal light
//! down it.
//!
//! The lines are drawn from the ground under the dragon to where each player stands, and they
//! follow until `LOCK` ticks before the strike, when they turn pale and freeze. Each line is
//! exactly what hurts. Soul damage: armor does not help, a shield cannot stop it. Step off it.
use std::collections::HashSet;

use crate::common::boss::{Attack, Ctx, Progress, distance, lift};
use crate::common::config;
use crate::common::damage;
use crate::common::fx;
use crate::common::rng::Rng;

use super::art;
use super::effects;

const LOCK: i32 = 10;
const AFTER: i32 = 14;
const HALF_WIDTH: f64 = 1.4;
const KIND: damage::Kind = damage::Kind::Soul;
/// The most lances one cast may hold, however many players.
const MAX_BEAMS: usize = 8;

pub const CONFIG: &str = "\
[crystal_lance]
# How likely it is picked against its other attacks (their weights add up; 0 turns it off).
weight = 1.0
# Seconds the lances are drawn (they follow the players until the last 0.5 s).
charge_seconds = 2.2
# Damage along each lance.
damage = 11.0
";

struct Settings {
    charge: i32,
    damage: f32,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(super::NAME);
        let key = |name: &str| format!("crystal_lance.{name}");
        Self {
            charge: (values.ranged(&key("charge_seconds"), 2.2, 0.0, 30.0) * 20.0) as i32,
            damage: values.ranged(&key("damage"), 11.0, 0.0, 1000.0) as f32,
        }
    }
}

struct Beam {
    target: Option<u32>,
    from: [f64; 3],
    to: [f64; 3],
    hit: HashSet<u32>,
}

/// The crystal lance that hangs over each line: what the player watches before it falls.
const LANCE_ITEM: &str = "minecraft:amethyst_shard";
const LANCE_SCALE: f32 = 4.2;
const LANCE_GLOW: i32 = 0x9A6CFF;
const LANCE_HEIGHT: f64 = 2.6;

pub struct CrystalLance {
    tick: i32,
    settings: Settings,
    beams: Vec<Beam>,
    lances: Vec<Option<u32>>,
    locked: bool,
    struck: bool,
}

impl CrystalLance {
    pub fn start(cx: &mut Ctx<'_>, _rng: &mut Rng, focus: Option<u32>) -> Option<Self> {
        let from = art::under(cx)?;
        let players = cx.fighter_entities(super::REACH);
        let mut beams = Vec::new();
        if players.is_empty() {
            let aim = cx.aim_at(focus, super::REACH)?;
            let to = art::ground(cx, aim);
            if distance(from, to) > 2.0 {
                beams.push(Beam {
                    target: None,
                    from,
                    to,
                    hit: HashSet::new(),
                });
            }
        } else {
            for entity in players.into_iter().take(MAX_BEAMS) {
                let Some(pos) = entity.position(&*cx.host) else {
                    continue;
                };
                let to = art::ground(cx, pos);
                if distance(from, to) < 2.0 {
                    continue;
                }
                beams.push(Beam {
                    target: Some(entity.id()),
                    from,
                    to,
                    hit: HashSet::new(),
                });
            }
        }
        if beams.is_empty() {
            return None;
        }
        let lances = beams
            .iter()
            .map(|beam| {
                let mid = [
                    (beam.from[0] + beam.to[0]) / 2.0,
                    beam.from[1] + LANCE_HEIGHT,
                    (beam.from[2] + beam.to[2]) / 2.0,
                ];
                art::display(cx, LANCE_ITEM, LANCE_SCALE, LANCE_GLOW, mid, 2)
            })
            .collect();
        if let Some(eyes) = cx.eyes() {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:block.beacon.activate",
                eyes,
                3.0,
                1.2,
            );
        }
        Some(Self {
            tick: 0,
            settings: Settings::load(),
            beams,
            lances,
            locked: false,
            struck: false,
        })
    }

    fn refresh(&mut self, cx: &Ctx<'_>) {
        let Some(from) = self.beams.first().map(|beam| beam.from) else {
            return;
        };
        let from = art::under(cx).unwrap_or(from);
        for beam in &mut self.beams {
            beam.from = from;
            if let Some(id) = beam.target
                && let Some(pos) = cx.host.entity(id).and_then(|e| e.position(&*cx.host))
            {
                beam.to = art::ground(cx, pos);
            }
        }
    }
}

impl Attack for CrystalLance {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let t = self.tick;
        self.tick += 1;
        let charge = self.settings.charge;
        if !self.locked && t < charge - LOCK {
            self.refresh(cx);
        }
        let armed = t >= charge - LOCK;
        if t % 2 == 0 {
            for beam in &self.beams {
                art::mark_lane(cx, beam.from, beam.to, HALF_WIDTH, armed, t);
            }
        }
        // Each lance hangs over the middle of its line, turning to point along it.
        for i in 0..self.beams.len() {
            let Some(id) = self.lances[i] else {
                continue;
            };
            let beam = &self.beams[i];
            let mid = [
                (beam.from[0] + beam.to[0]) / 2.0,
                beam.from[1] + LANCE_HEIGHT + 0.3 * (t as f64 * 0.2).sin(),
                (beam.from[2] + beam.to[2]) / 2.0,
            ];
            let yaw = (beam.to[2] - beam.from[2])
                .atan2(beam.to[0] - beam.from[0])
                .to_degrees() as f32;
            art::place(cx, id, mid, yaw + (t * 7 % 360) as f32, 0.0);
        }
        if !armed
            && let (Some(eyes), Some(sparks)) = (cx.eyes(), super::effects::sparks())
        {
            effects::burst(
                cx.host,
                cx.level,
                sparks.end_rod,
                eyes,
                [0.8; 3],
                0.03,
                4,
            );
        }
        if armed && !self.locked {
            self.locked = true;
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:block.beacon.power_select",
                self.beams[0].from,
                3.0,
                0.8,
            );
        }
        if !self.struck && t >= charge {
            self.struck = true;
            for i in 0..self.beams.len() {
                let from = self.beams[i].from;
                let to = self.beams[i].to;
                if let Some(id) = self.lances[i].take() {
                    fx::discard_helper(cx.host, id);
                }
                // The lance: a column of end-rod light along the line.
                if let Some(sparks) = super::effects::sparks() {
                    effects::dense(
                        cx.host,
                        cx.level,
                        sparks.end_rod,
                        &fx::line(lift(from, 1.0), lift(to, 1.0), 18),
                        2,
                        0.12,
                    );
                    for i in 0..6 {
                        let p = i as f64 / 5.0;
                        let at = [
                            from[0] + (to[0] - from[0]) * p,
                            from[1] + (to[1] - from[1]) * p,
                            from[2] + (to[2] - from[2]) * p,
                        ];
                        effects::burst(
                            cx.host,
                            cx.level,
                            sparks.dragon_breath,
                            lift(at, 1.0),
                            [0.4, 2.0, 0.4],
                            0.08,
                            20,
                        );
                    }
                }
                art::line(
                    cx,
                    from,
                    to,
                    HALF_WIDTH,
                    KIND,
                    self.settings.damage,
                    &mut self.beams[i].hit,
                );
            }
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.ender_dragon.growl",
                self.beams[0].from,
                5.0,
                0.7,
            );
        }
        if t >= charge + AFTER {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, host: &mut dyn mod_api::ServerHost) {
        for id in self.lances.iter_mut().filter_map(|lance| lance.take()) {
            fx::discard_helper(host, id);
        }
    }
}
