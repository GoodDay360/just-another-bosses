//! Hollow Cleave: the Hollow Lord sweeps his soul-lit blade in a wide arc in front of him.
//!
//! The sector is drawn while he winds up: grave violet while it still follows the target, pale
//! soul-white once locked for the last ticks. Whoever stands inside the drawn arc takes one
//! heavy physical blow (a facing shield turns it, armor helps) and is shoved back. In his
//! second wind the cleave comes twice: after the first arc, a short held beat draws a second,
//! wider arc before it sweeps. After the last cut he leans on his blade for a moment: the
//! opening. When a court is up (`court`), his courtiers echo the cleave a beat later in pale
//! teal, from where they stand.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Slash};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::court::{self, EchoKind};
use super::hit::{self, GLOW, LOCK};
use super::{NAME, REACH};

pub const CONFIG: &str = "\
[hollow_cleave]
# Hollow Cleave: a wide sweep of his blade in front of him; in his second wind a second,
# wider sweep follows after a held beat. Physical: a shield facing him blocks it.
damage = 17.0
second_damage = 14.0
# Reach in vanilla-humanoid units (multiplied by his bulk); the arc's half-angle in radians.
reach = 2.6
half_angle = 1.31
second_reach = 3.1
second_half_angle = 1.48
wind_up_ticks = 18
wind_up_jitter = 8
second_beat_ticks = 12
";

#[derive(Clone, Copy)]
struct Settings {
    damage: f32,
    second_damage: f32,
    reach: f64,
    half_angle: f64,
    second_reach: f64,
    second_half_angle: f64,
    wind: i32,
    jitter: i32,
    second_beat: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            damage: v.ranged("hollow_cleave.damage", 17.0, 0.0, 1000.0) as f32,
            second_damage: v.ranged("hollow_cleave.second_damage", 14.0, 0.0, 1000.0) as f32,
            reach: v.ranged("hollow_cleave.reach", 2.6, 0.5, 10.0),
            half_angle: v.ranged("hollow_cleave.half_angle", 1.31, 0.3, 3.14),
            second_reach: v.ranged("hollow_cleave.second_reach", 3.1, 0.5, 10.0),
            second_half_angle: v.ranged("hollow_cleave.second_half_angle", 1.48, 0.3, 3.14),
            wind: v.ranged("hollow_cleave.wind_up_ticks", 18.0, 4.0, 200.0) as i32,
            jitter: v.ranged("hollow_cleave.wind_up_jitter", 8.0, 0.0, 100.0) as i32,
            second_beat: v.ranged("hollow_cleave.second_beat_ticks", 12.0, 2.0, 60.0) as i32,
        }
    }
}

/// Ticks he needs after the last cut to straighten up again.
const SETTLE: i32 = 13;

const CUE: Score = &[
    hit(0, "entity.zombie.ambient", 0.45, 4.0),
    hit(4, "item.goat_horn.sound.3", 0.5, 4.0),
    roll(6, "entity.phantom.flap", 0.5, 2.0, 3, 5, 0.07),
    hit(14, "entity.zombie.hurt", 0.45, 3.0),
];
const SWEEP: Score = &[
    hit(0, "entity.player.attack.sweep", 0.65, 3.0),
    hit(0, "entity.phantom.swoop", 0.6, 2.6),
    hit(0, "item.trident.riptide_2", 0.55, 3.0),
    roll(2, "block.stone.break", 0.5, 2.5, 2, 3, 0.05),
];
const SECOND: Score = &[
    hit(0, "item.goat_horn.sound.3", 0.55, 4.5),
    hit(0, "entity.zombie.hurt", 0.5, 3.5),
    roll(2, "entity.phantom.swoop", 0.55, 2.2, 3, 3, 0.07),
];

const SLASH_LOOK: Look = Look::of(Pt::Soul).spread(0.25, 0.25, 0.25).count(1);

enum Step {
    Wind {
        left: i32,
        dir: [f64; 2],
    },
    SecondWind {
        left: i32,
        dir: [f64; 2],
    },
    Settle {
        left: i32,
    },
}

pub struct HollowCleave {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    /// Below half health: a second, wider sweep follows the first.
    enraged: bool,
    me: P,
    /// Which way the blade swings: +1 or -1.
    sweep: f64,
    /// 0: the first arc; 1: the second.
    beat: u8,
    prop: Option<Prop>,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl HollowCleave {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
    ) -> Option<Self> {
        let me = cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let wind = tell::windup(rng, settings.wind, settings.jitter, 0.25).max(LOCK + 2);
        let dir = shape::flat_dir(me, aim);
        let sweep = if rng.unit() < 0.5 { 1.0 } else { -1.0 };
        let prop = blade(cx, me, dir, settings.half_angle, sweep, k);
        let mut cleave = Self {
            settings,
            k,
            focus,
            enraged,
            me,
            sweep,
            beat: 0,
            prop,
            step: Step::Wind { left: wind, dir },
            sound: Vec::new(),
            tick: 0,
        };
        cleave
            .sound
            .push((shape::up(me, 2.0 * k), Playing::new(CUE)));
        Some(cleave)
    }

    /// The reach (vanilla-humanoid units) and half-angle (radians) of the current cut.
    fn arc(&self) -> (f64, f64) {
        if self.beat == 0 {
            (self.settings.reach, self.settings.half_angle)
        } else {
            (self.settings.second_reach, self.settings.second_half_angle)
        }
    }

