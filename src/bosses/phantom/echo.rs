//! Night Echo: the Phantom splits into echoing membranes and three marked circles open around its
//! prey — one that follows them under the real Phantom, and two flanking ones under its echoes
//! (a fourth behind them below half health). Each circle is the exact hitbox (3.0 blocks). When
//! they lock moon-white and finish, the Phantom and its echoes dive together onto all the marks:
//! physical damage (a raised shield facing up blocks a dive). The Phantom hovers low afterwards,
//! open to a knock from the air; its echoes burst into ash.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::Prop;
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::{
    danger, daze, descend, hit_disc, knock_down, landing, mark_points, membrane, score, soar,
    struck, warn_sound, HOVER, LOCK, MOON, NAME, NIGHT_BLAST,
};

pub const CONFIG: &str = "\
[night_echo]
# Marked circles open around the prey (one follows them; the others flank it, and one more sits
# behind it below half health). The Phantom and its echoes dive onto all of them together.
# Physical (a raised shield blocks a dive). The Phantom hovers low afterwards, open to a knock.
range = 44.0
radius = 3.0
damage = 11.5
edge_share = 0.5
windup_seconds = 1.25
hover_seconds = 0.6
offset = 4.0
";

const DOWN_TICKS: i32 = 42;

const OPEN: Score = &[
    hit(0, "entity.phantom.ambient", 0.55, 4.5),
    roll(4, "entity.phantom.flap", 0.6, 3.0, 3, 4, 0.06),
    hit(16, "entity.phantom.swoop", 0.9, 3.0),
];
const IMPACT: Score = &[
    hit(0, "entity.phantom.bite", 0.55, 4.5),
    hit(0, "entity.phantom.swoop", 0.6, 4.5),
    hit(1, "entity.generic.explode", 0.9, 2.5),
];
const KNOCK: Score = &[
    hit(0, "entity.phantom.hurt", 0.5, 4.5),
    hit(0, "item.mace.smash_ground", 0.62, 3.5),
    hit(2, "entity.phantom.death", 0.95, 2.5),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    radius: f64,
    damage: f32,
    edge: f32,
    windup: i32,
    hover: i32,
    offset: f64,
    marks: usize,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let ticks = |key: &str, default: f64| -> i32 {
            (v.ranged(key, default, 0.1, 20.0) * 20.0).round() as i32
        };
        let windup = ticks("night_echo.windup_seconds", 1.25);
        Self {
            range: v.ranged("night_echo.range", 44.0, 8.0, 64.0),
            radius: v.ranged("night_echo.radius", 3.0, 0.8, 8.0),
            damage: v.ranged("night_echo.damage", 11.5, 0.0, 1000.0) as f32,
            edge: v.ranged("night_echo.edge_share", 0.5, 0.0, 1.0) as f32,
            windup: if enraged {
                (windup as f64 * 0.84).round() as i32
            } else {
                windup
            },
            hover: ticks("night_echo.hover_seconds", 0.6).max(8),
            offset: v.ranged("night_echo.offset", 4.0, 1.5, 8.0),
            marks: if enraged { 4 } else { 3 },
        }
    }
}

struct Mark {
    at: P,
    tracks: bool,
}

enum Phase {
    Aim { left: i32, total: i32, marks: Vec<Mark>, echoes: Vec<Prop>, warned: bool },
    Hover { left: i32, at: P, start: f32 },
    Down { left: i32 },
    Settle { left: i32 },
    Done,
}

pub struct NightEcho {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl NightEcho {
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
        // Flanking marks sit to either side of the line from the Phantom to its prey.
        let fwd = shape::flat_dir(from, target);
        let side = shape::turn(fwd, std::f64::consts::FRAC_PI_2);
        let off = settings.offset * k;
        let mut spots = vec![(target, true)];
        let raw_spots = [
            shape::ahead(target, side, off),
            shape::ahead(target, side, -off),
            shape::ahead(target, fwd, off),
        ];
        for (i, raw) in raw_spots.into_iter().enumerate() {
            if 1 + i >= settings.marks {
                break;
            }
            let snap = cx.ground_below(shape::up(raw, 1.5), 2.5, 7.0).unwrap_or(raw);
            spots.push((snap, false));
        }
        let mut marks = Vec::new();
        let mut echoes = Vec::new();
        for (at, tracks) in spots {
            if !tracks {
                let sky = shape::up(at, 6.0);
                if let Some(prop) = membrane(cx, sky, (1.7 * k) as f32, super::DUSK as i32) {
                    echoes.push(prop);
                }
            }
            marks.push(Mark { at, tracks });
        }
        let total = tell::windup(rng, (settings.windup - 6).max(LOCK + 4), 6, 0.25).max(LOCK + 4);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        Some(Self {
            settings,
            focus,
            k,
            phase: Phase::Aim {
                left: total,
                total,
                marks,
                echoes,
                warned: false,
            },
            sound,
        })
    }
}

