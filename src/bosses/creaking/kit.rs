//! The Pale Creaking's kit. First the heart-bound shell: a creaking heart beats in its chest,
//! pale leaves fall off it. When the heart breaks the heartless thing rises out of a knot of
//! roots, pale moss hanging off its shoulders. Its moves, its turn, both deaths, the rise, and
//! the rite where eyes open in the pale dark.
//!
//! Its dangers are bark-pale while it aims and burn heart orange once they can't move; they
//! are squares and rings of roots, never circles of fire.
use mod_api::{LevelRef, ServerHost};

use crate::common::boss::{Attack, Ctx};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Debris, Effect, Keyframed, Rain, Shockwave, Spikes, Vortex};
use crate::common::cine::tell::Palette;
use crate::common::kit::{Kit, Mood, Presence, RiteShow};
use crate::common::phases::Prelude;
use crate::common::rng::Rng;

use super::moves;
use super::watcher;

pub const BARK: u32 = 0xD9D4CC;
pub const HEART: u32 = 0xFF8A2A;
pub const PALETTE: Palette = Palette::new(Look::dust(BARK, 1.4), Look::dust(HEART, 1.8), 9);
pub const LOG: &str = "minecraft:pale_oak_log";
pub const HEART_BLOCK: &str = "minecraft:creaking_heart";

pub const SPLINTER: Blast = Blast {
    radius: 3.0,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:white_ash", 3), ("minecraft:large_smoke", 1), ("minecraft:crit", 1)],
    sound: "minecraft:block.wood.break",
};

pub struct CreakingKit;
pub static KIT: CreakingKit = CreakingKit;

impl Kit for CreakingKit {
    fn count(&self) -> usize {
        4
    }

    fn config(&self) -> String {
        moves::CONFIG.to_owned()
    }

    fn start(&self, index: usize, cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, enraged: bool) -> Option<Box<dyn Attack>> {
        // The Watcher: while it still holds its heart and someone is looking at it, it does
        // not even begin a move.
        let phase = crate::common::phases::saved_phase(&*cx.host, cx.entity).unwrap_or(0);
        if phase == 0 && watcher::stared(cx) {
            return None;
        }
        match index {
            0 => Some(Box::new(moves::StillnessAdvance::start(cx, rng, focus, enraged)?)),
            1 => Some(Box::new(moves::RootSnare::start(cx, rng, focus, enraged)?)),
            2 => Some(Box::new(moves::TrunkSlam::start(cx, rng, focus)?)),
            3 => Some(Box::new(moves::PaleGrove::start(cx, rng)?)),
            _ => None,
        }
    }

    fn presence(&self) -> Box<dyn Presence> {
        Box::new(Heartwood::default())
    }

    fn prelude(&self) -> Option<Box<dyn Prelude>> {
        Some(Box::new(Knot::default()))
    }

    fn rite(&self, at: P) -> Option<Box<dyn RiteShow>> {
        Some(Box::new(EyesInThePale::new(at)))
    }
}

/// Two orange eyes opening at `at` (eye height), for `ticks`.
pub struct Eyes {
    pub at: P,
    pub facing: [f64; 2],
    pub ticks: i32,
    pub t: i32,
}

impl Effect for Eyes {
    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, _: &str, _: &mut Rng) -> bool {
        if self.t % 2 == 0 {
            let side = shape::turn(self.facing, std::f64::consts::FRAC_PI_2);
            let pts = [shape::ahead(self.at, side, 0.18), shape::ahead(self.at, side, -0.18)];
            look::draw(host, level, &Look::dust(HEART, 1.1), &pts, Tier::Ambient);
        }
        self.t += 1;
        self.t < self.ticks
    }
}

