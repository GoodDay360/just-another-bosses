//! The Iron Warden's rite: **The Warden Is Forged**. An anvil rings, four iron plates orbit a
//! block of iron and lock on one by one, a carved pumpkin drops onto the shoulders, and the
//! golem tears free.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::P;
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::kit::RiteShow;
use crate::common::rng::Rng;

const IRON: u32 = 0xB8C0C8;
const STEEL: u32 = 0xE8F0F8;

const TICKS: i32 = 100;
const OPEN: Score = &[
    hit(0, "block.anvil.place", 0.55, 4.5),
    roll(2, "block.iron.place", 0.6, 3.5, 4, 8, 0.05),
    hit(22, "block.anvil.use", 0.5, 4.0),
];
const FORGE: Score = &[
    roll(0, "block.anvil.land", 0.5, 4.5, 4, 6, 0.05),
    hit(18, "item.armor.equip_iron", 0.6, 4.0),
    hit(30, "entity.iron_golem.hurt", 0.5, 5.0),
];

pub struct WardenForged {
    at: P,
    plates: Vec<Prop>,
    head: Option<Prop>,
    sound: Option<Playing>,
}

impl WardenForged {
    pub fn new(at: P) -> Self {
        Self { at: [at[0], at[1] - 0.6, at[2]], plates: Vec::new(), head: None, sound: None }
    }

    fn plate_at(&self, i: usize, t: i32) -> P {
        let a = i as f64 / 4.0 * std::f64::consts::TAU + t as f64 * 0.1;
        let k = ((t - 20) as f64 / 56.0).clamp(0.0, 1.0);
        let r = 4.0 - k * 2.75;
        [self.at[0] + a.cos() * r, self.at[1] + 2.2 + k * 0.4, self.at[2] + a.sin() * r]
    }
}

impl RiteShow for WardenForged {
    fn length(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, level: LevelRef, dimension: &str, t: i32, _rng: &mut Rng) {
        let at = self.at;
        if t == 0 {
            self.sound = Some(Playing::new(OPEN));
            for i in 0..4 {
                let a = i as f64 / 4.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 4.0, at[1] + 2.2, at[2] + a.sin() * 4.0];
                if let Some(plate) = Prop::spawn(
                    host, dimension, Body::Block("minecraft:iron_block"), spot, [0.0, 0.0],
                    Pose::block_centred([0.38; 3]), Style::glowing(IRON as i32).glide(5),
                ) {
                    self.plates.push(plate);
                }
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 2.2, at[2]], radius: 4.8, height: 4.0, ticks: 66, arms: 4, inward: true, look: Look::dust(IRON, 1.3), t: 0 },
            );
        }
        if t >= 20 && t % 2 == 0 && t < 80 {
            for (i, plate) in self.plates.iter().enumerate() {
                plate.glide(host, self.plate_at(i, t), Some([t as f32 * 22.0 + i as f32 * 60.0, 0.0]));
            }
            if t % 14 == 0 {
                look::puff(host, level, &Look::of(Pt::Crit).spread(0.5, 0.5, 0.5).speed(0.05).count(4), [at[0], at[1] + 2.2, at[2]], Tier::Ambient);
            }
        }
        if t == 60 {
            let high = [at[0], at[1] + 6.5, at[2]];
            if let Some(head) = Prop::spawn(
                host, dimension, Body::Block("minecraft:carved_pumpkin"), high, [0.0, 0.0],
                Pose::block_centred([0.7; 3]), Style::glowing(STEEL as i32).glide(12),
            ) {
                head.glide(host, [at[0], at[1] + 3.3, at[2]], None);
                self.head = Some(head);
            }
        }
        if t == 82 {
            self.sound = Some(Playing::new(FORGE));
            let core = [at[0], at[1] + 2.4, at[2]];
            look::puff(host, level, &Look::of(Pt::Crit).spread(1.2, 1.2, 1.2).speed(0.14).count(30), core, Tier::Show);
            look::puff(host, level, &Look::dust(STEEL, 1.6).spread(1.2, 1.2, 1.2).count(26), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 7.5, 22, Look::dust(IRON, 1.4)));
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, at)
        {
            self.sound = None;
        }
    }

    fn finale(&mut self, host: &mut dyn ServerHost, level: LevelRef, _dimension: &str, _boss: Option<u32>, _rng: &mut Rng) {
        let at = [self.at[0], self.at[1] + 2.4, self.at[2]];
        look::puff(host, level, &Look::dust(STEEL, 1.6).spread(1.0, 1.2, 1.0).speed(0.1).count(24), at, Tier::Show);
        sound::play(host, level, "entity.iron_golem.ambient", at, 5.0, 0.5, Tier::Show);
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for plate in self.plates.drain(..) {
            plate.remove(host);
        }
        if let Some(head) = self.head.take() {
            head.remove(host);
        }
    }
}

/// The Warden Is Forged, as a `Kit::rite` constructor.
pub fn warden_forged(at: P) -> Box<dyn RiteShow> {
    Box::new(WardenForged::new(at))
}
