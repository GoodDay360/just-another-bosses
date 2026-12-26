//! Cauldron Hex — **The Brew**, the Matriarch's signature.
//!
//! She plants her cauldron and channels a brew: violet light climbs from it while a mark tracks
//! her prey and turns acid green just before the flask lands. Any damage to her during the channel
//! spoils the brew — the cauldron bursts into harmless steam, no curse lands, and she reels for a
//! moment (the opening). If the channel finishes, the flask arcs to the marked ring and bursts:
//! soul damage and a hex (poison, slowness, weakness) that milk lifts.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Shockwave};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::{danger, flask_prop, hex, landing, mark_points, LOCK, NAME, VIOLET};

pub const CONFIG: &str = "\
[cauldron_hex]
# The Brew: she channels this long (spoiled by any damage to her meanwhile). Below half health
# she channels faster.
channel_seconds = 2.0
# Seconds the flask is in the air once the channel completes.
flight_seconds = 0.6
# The landing ring (exact hitbox), the soul damage at its centre, and the share kept at the rim.
radius = 5.2
damage = 11.0
edge_share = 0.4
# Seconds the hex lasts: poison, slowness and weakness. Milk clears it.
curse_seconds = 6.0
";

const OPEN: Score = &[
    hit(0, "entity.witch.ambient", 0.55, 3.5),
    hit(0, "block.brewing_stand.brew", 0.55, 3.5),
    roll(6, "block.brewing_stand.brew", 0.5, 2.8, 6, 6, 0.05),
];
const SPOIL: Score = &[
    hit(0, "block.brewing_stand.brew", 0.5, 4.0),
    hit(1, "entity.generic.extinguish_fire", 0.55, 3.5),
    hit(2, "block.glass.break", 0.7, 2.5),
    hit(5, "entity.witch.ambient", 0.5, 3.0),
];
const LAUNCH: Score = &[
    hit(0, "entity.witch.throw", 0.55, 3.5),
    hit(0, "item.bottle.fill", 0.7, 2.5),
];
const CURSE: Score = &[
    hit(0, "entity.splash_potion.break", 0.5, 4.5),
    hit(2, "entity.witch.ambient", 0.55, 3.5),
    roll(4, "block.brewing_stand.brew", 0.5, 2.5, 4, 4, -0.04),
];

const HEX_BLAST: Blast = Blast {
    radius: 3.0,
    centre: "minecraft:witch",
    scatter: &[
        ("minecraft:witch", 3),
        ("minecraft:splash", 2),
        ("minecraft:large_smoke", 1),
    ],
    sound: "minecraft:entity.splash_potion.break",
};

#[derive(Clone, Copy)]
struct Settings {
    radius: f64,
    damage: f32,
    edge: f32,
    channel: i32,
    flight: i32,
    curse: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let seconds = |key: &str, default: f64| -> i32 {
            (v.ranged(key, default, 0.1, 30.0) * 20.0).round() as i32
        };
        let channel = seconds("cauldron_hex.channel_seconds", 2.0);
        Self {
            radius: v.ranged("cauldron_hex.radius", 5.2, 1.5, 12.0),
            damage: v.ranged("cauldron_hex.damage", 11.0, 0.0, 1000.0) as f32,
            edge: v.ranged("cauldron_hex.edge_share", 0.4, 0.0, 1.0) as f32,
            channel: if enraged { (channel as f64 * 0.78).round() as i32 } else { channel },
            flight: seconds("cauldron_hex.flight_seconds", 0.6).max(4),
            curse: seconds("cauldron_hex.curse_seconds", 6.0),
        }
    }
}

#[derive(Clone, Copy)]
enum Phase {
    /// Channeling the brew: `left` ticks to the launch (its mark shows `left + flight` to impact).
    Channel { left: i32, total: i32, start_health: f32 },
    /// The flask is in the air.
    Flight { left: i32, from: P },
    /// The brew was spoiled: she reels, dizzy.
    Spoil { left: i32 },
    /// The flask has burst; a breath to settle.
    Settle { left: i32 },
    Done,
}

pub struct Brew {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    radius: f64,
    /// The landing spot (tracks the target until locked).
    at: P,
    /// Where the cauldron was planted (also where the flask launches from).
    cauldron_at: P,
    mark_total: i32,
    warned: bool,
    phase: Phase,
    cauldron: Option<Prop>,
    flask: Option<Prop>,
    sound: Vec<(P, Playing)>,
}

