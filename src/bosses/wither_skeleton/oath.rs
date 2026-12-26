//! **Gate Oath**: the Cinder Knight's blighted line.
//!
//! `Oath Line` plants a long line of blight across the ground in front of him — the gate he
//! swore to hold. The line stands for `seconds`, drawn in blight green with soul flames licking
//! off it, and pulses **soul** damage every `pulse_ticks` to anyone standing on it (armor and
//! shields don't help: don't stand on the blight).
//!
//! **Stepping over his own oath burns him.** If the Knight's body is on the line when it pulses
//! — because he walked after you across it, or you knocked him over it — the blight turns on
//! him: he takes a soul burn, the line collapses, and he is left reeling for `stagger_ticks`
//! ticks (an opening the brain turns into a `Stagger` move: he stands still, open to every blow).
//!
//! The line lives on the brain (`active`); `Oath Line` hands it over through a one-slot board.
//! Nothing here summons a helper; all visuals are particles and a shared look.
use std::sync::{Arc, Mutex, MutexGuard};

use mod_api::ServerHost;

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::hit::{self, BLIGHT, SOUL_FLAME};

pub const CONFIG: &str = "\
[oath_line]
# Gate Oath: the blighted line planted in front of him. It pulses soul damage to players on it;
# if the Knight himself is caught on it, it burns him, collapses, and leaves him staggered.
seconds = 12.0
# Line length and half-width, distance in front of him, in vanilla-humanoid units x bulk.
length = 7.0
half_width = 0.75
distance = 1.4
pulse_ticks = 12
pulse_damage = 5.0
# Boss-only soul burn when caught on his own line (scaled by his health scale like any hit).
self_burn_damage = 150.0
stagger_ticks = 40
";

pub struct Settings {
    pub seconds: f64,
    pub length: f64,
    pub half: f64,
    pub distance: f64,
    pub pulse: i32,
    pub pulse_damage: f32,
    pub self_burn: f32,
    pub stagger: i32,
}

impl Settings {
    pub fn load() -> Self {
        let v = config::current(super::NAME);
        Self {
            seconds: v.ranged("oath_line.seconds", 12.0, 2.0, 60.0),
            length: v.ranged("oath_line.length", 7.0, 2.0, 20.0),
            half: v.ranged("oath_line.half_width", 0.75, 0.1, 3.0),
            distance: v.ranged("oath_line.distance", 1.4, 0.2, 6.0),
            pulse: v.ranged("oath_line.pulse_ticks", 12.0, 4.0, 40.0) as i32,
            pulse_damage: v.ranged("oath_line.pulse_damage", 5.0, 0.0, 200.0) as f32,
            self_burn: v.ranged("oath_line.self_burn_damage", 150.0, 0.0, 10000.0) as f32,
            stagger: v.ranged("oath_line.stagger_ticks", 40.0, 5.0, 200.0) as i32,
        }
    }
}

/// One planted oath line, in world data.
#[derive(Clone, Copy, Debug)]
pub struct Oath {
    /// Start of the line (ground).
    pub from: P,
    /// Unit direction along the line.
    pub dir: [f64; 2],
    pub len: f64,
    pub half: f64,
    pub left: i32,
    pub total: i32,
}

/// One-slot board: the attack plants a line, the brain picks it up next tick.
pub type PendingOath = Arc<Mutex<Option<Oath>>>;

pub fn new_pending() -> PendingOath {
    Arc::new(Mutex::new(None))
}

pub fn lock(pending: &PendingOath) -> MutexGuard<'_, Option<Oath>> {
    pending.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// One tick of the planted line, called by the brain every tick while the Knight lives.