const ARRIVE: Score = &[
    hit(0, "entity.creaking.spawn", 0.5, 4.0),
    hit(0, "block.creaking_heart.spawn", 0.5, 3.0),
    roll(4, "entity.creaking.twitch", 0.6, 2.5, 4, 3, 0.05),
    hit(10, "item.goat_horn.sound.5", 0.6, 3.0),
];
const BEAT: Score = &[hit(0, "block.creaking_heart.idle", 0.5, 3.0), hit(5, "block.creaking_heart.idle", 0.6, 2.0)];
const TURN: Score = &[
    hit(0, "entity.creaking.freeze", 0.5, 4.0),
    roll(4, "entity.creaking.twitch", 0.5, 3.0, 10, 4, 0.04),
    roll(10, "block.creaking_heart.hurt", 0.5, 3.0, 3, 12, 0.1),
    hit(45, "entity.creaking.unfreeze", 0.5, 5.0),
    hit(45, "item.goat_horn.sound.5", 0.5, 5.0),
];
const HEART_BREAK: Score = &[
    hit(0, "block.creaking_heart.break", 0.5, 5.0),
    hit(0, "entity.creaking.death", 0.5, 4.0),
    roll(4, "block.resin.break", 0.5, 3.0, 4, 3, 0.1),
];
const LAST_DEATH: Score = &[
    hit(0, "entity.creaking.death", 0.5, 5.0),
    roll(0, "block.wood.break", 0.5, 3.0, 8, 3, -0.02),
    hit(12, "block.creaking_heart.break", 0.5, 3.0),
    roll(20, "entity.creaking.sway", 0.5, 2.0, 3, 10, -0.05),
];

#[derive(Default)]
struct Heartwood {
    heart: Option<Prop>,
    moss: Vec<Prop>,
    tick: i32,
    sound: Option<Playing>,
    last_health: f32,
    watching: bool,
}

impl Heartwood {
    fn ensure(&mut self, cx: &mut Ctx<'_>, phase: usize) {
        if self.tick % 20 != 0 {
            return;
        }
        let Some(at) = cx.position() else { return };
        if phase == 0 && self.heart.is_none() {
            self.heart = Prop::spawn(cx.host, cx.dimension, Body::Block(HEART_BLOCK), shape::up(at, 2.0), [0.0, 0.0], Pose::block_centred([0.5; 3]), Style::glowing(HEART as i32).glide(2));
        }
        if phase > 0 && self.moss.is_empty() {
            for _ in 0..3 {
                if let Some(p) = Prop::spawn(cx.host, cx.dimension, Body::Block("minecraft:pale_hanging_moss"), shape::up(at, 3.0), [0.0, 0.0], Pose::block([0.9, 1.6, 0.9]).moved([-0.45, -1.6, -0.45]), Style::plain().glide(3)) {
                    self.moss.push(p);
                }
            }
        }
    }
}

