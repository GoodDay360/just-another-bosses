//! Slime Wave: the Slime rears and slings a broad sheet of itself forward in an arc.
//!
//! The wedge it will wash over is drawn in front of it and turns with it until it locks (the
//! last ticks in vivid lime); the wave bursts across that arc (Physical; a shield facing the
//! Slime stops it) and shoves away what it catches. Get behind it or out of the wedge. Its
//! reach and the blow grow with Devour stacks.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Slash};
use crate::common::cine::tell::Voices;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::aim::{self, PALETTE};
use super::devour::Devour;

pub const CONFIG: &str = "\
[slime_wave]
# A broad wave bursts forward in an arc in front of it (physical, blockable): stand behind it
# or out of the wedge. Radius is in blocks, half-angle either side of the line it faces.
range = 28.0
radius = 5.5
half_angle_degrees = 75
damage = 12.0
weight = 1.0
";

const CALL: Score = &[
    hit(0, "entity.slime.squish", 0.5, 4.0),
    roll(0, "block.slime_block.step", 0.65, 3.5, 5, 3, 0.08),
    hit(12, "item.goat_horn.sound.0", 0.55, 3.5),
];
const SNAP: Score = &[
    hit(0, "block.slime_block.break", 0.5, 5.0),
    hit(0, "entity.generic.explode", 0.65, 4.0),
    roll(1, "entity.slime.squish", 0.55, 4.0, 4, 2, 0.06),
];

const WAVE_BLAST: Blast = Blast {
    radius: 4.4,
    centre: "minecraft:explosion_emitter",
    scatter: &[("minecraft:item_slime", 5), ("minecraft:poof", 3)],
    sound: "minecraft:block.slime_block.break",
};

pub struct SlimeWave {
    devour: Devour,
    center: P,
    dir: [f64; 2],
    range: f64,
    focus: Option<u32>,
    radius: f64,
    half_angle: f64,
    damage: f32,
    left: i32,
    locked: bool,
    voices: Voices,
    tail: i32,
    done: bool,
}

impl SlimeWave {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>, devour: Devour) -> Option<Self> {
        let center = aim::ground(cx, cx.position()?);
        let range = aim::value("slime_wave.range", 28.0, 4.0, 64.0);
        let target = cx.aim_at(focus, range)?;
        let dir = shape::flat_dir(center, target);
        let left = aim::windup(rng, 16, 6, 0.2) + PALETTE.lock;
        let mut voices = Voices::default();
        voices.play(shape::up(center, 0.5), CALL);
        let base = aim::value("slime_wave.radius", 5.5, 2.5, 12.0);
        let damage = aim::value("slime_wave.damage", 12.0, 0.0, 1000.0);
        Some(Self {
            radius: devour.widen(base),
            half_angle: aim::value("slime_wave.half_angle_degrees", 75.0, 20.0, 120.0).to_radians(),
            damage: (damage * devour.power()) as f32,
            devour,
            center,
            dir,
            range,
            focus,
            left,
            locked: false,
            voices,
            tail: 5,
            done: false,
        })
    }

    fn arc_points(&self) -> Vec<P> {
        let ground = shape::up(self.center, 0.12);
        let mut pts = shape::wedge(ground, self.dir, self.radius, self.half_angle * 2.0, 28);
        pts.extend(shape::arc(ground, self.radius * 0.58, self.dir, self.half_angle * 2.0, 12));
        pts
    }

    fn inside(&self, at: P) -> bool {
        let dx = at[0] - self.center[0];
        let dz = at[2] - self.center[2];
        let d = (dx * dx + dz * dz).sqrt();
        if d > self.radius {
            return false;
        }
        if d < 0.05 {
            return true;
        }
        ((dx * self.dir[0] + dz * self.dir[1]) / d) >= self.half_angle.cos()
    }
}

impl Attack for SlimeWave {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        if self.done {
            self.tail -= 1;
            self.voices.tick(cx.host, cx.level);
            if self.tail <= 0 {
                return Progress::Done;
            }
            return Progress::Running;
        }
        if let Some(me) = cx.position() {
            self.center = aim::ground(cx, me);
            if self.left > PALETTE.lock
                && let Some(target) = cx.aim_at(self.focus, self.range)
            {
                self.dir = shape::flat_dir(self.center, target);
            }
        }
        let pts = self.arc_points();
        PALETTE.draw(cx, &pts, self.left);
        if self.left % 3 == 0 {
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::ItemSlime).spread(self.radius * 0.35, 0.1, self.radius * 0.35).count(3),
                shape::up(self.center, 0.15),
                Tier::Ambient,
            );
        }
        if self.left == PALETTE.lock && !self.locked {
            self.locked = true;
            sound::play(cx.host, cx.level, "entity.slime.attack", shape::up(self.center, 0.5), 2.8, 0.95, Tier::Danger);
        }
        self.left -= 1;
        if self.left <= 0 {
            self.done = true;
            self.tail = 5;
            let blow = Blow::new(self.damage, Kind::Physical).push(1.1, 0.35);
            let mut hit_ids = Vec::new();
            for (entity, at) in strike::within(cx, self.center, self.radius, 3.0) {
                if self.inside(at) && !hit_ids.contains(&entity.id()) {
                    hit_ids.push(entity.id());
                    strike::land(cx, entity, self.center, blow, None);
                }
            }
            stage::play(
                cx.host,
                cx.dimension,
                Slash {
                    center: shape::up(self.center, 0.6),
                    radius: self.radius * 0.94,
                    from: self.dir,
                    sweep: self.half_angle * 2.0,
                    ticks: 8,
                    look: Look::of(Pt::ItemSlime).spread(0.2, 0.2, 0.2).count(2),
                    depth: 2,
                    t: 0,
                },
            );
            impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(self.center, 0.7), &WAVE_BLAST, Tier::Show);
            stage::play(
                cx.host,
                cx.dimension,
                Shockwave::new(self.center, self.radius + 2.0, 9, Look::of(Pt::ItemSlime).count(2))
                    .trail(Look::dust(aim::LOCKED, 1.3)),
            );
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::ItemSlime).spread(self.radius * 0.4, 0.4, self.radius * 0.4).speed(0.12).count(22),
                shape::up(self.center, 0.5),
                Tier::Show,
            );
            sound::play(cx.host, cx.level, "block.slime_block.break", shape::up(self.center, 0.4), 3.2, 0.6, Tier::Danger);
            self.voices.play(shape::up(self.center, 0.4), SNAP);
            let _ = (&self.devour, rng);
        }
        self.voices.tick(cx.host, cx.level);
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