impl Attack for NightEcho {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Aim {
                left,
                total,
                mut marks,
                mut echoes,
                mut warned,
            } => {
                let radius = self.settings.radius * self.k;
                // Only the mark under the real Phantom follows its prey.
                if left > LOCK
                    && let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5)
                {
                    let ground = landing(cx, target);
                    for mark in &mut marks {
                        if mark.tracks {
                            mark.at = ground;
                        }
                    }
                }
                for (i, mark) in marks.iter().enumerate() {
                    let points = mark_points(mark.at, radius, left, total);
                    danger(cx, &points, left);
                    // Echoes wheel above the flanking marks.
                    if i > 0
                        && let Some(prop) = echoes.get(i - 1)
                    {
                        let bob = ((left as f64 * 0.2) + i as f64).sin() * 0.3;
                        prop.glide(cx.host, shape::up(mark.at, 6.0 + bob), None);
                    }
                }
                if !warned && left <= LOCK {
                    warned = true;
                    if let Some(first) = marks.first() {
                        warn_sound(cx, "entity.phantom.swoop", shape::up(first.at, 0.8), 1.8, 1.4);
                    }
                }
                if left <= 1 {
                    let center = marks.first().map(|m| m.at).unwrap_or([0.0; 3]);
                    let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.4, 0.45);
                    for mark in &marks {
                        let _ = hit_disc(
                            cx,
                            mark.at,
                            radius,
                            3.4 * self.k,
                            shape::up(mark.at, 10.0),
                            blow,
                            self.settings.edge,
                        );
                        let streak =
                            shape::line(shape::up(mark.at, 1.0), shape::up(mark.at, 12.0), 12);
                        look::draw(
                            cx.host,
                            cx.level,
                            &Look::dust(MOON, 1.5),
                            &streak,
                            Tier::Show,
                        );
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::LargeSmoke).spread(radius * 0.5, 0.45, radius * 0.5).speed(0.05).count(16),
                            shape::up(mark.at, 0.5),
                            Tier::Show,
                        );
                    }
                    for prop in echoes.drain(..) {
                        if let Some(pos) = prop.position(&*cx.host) {
                            look::puff(
                                cx.host,
                                cx.level,
                                &Look::of(Pt::Ash).spread(0.4, 0.4, 0.4).count(10),
                                shape::up(pos, -1.0),
                                Tier::Show,
                            );
                        }
                        prop.remove(cx.host);
                    }
                    // The real Phantom takes the middle mark and hovers low there.
                    descend(cx, shape::up(center, HOVER));
                    impact::flash(cx.host, cx.level, shape::up(center, 1.0), MOON, Tier::Show);
                    impact::blast(
                        cx.host,
                        cx.level,
                        Some(cx.entity),
                        shape::up(center, 0.5),
                        &NIGHT_BLAST,
                        Tier::Show,
                    );
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Shockwave::new(shape::up(center, 0.08), radius + 2.0, 9, Look::dust(super::DUSK, 1.8))
                            .trail(Look::of(Pt::Ash)),
                    );
                    score(&mut self.sound, shape::up(center, 0.8), IMPACT);
                    let health = cx.living.health(&*cx.host).unwrap_or(0.0);
                    Phase::Hover {
                        left: self.settings.hover,
                        at: center,
                        start: health,
                    }
                } else {
                    Phase::Aim {
                        left: left - 1,
                        total,
                        marks,
                        echoes,
                        warned,
                    }
                }
            }
            Phase::Hover { left, at, start } => {
                if struck(cx, start) {
                    let landed = knock_down(cx, rng);
                    score(&mut self.sound, shape::up(landed, 0.6), KNOCK);
                    Phase::Down {
                        left: DOWN_TICKS,
                    }
                } else if left <= 1 {
                    let pos = cx.position().unwrap_or(shape::up(at, HOVER));
                    soar(cx, pos);
                    Phase::Settle { left: 6 }
                } else {
                    let ring = shape::ring(shape::up(at, 0.12), 1.6 * self.k, 14, left as f64 * 0.1);
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::dust(super::SHADE, 1.8),
                        &ring,
                        Tier::Ambient,
                    );
                    Phase::Hover {
                        left: left - 1,
                        at,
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

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Phase::Aim { echoes, .. } = &mut self.phase {
            for prop in echoes.drain(..) {
                prop.remove(host);
            }
        }
    }
}
