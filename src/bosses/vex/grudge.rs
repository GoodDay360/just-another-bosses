//! Latched Grudge: the Vex blinks down beside its prey and a grudge **clings** to them — a small
//! ring follows the latched player and pulses for soul damage (and a slow) as it tightens, with
//! a larger ring showing the final collection. It cannot be outrun; it is broken by hitting the
//! Vex: twice during the latch (three times below half health) the Vex stops and wrenches the
//! grudge, turning **solid** (golden glint — the swing window) for a moment. Hit it during any
//! wrench and the grudge shatters, the latch ends and nothing more is collected (the golden ring
//! on the Vex flares). Let every wrench pass and the debt is collected in full at the end.
use mod_api::ServerHost;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit};
use crate::common::cine::stage::{self, Column, Shockwave};
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::{danger, hit_disc, landing, mark_points, score, set_solid, solid, AMBER, BLUE, GHOST, LOCK, NAME, SOLID};

pub const CONFIG: &str = "\
[latched_grudge]
# A grudge clings to the prey: it pulses every pulse_seconds for soul damage in pulse_radius
# (slowing), and is collected at the end for final_damage in final_radius. Break it by hitting
# the Vex during one of its wrenches: it stops, turns solid for window_ticks (a swing window)
# every window_every_ticks, windows times (one more below half health).
range = 32.0
latch_seconds = 4.0
pulse_seconds = 0.8
pulse_radius = 2.2
pulse_damage = 3.0
slow_seconds = 2.0
final_radius = 3.4
final_damage = 11.0
windows = 2
windows_enraged = 3
window_ticks = 14
window_every_ticks = 22
first_window_ticks = 18
";

const OPEN: Score = &[
    hit(0, "entity.vex.ambient", 0.7, 4.0),
    hit(0, "entity.vex.charge", 0.8, 3.0),
    hit(2, "block.soul_sand.break", 0.7, 2.5),
];
const WRENCH: Score = &[
    hit(0, "entity.vex.charge", 0.6, 4.0),
    hit(1, "entity.vex.ambient", 1.2, 3.0),
];
const RELEASED: Score = &[
    hit(0, "block.glass.break", 0.8, 3.5),
    hit(0, "entity.vex.hurt", 0.9, 3.0),
    hit(2, "block.beacon.deactivate", 0.8, 2.5),
];
const PULSE: Score = &[
    hit(0, "entity.vex.attack", 1.1, 3.5),
    hit(0, "block.soul_sand.break", 0.8, 2.5),
];
const COLLECT: Score = &[
    hit(0, "entity.vex.attack", 0.6, 4.5),
    hit(0, "entity.generic.explode", 0.55, 4.0),
    hit(2, "block.soul_sand.break", 0.5, 3.5),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    latch: i32,
    pulse_every: i32,
    pulse_radius: f64,
    pulse_damage: f32,
    slow: i32,
    final_radius: f64,
    final_damage: f32,
    windows: i32,
    window_ticks: i32,
    window_every: i32,
    first_window: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let ticks = |key: &str, default: f64| -> i32 {
            (v.ranged(key, default, 0.05, 30.0) * 20.0).round() as i32
        };
        let key = if enraged { "latched_grudge.windows_enraged" } else { "latched_grudge.windows" };
        Self {
            range: v.ranged("latched_grudge.range", 32.0, 6.0, 48.0),
            latch: ticks("latched_grudge.latch_seconds", 4.0).max(20),
            pulse_every: ticks("latched_grudge.pulse_seconds", 0.8).max(6),
            pulse_radius: v.ranged("latched_grudge.pulse_radius", 2.2, 0.6, 6.0),
            pulse_damage: v.ranged("latched_grudge.pulse_damage", 3.0, 0.0, 1000.0) as f32,
            slow: ticks("latched_grudge.slow_seconds", 2.0),
            final_radius: v.ranged("latched_grudge.final_radius", 3.4, 1.0, 8.0),
            final_damage: v.ranged("latched_grudge.final_damage", 11.0, 0.0, 1000.0) as f32,
            windows: v.ranged(key, if enraged { 3.0 } else { 2.0 }, 0.0, 6.0) as i32,
            window_ticks: v.ranged("latched_grudge.window_ticks", 14.0, LOCK as f64 + 2.0, 60.0) as i32,
            window_every: v.ranged("latched_grudge.window_every_ticks", 22.0, 10.0, 80.0) as i32,
            first_window: v.ranged("latched_grudge.first_window_ticks", 18.0, 4.0, 80.0) as i32,
        }
    }
}

