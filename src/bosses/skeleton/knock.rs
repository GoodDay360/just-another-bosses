//! Knockback Shot: the Bonewright looses a heavy, wide arrow meant to throw you off your feet.
//!
//! The lane is drawn from the bow toward the target (steel-grey tracking, moonlit white locked)
//! and stops at solid cover. It hits hard and whoever it catches is hurled far back — out of
//! cover, toward the stuck arrows, or off a ledge. A facing shield turns it and holds the shove
//! to a fraction. An arrow that misses sticks and joins the Endless Quiver (`quiver`).
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::hit::{self, GLOW, LOCK};
use super::quiver::{self, Pending, StuckRequest};
use super::{NAME, REACH};

pub const CONFIG: &str = "\
[knockback_shot]
# Knockback Shot: a wide, heavy shot that shoves whoever it catches far back; a shield holds.
# Length and width in vanilla-humanoid units (x bulk).
damage = 10.0
push = 3.4
lift = 0.8
wind_up_ticks = 14
wind_up_jitter = 5
length = 11.25
half_width = 0.70
flight_ticks = 3
";

struct Settings {
    damage: f32,
    push: f64,
    lift: f64,
    wind: i32,
    jitter: i32,
    length: f64,
    half: f64,
    flight: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            damage: v.ranged("knockback_shot.damage", 10.0, 0.0, 500.0) as f32,
            push: v.ranged("knockback_shot.push", 3.4, 0.0, 12.0),
            lift: v.ranged("knockback_shot.lift", 0.8, 0.0, 4.0),
            wind: v.ranged("knockback_shot.wind_up_ticks", 14.0, 4.0, 200.0) as i32,
            jitter: v.ranged("knockback_shot.wind_up_jitter", 5.0, 0.0, 100.0) as i32,
            length: v.ranged("knockback_shot.length", 11.25, 1.0, 20.0),
            half: v.ranged("knockback_shot.half_width", 0.70, 0.1, 4.0),
            flight: v.ranged("knockback_shot.flight_ticks", 3.0, 1.0, 30.0) as i32,
        }
    }
}

const CUE: Score = &[
    hit(0, "entity.skeleton.ambient", 0.55, 3.5),
    roll(0, "item.crossbow.loading_middle", 0.6, 2.5, 2, 4, 0.05),
    hit(8, "entity.skeleton.hurt", 0.65, 3.0),
];
const FIRE: Score = &[
    hit(0, "entity.arrow.shoot", 0.7, 3.5),
    hit(0, "item.trident.throw", 0.75, 3.0),
    hit(2, "entity.player.attack.knockback", 0.7, 2.5),
];

enum Step {
    Wind {
        left: i32,
        dir: [f64; 2],
        len: f64,
    },
    Fly {
        t: i32,
        dir: [f64; 2],
        len: f64,
    },
    Leave {
        left: i32,
    },
}

pub struct KnockbackShot {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    board: Pending,
    prop: Option<Prop>,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl KnockbackShot {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        board: Pending,
    ) -> Option<Self> {
        let me = cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let wind = tell::windup(rng, settings.wind, settings.jitter, 0.25).max(LOCK + 2);
        let dir = shape::flat_dir(me, aim);
        let half = settings.half * k;
        let len = hit::trace_len(cx, me, dir, settings.length * k, half);
        let pose = Pose::sized(1.3 * k as f32);
        let prop = Prop::spawn(
            cx.host,
            cx.dimension,
            Body::Item("minecraft:spectral_arrow"),
            shape::up(me, 1.4 * k),
            [shape::yaw_of(dir), 0.0],
            pose,
            Style::glowing(GLOW).glide(2),
        );
        let mut shot = Self {
            settings,
            k,
            focus,
            board,
            prop,
            step: Step::Wind { left: wind, dir, len },
            sound: Vec::new(),
            tick: 0,
        };
        shot.sound
            .push((shape::up(me, 1.5 * k), Playing::new(CUE)));
        Some(shot)
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for KnockbackShot {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let Some(me) = cx.position() else {
            return Progress::Done;
        };
        let k = self.k;
        let half = self.settings.half * k;
        let max_len = self.settings.length * k;
        let step = std::mem::replace(&mut self.step, Step::Leave { left: 1 });
        match step {
            Step::Wind {
                left,
                mut dir,
                mut len,
            } => {
                let locked = left <= LOCK;
                if !locked {
                    if let Some(aim) = cx.aim_at(self.focus, REACH * 1.5) {
                        dir = shape::flat_dir(me, aim);
                    }
                    len = hit::trace_len(cx, me, dir, max_len, half);
                }
                let pts = hit::lane_points(me, dir, len, half);
                hit::danger(cx, &pts, locked);
                if let Some(prop) = &self.prop {
                    let at = shape::up(me, 1.4 * k + (self.tick as f64 * 0.25).sin() * 0.05);
                    prop.glide(cx.host, at, Some([shape::yaw_of(dir), -15.0]));
                }
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.anvil.place",
                        shape::up(me, 1.2 * k),
                        1.6,
                        0.7,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    if len < 0.8 {
                        if let Some(prop) = self.prop.take() {
                            prop.remove(cx.host);
                        }
                        self.tick_sounds(cx);
                        return Progress::Done;
                    }
                    self.sound
                        .push((shape::up(me, 1.5 * k), Playing::new(FIRE)));
                    self.step = Step::Fly { t: 0, dir, len };
                } else {
                    self.step = Step::Wind {
                        left: left - 1,
                        dir,
                        len,
                    };
                }
            }
            Step::Fly { t, dir, len } => {
                let ticks = self.settings.flight.max(1);
                let p = ((t + 1) as f64 / ticks as f64).min(1.0);
                let from = shape::up(me, 1.3 * k);
                let to = shape::up(shape::ahead(me, dir, len), 1.1 * k);
                let at = shape::lerp(from, to, p);
                if let Some(prop) = &self.prop {
                    prop.glide(cx.host, at, Some([shape::yaw_of(dir), -10.0]));
                }
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::EnchantedHit).spread(0.12, 0.12, 0.12).count(2),
                    at,
                    Tier::Show,
                );
                if p >= 1.0 {
                    let blow = Blow::new(self.settings.damage, Kind::Physical)
                        .push(self.settings.push, self.settings.lift);
                    let outcome = hit::lane_hit(cx, me, dir, len, half, 2.6 * k, blow);
                    let trail = shape::line(
                        shape::up(shape::ahead(me, dir, 0.5), 1.2 * k),
                        to,
                        12,
                    );
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::EnchantedHit).spread(0.15, 0.15, 0.15).count(2),
                        &trail,
                        Tier::Show,
                    );
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Poof).spread(half, 0.3, half).speed(0.05).count(8),
                        to,
                        Tier::Show,
                    );
                    if !outcome.landed {
                        let end = shape::ahead(me, dir, (len - 0.3).max(0.2));
                        quiver::lock(&self.board).push(StuckRequest { at: end });
                    }
                    if let Some(prop) = self.prop.take() {
                        prop.remove(cx.host);
                    }
                    self.step = Step::Leave { left: 8 };
                } else {
                    self.step = Step::Fly { t: t + 1, dir, len };
                }
            }
            Step::Leave { left } => {
                if left <= 1 {
                    if let Some(prop) = self.prop.take() {
                        prop.remove(cx.host);
                    }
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
        if let Some(prop) = self.prop.take() {
            prop.remove(host);
        }
    }
}
