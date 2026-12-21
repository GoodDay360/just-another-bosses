//! Grounded Wail: the Ghast halts and wails, and a huge circle is drawn on the ground beneath it
//! (tear-blue, locking white for the last ticks). When the wail ends the whole circle bursts:
//! 12 soul at the centre, down to 40% at the rim, with a pillar of grief. Run out of the circle.
//!
//! **The counter:** it is wide open while it wails. Deal it `interrupt_share` of its health
//! (8% of the phase bar) before the wail finishes and the wail breaks — the blast never comes,
//! the Ghast crashes to the ground, and it lies there dazed and unable to act for `grounded_seconds`
//! (the longest opening in the fight). Its wide body needs a clear spot to land on, searched
//! nearby when the crash comes.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Shockwave, Spikes, Vortex};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::{
    danger, grounding_spot, hit_disc, mark_points, score, warn_sound, LOCK, NAME, TEAR,
};

pub const CONFIG: &str = "\
[grounded_wail]
# The wail: a circle under the Ghast bursts for soul damage when the channel ends. Break the
# channel by dealing it interrupt_share of its health meanwhile: the blast is cancelled, it
# crashes to the ground and lies dazed for grounded_seconds.
range = 44.0
radius = 10.0
damage = 12.0
edge_share = 0.4
channel_seconds = 2.5
grounded_seconds = 2.5
interrupt_share = 0.08
";

const OPEN: Score = &[
    hit(0, "entity.ghast.scream", 0.42, 5.5),
    roll(4, "entity.ghast.ambient", 0.45, 3.5, 4, 8, 0.08),
    roll(14, "block.respawn_anchor.charge", 0.5, 3.0, 4, 6, 0.1),
];
const BLAST: Score = &[
    hit(0, "entity.ghast.scream", 0.5, 5.5),
    hit(0, "entity.lightning_bolt.thunder", 0.55, 4.5),
    hit(0, "entity.generic.explode", 0.5, 5.0),
    roll(4, "entity.ghast.shoot", 0.55, 3.0, 2, 6, 0.1),
];
const CRASH: Score = &[
    hit(0, "entity.ghast.hurt", 0.5, 5.0),
    hit(0, "item.mace.smash_ground_heavy", 0.55, 4.5),
    hit(2, "block.anvil.land", 0.5, 3.5),
    hit(4, "entity.ghast.ambient", 0.6, 4.0),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    radius: f64,
    damage: f32,
    edge: f32,
    channel: i32,
    grounded: i32,
    interrupt: f32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let ticks = |key: &str, default: f64| -> i32 {
            (v.ranged(key, default, 0.2, 20.0) * 20.0).round() as i32
        };
        let channel = ticks("grounded_wail.channel_seconds", 2.5);
        Self {
            range: v.ranged("grounded_wail.range", 44.0, 8.0, 64.0),
            radius: v.ranged("grounded_wail.radius", 10.0, 3.0, 24.0),
            damage: v.ranged("grounded_wail.damage", 12.0, 0.0, 1000.0) as f32,
            edge: v.ranged("grounded_wail.edge_share", 0.4, 0.0, 1.0) as f32,
            channel: if enraged { (channel as f64 * 0.82).round() as i32 } else { channel },
            grounded: ticks("grounded_wail.grounded_seconds", 2.5).max(10),
            interrupt: v.ranged("grounded_wail.interrupt_share", 0.08, 0.005, 0.5) as f32,
        }
    }
}

#[derive(Clone, Copy)]
enum Phase {
    Wail { left: i32, total: i32, start: f32, warned: bool },
    Grounded { left: i32 },
    Settle { left: i32 },
    Done,
}

pub struct GroundedWail {
    settings: Settings,
    k: f64,
    center: P,
    phase: Phase,
    tick: i32,
    sound: Vec<(P, Playing)>,
}

