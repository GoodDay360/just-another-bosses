//! Unstoppable Charge — the Unyoked Ravager's phase-2 signature.
//!
//! It bellows (a warning sound and a locked lane in front of it, 20 blocks long), paws the
//! ground, then charges straight down the lane like a runaway wagon:
//! - **Unstoppable:** every breakable block in its body's way is smashed to rubble as it
//!   passes (no drops), with debris flying; it does not slow down for anything breakable.
//! - **One blow:** whoever stands in the lane when the charge passes takes one heavy physical
//!   hit (a shield facing the Ravager blocks it) and is thrown aside.
//! - **It ends at 20 blocks — or at an unbreakable block** (bedrock, barrier, portal frames,
//!   containers): it never breaks those and never glitches into them; it slams to a halt in
//!   front of it instead.
//! - **Stunned:** when the charge ends (either way) it reels, playing the ravager's stunned
//!   snort and shaking its head with dizzy motes for `stun_seconds` — a wide-open opening.
use mod_api::{HostBlockStates, ServerHost};

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{self, Playing, Score, hit, roll};
use crate::common::cine::tell;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::{self, Blow};

use super::hit::{self, LOCK};
use super::REACH;

pub const CONFIG: &str = "\
[unstoppable_charge]
# Phase 2 only. The Ravager roars, locks a lane `length` blocks long and charges down it,
# smashing breakable blocks and hitting once for `damage` (Physical, blockable). It stops at
# the lane's end or at an unbreakable block, then reels stunned for `stun_seconds` (an opening).
damage = 20.0
push = 1.3
lift = 0.45
length = 20.0
speed = 0.85
wind_up_ticks = 18
wind_up_jitter = 5
stun_seconds = 2.8
";

struct Settings {
    damage: f32,
    push: f64,
    lift: f64,
    length: f64,
    speed: f64,
    wind: i32,
    jitter: i32,
    stun: i32,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(super::NAME);
        Self {
            damage: v.ranged("unstoppable_charge.damage", 20.0, 0.0, 1000.0) as f32,
            push: v.ranged("unstoppable_charge.push", 1.3, 0.0, 10.0),
            lift: v.ranged("unstoppable_charge.lift", 0.45, 0.0, 4.0),
            length: v.ranged("unstoppable_charge.length", 20.0, 4.0, 40.0),
            speed: v.ranged("unstoppable_charge.speed", 0.85, 0.2, 3.0),
            wind: v.ranged("unstoppable_charge.wind_up_ticks", 18.0, 4.0, 100.0) as i32,
            jitter: v.ranged("unstoppable_charge.wind_up_jitter", 5.0, 0.0, 40.0) as i32,
            stun: (v.ranged("unstoppable_charge.stun_seconds", 2.8, 0.2, 10.0) * 20.0).round()
                as i32,
        }
    }
}

const CUE: Score = &[
    hit(0, "entity.ravager.roar", 0.5, 4.5),
    hit(0, "entity.ravager.ambient", 0.55, 4.0),
    roll(4, "entity.ravager.step", 0.55, 3.0, 3, 4, 0.06),
    hit(0, "item.goat_horn.sound.1", 0.55, 4.0),
];
const LAUNCH: Score = &[
    hit(0, "entity.ravager.roar", 0.45, 5.0),
    hit(0, "entity.ravager.attack", 0.6, 4.5),
    roll(2, "entity.ravager.step", 0.5, 4.0, 5, 3, 0.05),
];
const CRASH: Score = &[
    hit(0, "item.mace.smash_ground_heavy", 0.55, 4.5),
    hit(0, "block.stone.break", 0.55, 4.5),
    hit(2, "entity.ravager.stunned", 0.5, 4.0),
];

enum Step {
    Wind { left: i32, dir: [f64; 2] },
    Charge { travelled: f64, dir: [f64; 2], hit_ids: Vec<u32> },
    Stunned { left: i32 },
}

pub struct Charge {
    settings: Settings,
    k: f64,
    focus: Option<u32>,
    me: P,
    step: Step,
    sound: Vec<(P, Playing)>,
    tick: i32,
    stunned_sounded: bool,
}

impl Charge {
    pub fn start(cx: &mut Ctx<'_>, rng: &mut Rng, focus: Option<u32>) -> Option<Self> {
        let me = cx.position()?;
        let aim = cx.aim_at(focus, REACH)?;
        let k = hit::bulk(cx);
        let settings = Settings::load();
        let wind = tell::windup(rng, settings.wind, settings.jitter, 0.25).max(LOCK + 2);
        let dir = shape::flat_dir(me, aim);
        let mut charge = Self {
            settings,
            k,
            focus,
            me,
            step: Step::Wind { left: wind, dir },
            sound: Vec::new(),
            tick: 0,
            stunned_sounded: false,
        };
        charge
            .sound
            .push((shape::up(me, 1.5 * k), Playing::new(CUE)));
        Some(charge)
    }

