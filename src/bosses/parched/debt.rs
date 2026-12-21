//! Debt Mark — the Desert Parched's signature: **The Debt**.
//!
//! It looses a sigil onto a marked circle where its prey stands. Whoever is inside when it lands
//! is **in debt**: a gold ring closes around them and a growing inner ring shows the debt piling
//! up. Every bit of damage the Parched takes while the debt is on them is tallied; when the debt
//! falls due the tally is **repaid**: one homing arrow per `arrow_cost` of its health lost, up to
//! a cap, each arcing after the debtor for physical damage. A raised shield facing the Parched
//! **reflects** an arrow back into it for `reflect_damage`. Deal no damage during the Debt and
//! nothing is owed. Below half health the cap is higher.
use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress, block, guarding_against};
use crate::common::cine::budget::Tier;
use crate::common::cine::impact;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::Prop;
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;

use super::{arrow, danger, landing, mark_points, score, warn_sound, CRIMSON, DUE, LOCK, NAME};

pub const CONFIG: &str = "\
[debt_mark]
# The Debt: a sigil lands in a circle; whoever is in it is marked for debt_seconds. Damage the
# Parched takes meanwhile is repaid as homing arrows: one per arrow_cost of its health lost (up
# to max_arrows), each arrow_damage physical; a raised shield facing the Parched reflects one
# back into it for reflect_damage. Deal nothing during the Debt and nothing is owed.
range = 44.0
sigil_seconds = 0.9
sigil_radius = 2.4
debt_seconds = 4.0
arrow_cost = 0.25
max_arrows = 6
max_arrows_enraged = 8
arrow_damage = 3.0
reflect_damage = 3.0
arrow_speed = 0.35
arrow_life_ticks = 55
";

const OPEN: Score = &[
    hit(0, "entity.skeleton.shoot", 0.55, 4.5),
    hit(0, "entity.parched.ambient", 0.6, 3.0),
    roll(3, "block.sand.break", 0.7, 2.5, 2, 4, 0.06),
];
const SNAP: Score = &[
    hit(0, "block.sand.break", 0.6, 4.0),
    hit(0, "entity.parched.ambient", 1.1, 3.0),
    hit(2, "block.respawn_anchor.charge", 0.7, 2.5),
];
const DUE_SOUND: Score = &[
    hit(0, "entity.skeleton.shoot", 0.5, 4.5),
    hit(0, "entity.arrow.shoot", 0.5, 4.0),
    roll(3, "entity.parched.ambient", 0.7, 3.0, 3, 4, 0.06),
];

#[derive(Clone, Copy)]
struct Settings {
    range: f64,
    sigil: i32,
    sigil_radius: f64,
    debt: i32,
    arrow_cost: f32,
    max_arrows: usize,
    arrow_damage: f32,
    reflect: f32,
    speed: f64,
    life: i32,
}

impl Settings {
    fn load(enraged: bool) -> Self {
        let v = config::current(NAME);
        let ticks = |key: &str, default: f64| -> i32 {
            (v.ranged(key, default, 0.1, 30.0) * 20.0).round() as i32
        };
        let max_key = if enraged { "debt_mark.max_arrows_enraged" } else { "debt_mark.max_arrows" };
        Self {
            range: v.ranged("debt_mark.range", 44.0, 8.0, 64.0),
            sigil: ticks("debt_mark.sigil_seconds", 0.9),
            sigil_radius: v.ranged("debt_mark.sigil_radius", 2.4, 1.0, 8.0),
            debt: ticks("debt_mark.debt_seconds", 4.0),
            arrow_cost: v.ranged("debt_mark.arrow_cost", 0.25, 0.01, 10.0) as f32,
            max_arrows: v.ranged(max_key, if enraged { 8.0 } else { 6.0 }, 1.0, 16.0) as usize,
            arrow_damage: v.ranged("debt_mark.arrow_damage", 3.0, 0.0, 1000.0) as f32,
            reflect: v.ranged("debt_mark.reflect_damage", 3.0, 0.0, 1000.0) as f32,
            speed: v.ranged("debt_mark.arrow_speed", 0.35, 0.1, 2.0),
            life: v.ranged("debt_mark.arrow_life_ticks", 55.0, 10.0, 200.0) as i32,
        }
    }
}

struct Arrow {
    prop: Option<Prop>,
    pos: P,
    left: i32,
}

enum Phase {
    Sigil { left: i32, total: i32, at: P, warned: bool },
    Channel { left: i32, marked: u32, last_health: f32, debt: f32 },
    Collect { left: i32, marked: u32, arrows: Vec<Arrow> },
    Settle { left: i32 },
    Done,
}

pub struct DebtMark {
    settings: Settings,
    focus: Option<u32>,
    k: f64,
    phase: Phase,
    sound: Vec<(P, Playing)>,
}

