//! **Endless Quiver**: the Bonewright's missed arrows do not lie still.
//!
//! Arrows that missed — from `Stuck Arrow Volley`, `Bone Shot` or `Knockback Shot` — stick where
//! they land: a planted arrow display with an `interaction` hitbox the player can **break** with
//! a blow (`common::strikes`). An unbroken arrow waits `refire_seconds`, its base turning a
//! shrinking ring, then lifts, draws a short lane toward the nearest player (cold steel to
//! moonlit white, stopping at cover) and looses itself along it for physical damage.
//!
//! The quiver lives on the `Skeleton` boss and ticks every server tick; every helper it spawns
//! (arrow display, interaction hitbox) goes through the tracked-helper path and is removed —
//! and forgotten by `strikes` — when the arrow breaks, fires, or on `clean_up`.
use std::sync::{Arc, Mutex};

use mod_api::{ServerHost, Tag};

use crate::common::boss::Ctx;
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::fx;
use crate::common::rng::Rng;
use crate::common::strike::Blow;
use crate::common::strikes;

use super::hit::{self, LOCK, STUCK_GLOW};
use super::REACH;

pub const CONFIG: &str = "\
[endless_quiver]
# Endless Quiver: an arrow that missed sticks where it landed; break it or it looses itself
# again along a lane drawn toward the nearest player. As the Bonewright Ascendant (phase 2) the
# wait is a quarter shorter and 4 more arrows may lie at once.
refire_seconds = 2.8
refire_wind_ticks = 12
refire_damage = 12.0
# How far a stuck arrow reaches for a target, in blocks.
refire_range = 10.0
# How many stuck arrows may lie at once.
max_arrows = 10
";

struct Settings {
    refire: i32,
    wind: i32,
    damage: f32,
    range: f64,
    max: usize,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(super::NAME);
        Self {
            refire: (v.ranged("endless_quiver.refire_seconds", 2.8, 0.5, 20.0) * 20.0).round() as i32,
            wind: v.ranged("endless_quiver.refire_wind_ticks", 12.0, 4.0, 80.0) as i32,
            damage: v.ranged("endless_quiver.refire_damage", 12.0, 0.0, 500.0) as f32,
            range: v.ranged("endless_quiver.refire_range", 10.0, 2.0, 40.0),
            max: v.ranged("endless_quiver.max_arrows", 10.0, 1.0, 40.0) as usize,
        }
    }
}

/// A missed arrow waiting to be planted by the brain.
#[derive(Clone, Copy, Debug)]
pub struct StuckRequest {
    pub at: P,
}

pub type Pending = Arc<Mutex<Vec<StuckRequest>>>;

pub fn new_pending() -> Pending {
    Arc::new(Mutex::new(Vec::new()))
}

pub fn lock(pending: &Pending) -> std::sync::MutexGuard<'_, Vec<StuckRequest>> {
    pending.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

enum Phase {
    Waiting {
        left: i32,
        total: i32,
    },
    Wind {
        left: i32,
        dir: [f64; 2],
        len: f64,
    },
}

struct Stuck {
    at: P,
    prop: Option<Prop>,
    hitbox: Option<u32>,
    phase: Phase,
}

pub struct Quiver {
    board: Pending,
    arrows: Vec<Stuck>,
    frame: i32,
}

impl Quiver {
    pub fn new() -> Self {
        Self {
            board: new_pending(),
            arrows: Vec::new(),
            frame: 0,
        }
    }

    pub fn board(&self) -> Pending {
        self.board.clone()
    }

    /// How many stuck arrows are lying in wait right now.
    pub fn count(&self) -> usize {
        self.arrows.len()
    }