    fn tick_sounds(&mut self, cx: &mut Ctx<'_>) {
        self.sound
            .retain_mut(|(at, playing)| playing.tick(cx.host, cx.level, *at));
    }

    fn half_width(&self) -> f64 {
        1.35 * self.k
    }

    fn begin_stun(&mut self, cx: &mut Ctx<'_>) {
        let left = self.settings.stun.max(10);
        self.step = Step::Stunned { left };
        self.stunned_sounded = false;
        self.sound
            .push((shape::up(self.me, 1.2 * self.k), Playing::new(CRASH)));
        sound::play(
            cx.host,
            cx.level,
            "entity.ravager.stunned",
            shape::up(self.me, 1.3 * self.k),
            3.5,
            0.8,
            Tier::Danger,
        );
        self.stunned_sounded = true;
    }

    /// Checks the cells the body would fill at `at`. Unbreakable blocks (or containers) are a
    /// wall: returns false without breaking anything. Breakable solids are smashed to rubble
    /// (no drops) and the path stays open; air and fluids are simply passed.
    fn carve(&mut self, cx: &mut Ctx<'_>, at: P) -> bool {
        let half = self.half_width();
        let height = hit::body_height(cx);
        let x0 = (at[0] - half).floor() as i32;
        let x1 = (at[0] + half).floor() as i32;
        let z0 = (at[2] - half).floor() as i32;
        let z1 = (at[2] + half).floor() as i32;
        let y0 = (at[1] + 0.05).floor() as i32;
        let y1 = (at[1] + height - 0.05).floor() as i32;
        let mut broken = 0usize;
        // First pass: anything unbreakable stops the charge before we touch a single block.
        for x in x0..=x1 {
            for y in y0..=y1 {
                for z in z0..=z1 {
                    let Some(state) = cx.level.block_state(&*cx.host, [x, y, z]) else {
                        // Unloaded chunk or outside the world: stop here rather than run off.
                        return false;
                    };
                    if cx.host.block_states().replaceable(state) == Some(true) {
                        continue;
                    }
                    let breakable = cx.host.block_states().destroy_speed(state).is_some_and(|s| s >= 0.0)
                        && !crate::common::boss::keeps_items(cx, state);
                    if !breakable {
                        return false;
                    }
                }
            }
        }
        // Second pass: smash the breakable ones.
        for x in x0..=x1 {
            for y in y0..=y1 {
                for z in z0..=z1 {
                    let Some(state) = cx.level.block_state(&*cx.host, [x, y, z]) else {
                        continue;
                    };
                    if cx.host.block_states().replaceable(state) == Some(true) {
                        continue;
                    }
                    let _ = cx
                        .level
                        .destroy_block(cx.host, [x, y, z], false, None, false);
                    broken += 1;
                }
            }
        }
        if broken > 0 {
            look::puff(
                cx.host,
                cx.level,
                &Look::block("minecraft:stone").spread(1.0 * self.k, 0.9 * self.k, 1.0 * self.k).speed(0.12).count(10),
                shape::up(at, 1.0),
                Tier::Show,
            );
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::LargeSmoke).spread(0.8 * self.k, 0.6 * self.k, 0.8 * self.k).speed(0.06).count(6),
                shape::up(at, 0.8),
                Tier::Show,
            );
            sound::play(
                cx.host,
                cx.level,
                "block.stone.break",
                shape::up(at, 1.0),
                2.4,
                0.75,
                Tier::Show,
            );
        }
        true
    }
}

