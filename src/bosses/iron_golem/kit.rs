//! The Iron Warden's own kit: **Ironhide** (`ironhide`) — the iron plates on its body, the
//! armor they carry, and the Shield Wall's flank weakness — plus its arrival, second-wind swell
//! and death.
//!
//! The presence keeps one floating plate display per plate still on the Warden, strapped to its
//! chest, back and shoulders by its facing; at health gates (75%, 50%, 25% of the phase) one
//! plate flies off as debris and the transient armor modifier drops by `armor_per_plate`. While
//! Shield Wall holds (`ironhide::shield_yaw`), a hit is refunded when every nearby player is in
//! front of the Warden (it cannot turn while the wall holds): only a flanker behind it lands a
//! blow. All props and the modifier are removed in `clean_up`.
use mod_api::{
    AttributeModifier, AttributeOperation, Identifier, ModifierLifetime, ServerHost,
};

use crate::common::boss::{Attack, Ctx};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape;
use crate::common::cine::sound::{self, Score, hit, roll};
use crate::common::cine::stage::{self, Debris, Shockwave, Sound as StageSound, Vortex};
use crate::common::kit::{Kit, Mood, Presence};
use crate::common::rng::Rng;

use super::hit::{self, GLOW};
use super::ironhide::{self, Settings as HideSettings};
use super::{fist, plate_break, shield_wall, vine};

pub struct IronKit;

pub static KIT: IronKit = IronKit;

impl Kit for IronKit {
    fn prelude(&self) -> Option<Box<dyn crate::common::phases::Prelude>> {
        Some(Box::new(super::rise::ForgedAnew::new()))
    }

    fn rite(&self, at: [f64; 3]) -> Option<Box<dyn crate::common::kit::RiteShow>> {
        Some(super::rite::warden_forged(at))
    }

    fn count(&self) -> usize {
        4
    }

    fn config(&self) -> String {
        [
            ironhide::CONFIG,
            fist::CONFIG,
            plate_break::CONFIG,
            shield_wall::WALL_CONFIG,
            vine::CONFIG,
        ]
        .join("\n")
    }

    fn start(
        &self,
        index: usize,
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
    ) -> Option<Box<dyn Attack>> {
        let exposed = ironhide::exposed(cx.entity.id()) || enraged;
        match index {
            0 => fist::FistSlam::start(cx, rng, focus, exposed)
                .map(|m| Box::new(m) as Box<dyn Attack>),
            1 => plate_break::PlateBreak::start(cx, rng, focus, exposed)
                .map(|m| Box::new(m) as Box<dyn Attack>),
            2 => shield_wall::ShieldWall::start(cx, rng, exposed)
                .map(|m| Box::new(m) as Box<dyn Attack>),
            3 => vine::VineGrasp::start(cx, rng, focus)
                .map(|m| Box::new(m) as Box<dyn Attack>),
            _ => None,
        }
    }

    fn presence(&self) -> Box<dyn Presence> {
        Box::new(Warden::default())
    }
}

const IRON_ARMOR_ID: &str = "just_another_bosses:ironhide_armor";
const ARMOR_ATTR: &str = "minecraft:armor";

const ARRIVE: Score = &[
    hit(0, "entity.iron_golem.attack", 0.5, 4.5),
    hit(0, "block.metal.place", 0.6, 4.0),
    roll(3, "entity.iron_golem.step", 0.5, 3.5, 3, 4, 0.04),
    hit(12, "item.goat_horn.sound.1", 0.55, 4.0),
];
const TURN: Score = &[
    hit(0, "entity.iron_golem.damage", 0.5, 4.0),
    hit(0, "item.goat_horn.sound.1", 0.55, 4.5),
    roll(3, "block.anvil.land", 0.55, 3.0, 3, 6, 0.05),
    hit(38, "entity.iron_golem.attack", 0.55, 4.0),
];
const DEATH: Score = &[
    hit(0, "entity.iron_golem.death", 0.55, 4.5),
    hit(0, "block.netherite_block.break", 0.55, 4.0),
    roll(4, "block.anvil.land", 0.6, 3.0, 4, 5, -0.05),
    hit(18, "block.bell.resonate", 0.55, 3.0),
];

const IRON_BLAST: Blast = Blast {
    radius: 3.5,
    centre: "minecraft:explosion",
    scatter: &[("minecraft:crit", 3), ("minecraft:large_smoke", 2)],
    sound: "minecraft:entity.iron_golem.damage",
};

