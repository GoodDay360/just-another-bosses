//! Hall Curse — the Ancient Guardian's signature: **Curse Pylons**.
//!
//! It plants three prismarine pylons in a ring around itself (each a glowing column with a
//! strikeable hitbox) and channels the Hall Curse: while any pylon stands, everyone in the hall is
//! refreshed with **Darkness** and **Mining Fatigue** every second, and threads of curse-light run
//! from every standing pylon to the Elder. **The curse lifts only when all the pylons are broken**:
//! smash the last one during the channel and the curse ends at once, the Elder reels dazed for a
//! long opening, and nothing more is cast. If the channel runs its full length with a pylon still
//! standing, the remaining pylons shatter as the curse burns out.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Shockwave, Vortex};
use crate::common::config;
use crate::common::rng::Rng;

use super::{apply_effect, ground_at, pylons, score, ABYSS, CURSE, NAME};

pub const CONFIG: &str = "\
[hall_curse]
# Plants prismarine pylons in a ring around the Elder and channels the curse: while any pylon
# stands, players in the hall get darkness and mining fatigue. Break every pylon during the
# channel and the curse lifts at once, the Elder reels (broken_seconds) and the move ends.
range = 40.0
pylons = 3
pylon_ring = 7.5
plant_ticks = 18
channel_seconds = 6.5
hall_radius = 34.0
curse_darkness_seconds = 3.5
curse_fatigue_seconds = 2.5
broken_seconds = 2.0
";

const OPEN: Score = &[
    hit(0, "entity.elder_guardian.curse", 0.55, 4.5),
    hit(0, "block.conduit.activate", 0.6, 3.5),
    roll(4, "block.bubble_column.upwards_inside", 0.6, 3.0, 3, 6, 0.05),
];
const PULSE: Score = &[
    hit(0, "entity.elder_guardian.ambient", 0.7, 3.5),
    hit(0, "block.conduit.ambient", 0.8, 3.0),
];
const LIFT: Score = &[
    hit(0, "block.beacon.deactivate", 0.7, 4.5),
    hit(0, "entity.elder_guardian.hurt", 0.6, 4.0),
    hit(2, "block.glass.break", 0.7, 3.5),
];
const FADE: Score = &[
    hit(0, "entity.elder_guardian.curse", 0.7, 3.5),
    hit(0, "block.conduit.deactivate", 0.7, 3.0),
    roll(2, "block.bubble_column.upwards_inside", 0.7, 3.0, 3, 5, 0.06),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    count: usize,
    ring: f64,
    plant: i32,
    channel: i32,
    hall: f64,
    dark: i32,
    fatigue: i32,
    broken: i32,
}

impl Settings {
    fn load(_enraged: bool) -> Self {
        let v = config::current(NAME);
        let ticks = |key: &str, default: f64| -> i32 {
            (v.ranged(key, default, 0.1, 60.0) * 20.0).round() as i32
        };
        Self {
            range: v.ranged("hall_curse.range", 40.0, 8.0, 64.0),
            count: v.ranged("hall_curse.pylons", 3.0, 1.0, 6.0) as usize,
            ring: v.ranged("hall_curse.pylon_ring", 7.5, 2.0, 16.0),
            plant: ticks("hall_curse.plant_ticks", 18.0 / 20.0).max(4),
            channel: ticks("hall_curse.channel_seconds", 6.5).max(20),
            hall: v.ranged("hall_curse.hall_radius", 34.0, 8.0, 64.0),
            dark: ticks("hall_curse.curse_darkness_seconds", 3.5),
            fatigue: ticks("hall_curse.curse_fatigue_seconds", 2.5),
            broken: ticks("hall_curse.broken_seconds", 2.0),
        }
    }
}

enum Phase {
    Plant { left: i32, spots: Vec<P>, planted: bool },
    Channel { left: i32, total: i32, pulse_in: i32 },
    Broken { left: i32, total: i32 },
    Fade { left: i32 },
    Done,
}

