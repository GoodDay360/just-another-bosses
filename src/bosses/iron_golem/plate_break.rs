//! Plate Break: the Iron Warden heaves a massive slab of iron over its head and brings it down
//! on a marked circle at its target.
//!
//! The circle tracks the target until it locks (cold iron grey, pale steel locked). The slab
//! crashes down with **soul** damage — the Rift-forged weight goes straight through armor and
//! cannot be blocked by a shield; step out of the circle. When the Warden is exposed (no plates
//! left) it winds up faster. After the blow it heaves for a moment: the opening.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Debris, Shockwave};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::hit::{self, GLOW, LOCK};
use super::REACH;

pub const CONFIG: &str = "\
[plate_break]
# Plate Break: a slab of iron crashes onto a marked circle at the target. Soul (unblockable).
damage = 18.0
push = 1.0
lift = 0.5
radius = 2.0
wind_up_ticks = 30
wind_up_jitter = 8
settle_ticks = 16
";

struct Settings {
    damage: f32,
    push: f64,
    lift: f64,
    radius: f64,
    wind: i32,
    jitter: i32,
    settle: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(super::NAME);
        Self {
            damage: v.ranged("plate_break.damage", 18.0, 0.0, 1000.0) as f32,
            push: v.ranged("plate_break.push", 1.0, 0.0, 10.0),
            lift: v.ranged("plate_break.lift", 0.5, 0.0, 4.0),
            radius: v.ranged("plate_break.radius", 2.0, 0.5, 8.0),
            wind: v.ranged("plate_break.wind_up_ticks", 30.0, 4.0, 200.0) as i32,
            jitter: v.ranged("plate_break.wind_up_jitter", 8.0, 0.0, 100.0) as i32,
            settle: v.ranged("plate_break.settle_ticks", 16.0, 2.0, 80.0) as i32,
        }
    }
}

const IRON_BLAST: Blast = Blast {
    radius: 4.0,
    centre: "minecraft:explosion_emitter",
    scatter: &[("minecraft:crit", 3), ("minecraft:large_smoke", 3), ("minecraft:enchanted_hit", 2)],
    sound: "minecraft:block.anvil.land",
};

const CUE: Score = &[
    hit(0, "entity.iron_golem.attack", 0.5, 4.0),
    hit(0, "block.beacon.activate", 0.6, 3.5),
    roll(3, "entity.iron_golem.step", 0.5, 3.0, 3, 4, 0.05),
    hit(12, "block.anvil.place", 0.6, 3.5),
];
const SLAM: Score = &[
    hit(0, "item.mace.smash_ground_heavy", 0.5, 4.5),
    hit(0, "block.anvil.land", 0.5, 4.0),
    hit(1, "entity.generic.explode", 0.55, 4.0),
    roll(3, "block.netherite_block.break", 0.55, 3.0, 3, 3, -0.04),
];

enum Step {
    Wind {
        left: i32,
        spot: P,
    },
    Settle {
        left: i32,
    },
}

pub struct PlateBreak {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    prop: Option<Prop>,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl PlateBreak {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        exposed: bool,
    ) -> Option<Self> {
        cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let spot = cx.ground_below(shape::up(aim, 0.6), 2.0, 8.0).unwrap_or(aim);
        let mut wind = tell::windup(rng, settings.wind, settings.jitter, 0.2).max(LOCK + 2);
        if exposed {
            wind = ((wind * 3) / 4).max(LOCK + 2);
        }
        let me = cx.position().unwrap_or(aim);
        let mut press = Self {
            settings,
            k,
            focus,
            prop: None,
            step: Step::Wind { left: wind, spot },
            sound: Vec::new(),
            tick: 0,
        };
        let _ = me;
        press
            .sound
            .push((shape::up(aim, 1.4 * k), Playing::new(CUE)));
        Some(press)
    }

    fn track_prop(&mut self, cx: &mut Ctx<'_>, spot: P, left: i32, total: i32) {
        let k = self.k;
        if self.prop.is_none() {
            let size = [1.5 * k as f32, 0.9 * k as f32, 1.5 * k as f32];
            let pose = Pose::block_centred(size)
                .turned(shape::quat([0.2, 1.0, 0.1], 0.5));
            self.prop = Prop::spawn(
                cx.host,
                cx.dimension,
                Body::Block("minecraft:iron_block"),
                shape::up(spot, 6.0 * k),
                [0.0, 0.0],
                pose,
                Style::glowing(GLOW).glide(3),
            );
        }
        if let Some(prop) = &mut self.prop {
            let drop = (left as f64 / total.max(1) as f64).clamp(0.0, 1.0);
            let bob = (self.tick as f64 * 0.2).sin() * 0.1;
            prop.glide(cx.host, shape::up(spot, 2.0 * k + 4.0 * k * drop + bob), None);
        }
    }

    fn remove_prop(&mut self, host: &mut dyn ServerHost) {
        if let Some(prop) = self.prop.take() {
            prop.remove(host);
        }
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for PlateBreak {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        let k = self.k;
        let radius = self.settings.radius * k;
        let step = std::mem::replace(&mut self.step, Step::Settle { left: 0 });
        match step {
            Step::Wind { left, mut spot } => {
                let locked = left <= LOCK;
                if !locked
                    && let Some(aim) = cx.aim_at(self.focus, REACH * 1.5)
                {
                    spot = cx.ground_below(shape::up(aim, 0.6), 2.0, 8.0).unwrap_or(aim);
                }
                let total = self.settings.wind + self.settings.jitter;
                self.track_prop(cx, spot, left, total.max(1));
                let pts = hit::disc_points(spot, radius);
                hit::danger(cx, &pts, locked);
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.beacon.power_select",
                        shape::up(spot, 1.0),
                        2.0,
                        0.6,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    // The slab lands.
                    let blow = Blow::new(self.settings.damage, Kind::Soul)
                        .push(self.settings.push, self.settings.lift);
                    hit::disc_hit(cx, spot, radius, 2.8 * k, blow);
                    if let Some(prop) = &mut self.prop {
                        prop.glide(cx.host, shape::up(spot, 0.45 * k), Some([20.0, 0.0]));
                    }
                    impact::flash(cx.host, cx.level, shape::up(spot, 0.8), 0xEEF2F7, Tier::Show);
                    impact::blast(cx.host, cx.level, Some(cx.entity), shape::up(spot, 0.6), &IRON_BLAST, Tier::Show);
                    stage::play(cx.host, cx.dimension, Shockwave::new(spot, radius + 3.0, 14, hit::AIM));
                    Debris::burst(cx.host, cx.dimension, "minecraft:iron_block", shape::up(spot, 0.5), 5, 0.5, 0.28, rng);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::LargeSmoke).spread(radius * 0.6, 0.5, radius * 0.6).speed(0.06).count(16),
                        shape::up(spot, 0.5),
                        Tier::Show,
                    );
                    self.sound.push((shape::up(spot, 0.5), Playing::new(SLAM)));
                    self.step = Step::Settle {
                        left: self.settings.settle.max(2),
                    };
                } else {
                    self.step = Step::Wind { left: left - 1, spot };
                }
            }
            Step::Settle { left } => {
                if left <= 1 {
                    self.remove_prop(cx.host);
                    self.tick_sounds(cx);
                    return Progress::Done;
                }
                self.step = Step::Settle { left: left - 1 };
            }
        }
        self.tick_sounds(cx);
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        self.remove_prop(host);
    }
}
