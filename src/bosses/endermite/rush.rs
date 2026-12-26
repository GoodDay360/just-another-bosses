//! Gate Rush — the Pearl Endermite's signature play: **Pearl Gates**.
//!
//! It tops its standing pearls up to three (planting new ones around its prey's spot), dissolves
//! into a pearl glint, and a marked 2.8-block burst opens on every pearl it holds. The circles
//! lock mint-white for the last ticks, then it rushes through the gates one after another, a few
//! ticks apart, bursting at each pearl: physical damage (a raised shield facing a pearl blocks
//! that burst) and the pearl is spent. Below half health it plants and rushes quicker.
//!
//! **Break the pearls** (strike their hitboxes): every pearl smashed before the rush fizzles its
//! circle; if you break them all before the fuse ends the rush collapses, the Endermite stumbles
//! out dazed where it hid, and the whole move is your opening.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Shockwave};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::{
    danger, ground_at, hide, hit_disc, landing, look_puff, mark_points, pearls, score, show,
    warn_sound, LOCK, MINT, NAME, PEARL,
};

pub const CONFIG: &str = "\
[gate_rush]
# The Endermite tops its standing pearls up to `pearls` (new ones planted around its prey) and
# rushes through every pearl it holds: physical damage in each pearl's burst circle (radius,
# damage, share at the rim); each pearl spent on the rush. Break them all before the fuse ends
# and the rush fizzles.
range = 40.0
pearls = 3
radius = 2.8
damage = 11.0
edge_share = 0.6
fuse_seconds = 1.0
";

const FIZZLE_TICKS: i32 = 40;

const OPEN: Score = &[
    hit(0, "entity.endermite.ambient", 0.5, 4.5),
    hit(0, "entity.enderman.teleport", 0.75, 3.5),
    roll(5, "block.portal.ambient", 0.6, 2.5, 3, 5, 0.06),
];
const BURST: Score = &[
    hit(0, "entity.endermite.hurt", 0.55, 4.0),
    hit(0, "entity.enderman.teleport", 0.6, 4.0),
    hit(1, "entity.player.attack.sweep", 1.1, 3.0),
];
const FIZZLE: Score = &[
    hit(0, "block.beacon.deactivate", 0.7, 3.5),
    hit(0, "entity.endermite.death", 0.8, 3.0),
    hit(2, "entity.endermite.hurt", 0.6, 4.0),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    pearls: usize,
    radius: f64,
    damage: f32,
    edge: f32,
    fuse: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let fuse = (v.ranged("gate_rush.fuse_seconds", 1.0, 0.3, 5.0) * 20.0).round() as i32;
        Self {
            range: v.ranged("gate_rush.range", 40.0, 8.0, 64.0),
            pearls: v.ranged("gate_rush.pearls", 3.0, 1.0, 6.0) as usize,
            radius: v.ranged("gate_rush.radius", 2.8, 0.8, 8.0),
            damage: v.ranged("gate_rush.damage", 11.0, 0.0, 1000.0) as f32,
            edge: v.ranged("gate_rush.edge_share", 0.6, 0.0, 1.0) as f32,
            fuse: if enraged {
                (fuse as f64 * 0.84).round() as i32
            } else {
                fuse
            },
        }
    }
}

enum Phase {
    Fuse { left: i32, total: i32, warned: bool },
    Rush { rest: Vec<P>, left: i32 },
    Fizzle { left: i32 },
    Settle { left: i32 },
    Done,
}

pub struct GateRush {
    settings: Settings,
    boss: u32,
    k: f64,
    hidden: bool,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl GateRush {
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
        let fwd = shape::flat_dir(from, target);
        let side = shape::turn(fwd, std::f64::consts::FRAC_PI_2);
        let off = 3.4 * k;
        // Top the standing pearls up to three around its prey, then rush what stands.
        let raw_spots = [
            target,
            shape::ahead(target, side, off),
            shape::ahead(target, side, -off),
            shape::ahead(target, fwd, off),
        ];
        let mut planted = 0;
        for raw in raw_spots {
            if pearls::count() >= settings.pearls {
                break;
            }
            let spot = cx
                .ground_below(shape::up(raw, 1.5), 2.5, 7.0)
                .unwrap_or(raw);
            if pearls::positions()
                .iter()
                .any(|p| shape::flat_distance(*p, spot) < 1.2)
            {
                continue;
            }
            pearls::plant(cx, spot);
            planted += 1;
            if planted >= settings.pearls {
                break;
            }
        }
        let total = tell::windup(rng, (settings.fuse - 6).max(LOCK + 4), 8, 0.3).max(LOCK + 4);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        hide(cx);
        look_puff(
            cx,
            &Look::of(Pt::LargeSmoke).spread(0.4, 0.4, 0.4).speed(0.04).count(14),
            shape::up(from, 0.4),
            Tier::Show,
        );
        look_puff(
            cx,
            &Look::of(Pt::ReversePortal).spread(0.35, 0.35, 0.35).count(10),
            shape::up(from, 0.5),
            Tier::Show,
        );
        Some(Self {
            settings,
            boss: cx.entity.id(),
            k,
            hidden: true,
            phase: Phase::Fuse {
                left: total,
                total,
                warned: false,
            },
            sound,
        })
    }