    /// One tick: plant new arrows, break struck ones, count down, wind up and loose the rest.
    /// As the Ascendant (`ascendant`), the wait shrinks by a quarter and four more arrows fit.
    pub fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng, ascendant: bool) {
        self.frame = self.frame.wrapping_add(1);
        let settings = Settings::load();
        let k = hit::bulk(cx);
        let refire = if ascendant {
            (settings.refire as f64 * 0.75).round() as i32
        } else {
            settings.refire
        };
        let max = settings.max + if ascendant { 4 } else { 0 };
        let incoming = {
            let mut pending = lock(&self.board);
            std::mem::take(&mut *pending)
        };
        for request in incoming {
            if self.arrows.len() >= max.max(1) {
                break;
            }
            let arrow = self.plant(cx, request.at, refire, k);
            self.arrows.push(arrow);
        }
        let mut i = 0;
        while i < self.arrows.len() {
            // Struck by a player?
            let struck = self.arrows[i]
                .hitbox
                .is_some_and(|id| strikes::take(id));
            if struck {
                let arrow = self.arrows.remove(i);
                self.break_arrow(cx, arrow, k);
                continue;
            }
            let at = self.arrows[i].at;
            let next = match self.arrows[i].phase {
                Phase::Waiting { left, total } => {
                    // A shrinking ring at its base counts down to the refire.
                    if self.frame % 4 == 0 {
                        let frac = (left as f64 / total.max(1) as f64).clamp(0.2, 1.0);
                        let ring = shape::ring(
                            shape::up(at, 0.14),
                            0.55 * frac * k,
                            10,
                            self.frame as f64 * 0.1 + i as f64,
                        );
                        hit::danger(cx, &ring, left <= LOCK);
                    }
                    if left <= 1 {
                        self.begin_wind(cx, i, k, &settings)
                    } else {
                        Some(Phase::Waiting {
                            left: left - 1,
                            total,
                        })
                    }
                }
                Phase::Wind { left, dir, len } => {
                    let half = 0.45 * k;
                    let pts = hit::lane_points(at, dir, len, half);
                    hit::danger(cx, &pts, left <= LOCK);
                    if left == LOCK
                        && let Some(prop) = &self.arrows[i].prop
                    {
                        prop.glide(
                            cx.host,
                            shape::up(at, 0.9 * k),
                            Some([shape::yaw_of(dir), -40.0]),
                        );
                        sound::play(
                            cx.host,
                            cx.level,
                            "block.amethyst_block.chime",
                            shape::up(at, 0.8),
                            1.2,
                            0.7,
                            Tier::Danger,
                        );
                    }
                    if left <= 1 {
                        let blow = Blow::new(settings.damage, Kind::Physical).push(0.5, 0.2);
                        hit::lane_hit(cx, at, dir, len, half, 2.4 * k, blow);
                        let start = shape::ahead(at, dir, 0.4);
                        let end = shape::ahead(at, dir, len);
                        let trail = shape::line(
                            shape::up(start, 0.9 * k),
                            shape::up(end, 0.9 * k),
                            12,
                        );
                        look::draw(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::Crit).spread(0.15, 0.15, 0.15).count(2),
                            &trail,
                            Tier::Show,
                        );
                        sound::play(
                            cx.host,
                            cx.level,
                            "entity.arrow.shoot",
                            shape::up(at, 0.9 * k),
                            2.0,
                            1.0,
                            Tier::Danger,
                        );
                        let arrow = self.arrows.remove(i);
                        remove_helpers(cx.host, arrow);
                        continue;
                    }
                    Some(Phase::Wind {
                        left: left - 1,
                        dir,
                        len,
                    })
                }
            };
            if let Some(phase) = next {
                self.arrows[i].phase = phase;
                i += 1;
            } else {
                let arrow = self.arrows.remove(i);
                remove_helpers(cx.host, arrow);
            }
        }
    }

    fn plant(&mut self, cx: &mut Ctx<'_>, at: P, refire: i32, k: f64) -> Stuck {
        // A planted arrow, leaning in the ground.
        let pose = Pose::sized(0.9 * k as f32).turned(shape::quat([1.0, 0.0, 0.2], 0.85));
        let prop = Prop::spawn(
            cx.host,
            cx.dimension,
            Body::Item("minecraft:arrow"),
            shape::up(at, 0.5 * k),
            [0.0, 0.0],
            pose,
            Style::glowing(STUCK_GLOW).glide(2),
        );
        let hitbox = spawn_hitbox(cx, at, k);
        sound::play(
            cx.host,
            cx.level,
            "entity.arrow.hit",
            at,
            1.4,
            1.0,
            Tier::Show,
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::block("minecraft:bone_block").spread(0.2, 0.15, 0.2).speed(0.05).count(3),
            shape::up(at, 0.3),
            Tier::Show,
        );
        Stuck {
            at,
            prop,
            hitbox,
            phase: Phase::Waiting {
                left: refire,
                total: refire.max(1),
            },
        }
    }

    /// Starts the refire wind-up toward the nearest player, or None when there is nobody (or
    /// cover right in front of the arrow) — the caller drops it.
    fn begin_wind(&mut self, cx: &mut Ctx<'_>, index: usize, k: f64, settings: &Settings) -> Option<Phase> {
        let at = self.arrows[index].at;
        let aim = match cx.aim_at(None, REACH) {
            Some(aim) => aim,
            None => return None,
        };
        let dir = shape::flat_dir(at, aim);
        let half = 0.45 * k;
        let len = hit::trace_len(cx, at, dir, settings.range, half);
        if len < 0.6 {
            return None;
        }
        let wind = settings.wind.max(LOCK + 2);
        if let Some(prop) = &self.arrows[index].prop {
            prop.glide(
                cx.host,
                shape::up(at, 0.8 * k),
                Some([shape::yaw_of(dir), -20.0]),
            );
        }
        sound::play(
            cx.host,
            cx.level,
            "entity.skeleton.ambient",
            shape::up(at, 0.8),
            1.0,
            1.4,
            Tier::Danger,
        );
        Some(Phase::Wind { left: wind, dir, len })
    }

    fn break_arrow(&self, cx: &mut Ctx<'_>, arrow: Stuck, k: f64) {
        let at = arrow.at;
        remove_helpers(cx.host, arrow);
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Crit).spread(0.3, 0.3, 0.3).speed(0.08).count(8),
            shape::up(at, 0.6 * k),
            Tier::Show,
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Poof).spread(0.25, 0.25, 0.25).speed(0.05).count(5),
            shape::up(at, 0.5 * k),
            Tier::Show,
        );
        sound::play(
            cx.host,
            cx.level,
            "entity.arrow.hit",
            at,
            1.8,
            0.6,
            Tier::Show,
        );
        sound::play(
            cx.host,
            cx.level,
            "block.bone_block.break",
            at,
            1.2,
            1.3,
            Tier::Show,
        );
    }

    /// The fight ended: drop every stuck arrow and its hitbox.
    pub fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for arrow in self.arrows.drain(..) {
            remove_helpers(host, arrow);
        }
        lock(&self.board).clear();
    }
}

fn remove_helpers(host: &mut dyn ServerHost, mut arrow: Stuck) {
    if let Some(prop) = arrow.prop.take() {
        prop.remove(host);
    }
    if let Some(id) = arrow.hitbox.take() {
        strikes::forget(id);
        fx::discard_helper(host, id);
    }
}

/// A small `interaction` hitbox at the arrow, watched by `common::strikes` so a player's blow
/// breaks it.
fn spawn_hitbox(cx: &mut Ctx<'_>, at: P, k: f64) -> Option<u32> {
    let height = (1.2 * k) as f32;
    let Tag::Compound(hitbox) = fx::compound(vec![
        ("width", fx::float((0.6 * k) as f32)),
        ("height", fx::float(height)),
        ("response", Tag::Byte(1)),
        ("Tags", Tag::List(vec![fx::string(crate::FX_TAG)])),
    ]) else {
        return None;
    };
    let id = fx::summon_helper(
        cx.host,
        cx.dimension,
        "minecraft:interaction",
        shape::up(at, height as f64 / 2.0),
        hitbox,
    )?;
    strikes::watch(id);
    Some(id)
}
