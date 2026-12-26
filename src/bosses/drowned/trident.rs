//! Trident Return: the Captain hurls his trident down a marked lane (16 blocks long, 1.3 wide).
//! The **outbound** throw is drawn sea-blue and locks brass: it deals physical damage on the strip
//! (a raised shield facing the Captain blocks it). The trident then hovers at the far end while
//! the **return** lane is drawn back along the same strip (locking brass again); when it locks the
//! trident flies home: physical damage on the strip (a raised shield facing the **far end** — the
//! direction the trident comes from — blocks the return). Below half health he throws twice.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::{danger, ground_at, landing, score, warn_sound, BRASS, LOCK, NAME};

pub const CONFIG: &str = "\
[trident_return]
# A lane the trident flies out along, then back: physical damage on the strip both ways (a raised
# shield facing the Captain blocks the outbound throw; a raised shield facing the far end blocks
# the return). Below half health he throws twice.
range = 44.0
length = 16.0
half_width = 0.81
out_damage = 11.0
return_damage = 15.0
out_windup_seconds = 0.8
return_windup_seconds = 0.7
flight_ticks = 8
throws = 1
throws_enraged = 2
";

const OPEN: Score = &[
    hit(0, "item.trident.throw", 0.55, 4.0),
    hit(0, "entity.drowned.shoot", 0.8, 3.0),
    hit(4, "item.trident.riptide_2", 0.8, 2.5),
];
const THROW: Score = &[
    hit(0, "item.trident.throw", 0.5, 4.5),
    hit(0, "entity.drowned.shoot", 0.7, 3.5),
];
const CALLBACK: Score = &[
    hit(0, "item.trident.riptide_3", 0.7, 4.5),
    hit(0, "item.trident.throw", 0.8, 3.5),
    hit(1, "entity.drowned.ambient", 0.7, 3.0),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    length: f64,
    half: f64,
    out_damage: f32,
    return_damage: f32,
    out_windup: i32,
    return_windup: i32,
    flight: i32,
    throws: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let ticks = |key: &str, default: f64| -> i32 {
            (v.ranged(key, default, 0.05, 20.0) * 20.0).round() as i32
        };
        let out_windup = ticks("trident_return.out_windup_seconds", 0.8);
        let key = if enraged { "trident_return.throws_enraged" } else { "trident_return.throws" };
        Self {
            range: v.ranged("trident_return.range", 44.0, 8.0, 64.0),
            length: v.ranged("trident_return.length", 16.0, 4.0, 32.0),
            half: v.ranged("trident_return.half_width", 0.81, 0.3, 4.0),
            out_damage: v.ranged("trident_return.out_damage", 11.0, 0.0, 1000.0) as f32,
            return_damage: v.ranged("trident_return.return_damage", 15.0, 0.0, 1000.0) as f32,
            out_windup: if enraged {
                (out_windup as f64 * 0.85).round() as i32
            } else {
                out_windup
            },
            return_windup: ticks("trident_return.return_windup_seconds", 0.7),
            flight: v.ranged("trident_return.flight_ticks", 8.0, 3.0, 30.0) as i32,
            throws: v.ranged(key, if enraged { 2.0 } else { 1.0 }, 1.0, 4.0) as i32,
        }
    }
}

enum Phase {
    Aim { left: i32, total: i32, start: P, dir: [f64; 2], warned: bool },
    Out { left: i32, total: i32, start: P, dir: [f64; 2], prop: Option<Prop> },
    BackAim { left: i32, total: i32, start: P, dir: [f64; 2], warned: bool, prop: Option<Prop> },
    Back { left: i32, total: i32, start: P, dir: [f64; 2], prop: Option<Prop> },
    Settle { left: i32 },
    Done,
}

pub struct TridentReturn {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    throws_left: i32,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

fn trident_prop(cx: &mut Ctx<'_>, at: P) -> Option<Prop> {
    Prop::spawn(
        cx.host,
        cx.dimension,
        Body::Item("minecraft:trident"),
        at,
        [0.0, 0.0],
        Pose::sized(1.3).turned(shape::quat([0.0, 0.0, 1.0], std::f32::consts::FRAC_PI_2)),
        Style::glowing(BRASS as i32).glide(2),
    )
}

impl TridentReturn {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let target = landing(cx, cx.aim_at(focus, settings.range * 1.5)?);
        let from = cx.position()?;
        let start = ground_at(cx, from);
        let dir = shape::flat_dir(start, target);
        let total = tell::windup(rng, (settings.out_windup - 6).max(LOCK + 4), 6, 0.25).max(LOCK + 4);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        Some(Self {
            settings,
            focus,
            k,
            throws_left: settings.throws,
            phase: Phase::Aim {
                left: total,
                total,
                start,
                dir,
                warned: false,
            },
            sound,
        })
    }

    fn strip(&self, from: P, dir: [f64; 2]) -> Vec<P> {
        let len = self.settings.length * self.k;
        let half = self.settings.half * self.k;
        shape::strip(shape::up(from, 0.12), dir, len, half, 14, 3)
    }

    fn far_end(&self, start: P, dir: [f64; 2]) -> P {
        shape::ahead(start, dir, self.settings.length * self.k)
    }
}