    fn fizzle(&mut self, cx: &mut Ctx<'_>) {
        show(cx);
        self.hidden = false;
        let at = cx
            .position()
            .map(|p| ground_at(cx, p))
            .unwrap_or([0.0; 3]);
        cx.entity.teleport_to(cx.host, shape::up(at, 0.05), None);
        look_puff(
            cx,
            &Look::of(Pt::LargeSmoke).spread(0.4, 0.4, 0.4).speed(0.04).count(14),
            shape::up(at, 0.4),
            Tier::Show,
        );
        score(&mut self.sound, shape::up(at, 0.4), FIZZLE);
        self.phase = Phase::Fizzle {
            left: FIZZLE_TICKS,
        };
    }

    fn stop(&mut self, cx: &mut Ctx<'_>, spot: P) {
        show(cx);
        cx.entity.teleport_to(cx.host, shape::up(spot, 0.08), None);
        let radius = self.settings.radius * self.k;
        let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.5, 0.45);
        let _ = hit_disc(cx, spot, radius, 3.0 * self.k, spot, blow, self.settings.edge);
        impact::flash(cx.host, cx.level, shape::up(spot, 0.6), MINT, Tier::Show);
        impact::blast(
            cx.host,
            cx.level,
            Some(cx.entity),
            shape::up(spot, 0.4),
            &super::PEARL_BLAST,
            Tier::Show,
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(shape::up(spot, 0.08), radius + 1.6, 8, Look::dust(PEARL, 1.7))
                .trail(Look::of(Pt::Portal)),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(
                shape::up(spot, 0.05),
                radius * 2.0,
                0.4 * self.k,
                3,
                5,
                Look::of(Pt::ReversePortal).spread(0.1, 0.3, 0.1),
            ),
        );
        look_puff(
            cx,
            &Look::of(Pt::ReversePortal).spread(radius * 0.45, 0.4, radius * 0.45).speed(0.06).count(16),
            shape::up(spot, 0.5),
            Tier::Show,
        );
        score(&mut self.sound, shape::up(spot, 0.5), BURST);
        // The gate is spent.
        let _ = pearls::shatter_at(cx, spot, 0.4);
    }
}

impl Attack for GateRush {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Fuse {
                left,
                total,
                mut warned,
            } => {
                let live: Vec<P> = pearls::positions()
                    .into_iter()
                    .take(self.settings.pearls)
                    .collect();
                if live.is_empty() {
                    // All its exits are closed: the rush collapses.
                    self.fizzle(cx);
                    Phase::Fizzle {
                        left: FIZZLE_TICKS,
                    }
                } else {
                    let radius = self.settings.radius * self.k;
                    for spot in &live {
                        let points = mark_points(*spot, radius, left, total);
                        danger(cx, &points, left);
                    }
                    if !warned && left <= LOCK {
                        warned = true;
                        if let Some(first) = live.first() {
                            warn_sound(cx, "entity.enderman.teleport", shape::up(*first, 0.6), 1.7, 1.4);
                        }
                    }
                    if left <= 1 {
                        let mut rest = live;
                        let first = rest.remove(0);
                        self.stop(cx, first);
                        if rest.is_empty() {
                            Phase::Settle { left: 12 }
                        } else {
                            Phase::Rush { rest, left: 6 }
                        }
                    } else {
                        Phase::Fuse {
                            left: left - 1,
                            total,
                            warned,
                        }
                    }
                }
            }
            Phase::Rush { mut rest, left } => {
                if left <= 1 {
                    if rest.is_empty() {
                        Phase::Settle { left: 10 }
                    } else {
                        let spot = rest.remove(0);
                        self.stop(cx, spot);
                        Phase::Rush { rest, left: 6 }
                    }
                } else {
                    Phase::Rush { rest, left: left - 1 }
                }
            }
            Phase::Fizzle { left } => {
                if left % 3 == 0
                    && let Some(feet) = cx.position()
                {
                    let ring = shape::ring(shape::up(feet, 0.5), 0.45, 7, left as f64 * 0.35);
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::tinted(Pt::Effect, PEARL).sized(1.2),
                        &ring,
                        Tier::Show,
                    );
                }
                if left <= 1 {
                    Phase::Done
                } else {
                    Phase::Fizzle { left: left - 1 }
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