impl Brew {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: u32, enraged: bool, k: f64) -> Option<Self> {
        let settings = Settings::load(enraged);
        let feet = cx.position()?;
        let aim = cx.aim_at(Some(focus), 60.0)?;
        let at = landing(cx, aim);
        let radius = settings.radius * k;
        // A jittered channel, sometimes held longer to catch an early interrupt.
        let total = tell::windup(rng, (settings.channel - 8).max(10), 9, 0.3).max(LOCK + 4);
        let dir = shape::flat_dir(feet, aim);
        let ahead = shape::ahead(feet, dir, 0.85 * k);
        let cauldron_at = cx.ground_below(shape::up(ahead, 0.8), 2.0, 6.0).unwrap_or(feet);
        let cauldron = Prop::spawn(
            cx.host,
            cx.dimension,
            Body::Block("minecraft:cauldron"),
            cauldron_at,
            [0.0, 0.0],
            Pose::block([1.0 * k as f32, 1.0, 1.0 * k as f32]),
            Style::glowing(VIOLET as i32).glide(2),
        );
        let start_health = cx.living.health(&*cx.host).unwrap_or(0.0);
        Some(Self {
            settings,
            focus: Some(focus),
            k,
            radius,
            at,
            cauldron_at,
            mark_total: total + settings.flight,
            warned: false,
            phase: Phase::Channel {
                left: total,
                total,
                start_health,
            },
            cauldron,
            flask: None,
            sound: vec![(shape::up(cauldron_at, 1.1), Playing::new(OPEN))],
        })
    }

    fn spoil(&mut self, cx: &mut Ctx<'_>) {
        let at = shape::up(self.cauldron_at, 1.0);
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::LargeSmoke).spread(0.7, 0.5, 0.7).speed(0.05).count(30),
            at,
            Tier::Show,
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Splash).spread(0.6, 0.4, 0.6).speed(0.1).count(20),
            at,
            Tier::Show,
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::tinted(Pt::Effect, VIOLET).spread(0.5, 0.5, 0.5).count(10),
            at,
            Tier::Show,
        );
        if let Some(prop) = self.cauldron.take() {
            prop.remove(cx.host);
        }
        self.sound.push((at, Playing::new(SPOIL)));
        self.phase = Phase::Spoil { left: 26 };
    }

    fn launch(&mut self, cx: &mut Ctx<'_>) {
        let from = shape::up(self.cauldron_at, 1.0);
        if let Some(prop) = self.cauldron.take() {
            prop.remove(cx.host);
        }
        let scale = (1.15 * self.k) as f32;
        self.flask = flask_prop(cx, from, scale);
        self.sound.push((from, Playing::new(LAUNCH)));
        // A curl of brew as the flask leaves the cauldron.
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Witch).spread(0.3, 0.3, 0.3).count(12),
            from,
            Tier::Show,
        );
        self.phase = Phase::Flight {
            left: self.settings.flight,
            from,
        };
    }

    fn burst(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let at = self.at;
        let radius = self.radius;
        let blow = Blow::new(self.settings.damage, Kind::Soul).push(0.5, 0.4);
        let struck = strike::disc(cx, at, radius, 3.2 * self.k, blow, self.settings.edge, None);
        let curse = self.settings.curse;
        hex(
            cx,
            &struck,
            &[
                ("minecraft:poison", curse, 1),
                ("minecraft:slowness", curse, 0),
                ("minecraft:weakness", curse, 0),
            ],
        );
        impact::blast(
            cx.host,
            cx.level,
            Some(cx.entity),
            shape::up(at, 0.4),
            &HEX_BLAST,
            Tier::Show,
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Witch).spread(radius * 0.45, 0.4, radius * 0.45).speed(0.08).count(30),
            shape::up(at, 0.5),
            Tier::Show,
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(at, radius + 2.0, 12, Look::dust(VIOLET, 1.8))
                .trail(Look::of(Pt::Witch)),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(
                at,
                4.2 * self.k,
                0.6 * self.k,
                5,
                6,
                Look::of(Pt::Witch).spread(0.15, 0.35, 0.15),
            ),
        );
        let _ = rng;
        self.sound.push((shape::up(at, 0.8), Playing::new(CURSE)));
        self.phase = Phase::Settle { left: 8 };
    }
}