pub fn tick(cx: &mut Ctx<'_>, active: &mut Option<Oath>, stagger: &mut i32, frame: i32) {
    let Some(mut oath) = active.take() else {
        return;
    };
    let settings = Settings::load();
    let k = hit::bulk(cx);
    // The line: its outline in old blight, and soul flames licking along it.
    let pts = hit::lane_points(oath.from, oath.dir, oath.len, oath.half);
    look::draw(cx.host, cx.level, &BLIGHT, &pts, Tier::Danger);
    if frame % 2 == 0 {
        let n = ((oath.len / 1.2) as usize).max(3);
        for i in 0..n {
            let t = (i as f64 + 0.5) / n as f64;
            let at = shape::ahead(oath.from, oath.dir, oath.len * t);
            let bob = ((frame as f64 * 0.18) + i as f64).sin().abs() * 0.6;
            look::puff(
                cx.host,
                cx.level,
                &SOUL_FLAME,
                shape::up(at, 0.15 + bob),
                Tier::Ambient,
            );
        }
    }
    let pulse = settings.pulse.max(4);
    let age = oath.total - oath.left;
    if age > 0 && age % pulse == 0 {
        // Soul damage to players standing on the line (armor and shields don't help).
        let blow = Blow::new(settings.pulse_damage, Kind::Soul).push(0.0, 0.1);
        hit::lane_hit(cx, oath.from, oath.dir, oath.len, oath.half, 2.6 * k, blow);
        // Is the Knight himself on his own oath?
        if let Some(me) = cx.position() {
            let (dx, dz) = (me[0] - oath.from[0], me[2] - oath.from[2]);
            let along = dx * oath.dir[0] + dz * oath.dir[1];
            let across = (dz * oath.dir[0] - dx * oath.dir[1]).abs();
            if along >= -0.2 && along <= oath.len + 0.2 && across <= oath.half + 0.6 {
                burn_him(cx, &settings);
                *stagger = settings.stagger.max(5);
                return;
            }
        }
    }
    oath.left -= 1;
    if oath.left <= 0 {
        // The oath gutters out.
        let mid = shape::ahead(oath.from, oath.dir, oath.len * 0.5);
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::LargeSmoke).spread(oath.len * 0.35, 0.4, oath.len * 0.35).count(10),
            shape::up(mid, 0.5),
            Tier::Show,
        );
        return;
    }
    *active = Some(oath);
}

/// The Knight stepped over his own oath: the blight turns on him.
fn burn_him(cx: &mut Ctx<'_>, settings: &Settings) {
    let Some(me) = cx.position() else { return };
    Kind::Soul.hurt(cx.host, cx.entity, settings.self_burn, None, None);
    if let Some(at) = cx.eyes() {
        sound::play(cx.host, cx.level, "entity.wither_skeleton.hurt", at, 3.0, 0.6, Tier::Show);
        sound::play(cx.host, cx.level, "block.fire.extinguish", at, 2.5, 0.7, Tier::Show);
        sound::play(cx.host, cx.level, "block.bell.resonate", at, 2.0, 0.5, Tier::Show);
    }
    look::puff(
        cx.host,
        cx.level,
        &Look::of(Pt::SoulFlame).spread(0.8, 1.3, 0.8).speed(0.05).count(26),
        shape::up(me, 1.2),
        Tier::Show,
    );
    look::puff(
        cx.host,
        cx.level,
        &Look::of(Pt::LargeSmoke).spread(0.8, 1.0, 0.8).speed(0.03).count(14),
        shape::up(me, 1.0),
        Tier::Show,
    );
}

/// The Knight reeling after his own line burned him: a move that does nothing but hold him
/// still and open for `left` ticks.
pub struct Stagger {
    left: i32,
}

impl Stagger {
    pub fn new(ticks: i32) -> Self {
        Self { left: ticks.max(1) }
    }
}

impl Attack for Stagger {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        if self.left % 6 == 0
            && let Some(me) = cx.position()
        {
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::Smoke).spread(0.5, 0.3, 0.5).speed(0.02).count(3),
                shape::up(me, 0.4),
                Tier::Ambient,
            );
        }
        if self.left <= 1 {
            return Progress::Done;
        }
        self.left -= 1;
        Progress::Running
    }

    fn clean_up(&mut self, _host: &mut dyn ServerHost) {}
}
