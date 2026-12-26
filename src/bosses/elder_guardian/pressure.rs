//! Deep Pressure: the Ancient Guardian calls the weight of the deep sea down on the ground around
//! it. A huge circle charges around its body (sea-blue ring and growing inner ring, locking
//! curse-violet), while one small pocket of air stays open inside it: a mint-glinting safe ring
//! off to one side. When the pressure closes, everyone inside the big circle is crushed for soul
//! damage — except whoever is standing in the air pocket. Run clear of the circle, or find the
//! pocket. Below half health it gathers faster.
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
use crate::common::strike::{self, Blow};

use super::{danger, ground_at, mark_points, score, warn_sound, GLINT, LOCK, NAME};

pub const CONFIG: &str = "\
[deep_pressure]
# A huge circle (radius) around the Elder charges, with one safe air pocket (safe_radius) off to
# one side at safe_distance from the centre: when it closes, everything else inside the big
# circle takes soul damage. Run out of the big circle or stand in the mint-glowing pocket.
range = 40.0
radius = 11.5
safe_radius = 3.0
safe_distance = 5.5
damage = 12.0
windup_seconds = 1.3
";

const OPEN: Score = &[
    hit(0, "entity.elder_guardian.ambient_land", 0.6, 3.8),
    hit(0, "block.bubble_column.whirlpool_inside", 0.55, 3.5),
    roll(4, "item.goat_horn.sound.4", 0.6, 3.0, 2, 8, 0.05),
];
const CRUSH: Score = &[
    hit(0, "entity.elder_guardian.hurt", 0.55, 4.5),
    hit(0, "entity.generic.splash", 0.9, 3.0),
    hit(1, "block.conduit.deactivate", 0.6, 3.5),
    hit(2, "entity.player.attack.sweep", 0.8, 3.0),
];

#[derive(Clone, Copy)]
struct Settings {
    radius: f64,
    safe_radius: f64,
    safe_distance: f64,
    damage: f32,
    windup: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let windup = (v.ranged("deep_pressure.windup_seconds", 1.3, 0.2, 10.0) * 20.0).round() as i32;
        Self {
            radius: v.ranged("deep_pressure.radius", 11.5, 4.0, 20.0),
            safe_radius: v.ranged("deep_pressure.safe_radius", 3.0, 1.0, 8.0),
            safe_distance: v.ranged("deep_pressure.safe_distance", 5.5, 0.0, 14.0),
            damage: v.ranged("deep_pressure.damage", 12.0, 0.0, 1000.0) as f32,
            windup: if enraged {
                (windup as f64 * 0.84).round() as i32
            } else {
                windup
            },
        }
    }
}

enum Phase {
    Charge { left: i32, total: i32, warned: bool },
    Settle { left: i32 },
    Done,
}

pub struct DeepPressure {
    settings: Settings,
    k: f64,
    center: P,
    pocket: P,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl DeepPressure {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        _focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let center = ground_at(cx, cx.position()?);
        let angle = rng.unit() * std::f64::consts::TAU;
        let reach = settings.safe_distance * k;
        let pocket = ground_at(
            cx,
            [
                center[0] + angle.cos() * reach,
                center[1],
                center[2] + angle.sin() * reach,
            ],
        );
        let total = tell::windup(rng, (settings.windup - 6).max(LOCK + 4), 8, 0.25).max(LOCK + 4);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        Some(Self {
            settings,
            k,
            center,
            pocket,
            phase: Phase::Charge {
                left: total,
                total,
                warned: false,
            },
            sound,
        })
    }

    fn pocket_points(&self) -> Vec<P> {
        let radius = self.settings.safe_radius * self.k;
        shape::ring(shape::up(self.pocket, 0.14), radius, 24, 0.0)
    }
}

impl Attack for DeepPressure {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Charge {
                left,
                total,
                mut warned,
            } => {
                let radius = self.settings.radius * self.k;
                let safe_radius = self.settings.safe_radius * self.k;
                let points = mark_points(self.center, radius, left, total);
                danger(cx, &points, left);
                // The air pocket: a bright mint ring that stays safe.
                let pocket = self.pocket_points();
                look::draw(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Nautilus).spread(0.05, 0.1, 0.05).count(1),
                    &pocket,
                    Tier::Danger,
                );
                if left % 4 == 0 {
                    let glow = shape::ring(shape::up(self.pocket, 0.3), safe_radius * 0.55, 14, left as f64 * 0.15);
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::dust(GLINT, 1.6).spread(0.1, 0.15, 0.1).count(1),
                        &glow,
                        Tier::Ambient,
                    );
                }
                if left % 3 == 0 {
                    let swirl = shape::ring(
                        shape::up(self.center, 0.14),
                        radius * 0.72,
                        20,
                        -left as f64 * 0.1,
                    );
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Bubble).spread(0.2, 0.15, 0.2).count(1),
                        &swirl,
                        Tier::Ambient,
                    );
                }
                if !warned && left <= LOCK {
                    warned = true;
                    warn_sound(
                        cx,
                        "item.goat_horn.sound.4",
                        shape::up(self.center, 1.2),
                        1.9,
                        1.1,
                    );
                }
                if left <= 1 {
                    let blow = Blow::new(self.settings.damage, Kind::Soul).push(0.7, 0.35);
                    for (entity, at) in strike::within(cx, self.center, radius, 4.2 * self.k) {
                        if shape::flat_distance(at, self.pocket) <= safe_radius {
                            continue;
                        }
                        strike::land(cx, entity, self.center, blow, None);
                    }
                    impact::flash(cx.host, cx.level, shape::up(self.center, 1.2), GLINT, Tier::Show);
                    impact::blast(
                        cx.host,
                        cx.level,
                        Some(cx.entity),
                        shape::up(self.center, 0.6),
                        &super::DEEP_BLAST,
                        Tier::Show,
                    );
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Shockwave::new(
                            shape::up(self.center, 0.08),
                            radius + 1.6,
                            16,
                            Look::dust(super::ABYSS, 1.9),
                        )
                        .trail(Look::of(Pt::Splash)),
                    );
                    for base in [self.center, self.pocket] {
                        stage::play(
                            cx.host,
                            cx.dimension,
                            Column::new(
                                shape::up(base, 0.05),
                                7.0 * self.k,
                                0.9 * self.k,
                                5,
                                8,
                                Look::of(Pt::Bubble).spread(0.25, 0.4, 0.25),
                            ),
                        );
                    }
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::dust(GLINT, 1.9).spread(0.6, 0.5, 0.6).count(12),
                        shape::up(self.pocket, 0.8),
                        Tier::Show,
                    );
                    score(&mut self.sound, shape::up(self.center, 1.0), CRUSH);
                    Phase::Settle { left: 10 }
                } else {
                    Phase::Charge {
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
