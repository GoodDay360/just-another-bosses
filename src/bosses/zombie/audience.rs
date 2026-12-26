//! Audience: the Hollow Lord calls his court back from the Rift.
//!
//! He plants the scepter and raises a hand; over the channel pale-teal marks open at his
//! flanks and a ring of souls turns around him. **If he is struck before the channel completes
//! the audience shatters** — the marks burst and no courtier rises (that is the counter). If it
//! completes, the marks flare and his spectral courtiers take their places (`court`): they
//! mimic his next few blows a beat later, in teal. As the Lord of Echoes (phase 2) he calls one
//! courtier more and the court owes him one echo more. No damage of its own.
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::config;
use crate::common::rng::Rng;

use super::court;
use super::hit::{self, ECHO_AIM, ECHO_LOCKED};
use super::{NAME, REACH};

pub const CONFIG: &str = "\
[audience]
# Audience: channels `channel_ticks` ticks; struck before it completes, the court shatters.
# On completion `courtiers` spectral courtiers rise and mimic his next `mimics` blows, a beat
# later each, for the echo damage and shapes below (sizes in vanilla-humanoid units x bulk;
# the cleave echo's half-angle is in radians). In phase 2 he calls one courtier and one echo more.
channel_ticks = 40
courtiers = 2
mimics = 3
echo_delay_ticks = 10
echo_wind_ticks = 12
echo_cleave_damage = 10.5
echo_scepter_damage = 10.5
echo_cleave_radius = 2.2
echo_cleave_half_angle = 1.25
echo_scepter_radius = 2.4
";

struct Settings {
    channel: i32,
    courtiers: usize,
    mimics: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            channel: v.ranged("audience.channel_ticks", 40.0, 10.0, 200.0) as i32,
            courtiers: v.ranged("audience.courtiers", 2.0, 1.0, 4.0) as usize,
            mimics: v.ranged("audience.mimics", 3.0, 1.0, 6.0) as i32,
        }
    }
}

const CUE: Score = &[
    hit(0, "entity.zombie.ambient", 0.45, 4.0),
    hit(0, "block.conduit.ambient", 0.6, 3.0),
    roll(4, "block.amethyst_block.chime", 0.6, 2.0, 4, 6, 0.08),
    hit(18, "item.goat_horn.sound.7", 0.5, 4.0),
];
const CALL: Score = &[
    hit(0, "block.beacon.activate", 0.6, 3.5),
    hit(0, "entity.vex.charge", 0.6, 3.0),
    roll(2, "block.amethyst_block.chime", 0.6, 2.5, 4, 4, 0.1),
];
const SHATTER: Score = &[
    hit(0, "block.glass.break", 0.55, 3.0),
    hit(0, "entity.zombie.hurt", 0.6, 3.0),
    roll(2, "block.amethyst_block.chime", 0.5, 2.0, 3, 3, -0.1),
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

pub struct Audience {
    k: f64,
    /// What this call raises: the configured court, plus one of each as the Lord of Echoes.
    courtiers: usize,
    mimics: i32,
    taken_hit: Arc<AtomicBool>,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl Audience {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        taken_hit: Arc<AtomicBool>,
        phase: usize,
    ) -> Option<Self> {
        let me = cx.position()?;
        cx.aim_at(None, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let boost = usize::from(phase > 0);
        let courtiers = (settings.courtiers + boost).min(4);
        let mimics = settings.mimics + boost as i32;
        let jitter = (rng.unit() * 8.0) as i32;
        let total = settings.channel + jitter;
        taken_hit.store(false, Ordering::Relaxed);
        let mut audience = Self {
            k,
            courtiers,
            mimics,
            taken_hit,
            step: Step::Channel { left: total, total },
            sound: Vec::new(),
            tick: 0,
        };
        audience.sound.push((shape::up(me, 1.6 * k), Playing::new(CUE)));
        Some(audience)
    }

    /// The spots at his flanks where the courtiers will stand.
    fn flank_spots(&self, cx: &Ctx<'_>, me: P) -> Vec<P> {
        let aim = cx.aim_at(None, REACH).unwrap_or([me[0], me[1], me[2] + 1.0]);
        let dir = shape::flat_dir(me, aim);
        let side = [-dir[1], dir[0]];
        let mut spots = Vec::new();
        for i in 0..self.courtiers.max(1) {
            let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
            let offset = (2.4 + 0.6 * (i / 2) as f64) * self.k * sign;
            let fx = me[0] + dir[0] * 1.6 * self.k + side[0] * offset;
            let fz = me[2] + dir[1] * 1.6 * self.k + side[1] * offset;
            let ground = cx
                .ground_below([fx, me[1] + 1.5, fz], 3.0, 6.0)
                .unwrap_or([fx, me[1], fz]);
            spots.push(shape::up(ground, 0.35));
        }
        spots
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

impl Attack for Audience {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let Some(me) = cx.position() else {
            return Progress::Done;
        };
        let k = self.k;
        let step = std::mem::replace(&mut self.step, Step::Leave { left: 1 });
        match step {
            Step::Channel { left, total } => {
                let spots = self.flank_spots(cx, me);
                // Struck mid-channel: the audience shatters.
                if self.taken_hit.swap(false, Ordering::Relaxed) {
                    self.sound.push((shape::up(me, 1.4 * k), Playing::new(SHATTER)));
                    for spot in &spots {
                        impact::flash(cx.host, cx.level, shape::up(*spot, 1.2 * k), 0x3FD6C8, Tier::Show);
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::Poof).spread(0.5, 0.9, 0.5).speed(0.06).count(10),
                            shape::up(*spot, 1.2 * k),
                            Tier::Show,
                        );
                    }
                    self.step = Step::Leave { left: 12 };
                    self.tick_sounds(cx);
                    return Progress::Running;
                }
                let frac = 1.0 - (left as f64 / total.max(1) as f64);
                // His ring of souls turns and closes as the call grows.
                let ground = shape::up(me, 0.14);
                let r = (2.2 - 0.9 * frac) * k;
                let ring = shape::ring(ground, r, 26, self.tick as f64 * 0.2);
                hit::echo_danger(cx, &ring, left <= hit::LOCK);
                // The flanking marks open where the courtiers will stand.
                for (i, spot) in spots.iter().enumerate() {
                    let mark = shape::ring(
                        shape::up(*spot, 0.05),
                        (0.5 + 0.6 * frac) * k,
                        16,
                        self.tick as f64 * 0.15 + i as f64,
                    );
                    hit::echo_danger(cx, &mark, left <= hit::LOCK);
                    if self.tick % 4 == 0 {
                        let column = shape::helix(
                            shape::up(*spot, 0.1),
                            0.35 * k,
                            2.4 * k * frac,
                            2.0,
                            self.tick as f64 * 0.2,
                            10,
                        );
                        let look = if left <= hit::LOCK {
                            &ECHO_LOCKED
                        } else {
                            &ECHO_AIM
                        };
                        look::draw(cx.host, cx.level, look, &column, Tier::Show);
                    }
                }
                if left <= 1 {
                    court::call(cx, self.courtiers, self.mimics);
                    self.sound.push((shape::up(me, 1.5 * k), Playing::new(CALL)));
                    impact::flash(cx.host, cx.level, shape::up(me, 1.4 * k), 0x3FD6C8, Tier::Show);
                    for spot in &spots {
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::Soul).spread(0.5, 1.0, 0.5).speed(0.08).count(16),
                            shape::up(*spot, 1.4 * k),
                            Tier::Show,
                        );
                    }
                    self.step = Step::Leave { left: 14 };
                } else {
                    self.step = Step::Channel { left: left - 1, total };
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