impl Attack for TridentReturn {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Aim {
                left,
                total,
                start,
                mut dir,
                mut warned,
            } => {
                if left > LOCK
                    && let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5)
                {
                    dir = shape::flat_dir(start, landing(cx, target));
                }
                let points = self.strip(start, dir);
                danger(cx, &points, left);
                if !warned && left <= LOCK {
                    warned = true;
                    warn_sound(cx, "entity.drowned.shoot", shape::up(start, 1.2), 1.8, 1.4);
                }
                if left <= 1 {
                    let len = self.settings.length * self.k;
                    let half = self.settings.half * self.k;
                    let blow = Blow::new(self.settings.out_damage, Kind::Physical).push(0.4, 0.3);
                    let _ = strike::lane(cx, start, dir, len, half, 3.0 * self.k, blow, None);
                    let from = shape::up(start, 1.1 * self.k);
                    let prop = trident_prop(cx, from);
                    score(&mut self.sound, from, THROW);
                    Phase::Out {
                        left: self.settings.flight,
                        total: self.settings.flight,
                        start,
                        dir,
                        prop,
                    }
                } else {
                    Phase::Aim {
                        left: left - 1,
                        total,
                        start,
                        dir,
                        warned,
                    }
                }
            }
            Phase::Out {
                left,
                total,
                start,
                dir,
                prop,
            } => {
                let far = self.far_end(start, dir);
                let progress = 1.0 - (left - 1).max(0) as f64 / total.max(1) as f64;
                let pos = shape::lerp(shape::up(start, 1.1 * self.k), shape::up(far, 1.0 * self.k), progress);
                if let Some(p) = &prop {
                    p.glide(cx.host, pos, Some([shape::yaw_of(dir), 0.0]));
                }
                if left % 2 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Splash).spread(0.15, 0.15, 0.15).count(1),
                        pos,
                        Tier::Ambient,
                    );
                }
                if left <= 1 {
                    let rw = self.settings.return_windup.max(LOCK + 2);
                    Phase::BackAim {
                        left: rw,
                        total: rw,
                        start,
                        dir,
                        warned: false,
                        prop,
                    }
                } else {
                    Phase::Out {
                        left: left - 1,
                        total,
                        start,
                        dir,
                        prop,
                    }
                }
            }
            Phase::BackAim {
                left,
                total,
                start,
                dir,
                mut warned,
                prop,
            } => {
                let prop = prop;
                // The return lane, drawn from the far end back toward the Captain.
                let far = self.far_end(start, dir);
                let back_dir = [-dir[0], -dir[1]];
                let points = self.strip(far, back_dir);
                danger(cx, &points, left);
                if let Some(p) = &prop {
                    p.glide(cx.host, shape::up(far, 1.0 * self.k), Some([shape::yaw_of(back_dir), 0.0]));
                }
                if !warned && left <= LOCK {
                    warned = true;
                    warn_sound(cx, "item.trident.riptide_2", shape::up(far, 1.0), 1.8, 1.3);
                }
                if left <= 1 {
                    let len = self.settings.length * self.k;
                    let half = self.settings.half * self.k;
                    let blow = Blow::new(self.settings.return_damage, Kind::Physical).push(0.5, 0.35);
                    let _ = strike::lane(cx, far, back_dir, len, half, 3.0 * self.k, blow, None);
                    score(&mut self.sound, shape::up(far, 1.0), CALLBACK);
                    Phase::Back {
                        left: self.settings.flight,
                        total: self.settings.flight,
                        start,
                        dir,
                        prop,
                    }
                } else {
                    Phase::BackAim {
                        left: left - 1,
                        total,
                        start,
                        dir,
                        warned,
                        prop,
                    }
                }
            }
            Phase::Back {
                left,
                total,
                start,
                dir,
                mut prop,
            } => {
                let far = self.far_end(start, dir);
                let progress = 1.0 - (left - 1).max(0) as f64 / total.max(1) as f64;
                let captain = shape::up(ground_at(cx, cx.position().unwrap_or(start)), 1.1 * self.k);
                let pos = shape::lerp(shape::up(far, 1.0 * self.k), captain, progress);
                if let Some(p) = &prop {
                    p.glide(cx.host, pos, Some([shape::yaw_of([-dir[0], -dir[1]]), 0.0]));
                }
                if left % 2 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::dust(BRASS, 1.5).spread(0.15, 0.15, 0.15).count(1),
                        pos,
                        Tier::Ambient,
                    );
                }
                if left <= 1 {
                    if let Some(p) = prop.take() {
                        p.remove(cx.host);
                    }
                    self.throws_left -= 1;
                    if self.throws_left > 0 {
                        let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5) else {
                            self.phase = Phase::Done;
                            self.sound.retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
                            return Progress::Done;
                        };
                        let start = ground_at(cx, cx.position().unwrap_or(start));
                        let dir = shape::flat_dir(start, landing(cx, target));
                        let total = tell::windup(rng, 10, 6, 0.25).max(LOCK + 4);
                        self.phase = Phase::Aim {
                            left: total,
                            total,
                            start,
                            dir,
                            warned: false,
                        };
                        self.sound.retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
                        return Progress::Running;
                    }
                    Phase::Settle { left: 7 }
                } else {
                    Phase::Back {
                        left: left - 1,
                        total,
                        start,
                        dir,
                        prop,
                    }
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

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        match &mut self.phase {
            Phase::Out { prop, .. } | Phase::BackAim { prop, .. } | Phase::Back { prop, .. } => {
                if let Some(p) = prop.take() {
                    p.remove(host);
                }
            }
            _ => {}
        }
    }
}