struct Plate {
    prop: Prop,
    right: f64,
    forward: f64,
    up: f64,
    yaw_face: f64,
}

#[derive(Default)]
struct Warden {
    plates: Vec<Plate>,
    boss: Option<u32>,
    started: bool,
    k: f64,
    gate: usize,
    enraged_done: bool,
    last_health: f32,
    last_yaw: f64,
    tick: i32,
    armor_applied: f64,
    flash: i32,
}

impl Warden {
    fn apply_armor(&mut self, host: &mut dyn ServerHost, amount: f64) {
        if (self.armor_applied - amount).abs() < 1e-6 {
            return;
        }
        self.armor_applied = amount;
        let Some(living) = self
            .boss
            .and_then(|id| host.entity(id))
            .and_then(|e| host.living(e))
        else {
            return;
        };
        if amount <= 0.0 {
            if let Ok(id) = Identifier::parse(IRON_ARMOR_ID) {
                living.remove_attribute_modifier(host, ARMOR_ATTR, &id);
            }
            return;
        }
        if let Ok(id) = Identifier::parse(IRON_ARMOR_ID) {
            let modifier = AttributeModifier::new(id, amount, AttributeOperation::AddValue);
            living.replace_attribute_modifier(host, ARMOR_ATTR, modifier, ModifierLifetime::Transient);
        }
    }

    fn facing(cx: &Ctx<'_>) -> f64 {
        cx.entity
            .rotation(&*cx.host)
            .map_or(0.0, |r| (r[0] as f64).to_radians())
    }

    fn plate_pose(&self, p: &Plate, facing: f64) -> Pose {
        let k = self.k.max(0.5) as f32;
        Pose::block_centred([0.55 * k, 0.62 * k, 0.16 * k])
            .turned(shape::quat([0.0, 1.0, 0.0], -(facing as f32 + p.yaw_face as f32)))
    }

    fn plate_at(feet: [f64; 3], facing: f64, p: &Plate, k: f64) -> [f64; 3] {
        let fx = -facing.sin();
        let fz = facing.cos();
        let rx = facing.cos();
        let rz = facing.sin();
        [
            feet[0] + (fx * p.forward + rx * p.right) * k,
            feet[1] + p.up * k,
            feet[2] + (fz * p.forward + rz * p.right) * k,
        ]
    }

    fn ensure(&mut self, cx: &mut Ctx<'_>) {
        if self.started {
            return;
        }
        self.started = true;
        let id = cx.entity.id();
        self.boss = Some(id);
        self.k = hit::bulk(cx);
        let settings = HideSettings::load();
        let k = self.k.max(0.5);
        let facing = Self::facing(cx);
        self.last_yaw = facing;
        let layout: [(f64, f64, f64, f64); 4] = [
            (0.0, 0.62, 2.6, 0.0),
            (0.0, -0.62, 2.6, std::f64::consts::PI),
            (0.95, 0.04, 3.5, std::f64::consts::FRAC_PI_2),
            (-0.95, 0.04, 3.5, -std::f64::consts::FRAC_PI_2),
        ];
        if let Some(feet) = cx.position() {
            for i in 0..settings.plates.min(layout.len()) {
                let (right, forward, up, yaw_face) = layout[i];
                if let Some(prop) = Prop::spawn(
                    cx.host,
                    cx.dimension,
                    Body::Block("minecraft:iron_block"),
                    feet,
                    [0.0, 0.0],
                    Pose::sized(1.0),
                    Style::glowing(GLOW).glide(3),
                ) {
                    self.plates.push(Plate {
                        prop,
                        right,
                        forward,
                        up,
                        yaw_face,
                    });
                }
            }
            for i in 0..self.plates.len() {
                let at = Self::plate_at(feet, facing, &self.plates[i], k);
                let pose = self.plate_pose(&self.plates[i], facing);
                let _ = self.plates[i].prop.pose(cx.host, pose, 0, Tier::Show);
                self.plates[i].prop.glide(cx.host, at, None);
            }
        }
        ironhide::set_plates(id, self.plates.len());
        let armor = self.plates.len() as f64 * settings.armor_per_plate;
        self.armor_applied = 0.0;
        self.apply_armor(cx.host, armor);
        self.last_health = cx.living.health(&*cx.host).unwrap_or(0.0);
    }

