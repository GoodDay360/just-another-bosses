//! Sleepless Stare: the Night Phantom drops low, closes its wings around a wide gaze and stares.
//!
//! The ring drawn on the ground around it is the reach of its stare (it follows the Phantom's
//! low hover spot and locks moon-white for the last ticks). When the lock ends, everyone inside
//! that ring who is **looking at the Phantom** (within `gaze_cone_degrees` of their own view,
//! with a clear line of sight) is struck for soul damage and blinded — the Phantom hunts the
//! ones who still watch it. **Look away, leave the ring, or strike it while it hovers low:** a
//! hit knocks it out of the air and cancels the stare. Below half health it stares twice.
use mod_api::{ActiveEffect, EntityRef, ServerHost};

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::stage::Shockwave;
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::{
    danger, daze, descend, knock_down, landing, mark_points, score, soar, struck, warn_sound,
    DUSK, HOVER, LOCK, MOON, NAME, SHADE,
};

pub const CONFIG: &str = "\
[sleepless_stare]
# The Phantom drops low and stares. The drawn ring is its gaze reach: when the lock ends, anyone
# inside it who is looking at the Phantom (within gaze_cone_degrees, clear line of sight) takes
# soul damage and is blinded. Look away, leave the ring, or strike it while it hovers low (a hit
# knocks it down and cancels the stare). Below half health it stares twice.
range = 44.0
gaze_range = 14.0
gaze_cone_degrees = 55.0
damage = 11.0
blind_seconds = 4.0
windup_seconds = 1.35
hover_seconds = 0.9
";

const DOWN_TICKS: i32 = 44;

const OPEN: Score = &[
    hit(0, "entity.phantom.ambient", 0.6, 3.2),
    hit(2, "entity.enderman.stare", 0.55, 3.0),
    roll(6, "entity.phantom.flap", 0.5, 3.0, 2, 6, 0.05),
];
const PULSE: Score = &[
    hit(0, "entity.enderman.stare", 0.65, 4.5),
    hit(0, "entity.phantom.swoop", 0.55, 4.0),
    hit(2, "item.goat_horn.sound.1", 0.6, 3.5),
];
const KNOCK: Score = &[
    hit(0, "entity.phantom.hurt", 0.5, 4.5),
    hit(0, "item.mace.smash_ground", 0.6, 3.5),
    hit(2, "entity.phantom.death", 0.9, 2.5),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    gaze: f64,
    cone_cos: f64,
    damage: f32,
    blind: i32,
    windup: i32,
    hover: i32,
    pulses: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let seconds = |key: &str, default: f64| -> i32 {
            (v.ranged(key, default, 0.1, 20.0) * 20.0).round() as i32
        };
        let windup = seconds("sleepless_stare.windup_seconds", 1.35);
        let cone_degrees = v.ranged("sleepless_stare.gaze_cone_degrees", 55.0, 10.0, 170.0);
        Self {
            range: v.ranged("sleepless_stare.range", 44.0, 8.0, 64.0),
            gaze: v.ranged("sleepless_stare.gaze_range", 14.0, 4.0, 32.0),
            cone_cos: (cone_degrees * 0.5).to_radians().cos(),
            damage: v.ranged("sleepless_stare.damage", 11.0, 0.0, 1000.0) as f32,
            blind: seconds("sleepless_stare.blind_seconds", 4.0),
            windup: if enraged {
                (windup as f64 * 0.82).round() as i32
            } else {
                windup
            },
            hover: seconds("sleepless_stare.hover_seconds", 0.9).max(8),
            pulses: if enraged { 2 } else { 1 },
        }
    }
}

enum Phase {
    /// Low hover, gathering the stare: `left` ticks until the pulse.
    Gather {
        left: i32,
        total: i32,
        center: P,
        start: f32,
        pulses: i32,
        warned: bool,
    },
    /// Low and open after the stare: `left` ticks before it climbs away.
    Hover { left: i32, center: P, start: f32 },
    /// Knocked from the air: dazed on the ground.
    Down { left: i32 },
    Settle { left: i32 },
    Done,
}

pub struct SleeplessStare {
    settings: Settings,
    k: f64,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl SleeplessStare {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let target = landing(cx, cx.aim_at(focus, settings.range * 1.5)?);
        let total = tell::windup(rng, (settings.windup - 8).max(LOCK + 6), 8, 0.25).max(LOCK + 5);
        descend(cx, shape::up(target, HOVER));
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        let health = cx.living.health(&*cx.host).unwrap_or(0.0);
        Some(Self {
            settings,
            k,
            phase: Phase::Gather {
                left: total,
                total,
                center: target,
                start: health,
                pulses: settings.pulses,
                warned: false,
            },
            sound,
        })
    }

