//! Axe Throw: the Vindicator hurls the house's phantom axe at a player.
//!
//! The throw is planned before it leaves his hand: a straight lane from him toward the target
//! that **ricochets off solid walls** (up to the configured bounces) and runs out at the far end.
//! The whole path — every leg and every bounce — is drawn on the ground while he winds up, so
//! the arena's corners and pillars become part of the danger: the axe follows exactly the lines
//! shown, one after another, until it returns to his hand. A shield facing the incoming leg
//! turns it (physical). Standing in the open, a player only has to step off the first line.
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
use crate::common::strike::{self, Blow};

use super::shared::{self, GLOW, LOCK};
use super::{AXE, NAME, REACH};

pub const CONFIG: &str = "\
[axe_throw]
# The phantom axe: physical, it ricochets off solid walls along the path drawn as he winds up.
damage = 15.0
# How many times it may bounce before flying its last leg and returning.
bounces = 2
";

/// Blocks it flies each tick.
const SPEED: f64 = 0.9;
/// How far a leg may run before it is simply the far end of the throw, in vanilla humanoid
/// heights (scaled by the boss's bulk).
const REACH_LEGS: f64 = 9.0;

const CUE: Score = &[
    hit(0, "entity.vindicator.ambient", 0.55, 3.5),
    hit(0, "item.trident.throw", 0.6, 3.0),
    roll(3, "block.chain.break", 0.8, 1.5, 2, 4, 0.06),
];
const RELEASE: Score = &[
    hit(0, "entity.vindicator.attack", 0.65, 3.0),
    hit(0, "item.trident.throw", 0.75, 3.0),
];
const BOUNCE: Score = &[
    hit(0, "block.anvil.land", 0.6, 2.5),
    hit(0, "item.trident.hit_ground", 0.55, 2.0),
];
const CATCH: Score = &[hit(0, "item.armor.equip_iron", 0.8, 2.0), hit(0, "entity.player.attack.sweep", 0.9, 1.5)];

struct Settings {
    damage: f32,
    bounces: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            damage: v.ranged("axe_throw.damage", 15.0, 0.0, 1000.0) as f32,
            bounces: v.ranged("axe_throw.bounces", 2.0, 0.0, 5.0).round() as i32,
        }
    }
}

#[derive(Clone, Copy)]
struct Seg {
    from: P,
    dir: [f64; 2],
    len: f64,
}

fn seg_point(seg: &Seg, d: f64) -> P {
    [seg.from[0] + seg.dir[0] * d, seg.from[1], seg.from[2] + seg.dir[1] * d]
}

enum Phase {
    Wind { left: i32, total: i32 },
    Fly { seg: usize, along: f64 },
    Return { left: i32, from: P },
}

pub struct AxeThrow {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    chest_y: f64,
    segs: Vec<Seg>,
    pos: P,
    phase: Phase,
    tick: i32,
    prop: Option<Prop>,
    sound: Vec<(P, Playing)>,
    hit_ids: Vec<u32>,
}

