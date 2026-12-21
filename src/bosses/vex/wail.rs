//! Wail: the Vex stops and winds up for a scream — and for that moment it is **solid** (the
//! golden glint: the swing window). Hit it during the wind-up and the scream is broken
//! harmlessly (it staggers and the move is over). Leave it alone and it wails: three widening
//! rings of soul-scream are drawn around it (each a band, amber when it is about to burst) and
//! burst one after another from the inside out, a beat apart: 7 soul each. The safe places are
//! the gaps between the rings and the ground beyond the last one. Below half health a fourth
//! ring is added.
use mod_api::ServerHost;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::{danger, ground_at, score, set_solid, solid, BLUE, LOCK, NAME, SOLID};

pub const CONFIG: &str = "\
[wail]
# A wind-up (during which the Vex is SOLID: hit it to break the scream), then widening ring
# bands burst from the inside out, stagger_ticks apart. The gaps between bands and the ground
# beyond the last are safe. Soul damage per band. Below half health one more band.
range = 32.0
inner = 2.4
spacing = 2.4
band_half = 0.65
bands = 3
bands_enraged = 4
damage = 7.0
windup_ticks = 20
stagger_ticks = 8
";

const WIND: Score = &[
    hit(0, "entity.vex.charge", 0.55, 4.5),
    hit(0, "entity.vex.ambient", 0.6, 3.0),
    roll(5, "entity.vex.ambient", 0.85, 2.8, 3, 5, 0.06),
];
const BAND: Score = &[
    hit(0, "entity.vex.attack", 0.6, 4.5),
    hit(0, "entity.vex.charge", 0.8, 3.0),
    hit(1, "block.soul_sand.break", 0.8, 2.5),
];
const BROKEN: Score = &[
    hit(0, "entity.vex.hurt", 0.9, 3.5),
    hit(0, "block.beacon.deactivate", 0.8, 3.0),
    hit(3, "entity.vex.ambient", 1.1, 2.5),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    inner: f64,
    spacing: f64,
    half: f64,
    bands: usize,
    damage: f32,
    windup: i32,
    stagger: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let key = if enraged { "wail.bands_enraged" } else { "wail.bands" };
        Self {
            range: v.ranged("wail.range", 32.0, 6.0, 48.0),
            inner: v.ranged("wail.inner", 2.4, 1.0, 8.0),
            spacing: v.ranged("wail.spacing", 2.4, 1.5, 6.0),
            half: v.ranged("wail.band_half", 0.65, 0.2, 2.0),
            bands: v.ranged(key, if enraged { 4.0 } else { 3.0 }, 1.0, 8.0) as usize,
            damage: v.ranged("wail.damage", 7.0, 0.0, 1000.0) as f32,
            windup: v.ranged("wail.windup_ticks", 20.0, LOCK as f64 + 4.0, 80.0) as i32,
            stagger: v.ranged("wail.stagger_ticks", 8.0, 4.0, 40.0) as i32,
        }
    }
}

enum Phase {
    /// Winding up: solid, the bands forming as blue outlines.
    Wind { left: i32, start: f32 },
    /// The bands burst from the inside out.
    Burst { left: i32, fired: usize, next_in: i32 },
    Settle { left: i32 },
    Done,
}

pub struct Wail {
    settings: Settings,
    k: f64,
    tangible: Arc<AtomicBool>,
    center: P,
    tick: i32,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl Wail {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        _focus: u32,
        enraged: bool,
        k: f64,
        tangible: &Arc<AtomicBool>,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let from = cx.position()?;
        let _ = settings.range;
        let center = ground_at(cx, from);
        let total = tell::windup(rng, settings.windup - 4, 6, 0.25).max(LOCK + 4);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, WIND);
        }
        set_solid(tangible, true);
        Some(Self {
            settings,
            k,
            tangible: tangible.clone(),
            center,
            tick: 0,
            phase: Phase::Wind {
                left: total,
                start: cx.living.health(&*cx.host).unwrap_or(0.0),
            },
            sound,
        })
    }

    fn band_radii(&self, i: usize) -> (f64, f64) {
        let center = (self.settings.inner + i as f64 * self.settings.spacing) * self.k;
        let half = self.settings.half * self.k;
        (center - half, center + half)
    }

    fn ring(&self, radius: f64) -> Vec<P> {
        let n = ((radius * 5.0) as usize).clamp(10, 26);
        shape::ring(shape::up(self.center, 0.12), radius, n, 0.0)
    }
}

impl Attack for Wail {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Wind { left, start } => {
                // Solid: this wind-up is the swing window. Hit it to break the scream.
                if super::struck(cx, start) {
                    set_solid(&self.tangible, false);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::LargeSmoke).spread(0.5 * self.k, 0.5 * self.k, 0.5 * self.k).speed(0.05).count(14),
                        shape::up(self.center, 0.9 * self.k),
                        Tier::Show,
                    );
                    score(&mut self.sound, shape::up(self.center, 0.8), BROKEN);
                    Phase::Settle { left: 12 }
                } else {
                    solid(cx, self.k, self.tick);
                    for i in 0..self.settings.bands {
                        let (r_in, r_out) = self.band_radii(i);
                        look::draw(
                            cx.host,
                            cx.level,
                            &Look::dust(BLUE, 1.4),
                            &self.ring(r_in),
                            Tier::Danger,
                        );
                        look::draw(
                            cx.host,
                            cx.level,
                            &Look::dust(BLUE, 1.4),
                            &self.ring(r_out),
                            Tier::Danger,
                        );
                    }
                    if left <= 1 {
                        set_solid(&self.tangible, false);
                        let tail = self.settings.stagger * (self.settings.bands as i32 - 1) + 6;
                        Phase::Burst {
                            left: tail,
                            fired: 0,
                            next_in: 0,
                        }
                    } else {
                        Phase::Wind { left: left - 1, start }
                    }
                }
            }
            Phase::Burst {
                left,
                mut fired,
                mut next_in,
            } => {
                let bands = self.settings.bands;
                if next_in > 0 {
                    next_in -= 1;
                }
                // Each unfired band is drawn with its own countdown to its burst.
                for i in fired..bands {
                    let remaining = next_in + (i - fired) as i32 * self.settings.stagger;
                    let (r_in, r_out) = self.band_radii(i);
                    danger(cx, &self.ring(r_in), remaining);
                    danger(cx, &self.ring(r_out), remaining);
                }
                if next_in <= 0 && fired < bands {
                    let (r_in, r_out) = self.band_radii(fired);
                    let blow = Blow::new(self.settings.damage, Kind::Soul).push(0.0, 0.35);
                    let _ = strike::band(cx, self.center, r_in, r_out, 3.2 * self.k, blow, None);
                    for r in [r_in, r_out] {
                        look::draw(
                            cx.host,
                            cx.level,
                            &Look::dust(SOLID, 1.8),
                            &self.ring(r),
                            Tier::Danger,
                        );
                    }
                    let mid = (r_in + r_out) * 0.5;
                    let n = ((mid * 4.0) as usize).clamp(10, 24);
                    let puffs = shape::ring(shape::up(self.center, 0.3), mid, n, self.tick as f64 * 0.1);
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Soul).spread(0.2, 0.3, 0.2).count(1),
                        &puffs,
                        Tier::Show,
                    );
                    score(&mut self.sound, shape::up(self.center, 0.8), BAND);
                    fired += 1;
                    next_in = self.settings.stagger;
                }
                if fired >= bands && left <= 1 {
                    Phase::Settle { left: 8 }
                } else {
                    Phase::Burst {
                        left: left - 1,
                        fired,
                        next_in,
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
