//! Totem Leap: the Evoker hurls its totem in an arc onto a marked circle on the ground. The mark
//! follows its prey while jade and turns bone-white ten ticks before the totem comes down; when
//! it lands the Evoker blinks to the totem and the impact bursts as fangs burst (physical: a
//! shield facing the landing ring blocks it). It lands in your face — the long opening after is
//! the point. Below half health it leaps twice, the second after a short beat.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact::{self, Blast};
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::Prop;
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit};
use crate::common::cine::stage::{self, Column, Shockwave, Spikes};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::{danger, hit_disc, landing, mark_points, score, totem_prop, FANG_BLAST, LOCK, NAME};

pub const CONFIG: &str = "\
[totem_leap]
# The totem is thrown in an arc to a marked circle; the Evoker blinks to it and slams. Physical
# (a raised shield facing the landing ring blocks it). Below half health it leaps twice.
range = 28.0
radius = 3.4
damage = 13.0
edge_share = 0.45
flight_seconds = 0.9
";

const OPEN: Score = &[
    hit(0, "entity.evoker.prepare_summon", 0.55, 4.0),
    hit(0, "item.trident.throw", 0.65, 3.0),
    hit(3, "item.totem.use", 0.75, 2.5),
];
const SLAM: Score = &[
    hit(0, "item.mace.smash_ground", 0.55, 4.0),
    hit(0, "entity.evoker.cast_spell", 0.5, 3.5),
    hit(1, "block.anvil.land", 0.55, 2.5),
    hit(2, "block.bone_block.break", 0.65, 2.5),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    radius: f64,
    damage: f32,
    edge: f32,
    flight: i32,
    leaps: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let flight = (v.ranged("totem_leap.flight_seconds", 0.9, 0.2, 5.0) * 20.0).round() as i32;
        Self {
            range: v.ranged("totem_leap.range", 28.0, 6.0, 64.0),
            radius: v.ranged("totem_leap.radius", 3.4, 1.5, 10.0),
            damage: v.ranged("totem_leap.damage", 13.0, 0.0, 1000.0) as f32,
            edge: v.ranged("totem_leap.edge_share", 0.45, 0.0, 1.0) as f32,
            flight: flight.max(LOCK + 4),
            leaps: if enraged { 2 } else { 1 },
        }
    }
}

#[derive(Clone, Copy)]
enum Phase {
    /// A totem is in the air: `left` ticks to the slam.
    Aim { left: i32, total: i32, from: P, warned: bool },
    /// A short beat before the second leap.
    Beat { left: i32 },
    Done,
}

pub struct TotemLeap {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    leaps_left: i32,
    at: P,
    prop: Option<Prop>,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl TotemLeap {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        cx.aim_at(focus, settings.range * 1.5)?;
        let mut me = Self {
            settings,
            focus,
            k,
            leaps_left: settings.leaps,
            at: cx.position()?,
            prop: None,
            phase: Phase::Done,
            sound: Vec::new(),
        };
        me.begin(cx, rng, settings.flight)?;
        Some(me)
    }

    fn begin(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, flight: i32) -> Option<()> {
        let target = cx.aim_at(self.focus, self.settings.range * 1.5)?;
        self.at = landing(cx, target);
        let eyes = cx.eyes()?;
        let dir = shape::flat_dir(eyes, self.at);
        let hand = shape::ahead(shape::up(eyes, -0.2 * self.k), dir, 0.6 * self.k);
        self.prop = totem_prop(cx, hand, (1.1 * self.k) as f32, false);
        let total = tell::windup(rng, flight - 2, 6, 0.25).max(LOCK + 4);
        self.phase = Phase::Aim {
            left: total,
            total,
            from: hand,
            warned: false,
        };
        score(&mut self.sound, eyes, OPEN);
        Some(())
    }