impl AxeThrow {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>) -> Option<Self> {
        let me = cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let k = shared::bulk(cx);
        let settings = Settings::load();
        let chest_y = me[1] + 1.15 * k;
        let from = [me[0], chest_y, me[2]];
        let dir = shape::flat_dir(me, aim);
        let segs = trace(cx, from, dir, REACH_LEGS * k, settings.bounces, k);
        if segs.is_empty() {
            return None;
        }
        let wind = tell::windup(rng, 12, 5, 0.25);
        let pose = Pose::sized(1.0 * k as f32).turned(shape::quat([0.0, 0.0, 1.0], -0.7));
        let prop = Prop::spawn(
            cx.host,
            cx.dimension,
            Body::Item(AXE),
            shape::up(me, 1.6 * k),
            [0.0, 0.0],
            pose,
            Style::glowing(GLOW).glide(2),
        );
        let mut throw = Self {
            settings,
            k,
            focus,
            chest_y,
            segs,
            pos: from,
            phase: Phase::Wind {
                left: wind,
                total: wind,
            },
            tick: 0,
            prop,
            sound: Vec::new(),
            hit_ids: Vec::new(),
        };
        throw
            .sound
            .push((shape::up(me, 1.3 * k), Playing::new(CUE)));
        Some(throw)
    }

    /// The danger outline of the whole planned path, on the ground.
    fn path_points(&self, me: P, segs: &[Seg]) -> Vec<P> {
        let half = 0.75 * self.k;
        let mut pts = Vec::new();
        for (i, seg) in segs.iter().enumerate() {
            let ground = [seg.from[0], me[1], seg.from[2]];
            pts.extend(shared::lane_points(ground, seg.dir, seg.len, half));
            if i > 0 {
                pts.extend(shape::ring(shape::up(ground, 0.12), 0.7 * self.k, 10, 0.0));
            }
        }
        pts
    }

    /// Tests the slice `a`..`b` of `seg` for anyone to cut, once each.
    fn cut_through(&mut self, cx: &mut Ctx<'_>, seg: &Seg, a: P, b: P) {
        let k = self.k;
        let radius = 0.75 * k;
        let height = 3.0 * k;
        let len = shape::flat_distance(a, b);
        let steps = ((len / (0.35 * k).max(0.2)).ceil() as usize).max(1);
        let blow = Blow::new(self.settings.damage, Kind::Physical).push(0.8, 0.3);
        let mut victims: Vec<mod_api::EntityRef> = Vec::new();
        for i in 0..=steps {
            let at = shape::lerp(a, b, i as f64 / steps as f64);
            for (entity, _) in strike::within(cx, at, radius, height) {
                if !self.hit_ids.contains(&entity.id()) && !victims.contains(&entity) {
                    victims.push(entity);
                }
            }
        }
        let direct = self.prop.as_ref().and_then(|p| cx.host.entity(p.id()));
        for entity in victims {
            self.hit_ids.push(entity.id());
            // Blocked only from the leg's own direction (where the axe came from).
            let from = seg.from;
            strike::land(cx, entity, from, blow, direct);
            if let Some(at) = entity.position(&*cx.host) {
                shared::hit_sparks(cx, at);
            }
        }
    }

    /// Clamps the axe to the loaded ground: a straight leg ends at the first unloaded column.
    fn fly_step(&mut self, cx: &mut Ctx<'_>) -> bool {
        let mut remaining = SPEED;
        let mut seg_index = match self.phase {
            Phase::Fly { seg, .. } => seg,
            _ => return false,
        };
        let mut along = match self.phase {
            Phase::Fly { along, .. } => along,
            _ => 0.0,
        };
        while remaining > 0.0 && seg_index < self.segs.len() {
            let seg = self.segs[seg_index];
            let room = (seg.len - along).max(0.0);
            let take = remaining.min(room);
            let a = seg_point(&seg, along);
            let b = seg_point(&seg, along + take);
            self.cut_through(cx, &seg, a, b);
            self.pos = b;
            along += take;
            remaining -= take;
            if along >= seg.len - 1e-6 {
                seg_index += 1;
                along = 0.0;
                if seg_index < self.segs.len() {
                    // It bounced off the wall at the joint.
                    self.sound.push((self.pos, Playing::new(BOUNCE)));
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Crit).spread(0.3, 0.3, 0.3).speed(0.1).count(8),
                        self.pos,
                        Tier::Show,
                    );
                }
            }
        }
        self.phase = Phase::Fly {
            seg: seg_index,
            along,
        };
        seg_index >= self.segs.len()
    }
}

