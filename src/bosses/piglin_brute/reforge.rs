//! Reforge: the Gilded Warden kneels and hammers his broken crown back together.
//!
//! A forge circle turns around him and a gold block grows over his head as he works, chiming
//! and ringing with each hammer-blow; over `channel_ticks` the crown is remade. Hitting him does
//! not stop it: **this is the opening** — while he forges, the crown is broken and he is wide
//! open. When the channel completes the crown is handed back to the brain (`forged`) at full
//! blocks (`crown_blocks`).
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::config;
use crate::common::rng::Rng;

use super::hit::{self, GLOW};
use super::{NAME, REACH};

pub const CONFIG: &str = "\
[reforge]
# Reforge: channels `channel_ticks`, then the crown is whole again (crown_blocks). Striking him
# does not stop it: this is the opening to punish him while the crown is broken.
channel_ticks = 40
";

struct Settings {
    channel: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            channel: v.ranged("reforge.channel_ticks", 40.0, 10.0, 200.0) as i32,
        }
    }
}

const FORGE: Look = Look::dust(0xFFD24A, 1.2);

const CUE: Score = &[
    hit(0, "entity.piglin_brute.angry", 0.55, 3.5),
    hit(0, "block.anvil.use", 0.65, 3.0),
    roll(3, "item.armor.equip_gold", 0.65, 2.5, 3, 5, 0.06),
];
const DONE: Score = &[
    hit(0, "block.anvil.land", 0.55, 3.5),
    hit(0, "block.bell.resonate", 0.6, 3.5),
    roll(1, "block.amethyst_block.chime", 0.65, 2.5, 4, 3, 0.08),
];

enum Step {
    Channel {
        left: i32,
        total: i32,
    },
    Leave {
        left: i32,
    },
}

pub struct Reforge {
    k: f64,
    me: P,
    forged: Arc<AtomicBool>,
    prop: Option<Prop>,
    grow: u8,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl Reforge {
    pub fn start(cx: &mut Ctx<'_>, _rng: &mut Rng, forged: Arc<AtomicBool>) -> Option<Self> {
        let me = cx.position()?;
        cx.aim_at(None, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let total = settings.channel.max(10);
        forged.store(false, Ordering::Relaxed);
        let pose = Pose::block_centred([0.22 * k as f32; 3]);
        let prop = Prop::spawn(
            cx.host,
            cx.dimension,
            Body::Block("minecraft:gold_block"),
            shape::up(me, 2.2 * k),
            [0.0, 0.0],
            pose,
            Style::glowing(GLOW).glide(2),
        );
        let mut reforge = Self {
            k,
            me,
            forged,
            prop,
            grow: 0,
            step: Step::Channel { left: total, total },
            sound: Vec::new(),
            tick: 0,
        };
        reforge
            .sound
            .push((shape::up(me, 1.6 * k), Playing::new(CUE)));
        Some(reforge)
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }

    fn remove_prop(&mut self, host: &mut dyn ServerHost) {
        if let Some(prop) = self.prop.take() {
            prop.remove(host);
        }
    }
}

impl Attack for Reforge {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let k = self.k;
        let step = std::mem::replace(&mut self.step, Step::Leave { left: 1 });
        match step {
            Step::Channel { left, total } => {
                let frac = 1.0 - left as f64 / total as f64;
                // The forge circle turns around him.
                let ground = shape::up(self.me, 0.14);
                let pts = shape::ring(ground, 1.2 * k * (0.5 + 0.5 * frac), 18, self.tick as f64 * 0.15);
                look::draw(cx.host, cx.level, &FORGE, &pts, Tier::Show);
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::EnchantedHit).spread(0.3, 0.35, 0.3).speed(0.03).count(2),
                    shape::up(self.me, 2.2 * k),
                    Tier::Ambient,
                );
                // The crown block being hammered grows over his head in two beats.
                let beat = if frac >= 0.66 {
                    2
                } else if frac >= 0.33 {
                    1
                } else {
                    0
                };
                if beat > self.grow
                    && let Some(prop) = &mut self.prop
                {
                    self.grow = beat;
                    let size = match beat {
                        1 => 0.38 * k as f32,
                        _ => 0.55 * k as f32,
                    };
                    prop.pose(cx.host, Pose::block_centred([size; 3]), 8, Tier::Show);
                }
                if self.tick % 5 == 0 {
                    let volume = 1.4;
                    let pitch = 0.7 + frac as f32 * 0.3;
                    sound::play(
                        cx.host,
                        cx.level,
                        if (self.tick / 5) % 2 == 0 {
                            "block.anvil.use"
                        } else {
                            "item.armor.equip_gold"
                        },
                        shape::up(self.me, 2.2 * k),
                        volume,
                        pitch,
                        Tier::Show,
                    );
                }
                if left <= 1 {
                    // Forged: the crown is whole again.
                    self.forged.store(true, Ordering::Relaxed);
                    let at = shape::up(self.me, 2.2 * k);
                    impact::flash(cx.host, cx.level, at, 0xFFF0C8, Tier::Show);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::EnchantedHit).spread(0.6, 0.6, 0.6).speed(0.08).count(16),
                        at,
                        Tier::Show,
                    );
                    self.sound.push((at, Playing::new(DONE)));
                    self.remove_prop(cx.host);
                    self.step = Step::Leave { left: 8 };
                } else {
                    self.step = Step::Channel {
                        left: left - 1,
                        total,
                    };
                }
            }
            Step::Leave { left } => {
                if left <= 1 {
                    self.remove_prop(cx.host);
                    self.tick_sounds(cx);
                    return Progress::Done;
                }
                self.step = Step::Leave { left: left - 1 };
            }
        }
        self.tick_sounds(cx);
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        self.remove_prop(host);
    }
}