impl Presence for Heartwood {
    fn arrive(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let Some(at) = cx.position() else { return };
        stage::play(cx.host, cx.dimension, stage::Sound::new(at, ARRIVE));
        Spikes::erupt(cx.host, cx.dimension, LOG, &shape::ring(at, 2.6, 7, rng.unit()), 3.0, 0.6, 5, 30, 12, rng);
        stage::play(cx.host, cx.dimension, Shockwave::new(at, 8.0, 14, Look::of(Pt::PaleLeaves).count(3)).trail(Look::of(Pt::WhiteAsh).count(2)));
        impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 1.0), &SPLINTER, Tier::Show);
        impact::flash(cx.host, cx.level, shape::up(at, 2.0), HEART, Tier::Show);
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, mood: Mood, _rng: &mut Rng) {
        self.ensure(cx, mood.phase);
        self.tick += 1;
        let Some(at) = cx.position() else { return };
        // The Watcher: in its heart phase the hiding bark soaks part of any hit landed while
        // nobody is looking at it; stared at, the heart is open and takes the full blow.
        let health = cx.living.health(&*cx.host).unwrap_or(0.0);
        let stared = watcher::stared(cx);
        if self.last_health <= 0.0 {
            self.last_health = health;
        }
        if health < self.last_health - 1e-3 {
            let damage = self.last_health - health;
            if mood.phase == 0 && !stared {
                let soak = watcher::unobserved_soak();
                if soak > 0.0 {
                    cx.living.heal(cx.host, damage * soak);
                }
            }
            self.last_health = cx.living.health(&*cx.host).unwrap_or(health);
        } else {
            self.last_health = health;
        }
        if stared && mood.phase == 0 {
            if !self.watching {
                self.watching = true;
                if let Some(h) = &mut self.heart {
                    h.pose(cx.host, Pose::block_centred([0.78; 3]), 6, Tier::Show);
                }
            }
            if self.tick % 4 == 0 {
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::dust(HEART, 1.9).spread(0.3, 0.3, 0.3).count(6),
                    shape::up(at, 1.45 * mood.size),
                    Tier::Show,
                );
            }
        } else if self.watching {
            self.watching = false;
            if let Some(h) = &mut self.heart {
                h.pose(cx.host, Pose::block_centred([0.6; 3]), 6, Tier::Show);
            }
        }
        if let Some(h) = &mut self.heart {
            if self.tick % 2 == 0 {
                h.glide(cx.host, shape::up(at, 1.45 * mood.size), Some([(self.tick * 3) as f32, 0.0]));
            }
            let every = if mood.enraged { 14 } else { 24 };
            let beat = self.tick % every;
            if beat == 0 {
                h.pose(cx.host, Pose::block_centred([0.66; 3]), 3, Tier::Ambient);
                look::puff(cx.host, cx.level, &Look::dust(HEART, 1.6).spread(0.3, 0.3, 0.3).count(8), shape::up(at, 1.45 * mood.size), Tier::Ambient);
                self.sound = Some(Playing::new(BEAT));
            } else if beat == 4 {
                h.pose(cx.host, Pose::block_centred([0.5; 3]), 6, Tier::Ambient);
            }
        }
        if !self.moss.is_empty() && self.tick % 3 == 0 {
            // Hanging off its shoulders, swaying.
            let n = self.moss.len();
            for (i, p) in self.moss.iter().enumerate() {
                let a = self.tick as f64 * 0.04 + i as f64 / n as f64 * std::f64::consts::TAU;
                let sway = (self.tick as f64 * 0.12 + i as f64).sin() * 0.2;
                p.glide(cx.host, [at[0] + (0.6 + sway) * a.cos() * mood.size, at[1] + 2.9 * mood.size, at[2] + (0.6 + sway) * a.sin() * mood.size], None);
            }
        }
        if let Some(s) = &mut self.sound
            && !s.tick(cx.host, cx.level, at)
        {
            self.sound = None;
        }
        if self.tick % 4 == 0 {
            look::puff(cx.host, cx.level, &Look::of(Pt::PaleLeaves).spread(1.2, 1.4, 1.2).count(2), shape::up(at, 2.0 * mood.size), Tier::Ambient);
        }
        if mood.phase > 0 && self.tick % 6 == 0 {
            look::puff(cx.host, cx.level, &Look::of(Pt::WhiteAsh).spread(2.0, 1.5, 2.0).count(6), shape::up(at, 1.5), Tier::Ambient);
        }
    }

    fn enrage_ticks(&self) -> i32 {
        60
    }

    fn enrage(&mut self, cx: &mut Ctx<'_>, t: i32, rng: &mut Rng) {
        let Some(at) = cx.position() else { return };
        if t == 0 {
            self.sound = Some(Playing::new(TURN));
            stage::play(cx.host, cx.dimension, Vortex { center: at, radius: 9.0, height: 5.0, ticks: 44, arms: 8, inward: true, look: Look::of(Pt::PaleLeaves).count(2), t: 0 });
        }
        if let Some(s) = &mut self.sound
            && !s.tick(cx.host, cx.level, at)
        {
            self.sound = None;
        }
        // Three squares of roots tear up around it, each wider.
        for (k, when) in [(2.5, 8), (4.5, 20), (6.5, 32)] {
            if t == when {
                let side = k * 2.0;
                let n = (side * 1.2) as usize;
                let mut pts = Vec::new();
                for (sx, sz, dx, dz) in [(-1.0, -1.0, 1.0, 0.0), (1.0, -1.0, 0.0, 1.0), (1.0, 1.0, -1.0, 0.0), (-1.0, 1.0, 0.0, -1.0)] {
                    for i in 0..n {
                        let f = i as f64 / n as f64 * side;
                        pts.push([at[0] + sx * k + dx * f, at[1], at[2] + sz * k + dz * f]);
                    }
                }
                Spikes::erupt(cx.host, cx.dimension, LOG, &pts, 2.0 + k as f32 * 0.4, 0.55, 5, 44 - when, 12, rng);
            }
        }
        if t == 45 {
            impact::flash(cx.host, cx.level, shape::up(at, 2.0), HEART, Tier::Show);
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(at, 1.0), &Blast { radius: 6.0, centre: "minecraft:explosion_emitter", ..SPLINTER }, Tier::Show);
            stage::play(cx.host, cx.dimension, Shockwave::new(at, 13.0, 16, Look::of(Pt::PaleLeaves).count(3)).trail(PALETTE.locked));
            Debris::burst(cx.host, cx.dimension, LOG, at, 7, 0.6, 0.45, rng);
        }
    }

    fn death(&mut self, cx: &mut Ctx<'_>, last: bool, rng: &mut Rng) {
        let Some(at) = cx.position() else { return };
        if let Some(h) = self.heart.take() {
            if let Some(from) = h.position(&*cx.host) {
                Debris::burst(cx.host, cx.dimension, HEART_BLOCK, from, 4, 0.5, 0.3, rng);
                look::puff(cx.host, cx.level, &Look::block("minecraft:resin_block").spread(0.5, 0.5, 0.5).speed(0.3).count(40), from, Tier::Show);
                impact::flash(cx.host, cx.level, from, HEART, Tier::Show);
            }
            h.remove(cx.host);
        }
        for p in self.moss.drain(..) {
            stage::play(cx.host, cx.dimension, Keyframed::new(p, vec![(20, Pose::block([0.9, 0.01, 0.9]).moved([-0.45, -0.1, -0.45]))], 0));
        }
        if last {
            stage::play(cx.host, cx.dimension, stage::Sound::new(at, LAST_DEATH));
            Debris::burst(cx.host, cx.dimension, LOG, shape::up(at, 1.5), 9, 0.5, 0.5, rng);
            stage::play(cx.host, cx.dimension, Rain { center: at, radius: 6.0, height: 7.0, rate: 8, ticks: 120, look: Look::of(Pt::PaleLeaves).count(2), t: 0 });
            stage::play(cx.host, cx.dimension, Eyes { at: shape::up(at, 2.6), facing: [0.0, 1.0], ticks: 40, t: 0 });
            impact::blast(cx.host, cx.level, None, shape::up(at, 1.0), &SPLINTER, Tier::Show);
        } else {
            stage::play(cx.host, cx.dimension, stage::Sound::new(at, HEART_BREAK));
            stage::play(cx.host, cx.dimension, Shockwave::new(at, 9.0, 12, PALETTE.locked).trail(Look::of(Pt::PaleLeaves)));
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(h) = self.heart.take() {
            h.remove(host);
        }
        for p in self.moss.drain(..) {
            p.remove(host);
        }
    }
}