impl Attack for AxeThrow {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let me = match cx.position() {
            Some(me) => me,
            None => return Progress::Done,
        };
        let k = self.k;
        let phase = std::mem::replace(&mut self.phase, Phase::Return { left: 1, from: self.pos });
        match phase {
            Phase::Wind { left, total } => {
                let locked = left <= LOCK;
                if !locked && self.tick % 2 == 0 {
                    // The first leg still tracks; the walls it meets decide the rest.
                    if let Some(aim) = cx.aim_at(self.focus, REACH * 1.5) {
                        let dir = shape::flat_dir(me, aim);
                        let from = [me[0], self.chest_y, me[2]];
                        let segs = trace(cx, from, dir, REACH_LEGS * k, self.settings.bounces, k);
                        if !segs.is_empty() {
                            self.segs = segs;
                        }
                    }
                }
                let pts = self.path_points(me, &self.segs);
                shared::danger(cx, &pts, locked);
                // The axe hovers by his hand, tip toward the first leg.
                if let Some(prop) = &self.prop {
                    let dir = self.segs.first().map(|s| s.dir).unwrap_or([0.0, 1.0]);
                    let at = [me[0] + dir[0] * 0.9 * k, me[1] + 1.6 * k, me[2] + dir[1] * 0.9 * k];
                    prop.glide(cx.host, at, Some([shape::yaw_of(dir), 20.0]));
                }
                if left == LOCK {
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.anvil.place",
                        shape::up(me, 1.2 * k),
                        1.8,
                        0.55,
                        Tier::Danger,
                    );
                }
                if left <= 1 {
                    self.sound.push((shape::up(me, 1.3 * k), Playing::new(RELEASE)));
                    self.pos = self.segs[0].from;
                    self.phase = Phase::Fly { seg: 0, along: 0.0 };
                } else {
                    self.phase = Phase::Wind {
                        left: left - 1,
                        total,
                    };
                }
            }
            Phase::Fly { seg, along } => {
                self.phase = Phase::Fly { seg, along };
                // Draw what is still ahead of the axe.
                let half = 0.75 * k;
                let mut pts = Vec::new();
                for (i, s) in self.segs.iter().enumerate() {
                    if i < seg {
                        continue;
                    }
                    let start = if i == seg { along } else { 0.0 };
                    if start >= s.len {
                        continue;
                    }
                    let from = seg_point(s, start);
                    let ground = [from[0], me[1], from[2]];
                    pts.extend(shared::lane_points(ground, s.dir, s.len - start, half));
                }
                look::draw(cx.host, cx.level, &shared::LOCKED, &pts, Tier::Danger);
                // Move the prop along, spinning.
                if let Some(prop) = &self.prop {
                    if let Some(s) = self.segs.get(seg) {
                        prop.glide(cx.host, self.pos, Some([shape::yaw_of(s.dir), 90.0]));
                    }
                }
                look::puff(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Crit).spread(0.15, 0.15, 0.15).count(2),
                    self.pos,
                    Tier::Show,
                );
                let finished = self.fly_step(cx);
                if finished {
                    self.phase = Phase::Return {
                        left: 9,
                        from: self.pos,
                    };
                }
            }
            Phase::Return { left, from } => {
                if left <= 1 {
                    if let Some(prop) = self.prop.take() {
                        prop.remove(cx.host);
                    }
                    self.sound.push((shape::up(me, 1.2 * k), Playing::new(CATCH)));
                    self.tick_sounds(cx);
                    return Progress::Done;
                }
                let k_t = 1.0 - (left - 1) as f64 / 8.0;
                let hand = [me[0], me[1] + 1.3 * k, me[2]];
                let at = shape::lerp(from, hand, shape::ease(k_t));
                if let Some(prop) = &self.prop {
                    prop.glide(cx.host, at, Some([self.tick as f32 * 40.0, 0.0]));
                }
                self.phase = Phase::Return { left: left - 1, from };
            }
        }
        self.tick_sounds(cx);
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        if let Some(prop) = self.prop.take() {
            prop.remove(host);
        }
    }
}

impl AxeThrow {
    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }
}

/// Traces the axe's path from `from` along `dir`: straight legs that reflect off solid walls
/// (up to `max_bounces`), ending at `max_len` or where the world runs out.
fn trace(cx: &Ctx<'_>, from: P, mut dir: [f64; 2], max_len: f64, max_bounces: i32, k: f64) -> Vec<Seg> {
    let step = 0.35;
    let half = 0.28;
    let band = 0.55 * k.max(0.8);
    let y = from[1];
    let solid = |x: f64, z: f64| -> Option<bool> {
        cx.level.has_collisions(
            &*cx.host,
            [x - half, y - band, z - half, x + half, y + band, z + half],
        )
    };
    let mut segs = Vec::new();
    let mut pos = from;
    let mut seg_from = from;
    let mut seg_len = 0.0;
    let mut travelled = 0.0;
    let mut bounces = 0;
    while travelled + step <= max_len {
        let nx = pos[0] + dir[0] * step;
        let nz = pos[2] + dir[1] * step;
        match solid(nx, nz) {
            None => break,
            Some(false) => {
                pos = [nx, y, nz];
                seg_len += step;
                travelled += step;
            }
            Some(true) => {
                if seg_len > 0.05 {
                    segs.push(Seg {
                        from: seg_from,
                        dir,
                        len: seg_len,
                    });
                }
                if bounces >= max_bounces {
                    break;
                }
                let blocked_x = solid(nx, pos[2]) != Some(false);
                let blocked_z = solid(pos[0], nz) != Some(false);
                let (fx, fz) = match (blocked_x, blocked_z) {
                    (true, false) => (-dir[0], dir[1]),
                    (false, true) => (dir[0], -dir[1]),
                    // A corner, or a face neither single step reads: turn back the way it came.
                    _ => (-dir[0], -dir[1]),
                };
                dir = [fx, fz];
                bounces += 1;
                seg_from = pos;
                seg_len = 0.0;
            }
        }
    }
    if seg_len > 0.05 {
        segs.push(Seg {
            from: seg_from,
            dir,
            len: seg_len,
        });
    }
    segs
}