impl GroundedWail {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        cx.aim_at(focus, settings.range * 1.5)?;
        let feet = cx.position()?;
        let center = cx.ground_below(feet, 0.5, 30.0).unwrap_or(feet);
        let total = tell::windup(rng, (settings.channel - 6).max(LOCK + 8), 10, 0.25).max(LOCK + 5);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        stage::play(
            cx.host,
            cx.dimension,
            Vortex {
                center: feet,
                radius: settings.radius * k * 0.8,
                height: 6.0 * k,
                ticks: total,
                arms: 7,
                inward: true,
                look: Look::dust(TEAR, 1.5),
                t: 0,
            },
        );
        Some(Self {
            settings,
            k,
            center,
            phase: Phase::Wail {
                left: total,
                total,
                start: cx.health_fraction(),
                warned: false,
            },
            tick: 0,
            sound,
        })
    }

    fn crash(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let Some(from) = cx.position() else { return };
        let spot = grounding_spot(cx, from);
        cx.entity.teleport_to(cx.host, shape::up(spot, 0.05), None);
        // The ground shakes, harmlessly: the big blast is cancelled.
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::LargeSmoke).spread(2.0 * self.k, 0.5, 2.0 * self.k).speed(0.08).count(34),
            shape::up(spot, 0.6),
            Tier::Show,
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Cloud).spread(1.8 * self.k, 0.4, 1.8 * self.k).count(18),
            shape::up(spot, 0.4),
            Tier::Show,
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(shape::up(spot, 0.08), 5.0 * self.k, 10, Look::dust(TEAR, 1.5)),
        );
        Spikes::erupt(
            cx.host,
            cx.dimension,
            "minecraft:crying_obsidian",
            &[
                [spot[0] + 2.4 * self.k, spot[1], spot[2]],
                [spot[0] - 2.4 * self.k, spot[1], spot[2] + 0.8],
                [spot[0], spot[1], spot[2] - 2.3 * self.k],
            ],
            (1.2 * self.k) as f32,
            (0.8 * self.k) as f32,
            3,
            14,
            10,
            rng,
        );
        score(&mut self.sound, shape::up(spot, 1.0), CRASH);
        self.phase = Phase::Grounded {
            left: self.settings.grounded,
        };
    }

    fn blast(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let center = self.center;
        let radius = self.settings.radius * self.k;
        let blow = Blow::new(self.settings.damage, Kind::Soul).push(0.9, 0.7);
        let _ = hit_disc(cx, center, radius, 9.0 * self.k, blow, self.settings.edge);
        impact::flash(cx.host, cx.level, shape::up(center, 1.5), 0xFFFFFF, Tier::Show);
        impact::blast(
            cx.host,
            cx.level,
            Some(cx.entity),
            shape::up(center, 0.8),
            &impact::Blast {
                radius: 8.0,
                centre: "minecraft:explosion_emitter",
                ..super::TEAR_BLAST
            },
            Tier::Show,
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(shape::up(center, 0.08), radius + 2.0, 16, Look::dust(TEAR, 1.8))
                .trail(Look::of(Pt::SoulFlame)),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(
                shape::up(center, 0.05),
                12.0 * self.k,
                1.2 * self.k,
                6,
                12,
                Look::of(Pt::Soul).spread(0.25, 0.45, 0.25),
            ),
        );
        for i in 0..4 {
            let a = i as f64 / 4.0 * std::f64::consts::TAU + 0.4;
            let at = [center[0] + radius * 0.55 * a.cos(), center[1], center[2] + radius * 0.55 * a.sin()];
            stage::play(
                cx.host,
                cx.dimension,
                Column::new(
                    at,
                    6.0 * self.k,
                    0.6 * self.k,
                    5,
                    8,
                    Look::of(Pt::SoulFlame).spread(0.2, 0.4, 0.2),
                ),
            );
        }
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Cloud).spread(radius * 0.5, 0.5, radius * 0.5).count(26),
            shape::up(center, 0.8),
            Tier::Show,
        );
        if let Some(top) = cx.position() {
            score(&mut self.sound, shape::up(top, 1.2), BLAST);
        } else {
            score(&mut self.sound, shape::up(center, 1.2), BLAST);
        }
        let _ = rng;
        self.phase = Phase::Settle { left: 10 };
    }
}

impl Attack for GroundedWail {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Wail {
                left,
                total,
                start,
                mut warned,
            } => {
                // The counter: wound it enough during the wail and the channel breaks.
                if cx.health_fraction() < start - self.settings.interrupt {
                    self.crash(cx, rng);
                    self.phase
                } else {
                    let radius = self.settings.radius * self.k;
                    let points = mark_points(self.center, radius, left, total);
                    danger(cx, &points, left);
                    // Tears streaming from its eyes as the wail builds.
                    if left % 3 == 0
                        && let Some(eyes) = cx.eyes()
                    {
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::dust(TEAR, 1.5).spread(0.8 * self.k, 0.4, 0.8 * self.k).speed(0.05).count(4),
                            shape::up(eyes, -0.5 * self.k),
                            Tier::Ambient,
                        );
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::Soul).spread(0.7 * self.k, 0.4, 0.7 * self.k).count(2),
                            shape::up(eyes, -1.2 * self.k),
                            Tier::Ambient,
                        );
                    }
                    if left % 10 == 0
                        && let Some(top) = cx.position()
                    {
                        sound::play(
                            cx.host,
                            cx.level,
                            "entity.ghast.warn",
                            shape::up(top, 1.2 * self.k),
                            2.0,
                            0.8 + (1.0 - left as f32 / total as f32) * 0.5,
                            Tier::Show,
                        );
                    }
                    if !warned && left <= LOCK {
                        warned = true;
                        warn_sound(cx, "entity.ghast.scream", shape::up(self.center, 1.2), 2.0, 1.3);
                    }
                    if left <= 1 {
                        self.blast(cx, rng);
                        self.phase
                    } else {
                        Phase::Wail {
                            left: left - 1,
                            total,
                            start,
                            warned,
                        }
                    }
                }
            }
            Phase::Grounded { left } => {
                // Dazed on the ground: circling motes mark the opening.
                if left % 3 == 0
                    && let Some(eyes) = cx.eyes()
                {
                    let ring = shape::ring(
                        shape::up(eyes, 0.3 * self.k),
                        0.9 * self.k,
                        8,
                        left as f64 * 0.3,
                    );
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::tinted(Pt::Effect, TEAR).sized(1.6),
                        &ring,
                        Tier::Show,
                    );
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Cloud).spread(1.6 * self.k, 0.2, 1.6 * self.k).speed(0.01).count(2),
                        shape::up(eyes, -1.0 * self.k),
                        Tier::Ambient,
                    );
                }
                if left <= 1 {
                    Phase::Done
                } else {
                    Phase::Grounded { left: left - 1 }
                }
            }
            Phase::Settle { left } => {
                if left % 3 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Soul).spread(0.6, 0.3, 0.6).count(3),
                        shape::up(self.center, 0.7),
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
