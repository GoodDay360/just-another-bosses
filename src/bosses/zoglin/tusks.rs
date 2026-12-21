//! Tusks: the Fearless Zoglin's quick close-range gore.
//!
//! A short, broad arc in front of it (burnt orange, pale ember locked) — little wind-up, a
//! heavy shove, sometimes a second swipe straight after. Physical and blockable; bait the
//! swipe, block it, and punish the settle.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit};
use crate::common::cine::stage::{self, Slash};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::hit::{self, LOCK};
use super::{NAME, REACH};

pub const CONFIG: &str = "\
[tusks]
# Tusks: a fast, short gore arc with a shove; sometimes a second swipe.
damage = 10.0
push = 0.8
lift = 0.3
radius = 1.6
wind_up_ticks = 10
wind_up_jitter = 4
";

struct Settings {
    damage: f32,
    push: f64,
    lift: f64,
    radius: f64,
    wind: i32,
    jitter: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            damage: v.ranged("tusks.damage", 10.0, 0.0, 500.0) as f32,
            push: v.ranged("tusks.push", 0.8, 0.0, 10.0),
            lift: v.ranged("tusks.lift", 0.3, 0.0, 4.0),
            radius: v.ranged("tusks.radius", 1.6, 0.4, 8.0),
            wind: v.ranged("tusks.wind_up_ticks", 10.0, 3.0, 100.0) as i32,
            jitter: v.ranged("tusks.wind_up_jitter", 4.0, 0.0, 50.0) as i32,
        }
    }
}

const CUE: Score = &[
    hit(0, "entity.zoglin.attack", 0.6, 3.5),
    hit(0, "entity.zoglin.angry", 0.65, 3.5),
];
const SWIPE: Score = &[
    hit(0, "entity.zoglin.attack", 0.65, 3.5),
    hit(0, "entity.hoglin.attack", 0.7, 3.0),
    hit(1, "entity.player.attack.sweep", 0.6, 2.5),
];

enum Step {
    Wind {
        left: i32,
        dir: [f64; 2],
    },
    Leave {
        left: i32,
    },
}

pub struct ZoglinTusks {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    enraged: bool,
    beat: u8,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl ZoglinTusks {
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
        let wind = tell::windup(rng, settings.wind, settings.jitter, 0.2).max(LOCK + 2);
        let dir = shape::flat_dir(me, aim);
        let mut tusk = Self {
            settings,
            k,
            focus,
            enraged,
            beat: 0,
            step: Step::Wind { left: wind, dir },
            sound: Vec::new(),
            tick: 0,
        };
        tusk.sound
            .push((shape::up(me, 1.3 * k), Playing::new(CUE)));
        Some(tusk)
    }

    fn cut(&mut self, cx: &mut Ctx<'_>, me: P, dir: [f64; 2]) {
        let k = self.k;
        let radius = self.settings.radius * k;
        let blow = Blow::new(self.settings.damage, Kind::Physical)
            .push(self.settings.push, self.settings.lift);
        hit::arc_hit(cx, me, dir, radius, 1.0, 2.4 * k, blow);
        stage::play(
            cx.host,
            cx.dimension,
            Slash {
                center: shape::up(me, 0.8 * k),
                radius: radius * 0.92,
                from: dir,
                sweep: 1.9,
                ticks: 5,
                look: hit::AIM,
                depth: 2,
                t: 0,
            },
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Crit).spread(radius * 0.4, 0.3, radius * 0.4).speed(0.06).count(7),
            shape::up(me, 0.7 * k),
            Tier::Show,
        );
        self.sound.push((shape::up(me, 1.3 * k), Playing::new(SWIPE)));
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for ZoglinTusks {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        let Some(me) = cx.position() else {
            return Progress::Done;
        };
        let k = self.k;
        let radius = self.settings.radius * k;
        let step = std::mem::replace(&mut self.step, Step::Leave { left: 1 });
        match step {
            Step::Wind { left, mut dir } => {
                let locked = left <= LOCK;
                if !locked
                    && let Some(aim) = cx.aim_at(self.focus, REACH * 1.5)
                {
                    dir = shape::flat_dir(me, aim);
                }
                let pts = hit::arc_points(me, dir, radius, 1.0);
                hit::danger(cx, &pts, locked);
                if left <= 1 {
                    self.cut(cx, me, dir);
                    self.beat += 1;
                    let chance = if self.enraged { 0.45 } else { 0.3 };
                    if self.beat == 1 && rng.unit() < chance {
                        self.step = Step::Wind {
                            left: 7,
                            dir,
                        };
                    } else {
                        self.step = Step::Leave { left: 6 };
                    }
                } else {
                    self.step = Step::Wind { left: left - 1, dir };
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
