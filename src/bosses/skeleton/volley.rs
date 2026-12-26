//! Stuck Arrow Volley: the Bonewright looses a fan of arrows at marked spots around its target.
//!
//! The marks' centres track the target until they lock (cold steel-grey, then moonlit white for
//! the last ticks). Arrows fall from above; whoever stands in a marked circle takes one physical
//! hit (a facing shield holds it). **Every arrow that missed** stays where it landed — it is
//! handed to the Endless Quiver (`quiver`) as a stuck arrow, to lie in wait and loose itself
//! again later unless a player breaks it.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::hit::{self, GLOW, LOCK};
use super::quiver::{self, Pending, StuckRequest};
use super::{NAME, REACH};

pub const CONFIG: &str = "\
[stuck_volley]
# Stuck Arrow Volley: a fan of marked circles around the target; arrows that miss stick.
# Spread and radius in vanilla-humanoid units (x bulk).
damage = 12.0
marks = 5
spread = 2.0
mark_radius = 1.0
wind_up_ticks = 18
wind_up_jitter = 6
fall_height = 12
fall_ticks = 10
";

struct Settings {
    damage: f32,
    marks: usize,
    spread: f64,
    radius: f64,
    wind: i32,
    jitter: i32,
    height: f64,
    fall: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            damage: v.ranged("stuck_volley.damage", 12.0, 0.0, 500.0) as f32,
            marks: v.ranged("stuck_volley.marks", 5.0, 1.0, 9.0) as usize,
            spread: v.ranged("stuck_volley.spread", 2.0, 0.4, 6.0),
            radius: v.ranged("stuck_volley.mark_radius", 1.0, 0.3, 4.0),
            wind: v.ranged("stuck_volley.wind_up_ticks", 18.0, 4.0, 200.0) as i32,
            jitter: v.ranged("stuck_volley.wind_up_jitter", 6.0, 0.0, 100.0) as i32,
            height: v.ranged("stuck_volley.fall_height", 12.0, 2.0, 100.0),
            fall: v.ranged("stuck_volley.fall_ticks", 10.0, 2.0, 60.0) as i32,
        }
    }
}

const CUE: Score = &[
    hit(0, "entity.skeleton.ambient", 0.6, 3.5),
    hit(0, "item.crossbow.loading_start", 0.65, 2.5),
    roll(4, "item.crossbow.loading_middle", 0.65, 2.5, 2, 4, 0.05),
    hit(12, "entity.skeleton.shoot", 0.7, 3.0),
];
const LOOSE: Score = &[
    hit(0, "entity.arrow.shoot", 0.9, 3.0),
    roll(1, "entity.arrow.shoot", 1.0, 2.5, 3, 2, 0.04),
];
const LAND: Score = &[
    hit(0, "entity.arrow.hit", 0.7, 2.5),
    hit(0, "block.bone_block.break", 0.6, 1.6),
];

enum Step {
    Wind {
        left: i32,
        spots: Vec<P>,
    },
    Fly {
        t: i32,
        spots: Vec<P>,
    },
    Leave {
        left: i32,
    },
}

pub struct StuckVolley {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    board: Pending,
    props: Vec<Prop>,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
}