    fn slam(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) {
        if let Some(prop) = self.prop.take() {
            prop.remove(cx.host);
        }
        let at = self.at;
        let radius = self.settings.radius * self.k;
        // The Evoker blinks to the totem.
        cx.entity.teleport_to(cx.host, shape::up(at, 0.1), None);
        let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.9, 0.5);
        let _ = hit_disc(cx, at, radius, 3.2 * self.k, at, blow, self.settings.edge);
        // A crown of fangs around the rim.
        let n = 8;
        let fangs: Vec<P> = (0..n)
            .map(|i| {
                let a = i as f64 / n as f64 * std::f64::consts::TAU + 0.3;
                [
                    at[0] + radius * 0.72 * a.cos(),
                    at[1],
                    at[2] + radius * 0.72 * a.sin(),
                ]
            })
            .collect();
        Spikes::erupt(
            cx.host,
            cx.dimension,
            "minecraft:bone_block",
            &fangs,
            (2.6 * self.k) as f32,
            (1.1 * self.k) as f32,
            3,
            8,
            10,
            rng,
        );
        impact::flash(cx.host, cx.level, shape::up(at, 1.0), 0xFFF2C2, Tier::Show);
        impact::blast(
            cx.host,
            cx.level,
            Some(cx.entity),
            shape::up(at, 0.5),
            &Blast {
                radius: (3.4 * self.k) as f32,
                ..FANG_BLAST
            },
            Tier::Show,
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(shape::up(at, 0.08), radius + 2.0, 10, Look::dust(super::JADE, 1.8))
                .trail(Look::of(Pt::Enchant)),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(
                shape::up(at, 0.05),
                4.0 * self.k,
                0.5 * self.k,
                4,
                6,
                Look::of(Pt::Enchant).spread(0.15, 0.35, 0.15),
            ),
        );
        score(&mut self.sound, shape::up(at, 0.6), SLAM);
        self.leaps_left -= 1;
        self.phase = if self.leaps_left > 0 {
            Phase::Beat { left: 10 }
        } else {
            Phase::Done
        };
    }
}

impl Attack for TotemLeap {
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Aim {
                left,
                total,
                from,
                mut warned,
            } => {
                // The mark follows while jade, then is fixed; the totem homes with it.
                if left > LOCK
                    && let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5)
                {
                    self.at = landing(cx, target);
                }
                let radius = self.settings.radius * self.k;
                let points = mark_points(self.at, radius, left, total);
                danger(cx, &points, left);
                let progress = 1.0 - (left - 1).max(0) as f64 / total.max(1) as f64;
                let mut pos = shape::lerp(from, shape::up(self.at, 0.4), progress);
                pos[1] += (progress * std::f64::consts::PI).sin() * 3.2 * self.k;
                if let Some(prop) = &self.prop {
                    prop.glide(cx.host, pos, None);
                }
                if left % 2 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::dust(super::JADE, 1.4).spread(0.15, 0.15, 0.15).count(1),
                        pos,
                        Tier::Ambient,
                    );
                }
                if !warned && left <= LOCK {
                    warned = true;
                    sound::play(
                        cx.host,
                        cx.level,
                        "entity.evoker.cast_spell",
                        shape::up(self.at, 0.8),
                        1.6,
                        1.5,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    self.slam(cx, rng);
                    self.phase
                } else {
                    Phase::Aim {
                        left: left - 1,
                        total,
                        from,
                        warned,
                    }
                }
            }
            Phase::Beat { left } => {
                if left % 3 == 0
                    && let Some(eyes) = cx.eyes()
                {
                    let ring = shape::ring(shape::up(eyes, 0.3), 0.6 * self.k, 8, left as f64 * 0.3);
                    look::draw(
                        cx.host,
                        cx.level,
                        &Look::dust(super::JADE, 1.5),
                        &ring,
                        Tier::Ambient,
                    );
                }
                if left <= 1 {
                    // The second leap is quicker.
                    let _ = self.begin(cx, rng, self.settings.flight - 4);
                    self.phase
                } else {
                    Phase::Beat { left: left - 1 }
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
        if let Some(prop) = self.prop.take() {
            prop.remove(host);
        }
    }
}