impl DebtMark {
    pub fn start(
        cx: &mut Ctx<'_>,
        rng: &mut Rng,
        focus: Option<u32>,
        enraged: bool,
        k: f64,
    ) -> Option<Self> {
        let settings = Settings::load(enraged);
        let at = landing(cx, cx.aim_at(focus, settings.range * 1.5)?);
        let total = tell::windup(rng, (settings.sigil - 4).max(LOCK + 4), 6, 0.25).max(LOCK + 4);
        let mut sound = Vec::new();
        if let Some(eyes) = cx.eyes() {
            score(&mut sound, eyes, OPEN);
        }
        Some(Self {
            settings,
            focus,
            k,
            phase: Phase::Sigil {
                left: total,
                total,
                at,
                warned: false,
            },
            sound,
        })
    }

    fn tick_arrow(cx: &mut Ctx<'_>, arrow: &mut Arrow, marked: mod_api::EntityRef, origin: P, settings: &Settings, k: f64) -> bool {
        let Some(target) = marked.position(&*cx.host) else {
            return false;
        };
        let goal = [target[0], target[1] + 1.0, target[2]];
        let delta = shape::sub(goal, arrow.pos);
        let d = shape::len(delta);
        if d <= 0.9 {
            // Reach: shield facing the Parched reflects it; otherwise it lands.
            if let Some(slot) = guarding_against(&*cx.host, marked, origin, Kind::Physical) {
                block(cx.host, cx.level, marked, slot, settings.arrow_damage);
                let _ = Kind::Physical.hurt(cx.host, cx.entity, settings.reflect, Some(marked), Some(cx.entity));
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::dust(super::GOLD, 1.8).spread(0.4, 0.4, 0.4).count(10),
                    goal,
                    Tier::Show,
                );
                sound::play(cx.host, cx.level, "item.shield.block", goal, 1.6, 1.5, Tier::Show);
            } else {
                let _ = Kind::Physical.hurt(cx.host, marked, settings.arrow_damage, Some(cx.entity), Some(cx.entity));
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::dust(CRIMSON, 1.6).spread(0.35, 0.35, 0.35).count(8),
                    goal,
                    Tier::Show,
                );
                sound::play(cx.host, cx.level, "entity.arrow.hit_player", goal, 1.6, 1.0, Tier::Show);
            }
            return false;
        }
        let dir = shape::scale(delta, 1.0 / d);
        arrow.pos = shape::add(arrow.pos, shape::scale(dir, settings.speed * k));
        if let Some(prop) = &arrow.prop {
            prop.glide(cx.host, arrow.pos, Some([shape::yaw_of([dir[0], dir[2]]), 0.0]));
        }
        arrow.left -= 1;
        arrow.left > 0
    }
}

