//! Bilge Burst: the Captain stomps and the bilge under his feet bursts — a 4.5-block circle around
//! him fills with dark brine (sea-blue, locking brass) and then erupts: soul damage from the
//! centre out to 50% at the rim and a shove outward (armour does not help; unblockable — step out
//! of the circle). Below half health it gathers faster.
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

use super::{danger, ground_at, hit_disc, mark_points, score, warn_sound, BRINE, LOCK, NAME};

pub const CONFIG: &str = "\
[bilge_burst]
# A circle around the Captain bursts in soul brine: soul damage (falloff to edge_share) and an
# outward shove. Unblockable — step out of the circle.
range = 44.0
radius = 5.6
damage = 12.0
edge_share = 0.5
windup_seconds = 0.8
push = 0.8
lift = 0.3
";

const OPEN: Score = &[
    hit(0, "block.bubble_column.whirlpool_inside", 0.6, 4.5),
    hit(0, "entity.drowned.ambient", 0.7, 3.5),
    roll(4, "entity.drowned.ambient_water", 0.75, 3.0, 2, 5, 0.06),
];
const BURST: Score = &[
    hit(0, "entity.generic.splash", 0.5, 5.0),
    hit(0, "entity.drowned.shoot", 0.7, 4.0),
    hit(1, "entity.drowned.hurt", 0.8, 3.5),
];

#[derive(Clone, Copy)]
struct Settings {
    radius: f64,
    damage: f32,
    edge: f32,
    windup: i32,
    push: f64,
    lift: f64,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let windup = (v.ranged("bilge_burst.windup_seconds", 0.8, 0.2, 10.0) * 20.0).round() as i32;
        Self {
            radius: v.ranged("bilge_burst.radius", 5.6, 1.5, 10.0),
            damage: v.ranged("bilge_burst.damage", 12.0, 0.0, 1000.0) as f32,
            edge: v.ranged("bilge_burst.edge_share", 0.5, 0.0, 1.0) as f32,
            windup: if enraged {
                (windup as f64 * 0.84).round() as i32
            } else {
                windup
            },
            push: v.ranged("bilge_burst.push", 0.8, 0.0, 4.0),
            lift: v.ranged("bilge_burst.lift", 0.3, 0.0, 3.0),
        }
    }
}

enum Phase {
    Aim { left: i32, total: i32, warned: bool },
    Settle { left: i32 },
    Done,
}

pub struct BilgeBurst {
    settings: Settings,
    k: f64,
    center: P,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl BilgeBurst {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        _focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let center = ground_at(cx, cx.position()?);
        let total = tell::windup(rng, (settings.windup - 6).max(LOCK + 4), 6, 0.25).max(LOCK + 4);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        Some(Self {
            settings,
            k,
            center,
            phase: Phase::Aim {
                left: total,
                total,
                warned: false,
            },
            sound,
        })
    }
}

impl Attack for BilgeBurst {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Aim {
                left,
                total,
                mut warned,
            } => {
                let radius = self.settings.radius * self.k;
                let points = mark_points(self.center, radius, left, total);
                danger(cx, &points, left);
                if left % 3 == 0 {
                    let swirl = shape::ring(shape::up(self.center, 0.14), radius * 0.55, 14, left as f64 * 0.12);
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Bubble).spread(0.2, 0.1, 0.2).count(1),
                        &swirl,
                        Tier::Ambient,
                    );
                }
                if !warned && left <= LOCK {
                    warned = true;
                    warn_sound(cx, "entity.drowned.ambient", shape::up(self.center, 0.9), 1.8, 1.4);
                }
                if left <= 1 {
                    let blow = Blow::new(self.settings.damage, Kind::Soul)
                        .push(self.settings.push, self.settings.lift);
                    let _ = hit_disc(cx, self.center, radius, 3.5 * self.k, self.center, blow, self.settings.edge);
                    impact::flash(cx.host, cx.level, shape::up(self.center, 0.7), BRINE, Tier::Show);
                    impact::blast(
                        cx.host,
                        cx.level,
                        Some(cx.entity),
                        shape::up(self.center, 0.4),
                        &super::BRINE_BLAST,
                        Tier::Show,
                    );
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Shockwave::new(shape::up(self.center, 0.08), radius + 1.4, 10, Look::dust(BRINE, 1.7))
                            .trail(Look::of(Pt::Splash)),
                    );
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::LargeSmoke).spread(0.3, 0.3, 0.3).count(2),
                        &shape::ring(shape::up(self.center, 0.4), radius * 0.65, 16, 0.0),
                        Tier::Show,
                    );
                    score(&mut self.sound, shape::up(self.center, 0.7), BURST);
                    Phase::Settle { left: 7 }
                } else {
                    Phase::Aim {
                        left: left - 1,
                        total,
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

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