    /// Hold the phantom blade at the edge the swing starts from.
    fn hold_blade(&self, cx: &mut Ctx<'_>, dir: [f64; 2], half: f64, locked: bool) {
        let Some(prop) = &self.prop else { return };
        let start = shape::turn(dir, -self.sweep * half);
        let at = shape::up(
            shape::ahead(self.me, start, 1.5 * self.k),
            (if locked { 2.9 } else { 2.5 }) * self.k,
        );
        prop.glide(cx.host, at, Some([shape::yaw_of(dir), -20.0]));
    }

    /// The cut: one physical blow on the drawn arc, the slash across it, the sound.
    fn cut(&mut self, cx: &mut Ctx<'_>, dir: [f64; 2]) {
        let (reach, half) = self.arc();
        let radius = reach * self.k;
        let k = self.k;
        let damage = if self.beat == 0 {
            self.settings.damage
        } else {
            self.settings.second_damage
        };
        let blow = Blow::new(damage, Kind::Physical).push(1.2, 0.35);
        let _ = hit::arc_hit(cx, self.me, dir, radius, half, 3.0 * k, blow);
        if let Some(prop) = self.prop.take() {
            prop.remove(cx.host);
        }
        stage::play(
            cx.host,
            cx.dimension,
            Slash {
                center: shape::up(self.me, 0.9 * k),
                radius: radius * 0.95,
                from: dir,
                sweep: self.sweep * half * 2.0,
                ticks: 6,
                look: SLASH_LOOK,
                depth: 2,
                t: 0,
            },
        );
        if let Some(particles) = crate::common::fx::particles() {
            crate::common::fx::burst(
                cx.host,
                cx.level,
                particles.soul,
                shape::up(self.me, 1.4 * k),
                [radius * 0.35, 0.5, radius * 0.35],
                0.08,
                18,
            );
        }
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::LargeSmoke)
                .spread(radius * 0.45, 0.2, radius * 0.45)
                .speed(0.05)
                .count(6),
            shape::up(self.me, 0.4),
            Tier::Show,
        );
        self.sound.push((shape::up(self.me, 1.4 * k), Playing::new(SWEEP)));
        if self.beat == 0 {
            court::mimic(cx, EchoKind::Cleave, self.focus);
        }
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

/// A giant phantom blade held at the start of the arc, glowing grave-violet.
fn blade(
    cx: &mut Ctx<'_>,
    me: P,
    dir: [f64; 2],
    half: f64,
    sweep: f64,
    k: f64,
) -> Option<Prop> {
    let start = shape::turn(dir, -sweep * half);
    let at = shape::up(shape::ahead(me, start, 1.5 * k), 2.5 * k);
    let pose = Pose::sized(1.7 * k as f32).turned(shape::quat([0.0, 1.0, 0.0], 0.6));
    Prop::spawn(
        cx.host,
        cx.dimension,
        Body::Item("minecraft:diamond_sword"),
        at,
        [shape::yaw_of(dir), -20.0],
        pose,
        Style::glowing(GLOW).glide(2),
    )
}

impl Attack for HollowCleave {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let me = self.me;
        let k = self.k;
        let step = std::mem::replace(&mut self.step, Step::Settle { left: 0 });
        match step {
            Step::Wind { left, mut dir } => {
                let locked = left <= LOCK;
                if !locked
                    && let Some(aim) = cx.aim_at(self.focus, REACH * 1.5)
                {
                    dir = shape::flat_dir(me, aim);
                }
                let (reach, half) = self.arc();
                let pts = hit::arc_points(me, dir, reach * k, half);
                hit::danger(cx, &pts, locked);
                self.hold_blade(cx, dir, half, locked);
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "item.trident.throw",
                        shape::up(me, 1.6 * k),
                        1.6,
                        0.6,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    self.cut(cx, dir);
                    if self.beat == 0 && self.enraged {
                        // The second wind: a held beat, then a wider cut.
                        self.beat = 1;
                        self.sound
                            .push((shape::up(me, 1.8 * k), Playing::new(SECOND)));
                        self.prop = blade(
                            cx,
                            me,
                            dir,
                            self.settings.second_half_angle,
                            self.sweep,
                            k,
                        );
                        self.step = Step::SecondWind {
                            left: self.settings.second_beat.max(LOCK + 2),
                            dir,
                        };
                    } else {
                        self.step = Step::Settle { left: SETTLE };
                    }
                } else {
                    self.step = Step::Wind { left: left - 1, dir };
                }
            }
            Step::SecondWind { left, mut dir } => {
                let locked = left <= LOCK;
                if !locked
                    && let Some(aim) = cx.aim_at(self.focus, REACH * 1.5)
                {
                    dir = shape::flat_dir(me, aim);
                }
                let (reach, half) = self.arc();
                let pts = hit::arc_points(me, dir, reach * k, half);
                hit::danger(cx, &pts, locked);
                self.hold_blade(cx, dir, half, locked);
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "item.trident.throw",
                        shape::up(me, 1.6 * k),
                        1.8,
                        0.5,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    self.cut(cx, dir);
                    self.step = Step::Settle { left: SETTLE };
                } else {
                    self.step = Step::SecondWind { left: left - 1, dir };
                }
            }
            Step::Settle { left } => {
                if left % 5 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Smoke).spread(0.6, 0.25, 0.6).speed(0.02).count(3),
                        shape::up(me, 0.3 * k),
                        Tier::Ambient,
                    );
                }
                if left <= 1 {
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
        if let Some(prop) = self.prop.take() {
            prop.remove(host);
        }
    }
}