impl StuckVolley {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        board: Pending,
    ) -> Option<Self> {
        cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let wind = tell::windup(rng, settings.wind, settings.jitter, 0.2).max(LOCK + 2);
        let spots = layout(cx, aim, &settings, k);
        let me = cx.position().unwrap_or(aim);
        let mut volley = Self {
            settings,
            k,
            focus,
            board,
            props: Vec::new(),
            step: Step::Wind { left: wind, spots },
            sound: Vec::new(),
            tick: 0,
        };
        volley
            .sound
            .push((shape::up(me, 1.6 * k), Playing::new(CUE)));
        Some(volley)
    }

    fn draw_marks(&self, cx: &mut Ctx<'_>, spots: &[P], locked: bool, extra: bool) {
        let radius = self.settings.radius * self.k;
        for (i, spot) in spots.iter().enumerate() {
            let ground = shape::up(*spot, 0.12);
            let mut pts = shape::ring(
                ground,
                radius,
                16,
                self.tick as f64 * 0.1 + i as f64,
            );
            if extra {
                pts.extend(shape::ring(ground, radius * 0.5, 8, -(self.tick as f64) * 0.12));
            }
            hit::danger(cx, &pts, locked);
        }
    }

    fn remove_props(&mut self, host: &mut dyn ServerHost) {
        for prop in self.props.drain(..) {
            prop.remove(host);
        }
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

fn layout(cx: &Ctx<'_>, aim: P, settings: &Settings, k: f64) -> Vec<P> {
    let ground = cx.ground_below(shape::up(aim, 0.6), 2.0, 8.0).unwrap_or(aim);
    let n = settings.marks.max(1);
    let mut spots = Vec::with_capacity(n);
    spots.push(ground);
    let r = settings.spread * k;
    for i in 0..n.saturating_sub(1) {
        let a = i as f64 / (n - 1).max(1) as f64 * std::f64::consts::TAU + 0.6;
        let x = ground[0] + a.cos() * r;
        let z = ground[2] + a.sin() * r;
        spots.push(
            cx.ground_below([x, ground[1] + 1.5, z], 3.0, 8.0)
                .unwrap_or([x, ground[1], z]),
        );
    }
    spots
}

impl Attack for StuckVolley {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let k = self.k;
        let step = std::mem::replace(&mut self.step, Step::Leave { left: 1 });
        match step {
            Step::Wind { left, mut spots } => {
                let locked = left <= LOCK;
                // The fan slides with the target until the last ticks.
                if !locked
                    && let Some(aim) = cx.aim_at(self.focus, REACH * 1.5)
                    && let Some(first) = spots.first().copied()
                {
                    let ground = cx
                        .ground_below(shape::up(aim, 0.6), 2.0, 8.0)
                        .unwrap_or(aim);
                    let (dx, dz) = (ground[0] - first[0], ground[2] - first[2]);
                    for spot in spots.iter_mut() {
                        let (x, z) = (spot[0] + dx, spot[2] + dz);
                        *spot = cx
                            .ground_below([x, spot[1] + 1.5, z], 3.0, 8.0)
                            .unwrap_or([x, ground[1], z]);
                    }
                }
                self.draw_marks(cx, &spots, locked, true);
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.amethyst_block.chime",
                        shape::up(spots[0], 1.0),
                        1.6,
                        0.7,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    // The arrows fall: one display per mark, climbing down from the sky.
                    self.sound.push((
                        spots.first().map(|p| shape::up(*p, 2.0)).unwrap_or([0.0; 3]),
                        Playing::new(LOOSE),
                    ));
                    for spot in &spots {
                        let at = shape::up(*spot, self.settings.height);
                        let pose = Pose::sized(1.1 * k as f32)
                            .turned(shape::quat([1.0, 0.0, 0.0], std::f32::consts::PI));
                        if let Some(prop) = Prop::spawn(
                            cx.host,
                            cx.dimension,
                            Body::Item("minecraft:arrow"),
                            at,
                            [0.0, 0.0],
                            pose,
                            Style::glowing(GLOW).glide(2),
                        ) {
                            self.props.push(prop);
                        }
                    }
                    self.step = Step::Fly { t: 0, spots };
                } else {
                    self.step = Step::Wind { left: left - 1, spots };
                }
            }
            Step::Fly { t, spots } => {
                let ticks = self.settings.fall.max(2);
                let p = ((t + 1) as f64 / ticks as f64).min(1.0);
                let drop = 1.0 - p * p;
                let height = self.settings.height;
                for (i, spot) in spots.iter().enumerate() {
                    let at = shape::up(*spot, height * drop + 0.25);
                    if let Some(prop) = self.props.get(i) {
                        prop.glide(cx.host, at, None);
                    }
                    if self.tick % 2 == 0 {
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::Crit).spread(0.1, 0.1, 0.1).count(1),
                            at,
                            Tier::Ambient,
                        );
                    }
                }
                self.draw_marks(cx, &spots, true, false);
                if p >= 1.0 {
                    // The arrows land: each mark is its own small hit.
                    let radius = self.settings.radius * k;
                    let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.35, 0.15);
                    let mut missed = Vec::new();
                    for spot in &spots {
                        let outcome = hit::disc_hit(cx, *spot, radius, 2.6 * k, blow);
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::LargeSmoke).spread(radius * 0.4, 0.15, radius * 0.4).speed(0.04).count(5),
                            shape::up(*spot, 0.3),
                            Tier::Show,
                        );
                        if !outcome.landed {
                            missed.push(StuckRequest { at: *spot });
                        }
                    }
                    if !missed.is_empty() {
                        quiver::lock(&self.board).extend(missed);
                    }
                    if let Some(first) = spots.first() {
                        self.sound.push((shape::up(*first, 0.3), Playing::new(LAND)));
                    }
                    self.remove_props(cx.host);
                    self.step = Step::Leave { left: 6 };
                } else {
                    self.step = Step::Fly { t: t + 1, spots };
                }
            }
            Step::Leave { left } => {
                if left <= 1 {
                    self.tick_sounds(cx);
                    return Progress::Done;
                }
                self.step = Step::Leave { left: left - 1 };
            }
        }
        self.tick_sounds(cx);
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        self.remove_props(host);
    }
}
