//! The Iron Warden's second wind (**Forged Anew**): four iron plates circle a rising iron core
//! and slam into place one after another while the forge glow runs white-hot, then it bursts.
use mod_api::{LevelRef, ServerHost};

use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::phases::Prelude;

const IRON: u32 = 0xB8C0C8;
const STEEL: u32 = 0xE8F0F8;

const TICKS: i32 = 70;
const OPEN: Score = &[
    hit(0, "block.anvil.land", 0.5, 4.5),
    roll(2, "block.iron.place", 0.6, 3.5, 4, 8, 0.05),
    hit(30, "item.armor.equip_iron", 0.6, 4.5),
];
const BURST: Score = &[
    hit(0, "block.anvil.land", 0.5, 5.0),
    hit(0, "entity.iron_golem.hurt", 0.5, 5.0),
    roll(2, "block.iron.break", 0.6, 4.5, 4, 2, 0.08),
];

pub struct ForgedAnew {
    at: [f64; 3],
    core: Option<Prop>,
    plates: Vec<Prop>,
    sound: Option<Playing>,
}

impl ForgedAnew {
    pub fn new() -> Self {
        Self { at: [0.0; 3], core: None, plates: Vec::new(), sound: None }
    }

    fn plate_at(&self, i: usize, t: i32) -> [f64; 3] {
        let a = i as f64 / 4.0 * std::f64::consts::TAU + t as f64 * 0.09;
        let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
        let r = 3.8 - k * 2.6;
        [self.at[0] + a.cos() * r, self.at[1] + 1.4 + k * 0.6, self.at[2] + a.sin() * r]
    }
}

impl Prelude for ForgedAnew {
    fn ticks(&self) -> i32 {
        TICKS
    }

    fn tick(&mut self, host: &mut dyn ServerHost, dimension: &str, level: LevelRef, at: [f64; 3], t: i32) {
        if t == 0 {
            self.at = [at[0], at[1] - 0.2, at[2]];
            self.sound = Some(Playing::new(OPEN));
            if let Some(core) = Prop::spawn(
                host, dimension, Body::Block("minecraft:iron_block"),
                [at[0], at[1] - 1.8, at[2]], [0.0, 0.0],
                Pose::block_centred([0.95; 3]), Style::glowing(IRON as i32).glide(12),
            ) {
                core.glide(host, [at[0], at[1] + 1.6, at[2]], None);
                self.core = Some(core);
            }
            for i in 0..4 {
                let a = i as f64 / 4.0 * std::f64::consts::TAU;
                let spot = [at[0] + a.cos() * 3.8, at[1] + 1.4, at[2] + a.sin() * 3.8];
                if let Some(plate) = Prop::spawn(
                    host, dimension, Body::Block("minecraft:iron_block"), spot, [0.0, 0.0],
                    Pose::block_centred([0.36; 3]), Style::glowing(STEEL as i32).glide(5),
                ) {
                    self.plates.push(plate);
                }
            }
            stage::play(
                host, dimension,
                Vortex { center: [at[0], at[1] + 1.6, at[2]], radius: 4.8, height: 4.0, ticks: 62, arms: 4, inward: true, look: Look::dust(IRON, 1.3), t: 0 },
            );
        }
        if t >= 2 && t % 2 == 0 && t < 62 {
            let k = (t as f64 / TICKS as f64).clamp(0.0, 1.0);
            for (i, plate) in self.plates.iter().enumerate() {
                plate.glide(host, self.plate_at(i, t), Some([t as f32 * 24.0 + i as f32 * 58.0, 0.0]));
            }
            if t % 8 == 0 {
                look::puff(host, level, &Look::of(Pt::Crit).spread(0.5, 0.5, 0.5).speed(0.05).count(4), [at[0], at[1] + 1.6, at[2]], Tier::Ambient);
            }
            if t % 12 == 0
                && let Some(core) = &mut self.core
            {
                let grow = 0.95 + k as f32 * 0.25;
                core.pose(host, Pose::block_centred([grow; 3]), 6, Tier::Show);
            }
        }
        if t == 62 {
            self.sound = Some(Playing::new(BURST));
            let core = [at[0], at[1] + 1.6, at[2]];
            look::puff(host, level, &Look::of(Pt::Crit).spread(1.3, 1.3, 1.3).speed(0.15).count(32), core, Tier::Show);
            look::puff(host, level, &Look::dust(STEEL, 1.6).spread(1.2, 1.2, 1.2).count(26), core, Tier::Show);
            stage::play(host, dimension, Shockwave::new([at[0], at[1] + 0.1, at[2]], 6.5, 22, Look::dust(IRON, 1.4)));
            sound::play(host, level, "entity.iron_golem.ambient", core, 5.0, 0.5, Tier::Show);
        }
        if let Some(playing) = &mut self.sound
            && !playing.tick(host, level, [self.at[0], self.at[1] + 1.4, self.at[2]])
        {
            self.sound = None;
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(core) = self.core.take() {
            core.remove(host);
        }
        for plate in self.plates.drain(..) {
            plate.remove(host);
        }
    }
}