    fn drop_plate(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let Some(plate) = self.plates.pop() else {
            return;
        };
        let settings = HideSettings::load();
        if let Some(feet) = cx.position() {
            let at = plate.prop.position(&*cx.host).unwrap_or(feet);
            Debris::fling(
                cx.host,
                cx.dimension,
                "minecraft:iron_block",
                at,
                [rng.range(-0.2, 0.2), 0.26, rng.range(-0.2, 0.2)],
                feet[1],
                0.3,
                rng,
            );
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::Crit).spread(0.4, 0.4, 0.4).speed(0.08).count(12),
                at,
                Tier::Show,
            );
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::LargeSmoke).spread(0.4, 0.4, 0.4).speed(0.05).count(8),
                at,
                Tier::Show,
            );
            sound::play(cx.host, cx.level, "block.anvil.land", at, 1.8, 1.1, Tier::Show);
            sound::play(cx.host, cx.level, "block.metal.place", at, 1.4, 0.8, Tier::Show);
            if self.plates.is_empty() {
                sound::play(cx.host, cx.level, "block.bell.resonate", shape::up(feet, 2.0), 2.0, 0.55, Tier::Show);
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::LargeSmoke).spread(1.2, 1.2, 1.2).speed(0.05).count(20),
                    shape::up(feet, 3.0),
                    Tier::Show,
                );
            }
        }
        plate.prop.remove(cx.host);
        if let Some(boss) = self.boss {
            ironhide::set_plates(boss, self.plates.len());
        }
        let armor = self.plates.len() as f64 * settings.armor_per_plate;
        self.apply_armor(cx.host, armor);
        self.flash = 8;
    }

    /// Every nearby player is in front of the Warden's shield (none behind).
    fn frontal(cx: &Ctx<'_>, yaw_rad: f64) -> bool {
        let Some(feet) = cx.position() else {
            return false;
        };
        let fx = -yaw_rad.sin();
        let fz = yaw_rad.cos();
        let k = hit::bulk(cx);
        let mut front = false;
        let mut back = false;
        for entity in cx.fighter_entities(super::REACH) {
            let Some(at) = entity.position(&*cx.host) else {
                continue;
            };
            let d = shape::flat_distance(at, feet);
            if d > 4.0 * k || d < 0.01 {
                continue;
            }
            let dot = (at[0] - feet[0]) * fx + (at[2] - feet[2]) * fz;
            if dot >= 0.0 {
                front = true;
            } else {
                back = true;
            }
        }
        front && !back
    }

    fn clang(&self, cx: &mut Ctx<'_>, yaw_rad: f64) {
        let Some(feet) = cx.position() else { return };
        let k = self.k.max(0.5);
        let fx = -yaw_rad.sin();
        let fz = yaw_rad.cos();
        let at = [feet[0] + fx * 1.2 * k, feet[1] + 2.8 * k, feet[2] + fz * 1.2 * k];
        sound::play(cx.host, cx.level, "item.shield.block", at, 2.0, 0.8, Tier::Show);
        sound::play(cx.host, cx.level, "block.anvil.use", at, 1.4, 0.9, Tier::Show);
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::EnchantedHit).spread(0.5, 0.7, 0.5).speed(0.08).count(10),
            at,
            Tier::Show,
        );
    }

    fn remove_all(&mut self, host: &mut dyn ServerHost) {
        for plate in self.plates.drain(..) {
            plate.prop.remove(host);
        }
    }
}