impl Attack for Charge {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        self.tick += 1;
        let k = self.k;
        let half = self.half_width();
        let length = self.settings.length;
        let step = std::mem::replace(&mut self.step, Step::Stunned { left: 0 });
        self.step = match step {
            Step::Wind { left, mut dir } => {
                if let Some(aim) = cx.aim_at(self.focus, REACH * 1.5)
                    && let Some(me) = cx.position()
                {
                    dir = shape::flat_dir(me, aim);
                }
                if let Some(me) = cx.position() {
                    self.me = me;
                }
                let locked = left <= LOCK;
                let pts = hit::lane_points(self.me, dir, length, half);
                hit::danger(cx, &pts, locked);
                if self.tick % 4 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::LargeSmoke).spread(0.6 * k, 0.2, 0.6 * k).speed(0.04).count(4),
                        shape::up(self.me, 0.3),
                        Tier::Ambient,
                    );
                }
                if left <= 1 {
                    self.sound
                        .push((shape::up(self.me, 1.5 * k), Playing::new(LAUNCH)));
                    Step::Charge {
                        travelled: 0.0,
                        dir,
                        hit_ids: Vec::new(),
                    }
                } else {
                    Step::Wind { left: left - 1, dir }
                }
            }
            Step::Charge {
                travelled,
                dir,
                mut hit_ids,
            } => {
                let from = cx.position().unwrap_or(self.me);
                let step_len = self.settings.speed.min(length - travelled + 0.01).max(0.05);
                let next_x = from[0] + dir[0] * step_len;
                let next_z = from[2] + dir[1] * step_len;
                // Follow the ground down a step, but never run off into the unloaded dark.
                let probe = [next_x, from[1] + 1.0, next_z];
                let ground = cx.ground_below(probe, 2.0, 6.0);
                let next = match ground {
                    Some(g) => [next_x, g[1], next_z],
                    None => [next_x, from[1], next_z],
                };
                self.me = next;
                // The lane of wreckage ahead: unbreakable block or world edge stops the charge.
                if !self.carve(cx, next) {
                    // Slam against the wall in front: stop where we are, stunned.
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Crit).spread(0.8 * k, 0.8 * k, 0.8 * k).speed(0.12).count(16),
                        shape::up(from, 1.2 * k),
                        Tier::Show,
                    );
                    sound::play(
                        cx.host,
                        cx.level,
                        "block.anvil.land",
                        shape::up(from, 1.2 * k),
                        3.0,
                        0.6,
                        Tier::Danger,
                    );
                    cx.entity.teleport_to(cx.host, from, Some([shape::yaw_of(dir), 0.0]));
                    self.begin_stun(cx);
                    return Progress::Running;
                }
                // Smash through whoever is in the lane: one physical blow, with a shove.
                let blow = Blow::new(self.settings.damage, Kind::Physical)
                    .push(self.settings.push, self.settings.lift);
                for (entity, at) in strike::within(cx, next, half + 0.6 * k, hit::body_height(cx)) {
                    if hit_ids.contains(&entity.id()) {
                        continue;
                    }
                    hit_ids.push(entity.id());
                    if strike::land(cx, entity, next, blow, None) {
                        hit::hit_sparks(cx, at);
                    }
                }
                cx.entity
                    .teleport_to(cx.host, next, Some([shape::yaw_of(dir), 0.0]));
                // Dust and rubble streaming off the charge.
                if self.tick % 2 == 0 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::LargeSmoke).spread(0.5 * k, 0.25, 0.5 * k).speed(0.05).count(4),
                        shape::up(next, 0.4),
                        Tier::Ambient,
                    );
                }
                let travelled = travelled + step_len;
                if travelled >= length - 0.05 {
                    // Out of road: the charge spends itself and it reels.
                    self.begin_stun(cx);
                    Step::Stunned {
                        left: self.settings.stun.max(10),
                    }
                } else {
                    Step::Charge {
                        travelled,
                        dir,
                        hit_ids,
                    }
                }
            }
            Step::Stunned { left } => {
                if !self.stunned_sounded {
                    self.stunned_sounded = true;
                    if let Some(at) = cx.position() {
                        sound::play(
                            cx.host,
                            cx.level,
                            "entity.ravager.stunned",
                            shape::up(at, 1.2 * k),
                            3.0,
                            0.8,
                            Tier::Danger,
                        );
                    }
                }
                if let Some(at) = cx.position() {
                    if self.tick % 3 == 0 {
                        // Dizzy motes circling above its head.
                        let a = self.tick as f64 * 0.25;
                        let r = 0.7 * k;
                        let head = [
                            at[0] + a.cos() * r,
                            at[1] + hit::body_height(cx) + 0.3,
                            at[2] + a.sin() * r,
                        ];
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::tinted(Pt::Effect, 0xFFE7C2).spread(0.1, 0.1, 0.1).count(2),
                            head,
                            Tier::Show,
                        );
                    }
                    if self.tick % 6 == 0 {
                        look::puff(
                            cx.host,
                            cx.level,
                            &Look::of(Pt::Smoke).spread(0.5, 0.25, 0.5).speed(0.02).count(2),
                            shape::up(at, 0.3),
                            Tier::Ambient,
                        );
                    }
                }
                if left <= 1 {
                    self.tick_sounds(cx);
                    return Progress::Done;
                }
                Step::Stunned { left: left - 1 }
            }
        };
        self.tick_sounds(cx);
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