impl Attack for DebtMark {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let phase = std::mem::replace(&mut self.phase, Phase::Done);
        self.phase = match phase {
            Phase::Sigil {
                left,
                total,
                mut at,
                mut warned,
            } => {
                let radius = self.settings.sigil_radius * self.k;
                if left > LOCK
                    && let Some(target) = cx.aim_at(self.focus, self.settings.range * 1.5)
                {
                    at = landing(cx, target);
                }
                let points = mark_points(at, radius, left, total);
                danger(cx, &points, left);
                if !warned && left <= LOCK {
                    warned = true;
                    warn_sound(cx, "entity.skeleton.shoot", shape::up(at, 0.8), 1.8, 1.3);
                }
                if left <= 1 {
                    // The sigil lands: whoever is in its circle is now in debt.
                    let mut marked = None;
                    for entity in cx.fighter_entities(64.0) {
                        if let Some(pos) = entity.position(&*cx.host)
                            && shape::flat_distance(pos, at) <= radius
                            && (pos[1] - at[1]).abs() <= 2.5 * self.k
                        {
                            marked = Some(entity);
                            if Some(entity.id()) == self.focus {
                                break;
                            }
                        }
                    }
                    impact::flash(cx.host, cx.level, shape::up(at, 0.7), DUE, Tier::Show);
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::dust(DUE, 1.7).spread(radius * 0.4, 0.3, radius * 0.4).count(12),
                        shape::up(at, 0.4),
                        Tier::Show,
                    );
                    match marked {
                        Some(prey) => {
                            score(&mut self.sound, shape::up(at, 0.6), SNAP);
                            let last_health = cx.living.health(&*cx.host).unwrap_or(0.0);
                            Phase::Channel {
                                left: self.settings.debt,
                                marked: prey.id(),
                                last_health,
                                debt: 0.0,
                            }
                        }
                        None => Phase::Settle { left: 6 },
                    }
                } else {
                    Phase::Sigil {
                        left: left - 1,
                        total,
                        at,
                        warned,
                    }
                }
            }
            Phase::Channel {
                left,
                marked,
                mut last_health,
                mut debt,
            } => {
                let prey = cx.host.entity(marked).filter(|entity| {
                    cx.host
                        .living(*entity)
                        .and_then(|living| living.health(&*cx.host))
                        .is_some_and(|health| health > 0.0)
                });
                let Some(prey) = prey else {
                    return finish(&mut self.phase, &mut self.sound, cx, Phase::Settle { left: 8 });
                };
                // Tally the damage the Parched takes while the debt is on them.
                let health = cx.living.health(&*cx.host).unwrap_or(last_health);
                if health < last_health {
                    debt += last_health - health;
                }
                last_health = health;
                if let Some(pos) = prey.position(&*cx.host) {
                    let ground = landing(cx, pos);
                    let radius = 1.8 * self.k;
                    let ring = shape::ring(shape::up(ground, 0.13), radius, 22, left as f64 * 0.05);
                    look::draw(cx.host, cx.level, &Look::dust(DUE, 1.6), &ring, Tier::Danger);
                    let frac = (debt / (self.settings.arrow_cost * self.settings.max_arrows as f32)).clamp(0.0, 1.0) as f64;
                    if frac > 0.02 {
                        let inner = shape::ring(shape::up(ground, 0.14), radius * frac, 16, -left as f64 * 0.08);
                        look::draw(cx.host, cx.level, &Look::dust(CRIMSON, 1.7), &inner, Tier::Danger);
                    }
                    if left % 3 == 0 {
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::tinted(Pt::Enchant, DUE).spread(0.5, 0.5, 0.5).count(2),
                            shape::up(ground, 1.0),
                            Tier::Ambient,
                        );
                    }
                }
                if left <= 1 {
                    // The debt falls due: one homing arrow per `arrow_cost` lost.
                    let count = if debt <= 0.0 {
                        0
                    } else {
                        ((debt / self.settings.arrow_cost).ceil() as i32)
                            .clamp(1, self.settings.max_arrows as i32) as usize
                    };
                    let mut arrows = Vec::new();
                    if let Some(eyes) = cx.eyes() {
                        for i in 0..count {
                            let a = i as f64 / count.max(1) as f64 * std::f64::consts::TAU;
                            let pos = [
                                eyes[0] + 0.5 * a.cos(),
                                eyes[1] + 0.4,
                                eyes[2] + 0.5 * a.sin(),
                            ];
                            let prop = arrow(cx, pos, 1.2 * self.k as f32, DUE as i32, 0.0);
                            arrows.push(Arrow {
                                prop,
                                pos,
                                left: self.settings.life,
                            });
                        }
                        if count > 0 {
                            score(&mut self.sound, eyes, DUE_SOUND);
                        } else {
                            look::puff(
                                cx.host,
                                cx.level,
                                &Look::of(Pt::Smoke).spread(0.3, 0.3, 0.3).count(6),
                                eyes,
                                Tier::Show,
                            );
                        }
                    }
                    if arrows.is_empty() {
                        Phase::Settle { left: 6 }
                    } else {
                        Phase::Collect {
                            left: self.settings.life,
                            marked,
                            arrows,
                        }
                    }
                } else {
                    Phase::Channel {
                        left: left - 1,
                        marked,
                        last_health,
                        debt,
                    }
                }
            }
            Phase::Collect {
                left,
                marked,
                mut arrows,
            } => {
                let origin = cx.position().unwrap_or([0.0; 3]);
                let target = cx.host.entity(marked).filter(|entity| {
                    cx.host
                        .living(*entity)
                        .and_then(|living| living.health(&*cx.host))
                        .is_some_and(|health| health > 0.0)
                });
                let mut i = 0;
                while i < arrows.len() {
                    let mut a = arrows.remove(i);
                    let keep = match target {
                        Some(prey) => Self::tick_arrow(cx, &mut a, prey, origin, &self.settings, self.k),
                        None => false,
                    };
                    if keep {
                        arrows.insert(i, a);
                        i += 1;
                    } else if let Some(prop) = a.prop {
                        prop.remove(cx.host);
                    }
                }
                if arrows.is_empty() || left <= 1 || target.is_none() {
                    for a in arrows.drain(..) {
                        if let Some(prop) = a.prop {
                            prop.remove(cx.host);
                        }
                    }
                    Phase::Settle { left: 8 }
                } else {
                    Phase::Collect {
                        left: left - 1,
                        marked,
                        arrows,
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

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Phase::Collect { arrows, .. } = &mut self.phase {
            for a in arrows.drain(..) {
                if let Some(prop) = a.prop {
                    prop.remove(host);
                }
            }
        }
    }
}

fn finish(phase: &mut Phase, sound: &mut Vec<(P, Playing)>, cx: &mut Ctx<'_>, next: Phase) -> Progress {
    *phase = next;
    sound.retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    if matches!(phase, Phase::Done) {
        Progress::Done
    } else {
        Progress::Running
    }
}
