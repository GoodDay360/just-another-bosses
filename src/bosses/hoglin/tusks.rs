//! Tusks Shove: a broad, quick sweep of the Crimson Hoglin's tusks.
//!
//! Little damage, a lot of push: it knocks players away from its flanks (into walls, off ledges,
//! out of position) and sometimes turns straight into a second back-swing. The cone is drawn
//! until it locks (blood rose to pale rose-white). Physical and blockable — a facing shield
//! holds the tusk.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::hit::{self, LOCK};
use super::{NAME, REACH};

pub const CONFIG: &str = "\
[tusks_shove]
# Tusks Shove: a broad tusk sweep — light damage, heavy shove; sometimes a second back-swing.
damage = 10.0
push = 2.2
lift = 0.4
radius = 2.4
wind_up_ticks = 10
wind_up_jitter = 5
";

/// Half-angle of the tusk sweep, in radians (wider than a quarter turn each side).
const ARC_HALF: f64 = 1.2;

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
            damage: v.ranged("tusks_shove.damage", 10.0, 0.0, 500.0) as f32,
            push: v.ranged("tusks_shove.push", 2.2, 0.0, 10.0),
            lift: v.ranged("tusks_shove.lift", 0.4, 0.0, 4.0),
            radius: v.ranged("tusks_shove.radius", 2.4, 0.5, 8.0),
            wind: v.ranged("tusks_shove.wind_up_ticks", 10.0, 4.0, 200.0) as i32,
            jitter: v.ranged("tusks_shove.wind_up_jitter", 5.0, 0.0, 100.0) as i32,
        }
    }
}

const CUE: Score = &[
    hit(0, "entity.hoglin.angry", 0.55, 3.5),
    hit(0, "entity.hoglin.attack", 0.65, 3.0),
    roll(2, "entity.hoglin.step", 0.6, 2.5, 2, 4, 0.05),
];
const SWEEP: Score = &[
    hit(0, "entity.hoglin.attack", 0.6, 3.5),
    hit(0, "entity.player.attack.sweep", 0.55, 3.0),
    hit(1, "entity.ravager.attack", 0.65, 2.5),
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

pub struct TusksShove {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    enraged: bool,
    beat: u8,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl TusksShove {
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
        let mut shove = Self {
            settings,
            k,
            focus,
            enraged,
            beat: 0,
            step: Step::Wind { left: wind, dir },
            sound: Vec::new(),
            tick: 0,
        };
        shove
            .sound
            .push((shape::up(me, 1.4 * k), Playing::new(CUE)));
        Some(shove)
    }

    fn cut(&mut self, cx: &mut Ctx<'_>, me: P, dir: [f64; 2]) {
        let k = self.k;
        let radius = self.settings.radius * k;
        let blow = Blow::new(self.settings.damage, Kind::Physical)
            .push(self.settings.push, self.settings.lift);
        hit::arc_hit(cx, me, dir, radius, ARC_HALF, 2.6 * k, blow);
        let from = shape::ahead(me, dir, radius * 0.5);
        let side = [-dir[1] * radius * 0.5, 0.0, dir[0] * radius * 0.5];
        let trail = shape::arc(shape::up(from, 0.9 * k), radius * 0.55, dir, 2.0, 10);
        look::draw(
            cx.host,
            cx.level,
            &Look::of(Pt::Crit).spread(0.2, 0.2, 0.2).count(2),
            &trail,
            Tier::Show,
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::LargeSmoke).spread(radius * 0.5, 0.2, radius * 0.5).speed(0.05).count(6),
            shape::up(shape::add(from, [side[0], 0.0, side[2]]), 0.3),
            Tier::Show,
        );
        self.sound.push((shape::up(me, 1.4 * k), Playing::new(SWEEP)));
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for TusksShove {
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
                let pts = hit::arc_points(me, dir, radius, ARC_HALF);
                hit::danger(cx, &pts, locked);
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "entity.hoglin.hurt",
                        shape::up(me, 1.2 * k),
                        1.8,
                        0.8,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    self.cut(cx, me, dir);
                    self.beat += 1;
                    let chance = if self.enraged { 0.4 } else { 0.3 };
                    if self.beat == 1 && rng.unit() < chance {
                        // The back-swing comes quick.
                        let wind = 7 + (rng.unit() * 3.0) as i32;
                        self.step = Step::Wind { left: wind, dir };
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