    fn pulse(&mut self, cx: &mut Ctx<'_>, center: P) {
        let gaze = self.settings.gaze * self.k;
        let Some(boss_eye) = cx.eyes() else {
            return;
        };
        let watched: Vec<(EntityRef, P)> = {
            let host = &*cx.host;
            let mut watched = Vec::new();
            for player in cx.fighter_entities(gaze + 2.0) {
                let Some(eye) = player.eye_position(host) else {
                    continue;
                };
                let (dx, dy, dz) = (boss_eye[0] - eye[0], boss_eye[1] - eye[1], boss_eye[2] - eye[2]);
                let len = (dx * dx + dy * dy + dz * dz).sqrt();
                if len > gaze || len < 1e-3 {
                    continue;
                }
                let Some(look) = player.view_vector(host) else {
                    continue;
                };
                let dot = (look[0] * dx + look[1] * dy + look[2] * dz) / len;
                if dot < self.settings.cone_cos {
                    continue;
                }
                if cx.level.line_of_sight(host, eye, boss_eye) != Some(true) {
                    continue;
                }
                let at = player.position(host).unwrap_or(eye);
                watched.push((player, at));
            }
            watched
        };
        let blow = Blow::new(self.settings.damage, Kind::Soul).push(0.0, 0.0);
        for (player, at) in watched {
            let _ = strike::land(cx, player, boss_eye, blow, None);
            if let Some(key) = cx.host.effect_key("minecraft:blindness") {
                let active = ActiveEffect::new(key, self.settings.blind.max(1), 0, false, true, true);
                if let Some(living) = cx.host.living(player) {
                    living.add_effect(cx.host, &active);
                }
            }
            look::puff(
                cx.host,
                cx.level,
                &Look::dust(MOON, 1.8).spread(0.4, 0.5, 0.4).count(8),
                shape::up(at, 1.0),
                Tier::Show,
            );
        }
        impact::flash(cx.host, cx.level, boss_eye, MOON, Tier::Show);
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Ash).spread(gaze * 0.5, 0.4, gaze * 0.5).count(10),
            shape::up(center, 0.6),
            Tier::Show,
        );
        stage_ring(cx, center, gaze);
        score(&mut self.sound, shape::up(center, 0.8), PULSE);
    }
}

fn stage_ring(cx: &mut Ctx<'_>, center: P, gaze: f64) {
    crate::common::cine::stage::play(
        cx.host,
        cx.dimension,
        Shockwave::new(shape::up(center, 0.08), gaze, 12, Look::dust(DUSK, 1.8))
            .trail(Look::of(Pt::Ash)),
    );
}

impl Attack for SleeplessStare {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Gather {
                left,
                total,
                center,
                start,
                pulses,
                mut warned,
            } => {
                if struck(cx, start) {
                    let landed = knock_down(cx, rng);
                    score(&mut self.sound, shape::up(landed, 0.6), KNOCK);
                    Phase::Down {
                        left: DOWN_TICKS,
                    }
                } else {
                    let gaze = self.settings.gaze * self.k;
                    let points = mark_points(center, gaze, left, total);
                    danger(cx, &points, left);
                    let inner = shape::ring(
                        shape::up(center, 0.12),
                        1.8 * self.k,
                        14,
                        -left as f64 * 0.18,
                    );
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::dust(SHADE, 1.8),
                        &inner,
                        Tier::Ambient,
                    );
                    if left % 4 == 0 {
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::Ash).spread(gaze * 0.35, 0.2, gaze * 0.35).count(3),
                            shape::up(center, 0.4),
                            Tier::Ambient,
                        );
                    }
                    if !warned && left <= LOCK {
                        warned = true;
                        warn_sound(
                            cx,
                            "entity.enderman.stare",
                            shape::up(center, 0.8),
                            1.9,
                            1.25,
                        );
                    }
                    if left <= 1 {
                        self.pulse(cx, center);
                        let health = cx.living.health(&*cx.host).unwrap_or(0.0);
                        if pulses > 1 {
                            Phase::Gather {
                                left: 12,
                                total: 12,
                                center,
                                start: health,
                                pulses: pulses - 1,
                                warned: false,
                            }
                        } else {
                            Phase::Hover {
                                left: self.settings.hover,
                                center,
                                start: health,
                            }
                        }
                    } else {
                        Phase::Gather {
                            left: left - 1,
                            total,
                            center,
                            start,
                            pulses,
                            warned,
                        }
                    }
                }
            }
            Phase::Hover { left, center, start } => {
                if struck(cx, start) {
                    let landed = knock_down(cx, rng);
                    score(&mut self.sound, shape::up(landed, 0.6), KNOCK);
                    Phase::Down {
                        left: DOWN_TICKS,
                    }
                } else if left <= 1 {
                    soar(cx, shape::up(center, HOVER));
                    Phase::Settle { left: 8 }
                } else {
                    let ring = shape::ring(
                        shape::up(center, 0.12),
                        1.6 * self.k,
                        14,
                        left as f64 * 0.1,
                    );
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::dust(SHADE, 1.8),
                        &ring,
                        Tier::Ambient,
                    );
                    Phase::Hover {
                        left: left - 1,
                        center,
                        start,
                    }
                }
            }
            Phase::Down { left } => {
                daze(cx, left);
                if left <= 1 {
                    if let Some(feet) = cx.position() {
                        soar(cx, feet);
                    }
                    Phase::Done
                } else {
                    Phase::Down { left: left - 1 }
                }
            }
            Phase::Settle { left } => {
                if left <= 1 {
                    Phase::Done
                } else {
                    Phase::Settle { left: left - 1 }
                }
            }
            Phase::Done => Phase::Done,
        };
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
        if matches!(self.phase, Phase::Done) {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
