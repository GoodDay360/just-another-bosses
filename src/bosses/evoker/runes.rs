//! Spoken Runes — the Rift Evoker's signature: **Rune Denial**.
//!
//! It speaks glowing runes onto the floor around the arena (one where its prey stands at the
//! moment of casting, the rest ringed around the prey and around itself). Each rune is a circle
//! drawn in jade; its inner ring grows to meet the outer as its fuse burns, and it turns
//! bone-white on the last ticks. When the fuse ends it erupts in a column of soul fire (soul
//! damage in exactly its circle).
//!
//! **Denial:** hold a lit rune for half a second — stand inside its circle without leaving — and
//! it is silenced: it fizzles into grey smoke and never erupts. Standing in it briefly does
//! nothing; it must be held. Below half health the Evoker speaks one more rune and, once the
//! first set has answered, two more delayed runes: one under its prey and one under itself.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Shockwave};
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::{danger, landing, rune_points, score, LOCK, NAME};

pub const CONFIG: &str = "\
[spoken_runes]
# The signature: runes spoken onto the ground; hold one (stand inside its circle) for hold_seconds
# to silence it, or it erupts in its circle when its fuse runs out.
range = 30.0
runes = 4
runes_enraged = 5
# The rune's circle radius (the exact hitbox) and its soul damage at the centre.
radius = 2.1
damage = 11.0
# Seconds a player must stay inside a rune to silence it.
hold_seconds = 0.5
# Seconds from speaking to eruption (each rune of a set is staggered a little later).
fuse_seconds = 1.9
";

const OPEN: Score = &[
    hit(0, "entity.evoker.prepare_attack", 0.5, 4.0),
    hit(0, "entity.evoker.cast_spell", 0.55, 3.0),
    roll(5, "entity.illusioner.cast_spell", 0.6, 2.5, 4, 6, 0.06),
];
const ERUPT: Score = &[
    hit(0, "block.conduit.activate", 0.7, 3.0),
    hit(0, "entity.evoker.cast_spell", 0.52, 3.5),
    hit(2, "block.respawn_anchor.deplete", 0.55, 3.0),
];
const SILENCED: Score = &[
    hit(0, "block.beacon.deactivate", 0.6, 3.0),
    hit(3, "entity.evoker.ambient", 0.65, 3.0),
];

const RUNE_BLAST: Blast = Blast {
    radius: 2.2,
    centre: "minecraft:explosion",
    scatter: &[
        ("minecraft:soul_fire_flame", 3),
        ("minecraft:enchant", 3),
        ("minecraft:large_smoke", 1),
    ],
    sound: "minecraft:block.conduit.activate",
};

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    runes: i32,
    runes_enraged: i32,
    radius: f64,
    damage: f32,
    hold: i32,
    fuse: i32,
}

impl Settings {
    fn load(_enraged: bool) -> Self {
        let v = config::current(NAME);
        let ticks = |key: &str, default: f64| -> i32 {
            (v.ranged(key, default, 0.1, 20.0) * 20.0).round() as i32
        };
        Self {
            range: v.ranged("spoken_runes.range", 30.0, 6.0, 64.0),
            runes: v.ranged("spoken_runes.runes", 4.0, 1.0, 10.0) as i32,
            runes_enraged: v.ranged("spoken_runes.runes_enraged", 5.0, 1.0, 10.0) as i32,
            radius: v.ranged("spoken_runes.radius", 2.1, 0.8, 6.0),
            damage: v.ranged("spoken_runes.damage", 11.0, 0.0, 1000.0) as f32,
            hold: ticks("spoken_runes.hold_seconds", 0.5).max(4),
            fuse: ticks("spoken_runes.fuse_seconds", 1.9).max(LOCK + 6),
        }
    }
}

struct Rune {
    at: P,
    left: i32,
    total: i32,
    hold: i32,
    hold_ticks: i32,
    silenced: bool,
    fizzle: i32,
    warned: bool,
}

pub struct SpokenRunes {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    runes: Vec<Rune>,
    /// -3: no second wave; -1: waiting for the first set to clear; >0 ticks until the second
    /// wave; 0: speak it now; -2: spoken.
    second_in: i32,
    sound: Vec<(P, Playing)>,
}