impl Presence for Warden {
    fn arrive(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        self.ensure(cx);
        let Some(feet) = cx.position() else { return };
        let k = self.k.max(0.5);
        let chest = shape::up(feet, 2.6 * k);
        stage::play(cx.host, cx.dimension, StageSound::new(chest, ARRIVE));
        stage::play(cx.host, cx.dimension, Shockwave::new(feet, 8.0, 14, hit::AIM));
        impact::blast(cx.host, cx.level, Some(cx.entity), chest, &IRON_BLAST, Tier::Show);
        Debris::burst(cx.host, cx.dimension, "minecraft:iron_block", feet, 4, 0.45, 0.25, rng);
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::LargeSmoke).spread(1.0 * k, 0.8 * k, 1.0 * k).speed(0.05).count(16),
            chest,
            Tier::Show,
        );
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, mood: Mood, rng: &mut Rng) {
        self.ensure(cx);
        self.tick += 1;
        let k = self.k.max(0.5);
        let Some(feet) = cx.position() else { return };
        let facing = Self::facing(cx);
        // Health gates: one plate falls off at 75%, 50% and 25% of the phase.
        let gates = [0.75_f32, 0.5, 0.25];
        let frac = cx.health_fraction();
        while self.gate < gates.len() && frac <= gates[self.gate] + 1e-4 && !self.plates.is_empty() {
            self.drop_plate(cx, rng);
            self.gate += 1;
        }
        // Shield Wall: swallow a hit when every nearby player is in front.
        let health = cx.living.health(&*cx.host).unwrap_or(0.0);
        if self.last_health > 0.0 && health < self.last_health - 1e-3 {
            if let Some(boss) = self.boss
                && let Some(yaw) = ironhide::shield_yaw(boss)
            {
                let yaw_rad = yaw.to_radians();
                if Self::frontal(cx, yaw_rad) {
                    cx.living.heal(cx.host, self.last_health - health);
                    self.clang(cx, yaw_rad);
                }
            }
            self.last_health = cx.living.health(&*cx.host).unwrap_or(health);
        } else {
            self.last_health = health;
        }
        // Plates follow the body; re-pose them when the Warden turns.
        let turned = (facing - self.last_yaw).abs() > 0.12;
        if self.tick % 2 == 0 {
            for i in 0..self.plates.len() {
                let at = Self::plate_at(feet, facing, &self.plates[i], k);
                self.plates[i].prop.glide(cx.host, at, None);
            }
        }
        if turned && self.tick % 4 == 0 {
            for i in 0..self.plates.len() {
                let pose = self.plate_pose(&self.plates[i], facing);
                let _ = self.plates[i].prop.pose(cx.host, pose, 6, Tier::Show);
            }
            self.last_yaw = facing;
        }
        if self.tick % 5 == 0 {
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::Poof).spread(0.6 * k, 0.2, 0.6 * k).speed(0.02).count(2),
                shape::up(feet, 0.3),
                Tier::Ambient,
            );
        }
        if self.flash > 0 {
            self.flash -= 1;
            if self.tick % 2 == 0 {
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Crit).spread(0.6 * k, 1.0 * k, 0.6 * k).speed(0.06).count(4),
                    shape::up(feet, 2.6 * k),
                    Tier::Show,
                );
            }
        }
        if mood.enraged && !self.enraged_done {
            self.enraged_done = true;
            let chest = shape::up(feet, 2.6 * k);
            stage::play(cx.host, cx.dimension, StageSound::new(chest, TURN));
            stage::play(cx.host, cx.dimension, Shockwave::new(feet, 9.0, 14, hit::AIM));
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::Crit).spread(1.0 * k, 1.0 * k, 1.0 * k).speed(0.05).count(20),
                chest,
                Tier::Show,
            );
        }
    }

    fn enrage(&mut self, _cx: &mut Ctx<'_>, _t: i32, _rng: &mut Rng) {}

    fn death(&mut self, cx: &mut Ctx<'_>, _last: bool, rng: &mut Rng) {
        let Some(feet) = cx.position() else {
            self.remove_all(cx.host);
            self.apply_armor(cx.host, 0.0);
            return;
        };
        let k = self.k.max(0.5);
        let chest = shape::up(feet, 2.6 * k);
        for plate in self.plates.drain(..) {
            if let Some(at) = plate.prop.position(&*cx.host) {
                Debris::fling(
                    cx.host,
                    cx.dimension,
                    "minecraft:iron_block",
                    at,
                    [rng.range(-0.18, 0.18), 0.25, rng.range(-0.18, 0.18)],
                    feet[1],
                    0.28,
                    rng,
                );
            }
            plate.prop.remove(cx.host);
        }
        self.apply_armor(cx.host, 0.0);
        stage::play(cx.host, cx.dimension, StageSound::new(chest, DEATH));
        stage::play(
            cx.host,
            cx.dimension,
            Vortex {
                center: chest,
                radius: 5.0,
                height: 3.0,
                ticks: 30,
                arms: 5,
                inward: true,
                look: Look::of(Pt::LargeSmoke),
                t: 0,
            },
        );
        impact::blast(cx.host, cx.level, None, chest, &IRON_BLAST, Tier::Show);
        Debris::burst(cx.host, cx.dimension, "minecraft:iron_block", feet, 8, 0.6, 0.28, rng);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        self.remove_all(host);
        self.apply_armor(host, 0.0);
        if let Some(boss) = self.boss {
            ironhide::clear(boss);
        }
        self.boss = None;
    }
}