pub struct HallCurse {
    settings: Settings,
    boss: u32,
    k: f64,
    tick: i32,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl HallCurse {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        cx.aim_at(focus, settings.range * 1.5)?;
        let from = cx.position()?;
        let center = ground_at(cx, from);
        let base = rng.range(0.0, std::f64::consts::TAU);
        let n = settings.count.max(1);
        let ring = settings.ring * k;
        let mut spots = Vec::new();
        for i in 0..n {
            let a = base + i as f64 / n as f64 * std::f64::consts::TAU;
            let raw = [
                center[0] + ring * a.cos(),
                center[1],
                center[2] + ring * a.sin(),
            ];
            let spot = cx
                .ground_below(shape::up(raw, 1.5), 2.5, 8.0)
                .unwrap_or(raw);
            spots.push(spot);
        }
        Some(Self {
            settings,
            boss: cx.entity.id(),
            k,
            tick: 0,
            phase: Phase::Plant {
                left: settings.plant,
                spots,
                planted: false,
            },
            sound: Vec::new(),
        })
    }

    fn plant_all(&mut self, cx: &mut Ctx<'_>, spots: &[P]) {
        for spot in spots {
            pylons::plant(cx, *spot);
            impact::flash(cx.host, cx.level, shape::up(*spot, 1.2), CURSE, Tier::Show);
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::Bubble).spread(0.4, 0.5, 0.4).count(10),
                shape::up(*spot, 1.2),
                Tier::Show,
            );
        }
        if let Some(eyes) = cx.eyes() {
            score(&mut self.sound, eyes, OPEN);
        }
        let feet = cx.position().unwrap_or([0.0; 3]);
        stage::play(
            cx.host,
            cx.dimension,
            Vortex {
                center: feet,
                radius: self.settings.ring * self.k,
                height: 4.0 * self.k,
                ticks: self.settings.plant + 8,
                arms: 6,
                inward: false,
                look: Look::dust(CURSE, 1.4),
                t: 0,
            },
        );
    }
}