// --- The rise: a knot of roots --------------------------------------------------------------

const KNOT: Score = &[
    roll(0, "entity.creaking.twitch", 0.5, 3.0, 12, 6, 0.03),
    roll(10, "block.roots.break", 0.5, 3.0, 4, 16, 0.05),
    hit(60, "item.goat_horn.sound.5", 0.5, 5.0),
    hit(64, "entity.creaking.activate", 0.5, 5.0),
];

#[derive(Default)]
struct Knot {
    sound: Option<Playing>,
    rng: Option<Rng>,
}

impl Prelude for Knot {
    fn ticks(&self) -> i32 {
        80
    }

    fn tick(&mut self, host: &mut dyn ServerHost, dimension: &str, level: LevelRef, at: [f64; 3], t: i32) {
        let rng = self.rng.get_or_insert_with(|| Rng::new((at[0].to_bits() ^ at[2].to_bits()) as u64));
        if t == 0 {
            self.sound = Some(Playing::new(KNOT));
            stage::play(host, dimension, Rain { center: at, radius: 6.0, height: 6.0, rate: 6, ticks: 80, look: Look::of(Pt::PaleLeaves).count(2), t: 0 });
        }
        // Rings of roots close in and knot together where it will stand.
        for (r, when) in [(5.0, 0), (3.5, 18), (2.0, 36)] {
            if t == when {
                let ring = shape::ring(at, r, (r * 2.4) as usize, rng.unit());
                Spikes::erupt(host, dimension, LOG, &ring, 1.5 + (5.0 - r as f32) * 0.6, 0.5, 8, 72 - when, 6, rng);
            }
        }
        if t == 50 {
            Spikes::erupt(host, dimension, LOG, &[at], 4.2, 1.1, 14, 16, 4, rng);
        }
        if t % 5 == 0 {
            look::puff(host, level, &Look::block("minecraft:pale_oak_log").spread(1.5, 0.2, 1.5).speed(0.15).count(6), at, Tier::Show);
        }
        if t == 66 {
            stage::play(host, dimension, Eyes { at: shape::up(at, 3.2), facing: [0.0, 1.0], ticks: 14, t: 0 });
            impact::flash(host, level, shape::up(at, 3.0), HEART, Tier::Show);
        }
        if let Some(s) = &mut self.sound
            && !s.tick(host, level, at)
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}

// --- The rite: eyes in the pale -------------------------------------------------------------

const RITE_TICKS: i32 = 130;
const RITE_OPEN: Score = &[
    hit(0, "entity.creaking.ambient", 0.5, 3.0),
    roll(10, "entity.creaking.twitch", 0.5, 2.5, 10, 8, 0.02),
    hit(40, "item.goat_horn.sound.5", 0.6, 3.0),
    roll(70, "block.creaking_heart.idle", 0.5, 3.5, 4, 15, 0.08),
];
const RITE_FINALE: Score = &[
    hit(0, "block.creaking_heart.break", 0.5, 5.0),
    hit(0, "entity.creaking.activate", 0.5, 5.0),
    hit(2, "item.goat_horn.sound.5", 0.5, 5.0),
    roll(4, "block.wood.break", 0.5, 3.0, 5, 3, 0.05),
];

struct EyesInThePale {
    at: P,
    heart: Option<Prop>,
    sound: Option<Playing>,
}

impl EyesInThePale {
    fn new(at: P) -> Self {
        Self { at: [at[0], at[1] - 0.6, at[2]], heart: None, sound: None }
    }
}

impl RiteShow for EyesInThePale {
    fn length(&self) -> i32 {
        RITE_TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, dimension: &str, t: i32, rng: &mut Rng) {
        let at = self.at;
        if t == 0 {
            self.sound = Some(Playing::new(RITE_OPEN));
            stage::play(host, dimension, Rain { center: at, radius: 8.0, height: 7.0, rate: 6, ticks: 130, look: Look::of(Pt::PaleLeaves).count(2), t: 0 });
        }
        // Eyes open in the dark around the altar, one pair after another, all watching it.
        if t < 90 && t % 8 == 0 {
            let a = rng.unit() * std::f64::consts::TAU;
            let r = rng.range(6.5, 9.0);
            let spot = [at[0] + r * a.cos(), at[1] + 2.2 + rng.unit() * 0.6, at[2] + r * a.sin()];
            stage::play(host, dimension, Eyes { at: spot, facing: shape::flat_dir(spot, at), ticks: RITE_TICKS - t, t: 0 });
        }
        if t == 20 {
            stage::play(host, dimension, Vortex { center: at, radius: 7.0, height: 3.0, ticks: 100, arms: 6, inward: true, look: Look::of(Pt::PaleLeaves), t: 0 });
        }
        if t == 50 {
            Spikes::erupt(host, dimension, LOG, &shape::ring(at, 3.0, 6, 0.4), 3.4, 0.7, 40, 40, 6, rng);
        }
        if t == 70 {
            self.heart = Prop::spawn(host, dimension, Body::Block(HEART_BLOCK), shape::up(at, 0.3), [0.0, 0.0], Pose::block_centred([0.1; 3]), Style::glowing(HEART as i32).glide(4));
        }
        if t == 72
            && let Some(h) = &mut self.heart
        {
            h.pose(host, Pose::block_centred([0.9; 3]), 40, Tier::Show);
        }
        if t > 72 && t % 3 == 0
            && let Some(h) = &self.heart
        {
            let k = shape::ease(((t - 72) as f64 / 50.0).min(1.0));
            h.glide(host, shape::up(at, 0.3 + 2.2 * k), Some([t as f32 * 4.0, 0.0]));
        }
        if t > 72 && t % 15 == 0 {
            impact::flash(host, level, shape::up(at, 2.0), HEART, Tier::Show);
            look::puff(host, level, &Look::dust(HEART, 2.0).spread(0.6, 0.6, 0.6).count(14), shape::up(at, 2.0), Tier::Show);
        }
        if let Some(s) = &mut self.sound
            && !s.tick(host, level, at)
        {
            self.sound = None;
        }
    }

    fn finale(&mut self, host: &mut dyn ServerHost, level: LevelRef, dimension: &str, _boss: Option<u32>, rng: &mut Rng) {
        let at = self.at;
        if let Some(h) = self.heart.take() {
            h.remove(host);
        }
        impact::flash(host, level, shape::up(at, 2.0), HEART, Tier::Show);
        impact::blast(host, level, None, shape::up(at, 1.0), &Blast { radius: 6.0, centre: "minecraft:explosion_emitter", ..SPLINTER }, Tier::Show);
        stage::play(host, dimension, stage::Sound::new(at, RITE_FINALE));
        stage::play(host, dimension, Shockwave::new(at, 11.0, 16, Look::of(Pt::PaleLeaves).count(3)).trail(PALETTE.locked));
        Debris::burst(host, dimension, LOG, at, 8, 0.6, 0.5, rng);
        Debris::burst(host, dimension, HEART_BLOCK, shape::up(at, 2.0), 3, 0.4, 0.3, rng);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(h) = self.heart.take() {
            h.remove(host);
        }
    }
}
