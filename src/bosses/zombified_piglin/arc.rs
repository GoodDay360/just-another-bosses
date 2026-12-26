//! Reaping Arc: the Wrathful Dead swings its sword in a wide, heavy arc.
//!
//! The cone is drawn in front of it (wrath red, then pale locked). Physical, blockable; a
//! shield facing it holds. Sometimes the cut turns straight into a quick back-swing. After the
//! swing there is a short settle — the opening.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Slash};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::hit::{self, LOCK};
use super::{NAME, REACH};

pub const CONFIG: &str = "\
[reaping_arc]
# Reaping Arc: a wide physical cleave (half_angle_degrees either side of the aim), sometimes
# followed by a quick back-swing.
damage = 15.5
push = 0.8
lift = 0.35
radius = 2.9
half_angle_degrees = 58.0
wind_up_ticks = 16
wind_up_jitter = 5
";

struct Settings {
    damage: f32,
    push: f64,
    lift: f64,
    radius: f64,
    half_angle: f64,
    wind: i32,
    jitter: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            damage: v.ranged("reaping_arc.damage", 15.5, 0.0, 1000.0) as f32,
            push: v.ranged("reaping_arc.push", 0.8, 0.0, 10.0),
            lift: v.ranged("reaping_arc.lift", 0.35, 0.0, 4.0),
            radius: v.ranged("reaping_arc.radius", 2.9, 0.5, 8.0),
            half_angle: v
                .ranged("reaping_arc.half_angle_degrees", 58.0, 20.0, 120.0)
                .to_radians(),
            wind: v.ranged("reaping_arc.wind_up_ticks", 16.0, 4.0, 200.0) as i32,
            jitter: v.ranged("reaping_arc.wind_up_jitter", 5.0, 0.0, 100.0) as i32,
        }
    }
}

const CUE: Score = &[
    hit(0, "entity.zombified_piglin.angry", 0.6, 3.5),
    hit(0, "entity.player.attack.sweep", 0.65, 3.0),
    roll(3, "entity.zombified_piglin.ambient", 0.6, 2.5, 2, 4, 0.05),
];
const CUT: Score = &[
    hit(0, "entity.zombified_piglin.angry", 0.55, 3.5),
    hit(0, "entity.player.attack.sweep", 0.6, 3.0),
    hit(1, "block.anvil.use", 0.6, 2.0),
];

enum Step {
    Wind {
        left: i32,
        dir: [f64; 2],
        sweep: f64,
    },
    Leave {
        left: i32,
    },
}

pub struct ReapingArc {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    enraged: bool,
    beat: u8,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl ReapingArc {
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
        let mut arc = Self {
            settings,
            k,
            focus,
            enraged,
            beat: 0,
            step: Step::Wind {
                left: wind,
                dir,
                sweep,
            },
            sound: Vec::new(),
            tick: 0,
        };
        arc.sound
            .push((shape::up(me, 1.4 * k), Playing::new(CUE)));
        Some(arc)
    }

    fn cut(&mut self, cx: &mut Ctx<'_>, me: P, dir: [f64; 2], sweep: f64) {
        let k = self.k;
        let radius = self.settings.radius * k;
        let half_angle = self.settings.half_angle;
        let blow = Blow::new(self.settings.damage, Kind::Physical)
            .push(self.settings.push, self.settings.lift);
        hit::arc_hit(cx, me, dir, radius, half_angle, 2.6 * k, blow);
        stage::play(
            cx.host,
            cx.dimension,
            Slash {
                center: shape::up(me, 1.0 * k),
                radius: radius * 0.93,
                from: dir,
                sweep: sweep * 2.0 * half_angle,
                ticks: 6,
                look: hit::AIM,
                depth: 2,
                t: 0,
            },
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Crit).spread(radius * 0.4, 0.3, radius * 0.4).speed(0.06).count(8),
            shape::up(me, 0.8 * k),
            Tier::Show,
        );
        self.sound.push((shape::up(me, 1.4 * k), Playing::new(CUT)));
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for ReapingArc {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        let Some(me) = cx.position() else {
            return Progress::Done;
        };
        let k = self.k;
        let radius = self.settings.radius * k;
        let step = std::mem::replace(&mut self.step, Step::Leave { left: 1 });
        match step {
            Step::Wind {
                left,
                mut dir,
                sweep,
            } => {
                let locked = left <= LOCK;
                if !locked
                    && let Some(aim) = cx.aim_at(self.focus, REACH * 1.5)
                {
                    dir = shape::flat_dir(me, aim);
                }
                let pts = hit::arc_points(me, dir, radius, self.settings.half_angle);
                hit::danger(cx, &pts, locked);
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "entity.zombified_piglin.angry",
                        shape::up(me, 1.2 * k),
                        1.8,
                        0.75,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    self.cut(cx, me, dir, sweep);
                    self.beat += 1;
                    let chance = if self.enraged { 0.5 } else { 0.35 };
                    if self.beat == 1 && rng.unit() < chance {
                        let wind = 7 + (rng.unit() * 3.0) as i32;
                        self.step = Step::Wind {
                            left: wind.max(LOCK + 1),
                            dir,
                            sweep: -sweep,
                        };
                    } else {
                        self.step = Step::Leave { left: 8 };
                    }
                } else {
                    self.step = Step::Wind {
                        left: left - 1,
                        dir,
                        sweep,
                    };
                }
            }
            Step::Leave { left } => {
                if left <= 1 {
                    self.tick_sounds(cx);
                    return Progress::Done;
                }
                self.step = Step::Leave { left: left - 1 };
            }
        }
        self.tick_sounds(cx);
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
