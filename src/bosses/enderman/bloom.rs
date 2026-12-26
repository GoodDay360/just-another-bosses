//! Rift Bloom: the Seer closes its eyes and a ring of eye-petals opens around it on the floor.
//! Each petal is a marked circle (the exact hitbox); the centre (where the Seer stands) and the
//! ground outside the ring are safe, and the gaps between the petals can be threaded. When the
//! marks lock pale and finish, every petal bursts at once for soul damage. Below half health the
//! ring opens eight petals, closing the gaps.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::{danger, hit_disc, mark_points, score, warn_sound, FLARE, LOCK, NAME, VIOLET};

pub const CONFIG: &str = "\
[rift_bloom]
# A ring of eye-petal marks opens around the Seer: the petals are the hitbox, the centre and the
# outside are safe. Soul damage per petal. Below half health eight petals close the gaps.
petals = 6
petals_enraged = 8
ring_radius = 4.2
petal_radius = 2.0
damage = 12.0
edge_share = 0.6
windup_seconds = 1.3
";

const OPEN: Score = &[
    hit(0, "entity.enderman.ambient", 0.6, 4.5),
    hit(0, "entity.enderman.stare", 0.8, 3.0),
    roll(5, "block.portal.ambient", 0.7, 2.5, 3, 5, 0.05),
];
const ERUPT: Score = &[
    hit(0, "entity.enderman.death", 0.7, 4.0),
    hit(0, "block.respawn_anchor.deplete", 0.65, 3.5),
    hit(1, "entity.generic.explode", 0.8, 2.5),
];

#[derive(Clone, Copy)]
struct Settings {
    petals: usize,
    ring: f64,
    petal_radius: f64,
    damage: f32,
    edge: f32,
    windup: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let key = if enraged { "rift_bloom.petals_enraged" } else { "rift_bloom.petals" };
        let windup = (v.ranged("rift_bloom.windup_seconds", 1.3, 0.3, 10.0) * 20.0).round() as i32;
        Self {
            petals: v.ranged(key, if enraged { 8.0 } else { 6.0 }, 3.0, 16.0) as usize,
            ring: v.ranged("rift_bloom.ring_radius", 4.2, 2.0, 10.0),
            petal_radius: v.ranged("rift_bloom.petal_radius", 2.0, 0.6, 4.0),
            damage: v.ranged("rift_bloom.damage", 12.0, 0.0, 1000.0) as f32,
            edge: v.ranged("rift_bloom.edge_share", 0.6, 0.0, 1.0) as f32,
            windup: if enraged {
                (windup as f64 * 0.82).round() as i32
            } else {
                windup
            },
        }
    }
}

enum Phase {
    Aim { left: i32, total: i32, warned: bool },
    Settle { left: i32 },
    Done,
}

pub struct RiftBloom {
    settings: Settings,
    k: f64,
    petals: Vec<P>,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl RiftBloom {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        _focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let feet = cx.position()?;
        let center = cx.ground_below(shape::up(feet, 0.6), 1.0, 6.0).unwrap_or(feet);
        let n = settings.petals.max(1);
        let base = rng.range(0.0, std::f64::consts::TAU);
        let ring = settings.ring * k;
        let mut petals = Vec::with_capacity(n);
        for i in 0..n {
            let a = base + i as f64 / n as f64 * std::f64::consts::TAU;
            let raw = [
                center[0] + ring * a.cos(),
                center[1],
                center[2] + ring * a.sin(),
            ];
            let at = cx
                .ground_below(shape::up(raw, 1.5), 2.5, 7.0)
                .unwrap_or(raw);
            petals.push(at);
        }
        let total = tell::windup(rng, (settings.windup - 8).max(LOCK + 4), 6, 0.3).max(LOCK + 4);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        Some(Self {
            settings,
            k,
            petals,
            phase: Phase::Aim {
                left: total,
                total,
                warned: false,
            },
            sound,
        })
    }
}

impl Attack for RiftBloom {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Aim {
                left,
                total,
                mut warned,
            } => {
                let radius = self.settings.petal_radius * self.k;
                for petal in &self.petals {
                    let points = mark_points(*petal, radius, left, total);
                    danger(cx, &points, left);
                }
                if !warned && left <= LOCK {
                    warned = true;
                    if let Some(first) = self.petals.first() {
                        warn_sound(cx, "entity.enderman.stare", shape::up(*first, 0.8), 1.7, 1.35);
                    }
                }
                if left <= 1 {
                    let blow = Blow::new(self.settings.damage, Kind::Soul).push(0.3, 0.5);
                    let mut center = [0.0; 3];
                    for petal in &self.petals {
                        let _ = hit_disc(cx, *petal, radius, 3.0 * self.k, *petal, blow, self.settings.edge);
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::ReversePortal).spread(0.35, 0.35, 0.35).count(5),
                            shape::up(*petal, 0.5),
                            Tier::Show,
                        );
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::dust(FLARE, 1.7).spread(0.5, 0.3, 0.5).count(5),
                            shape::up(*petal, 0.35),
                            Tier::Show,
                        );
                        center[0] += petal[0];
                        center[1] += petal[1];
                        center[2] += petal[2];
                    }
                    let n = self.petals.len().max(1) as f64;
                    center = [center[0] / n, center[1] / n, center[2] / n];
                    impact::flash(cx.host, cx.level, shape::up(center, 1.0), FLARE, Tier::Show);
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Shockwave::new(
                            shape::up(center, 0.08),
                            (self.settings.ring + radius) * self.k,
                            10,
                            Look::dust(VIOLET, 1.6),
                        )
                        .trail(Look::of(Pt::Portal)),
                    );
                    score(&mut self.sound, shape::up(center, 0.8), ERUPT);
                    Phase::Settle { left: 10 }
                } else {
                    Phase::Aim {
                        left: left - 1,
                        total,
                        warned,
                    }
                }
            }
            Phase::Settle { left } => {
                if left % 3 == 0 {
                    let feet = cx.position().unwrap_or([0.0; 3]);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::ReversePortal).spread(0.5, 0.3, 0.5).count(3),
                        feet,
                        Tier::Ambient,
                    );
                }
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