enum Phase {
    Latch {
        left: i32,
        pulse_in: i32,
        next_window: i32,
        windows_left: i32,
        window_left: i32,
        window_start: f32,
    },
    Settle { left: i32 },
    Done,
}

pub struct LatchedGrudge {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    tangible: Arc<AtomicBool>,
    tick: i32,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl LatchedGrudge {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: u32,
        enraged: bool,
        k: f64,
        tangible: &Arc<AtomicBool>,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let target = landing(cx, cx.aim_at(Some(focus), settings.range * 1.5)?);
        let from = cx.position()?;
        // It blinks down beside its prey, low enough to be struck.
        let dir = shape::flat_dir(target, from);
        let side = shape::turn(dir, rng.range(1.0, 1.4) * if rng.unit() < 0.5 { 1.0 } else { -1.0 });
        let raw = shape::ahead(target, side, 2.4 * k);
        let spot = cx.ground_below(shape::up(raw, 1.0), 2.0, 6.0).unwrap_or(raw);
        cx.entity.teleport_to(cx.host, shape::up(spot, 0.35 * k), None);
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::LargeSmoke).spread(0.4 * k, 0.5 * k, 0.4 * k).speed(0.05).count(14),
            shape::up(spot, 0.8 * k),
            Tier::Show,
        );
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        // The latch lasts long enough for its last wrench to open.
        let need = settings.first_window + (settings.windows.max(1) - 1) * settings.window_every + settings.window_ticks + 6;
        let base = settings.latch + (rng.unit() * 8.0) as i32;
        let total = base.max(need);
        Some(Self {
            settings,
            focus: Some(focus),
            k,
            tangible: tangible.clone(),
            tick: 0,
            phase: Phase::Latch {
                left: total,
                pulse_in: settings.pulse_every,
                next_window: settings.first_window,
                windows_left: settings.windows,
                window_left: 0,
                window_start: 0.0,
            },
            sound,
        })
    }
}