impl SpokenRunes {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let target = cx.aim_at(focus, settings.range * 1.5)?;
        let origin = cx.position()?;
        let tp = landing(cx, target);
        let count = if enraged { settings.runes_enraged } else { settings.runes }.max(1);
        let mut spots: Vec<P> = vec![tp];
        for i in 1..count {
            // Alternate a ring around the prey and a ring around the Evoker.
            let (center, ring) = if i % 2 == 0 {
                (origin, 3.2 * k)
            } else {
                (tp, 3.8 * k)
            };
            let mut picked = tp;
            for _ in 0..7 {
                let a = rng.range(0.0, std::f64::consts::TAU);
                let r = rng.range(ring * 0.75, ring * 1.25);
                let raw = [center[0] + r * a.cos(), center[1], center[2] + r * a.sin()];
                let spot = cx
                    .ground_below(shape::up(raw, 1.5), 3.0, 7.0)
                    .unwrap_or(raw);
                if spots
                    .iter()
                    .all(|s| shape::flat_distance(*s, spot) >= 2.6 * k)
                {
                    picked = spot;
                    break;
                }
            }
            spots.push(picked);
        }
        let mut runes = Vec::new();
        for (i, spot) in spots.into_iter().enumerate() {
            let fuse = settings.fuse + i as i32 * 5 + (rng.unit() * 6.0) as i32;
            runes.push(Rune {
                at: spot,
                left: fuse,
                total: fuse,
                hold: 0,
                hold_ticks: settings.hold,
                silenced: false,
                fizzle: 0,
                warned: false,
            });
        }
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        Some(Self {
            settings,
            k,
            focus,
            runes,
            second_in: if enraged { -1 } else { -3 },
            sound,
        })
    }

    fn new_rune(&self, at: P, fuse: i32) -> Rune {
        Rune {
            at,
            left: fuse,
            total: fuse,
            hold: 0,
            hold_ticks: self.settings.hold,
            silenced: false,
            fizzle: 0,
            warned: false,
        }
    }

    fn erupt(&mut self, cx: &mut Ctx<'_>, at: P) {
        let radius = self.settings.radius * self.k;
        let blow = Blow::new(self.settings.damage, Kind::Soul).push(0.4, 0.5);
        let _ = strike::disc(cx, at, radius, 3.2 * self.k, blow, 0.5, None);
        let ground = shape::up(at, 0.06);
        impact::flash(cx.host, cx.level, shape::up(at, 0.6), 0xFFF2C2, Tier::Show);
        impact::blast(
            cx.host,
            cx.level,
            Some(cx.entity),
            shape::up(at, 0.4),
            &RUNE_BLAST,
            Tier::Show,
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(
                ground,
                4.8 * self.k,
                0.45 * self.k,
                4,
                7,
                Look::of(Pt::SoulFlame).spread(0.1, 0.35, 0.1),
            ),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(ground, radius + 1.8, 8, Look::dust(super::JADE, 1.8))
                .trail(Look::of(Pt::Enchant)),
        );
        score(&mut self.sound, shape::up(at, 0.6), ERUPT);
    }

    fn silence(&mut self, cx: &mut Ctx<'_>, at: P) {
        let radius = self.settings.radius * self.k;
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::LargeSmoke).spread(radius * 0.4, 0.3, radius * 0.4).speed(0.04).count(16),
            shape::up(at, 0.3),
            Tier::Show,
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Poof).spread(radius * 0.5, 0.2, radius * 0.5).speed(0.05).count(10),
            shape::up(at, 0.2),
            Tier::Show,
        );
        score(&mut self.sound, shape::up(at, 0.4), SILENCED);
    }

    fn speak_second(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let base = self.settings.fuse;
        if let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5) {
            let at = landing(cx, target);
            let rune = self.new_rune(at, base + 6);
            self.runes.push(rune);
        }
        if let Some(feet) = cx.position() {
            let at = cx
                .ground_below(shape::up(feet, 0.6), 1.0, 4.0)
                .unwrap_or(feet);
            let rune = self.new_rune(at, base);
            self.runes.push(rune);
        }
        if let Some(eyes) = cx.eyes() {
            score(&mut self.sound, eyes, OPEN);
        }
        let _ = rng;
    }
}

impl Attack for SpokenRunes {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        let radius = self.settings.radius * self.k;
        let players = cx.fighters(64.0);
        let mut i = 0;
        while i < self.runes.len() {
            // A silenced rune only fades.
            if self.runes[i].silenced {
                if self.runes[i].fizzle > 0 {
                    let r = &mut self.runes[i];
                    r.fizzle -= 1;
                    let fade = r.fizzle as f64 / 16.0;
                    let ring = shape::ring(shape::up(r.at, 0.12), radius * (0.35 + 0.65 * fade), 14, 0.0);
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::dust(super::ASH, 1.2),
                        &ring,
                        Tier::Show,
                    );
                    i += 1;
                } else {
                    self.runes.remove(i);
                }
                continue;
            }
            let r = &mut self.runes[i];
            // Denial: stay inside the circle to hold it down.
            let held = players.iter().any(|p| {
                shape::flat_distance(*p, r.at) <= radius && (p[1] - r.at[1]).abs() <= 2.5 * self.k
            });
            if held {
                r.hold += 1;
                if r.hold == 1 {
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.beacon.activate",
                        shape::up(r.at, 0.3),
                        0.9,
                        1.8,
                        Tier::Danger,
                    );
                }
            } else {
                r.hold = 0;
            }
            if r.hold >= r.hold_ticks {
                let at = r.at;
                r.silenced = true;
                r.fizzle = 16;
                self.silence(cx, at);
                i += 1;
                continue;
            }
            // Draw the rune: jade while it is live, bone-white on its final ticks.
            let at = r.at;
            let left = r.left;
            let total = r.total;
            let hold = r.hold as f64 / r.hold_ticks.max(1) as f64;
            let warned = r.warned;
            let points = rune_points(at, radius, left, total);
            danger(cx, &points, left);
            if hold > 0.0 {
                // The hold: a bright ring collapsing inward as the silence takes.
                let shrink = shape::ring(
                    shape::up(at, 0.15),
                    radius * (1.0 - 0.82 * hold),
                    16,
                    0.0,
                );
                look::draw(
                    cx.host,
                    cx.level,
                    &Look::dust(0xFFF2C2, 2.0),
                    &shrink,
                    Tier::Danger,
                );
            }
            if !warned && left <= LOCK {
                self.runes[i].warned = true;
                sound::play(
                    cx.host,
                    cx.level,
                    "entity.evoker.cast_spell",
                    shape::up(at, 0.5),
                    1.5,
                    1.65,
                    Tier::Danger,
                );
            }
            if left <= 1 {
                self.runes.remove(i);
                self.erupt(cx, at);
            } else {
                self.runes[i].left = left - 1;
                i += 1;
            }
        }
        // Below half health: once the first set has resolved, two delayed runes follow.
        if self.second_in == -1 && self.runes.is_empty() {
            self.second_in = 12;
        }
        if self.second_in > 0 {
            self.second_in -= 1;
        } else if self.second_in == 0 {
            self.second_in = -2;
            self.speak_second(cx, rng);
        }
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
        if self.runes.is_empty() && (self.second_in == -3 || self.second_in == -2) {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
