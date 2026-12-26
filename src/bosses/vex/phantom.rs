//! Spectral Echoes: the Vex splits its grudge into phantom copies of itself that sweep across
//! the prey along lanes crossing at its spot, while the real Vex hangs still and **solid**.
//!
//! The lanes are drawn while the real Vex turns solid (golden glint — the swing window) and
//! lock amber just before the copies cut. Any hit on the real Vex during that window shatters
//! the copies and the lanes never land: its solidity is its weak point, not just its opening.
//! If it is left alone, the copies sweep the strips (physical; a raised shield facing an arm's
//! start stops it). Below half health a third, diagonal lane joins the cross.
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::{danger, landing, score, set_solid, solid, warn_sound, BLUE, LOCK, NAME, SOLID};

pub const CONFIG: &str = "\
[spectral_echoes]
# Phantom copies sweep lanes crossing at the prey's spot while the real Vex hangs SOLID (the
# swing window). Hit it during the window to shatter the copies; otherwise the strips strike
# (physical; a shield facing an arm's start blocks). Below half health a diagonal lane joins.
range = 32.0
arm = 5.5
half_width = 1.15
damage = 10.0
arms = 2
arms_enraged = 3
prep_ticks = 10
window_ticks = 14
";

const IN: Score = &[
    hit(0, "entity.vex.charge", 0.7, 3.2),
    hit(2, "entity.enderman.teleport", 0.8, 3.5),
    roll(4, "entity.vex.ambient", 0.9, 2.6, 3, 5, 0.06),
];
const SWEEP: Score = &[
    hit(0, "entity.vex.attack", 0.65, 3.8),
    hit(0, "entity.player.attack.sweep", 0.8, 3.6),
    hit(1, "entity.vex.hurt", 0.6, 3.0),
];
const SHATTER: Score = &[
    hit(0, "entity.vex.hurt", 0.75, 4.2),
    hit(0, "block.glass.break", 0.65, 3.4),
    hit(2, "entity.vex.ambient", 0.8, 3.8),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    arm: f64,
    half: f64,
    damage: f32,
    arms: usize,
    prep: i32,
    window: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let key = if enraged { "spectral_echoes.arms_enraged" } else { "spectral_echoes.arms" };
        Self {
            range: v.ranged("spectral_echoes.range", 32.0, 6.0, 48.0),
            arm: v.ranged("spectral_echoes.arm", 5.5, 2.0, 12.0),
            half: v.ranged("spectral_echoes.half_width", 1.15, 0.3, 4.0),
            damage: v.ranged("spectral_echoes.damage", 10.0, 0.0, 1000.0) as f32,
            arms: v.ranged(key, if enraged { 3.0 } else { 2.0 }, 1.0, 4.0) as usize,
            prep: v.ranged("spectral_echoes.prep_ticks", 10.0, 2.0, 40.0) as i32,
            window: v.ranged("spectral_echoes.window_ticks", 14.0, LOCK as f64 + 2.0, 60.0) as i32,
        }
    }
}

enum Phase {
    /// The echoes gather: solid for the last `window` ticks, then the copies sweep.
    Wind { left: i32, warned: bool, opened: bool },
    Settle { left: i32 },
    Done,
}

pub struct SpectralEchoes {
    settings: Settings,
    k: f64,
    tangible: Arc<AtomicBool>,
    center: P,
    base: [f64; 2],
    start_health: f32,
    tick: i32,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl SpectralEchoes {
    pub fn start(
        cx: &mut Ctx<'_>,
        _rng: &mut Rng,
        focus: u32,
        enraged: bool,
        k: f64,
        tangible: &Arc<AtomicBool>,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let target = landing(cx, cx.aim_at(Some(focus), settings.range * 1.5)?);
        let from = cx.position()?;
        let base = shape::flat_dir(from, target);
        let total = settings.prep + settings.window;
        Some(Self {
            settings,
            k,
            tangible: tangible.clone(),
            center: target,
            base,
            start_health: cx.living.health(&*cx.host).unwrap_or(0.0),
            tick: 0,
            phase: Phase::Wind {
                left: total,
                warned: false,
                opened: false,
            },
            sound: Vec::new(),
        })
    }

    fn axis(&self, arm: usize) -> [f64; 2] {
        let angle = match arm {
            0 => 0.0,
            1 => std::f64::consts::FRAC_PI_2,
            _ => std::f64::consts::FRAC_PI_4,
        };
        shape::turn(self.base, angle)
    }

    /// The arm's start point, its direction, and its length.
    fn arm_geometry(&self, arm: usize) -> (P, [f64; 2], f64) {
        let d = self.axis(arm);
        let len = self.settings.arm * 2.0 * self.k;
        let start = shape::ahead(self.center, d, -self.settings.arm * self.k);
        (shape::up(start, 0.12), d, len)
    }

    fn draw_arms(&self, cx: &mut Ctx<'_>, left: i32, half: f64) {
        for arm in 0..self.settings.arms {
            let (start, dir, len) = self.arm_geometry(arm);
            let strip = shape::strip(start, dir, len, half, 12, 3);
            danger(cx, &strip, left);
        }
    }

    fn sweep(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        let half = self.settings.half * self.k;
        let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.5, 0.4);
        for arm in 0..self.settings.arms {
            let (start, dir, len) = self.arm_geometry(arm);
            let _ = strike::lane(cx, start, dir, len, half, 3.0 * self.k, blow, None);
            let mid = shape::ahead(start, dir, len * 0.5);
            impact::flash(cx.host, cx.level, shape::up(mid, 0.8 * self.k), SOLID, Tier::Show);
            look::puff(
                cx.host,
                cx.level,
                &Look::dust(BLUE, 1.5).spread(half, 0.3, half).count(8),
                shape::up(mid, 0.4),
                Tier::Show,
            );
            let _ = rng;
        }
        score(&mut self.sound, shape::up(self.center, 0.8 * self.k), SWEEP);
        set_solid(&self.tangible, false);
    }
}

impl Attack for SpectralEchoes {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        self.tick += 1;
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Wind { left, mut warned, mut opened } => {
                let half = self.settings.half * self.k;
                let window = self.settings.window;
                self.draw_arms(cx, left, half);
                if left <= window {
                    if !opened {
                        opened = true;
                        set_solid(&self.tangible, true);
                        if let Some(eyes) = cx.eyes() {
                            score(&mut self.sound, eyes, IN);
                        }
                    }
                    solid(cx, self.k, self.tick);
                    if !warned && left <= LOCK {
                        warned = true;
                        warn_sound(cx, "entity.vex.charge", shape::up(self.center, 0.8 * self.k), 1.7, 1.5);
                    }
                    // Struck while solid: the echoes shatter and the lanes never land.
                    if super::struck(cx, self.start_health) {
                        set_solid(&self.tangible, false);
                        score(&mut self.sound, shape::up(self.center, 0.9 * self.k), SHATTER);
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::dust(SOLID, 1.7).spread(self.settings.arm * 0.5 * self.k, 0.6, self.settings.arm * 0.5 * self.k).count(18),
                            shape::up(self.center, 0.6 * self.k),
                            Tier::Show,
                        );
                        Phase::Settle { left: 8 }
                    } else if left <= 1 {
                        self.sweep(cx, rng);
                        Phase::Settle { left: 8 }
                    } else {
                        Phase::Wind { left: left - 1, warned, opened }
                    }
                } else {
                    Phase::Wind { left: left - 1, warned, opened }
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
