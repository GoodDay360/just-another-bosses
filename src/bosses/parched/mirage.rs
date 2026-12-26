//! Mirage: the Parched vanishes in a shimmer of heat and leaves a **sun-flash** where it stood —
//! a 4.4-block circle on the ground fills gold and locks crimson, then bursts for soul damage
//! (50% at the rim) and **Blindness** (milk lifts it). The real Parched steps out of the heat
//! several blocks to the side, revealed only as the flash goes off. Step out of the circle.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit};
use crate::common::cine::stage::{self, Column, Shockwave};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::{apply_effect, danger, ground_at, hit_disc, landing, mark_points, score, warn_sound, CRIMSON, DUE, LOCK, NAME};

pub const CONFIG: &str = "\
[mirage]
# It vanishes in heat-haze, leaving a sun-flash on a circle (radius) where it stood: soul damage
# (falloff to edge_share) and blindness (milk lifts it), then it reappears distance blocks away.
range = 44.0
radius = 4.4
damage = 9.0
edge_share = 0.5
blind_seconds = 2.5
fuse_seconds = 0.85
distance = 8.0
";

const OPEN: Score = &[
    hit(0, "entity.parched.ambient", 0.7, 4.0),
    hit(0, "entity.enderman.teleport", 0.8, 3.0),
    hit(1, "block.sand.break", 0.7, 3.0),
];
const FLASH: Score = &[
    hit(0, "entity.generic.explode", 0.85, 4.0),
    hit(0, "entity.parched.hurt", 0.7, 3.5),
    hit(1, "block.glass.break", 0.9, 3.0),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    radius: f64,
    damage: f32,
    edge: f32,
    blind: i32,
    fuse: i32,
    distance: f64,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let ticks = |key: &str, default: f64| -> i32 {
            (v.ranged(key, default, 0.1, 20.0) * 20.0).round() as i32
        };
        let fuse = ticks("mirage.fuse_seconds", 0.85);
        Self {
            range: v.ranged("mirage.range", 44.0, 8.0, 64.0),
            radius: v.ranged("mirage.radius", 4.4, 1.0, 10.0),
            damage: v.ranged("mirage.damage", 9.0, 0.0, 1000.0) as f32,
            edge: v.ranged("mirage.edge_share", 0.5, 0.0, 1.0) as f32,
            blind: ticks("mirage.blind_seconds", 2.5),
            fuse: if enraged {
                (fuse as f64 * 0.85).round() as i32
            } else {
                fuse
            },
            distance: v.ranged("mirage.distance", 8.0, 2.0, 16.0),
        }
    }
}

enum Phase {
    Flash { left: i32, total: i32, old: P, dest: P, warned: bool },
    Settle { left: i32 },
    Done,
}

pub struct Mirage {
    settings: Settings,
    k: f64,
    boss: u32,
    hidden: bool,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl Mirage {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let target = landing(cx, cx.aim_at(focus, settings.range * 1.5)?);
        let old = ground_at(cx, cx.position()?);
        // It steps out to one side, away from its prey.
        let away = shape::flat_dir(target, old);
        let side = shape::turn(away, rng.range(0.4, 0.9) * if rng.unit() < 0.5 { 1.0 } else { -1.0 });
        let raw = shape::ahead(old, side, settings.distance * k);
        let dest = cx
            .ground_below(shape::up(raw, 2.0), 3.0, 10.0)
            .unwrap_or([raw[0], old[1], raw[2]]);
        let total = tell::windup(rng, (settings.fuse - 4).max(LOCK + 4), 6, 0.25).max(LOCK + 4);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        cx.entity.set_invisible(cx.host, true);
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::LargeSmoke).spread(0.5 * k, 0.6 * k, 0.5 * k).speed(0.05).count(14),
            shape::up(old, 1.0 * k),
            Tier::Show,
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::dust(DUE, 1.5).spread(0.5 * k, 0.6 * k, 0.5 * k).count(10),
            shape::up(old, 1.0 * k),
            Tier::Show,
        );
        Some(Self {
            settings,
            k,
            boss: cx.entity.id(),
            hidden: true,
            phase: Phase::Flash {
                left: total,
                total,
                old,
                dest,
                warned: false,
            },
            sound,
        })
    }
}

impl Attack for Mirage {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Flash {
                left,
                total,
                old,
                dest,
                mut warned,
            } => {
                let radius = self.settings.radius * self.k;
                let points = mark_points(old, radius, left, total);
                danger(cx, &points, left);
                if left % 3 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Flame).spread(radius * 0.35, 0.1, radius * 0.35).count(3),
                        shape::up(old, 0.2),
                        Tier::Ambient,
                    );
                }
                if !warned && left <= LOCK {
                    warned = true;
                    warn_sound(cx, "entity.parched.ambient", shape::up(old, 0.9), 1.9, 1.3);
                }
                if left <= 1 {
                    let blow = Blow::new(self.settings.damage, Kind::Soul).push(0.3, 0.3);
                    let struck = hit_disc(cx, old, radius, 3.4 * self.k, old, blow, self.settings.edge);
                    apply_effect(cx, &struck, "minecraft:blindness", self.settings.blind, 0);
                    impact::flash(cx.host, cx.level, shape::up(old, 1.0), DUE, Tier::Show);
                    impact::blast(
                        cx.host,
                        cx.level,
                        Some(cx.entity),
                        shape::up(old, 0.5),
                        &super::SUN_BLAST,
                        Tier::Show,
                    );
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Shockwave::new(shape::up(old, 0.08), radius + 1.6, 9, Look::dust(CRIMSON, 1.7))
                            .trail(Look::of(Pt::Smoke)),
                    );
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Column::new(
                            shape::up(old, 0.05),
                            4.0 * self.k,
                            0.45 * self.k,
                            4,
                            5,
                            Look::of(Pt::WhiteAsh).spread(0.12, 0.3, 0.12),
                        ),
                    );
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::LargeSmoke).spread(radius * 0.5, 0.5, radius * 0.5).speed(0.05).count(18),
                        shape::up(old, 0.5),
                        Tier::Show,
                    );
                    score(&mut self.sound, shape::up(old, 0.8), FLASH);
                    // The real Parched steps out of the heat at its new spot.
                    cx.entity.set_invisible(cx.host, false);
                    self.hidden = false;
                    cx.entity.teleport_to(cx.host, shape::up(dest, 0.05), None);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::LargeSmoke).spread(0.4 * self.k, 0.5 * self.k, 0.4 * self.k).speed(0.05).count(10),
                        shape::up(dest, 1.0 * self.k),
                        Tier::Show,
                    );
                    Phase::Settle { left: 7 }
                } else {
                    Phase::Flash {
                        left: left - 1,
                        total,
                        old,
                        dest,
                        warned,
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
        if self.hidden {
            if let Some(entity) = host.entity(self.boss) {
                entity.set_invisible(host, false);
            }
        }
        self.hidden = false;
    }
}