impl Attack for HallCurse {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Plant {
                left,
                spots,
                planted,
            } => {
                if !planted {
                    self.plant_all(cx, &spots);
                }
                // Show the rising pylon spots while they settle.
                for spot in &spots {
                    let ring = shape::ring(shape::up(*spot, 0.12), 0.8 * self.k, 12, self.tick as f64 * 0.1);
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::dust(CURSE, 1.4),
                        &ring,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    let total = self.settings.channel;
                    Phase::Channel {
                        left: total,
                        total,
                        pulse_in: 4,
                    }
                } else {
                    Phase::Plant {
                        left: left - 1,
                        spots,
                        planted: true,
                    }
                }
            }
            Phase::Channel {
                left,
                total,
                mut pulse_in,
            } => {
                let live = pylons::positions(self.boss);
                if live.is_empty() {
                    // The last pylon fell: the curse lifts and the Elder reels.
                    if let Some(eyes) = cx.eyes() {
                        score(&mut self.sound, eyes, LIFT);
                    }
                    let feet = cx.position().unwrap_or([0.0; 3]);
                    let ground = ground_at(cx, feet);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::LargeSmoke).spread(1.0 * self.k, 0.8 * self.k, 1.0 * self.k).speed(0.05).count(26),
                        shape::up(feet, 1.0),
                        Tier::Show,
                    );
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::dust(ABYSS, 1.8).spread(1.0 * self.k, 0.8 * self.k, 1.0 * self.k).count(18),
                        shape::up(feet, 1.0),
                        Tier::Show,
                    );
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Shockwave::new(
                            shape::up(ground, 0.08),
                            7.0 * self.k,
                            12,
                            Look::dust(ABYSS, 1.8),
                        )
                        .trail(Look::of(Pt::Bubble)),
                    );
                    let broken = self.settings.broken;
                    Phase::Broken {
                        left: broken,
                        total: broken,
                    }
                } else {
                    // Threads of curse-light from each standing pylon to the Elder.
                    if self.tick % 2 == 0
                        && let Some(eyes) = cx.eyes()
                    {
                        for spot in &live {
                            let line = shape::line(shape::up(*spot, 3.0), eyes, 10);
                            look::draw(
                                cx.host,
                                cx.level,
                                &Look::dust(CURSE, 1.35),
                                &line,
                                Tier::Show,
                            );
                        }
                    }
                    pulse_in -= 1;
                    if pulse_in <= 0 {
                        pulse_in = 20;
                        let players = cx.fighter_entities(self.settings.hall);
                        apply_effect(cx, &players, "minecraft:darkness", self.settings.dark, 0);
                        apply_effect(cx, &players, "minecraft:mining_fatigue", self.settings.fatigue, 0);
                        // While the pylons feed the curse, the Elder drinks from them: every
                        // second the curse stands heals him 1.5% of his health per pylon (up to
                        // three). Smashing the pylons stops the healing too.
                        let max = cx.living.max_health(&*cx.host).unwrap_or(20.0);
                        cx.living
                            .heal(cx.host, max * 0.015 * live.len().min(3) as f32);
                        if let Some(feet) = cx.position() {
                            look::puff(
                                cx.host,
                                cx.level,
                                &Look::of(Pt::Totem).spread(0.5 * self.k, 0.6, 0.5 * self.k).count(6),
                                shape::up(feet, 1.2),
                                Tier::Show,
                            );
                        }
                        if let Some(feet) = cx.position() {
                            let ring = shape::ring(shape::up(feet, 0.3), 2.4 * self.k, 16, self.tick as f64 * 0.1);
                            look::draw(
                                cx.host,
                                cx.level,
                                &Look::dust(CURSE, 1.7),
                                &ring,
                                Tier::Show,
                            );
                            look::puff(
                                cx.host,
                                cx.level,
                                &Look::of(Pt::ReversePortal).spread(1.0 * self.k, 0.5, 1.0 * self.k).count(10),
                                shape::up(feet, 1.4 * self.k),
                                Tier::Show,
                            );
                            score(&mut self.sound, shape::up(feet, 1.4), PULSE);
                        }
                    }
                    if left <= 1 {
                        // The channel ran its length: the remaining pylons shatter as the curse
                        // burns out.
                        pylons::shatter_all(cx, self.boss);
                        if let Some(eyes) = cx.eyes() {
                            score(&mut self.sound, eyes, FADE);
                        }
                        Phase::Fade { left: 18 }
                    } else {
                        Phase::Channel {
                            left: left - 1,
                            total,
                            pulse_in,
                        }
                    }
                }
            }
            Phase::Broken { left, total } => {
                // Dazed: the opening after the curse breaks.
                if left % 3 == 0
                    && let Some(eyes) = cx.eyes()
                {
                    let t = left as f64 * 0.3;
                    let ring = shape::ring(shape::up(eyes, 0.4), 1.3 * self.k, 8, t);
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::tinted(Pt::Effect, CURSE).sized(1.6),
                        &ring,
                        Tier::Show,
                    );
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Bubble).spread(0.6 * self.k, 0.4 * self.k, 0.6 * self.k).count(2),
                        shape::up(eyes, -0.6),
                        Tier::Ambient,
                    );
                }
                let _ = total;
                if left <= 1 {
                    Phase::Done
                } else {
                    Phase::Broken { left: left - 1, total }
                }
            }
            Phase::Fade { left } => {
                if left % 4 == 0
                    && let Some(feet) = cx.position()
                {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::LargeSmoke).spread(0.6 * self.k, 0.4 * self.k, 0.6 * self.k).count(2),
                        shape::up(feet, 1.2 * self.k),
                        Tier::Ambient,
                    );
                }
                if left <= 1 {
                    Phase::Done
                } else {
                    Phase::Fade { left: left - 1 }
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
        // Pylons belong to the Presence's registry, but a cut-off Hall Curse leaves none behind.
        pylons::clear_boss(host, self.boss);
    }
}