impl Attack for LatchedGrudge {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Latch {
                left,
                mut pulse_in,
                mut next_window,
                mut windows_left,
                mut window_left,
                mut window_start,
            } => {
                let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5) else {
                    set_solid(&self.tangible, false);
                    self.phase = Phase::Settle { left: 6 };
                    self.sound
                        .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
                    return Progress::Running;
                };
                let ground = landing(cx, target);
                let in_window = window_left > 0;
                if in_window {
                    // Solid: the wrench is open. A hit breaks the grudge.
                    solid(cx, self.k, self.tick);
                    if super::struck(cx, window_start) {
                        set_solid(&self.tangible, false);
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::LargeSmoke).spread(0.6 * self.k, 0.6 * self.k, 0.6 * self.k).speed(0.06).count(18),
                            shape::up(ground, 1.0),
                            Tier::Show,
                        );
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::dust(SOLID, 1.8).spread(0.7, 0.5, 0.7).count(14),
                            shape::up(ground, 0.9),
                            Tier::Show,
                        );
                        stage::play(
                            cx.host,
                            cx.dimension,
                            Shockwave::new(shape::up(ground, 0.08), 3.0 * self.k, 8, Look::dust(AMBER, 1.7)),
                        );
                        score(&mut self.sound, shape::up(ground, 0.8), RELEASED);
                        set_solid(&self.tangible, false);
                        self.phase = Phase::Settle { left: 10 };
                        self.sound
                            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
                        return Progress::Running;
                    }
                    window_left -= 1;
                    if window_left == 0 {
                        set_solid(&self.tangible, false);
                    }
                } else if windows_left > 0 && next_window <= 0 {
                    // A wrench opens: solid from now.
                    window_left = self.settings.window_ticks;
                    windows_left -= 1;
                    next_window = self.settings.window_every;
                    window_start = cx.living.health(&*cx.host).unwrap_or(0.0);
                    set_solid(&self.tangible, true);
                    if let Some(eyes) = cx.eyes() {
                        score(&mut self.sound, eyes, WRENCH);
                    }
                }
                if !in_window && window_left == 0 {
                    next_window -= 1;
                }
                // The rings on the latched prey.
                let pulse_radius = self.settings.pulse_radius * self.k;
                let final_radius = self.settings.final_radius * self.k;
                let outer = shape::ring(shape::up(ground, 0.1), final_radius, 26, 0.0);
                look::draw(cx.host, cx.level, &Look::dust(GHOST, 1.4), &outer, Tier::Show);
                let points = mark_points(ground, pulse_radius, pulse_in.max(1), self.settings.pulse_every.max(1));
                danger(cx, &points, pulse_in.max(1));
                pulse_in -= 1;
                if left <= 1 {
                    // Collection: the grudge is paid in full.
                    set_solid(&self.tangible, false);
                    let blow = Blow::new(self.settings.final_damage, Kind::Soul).push(0.4, 0.35);
                    let _ = hit_disc(cx, ground, final_radius, 3.2 * self.k, ground, blow, 0.4);
                    impact::flash(cx.host, cx.level, shape::up(ground, 0.9), AMBER, Tier::Show);
                    impact::blast(
                        cx.host,
                        cx.level,
                        Some(cx.entity),
                        shape::up(ground, 0.4),
                        &impact::Blast {
                            radius: 2.8,
                            centre: "minecraft:explosion",
                            scatter: &[
                                ("minecraft:soul", 3),
                                ("minecraft:large_smoke", 2),
                                ("minecraft:crit", 1),
                            ],
                            sound: "minecraft:entity.vex.attack",
                        },
                        Tier::Show,
                    );
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Shockwave::new(shape::up(ground, 0.08), final_radius + 1.6, 9, Look::dust(BLUE, 1.7))
                            .trail(Look::of(Pt::Soul)),
                    );
                    stage::play(
                        cx.host,
                        cx.dimension,
                        Column::new(
                            shape::up(ground, 0.05),
                            4.5 * self.k,
                            0.5 * self.k,
                            4,
                            6,
                            Look::of(Pt::Soul).spread(0.15, 0.35, 0.15),
                        ),
                    );
                    score(&mut self.sound, shape::up(ground, 0.6), COLLECT);
                    Phase::Settle { left: 10 }
                } else if pulse_in <= 0 {
                    // A pulse of the grudge.
                    pulse_in = self.settings.pulse_every;
                    let blow = Blow::new(self.settings.pulse_damage, Kind::Soul).push(0.0, 0.15);
                    let struck = hit_disc(cx, ground, pulse_radius, 3.0 * self.k, ground, blow, 0.8);
                    super::apply_slow(cx, &struck, self.settings.slow);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::tinted(Pt::EnchantedHit, BLUE).spread(pulse_radius * 0.5, 0.3, pulse_radius * 0.5).count(10),
                        shape::up(ground, 0.6),
                        Tier::Show,
                    );
                    score(&mut self.sound, shape::up(ground, 0.6), PULSE);
                    Phase::Latch {
                        left: left - 1,
                        pulse_in,
                        next_window,
                        windows_left,
                        window_left,
                        window_start,
                    }
                } else {
                    Phase::Latch {
                        left: left - 1,
                        pulse_in,
                        next_window,
                        windows_left,
                        window_left,
                        window_start,
                    }
                }
            }
            Phase::Settle { left } => {
                if left % 3 == 0
                    && let Some(eyes) = cx.eyes()
                {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::LargeSmoke).spread(0.3 * self.k, 0.2 * self.k, 0.3 * self.k).count(1),
                        eyes,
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

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {
        set_solid(&self.tangible, false);
    }
}