impl Attack for Brew {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Channel {
                left,
                total,
                start_health,
            } => {
                // Any damage to her spoils the brew at once.
                let health = cx.living.health(&*cx.host).unwrap_or(start_health);
                if health < start_health - 0.001 {
                    self.spoil(cx);
                    self.phase
                } else {
                    let flight = self.settings.flight;
                    let to_impact = left + flight;
                    // The mark follows until locked, then stays where it is drawn.
                    if to_impact > LOCK
                        && let Some(aim) = cx.aim_at(self.focus, 70.0)
                    {
                        self.at = landing(cx, aim);
                    }
                    let points = mark_points(self.at, self.radius, to_impact, self.mark_total);
                    danger(cx, &points, to_impact);
                    // The cauldron boils over, its fumes climbing with the channel.
                    let rise = 1.0 - left as f64 / total.max(1) as f64;
                    let rim = shape::up(self.cauldron_at, 1.05);
                    if left % 3 == 0 {
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::Witch)
                                .spread(0.25 * self.k, 0.1, 0.25 * self.k)
                                .speed(0.04)
                                .count(2),
                            rim,
                            Tier::Ambient,
                        );
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::dust(VIOLET, 1.4)
                                .spread(0.3 * self.k, 0.25, 0.3 * self.k)
                                .speed(0.03)
                                .count(2),
                            shape::up(rim, 0.4 + 1.6 * rise * self.k),
                            Tier::Ambient,
                        );
                    }
                    // While the brew channels undisturbed she sips it: a small heal at the
                    // cauldron every half second. Interrupting her stops it too.
                    if left % 10 == 0 {
                        super::brew_heal(cx, (1.4 * self.k) as f32);
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::Totem)
                                .spread(0.3 * self.k, 0.3, 0.3 * self.k)
                                .speed(0.04)
                                .count(4),
                            rim,
                            Tier::Show,
                        );
                    }
                    if !self.warned && to_impact <= LOCK {
                        self.warned = true;
                        sound::play(
                            cx.host,
                            cx.level,
                            "block.brewing_stand.brew",
                            rim,
                            1.6,
                            1.7,
                            Tier::Danger,
                        );
                    }
                    if left <= 1 {
                        self.launch(cx);
                        self.phase
                    } else {
                        Phase::Channel {
                            left: left - 1,
                            total,
                            start_health,
                        }
                    }
                }
            }
            Phase::Flight { left, from } => {
                // The flask keeps homing on the marked spot until the mark locks, then commits.
                if left > LOCK
                    && let Some(aim) = cx.aim_at(self.focus, 70.0)
                {
                    self.at = landing(cx, aim);
                }
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.brewing_stand.brew",
                        shape::up(self.cauldron_at, 1.1),
                        1.6,
                        1.7,
                        Tier::Danger,
                    );
                }
                let total = self.settings.flight.max(1);
                let progress = 1.0 - (left - 1).max(0) as f64 / total as f64;
                let mut at = shape::lerp(from, shape::up(self.at, 0.25), progress);
                at[1] += (progress * std::f64::consts::PI).sin() * 2.4 * self.k;
                if let Some(prop) = &self.flask {
                    prop.glide(cx.host, at, None);
                }
                if left % 2 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Witch).spread(0.12, 0.12, 0.12).count(2),
                        at,
                        Tier::Show,
                    );
                }
                // The mark stays drawn under the flying flask; it locks for the last `LOCK` ticks.
                let points = mark_points(self.at, self.radius, left, self.mark_total);
                danger(cx, &points, left);
                if left <= 1 {
                    if let Some(prop) = self.flask.take() {
                        prop.remove(cx.host);
                    }
                    self.burst(cx, rng);
                    self.phase
                } else {
                    Phase::Flight { left: left - 1, from }
                }
            }
            Phase::Spoil { left } => {
                if left % 3 == 0
                    && let Some(eyes) = cx.eyes()
                {
                    // Dizzy motes reeling around her head.
                    let t = left as f64 * 0.35;
                    let ring = shape::ring(shape::up(eyes, 0.25 * self.k), 0.55 * self.k, 6, t);
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::tinted(Pt::Effect, VIOLET).sized(1.4),
                        &ring,
                        Tier::Show,
                    );
                }
                if left <= 1 {
                    Phase::Done
                } else {
                    Phase::Spoil { left: left - 1 }
                }
            }
            Phase::Settle { left } => {
                // A few fumes drift where the curse landed.
                if left % 2 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Witch).spread(0.4, 0.2, 0.4).count(2),
                        shape::up(self.at, 0.6),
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
        self.sound.retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
        if matches!(self.phase, Phase::Done) {
            Progress::Done
        } else {
            Progress::Running
        }
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(prop) = self.cauldron.take() {
            prop.remove(host);
        }
        if let Some(prop) = self.flask.take() {
            prop.remove(host);
        }
    }
}
