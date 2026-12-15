//! the common::passive brain's final-death burst (adapted from the common::mob brain's): the body's icon pieces implode,
//! then scatter and are gone. The displays are the mod's helpers, so a crash or a quit with the
//! burst playing is swept. The Wither uses [`start_look`] for its own death, too.
//!
//! A burst never does its whole look in the tick that starts it: its pieces are summoned a few
//! per server tick, and only a couple of bursts run at once, so a busy fight cannot overrun the
//! tick hook.
use std::sync::Mutex;

use mod_api::{ServerHost, Tag};

use crate::common::boss::{Ctx, lift};
use crate::common::fx;

use super::profile::Profile;

const IMPLODE: i32 = 15;
const SCATTER: i32 = 35;
/// Bursts playing at once; further deaths this tick go without a burst.
const MAX_BURSTS: usize = 2;
/// Display pieces one burst summons per server tick.
const PIECES_PER_TICK: usize = 4;

struct Burst {
    dimension: String,
    center: [f64; 3],
    tick: i32,
    look: DeathLook,
    want: usize,
    pieces: Vec<u32>,
}

static BURSTS: Mutex<Vec<Burst>> = Mutex::new(Vec::new());

/// What a death burst looks like: its display pieces, its colours and its sound.
#[derive(Clone, Copy)]
pub struct DeathLook {
    /// The item or block (`block:minecraft:...`) its pieces show.
    pub display: &'static str,
    /// The pieces' glow (0xRRGGBB).
    pub glow: i32,
    /// Its trailing particle.
    pub particle: super::profile::P,
    /// The particle of the moment it breaks apart.
    pub burst: super::profile::P,
    pub sound: &'static str,
    /// How many pieces.
    pub pieces: usize,
}

/// Starts the burst for a dying profile boss.
pub fn start_death(cx: &mut Ctx<'_>, profile: &'static Profile) {
    start_look(
        cx,
        DeathLook {
            display: profile.death.display.unwrap_or(profile.advancement.icon),
            glow: profile.death.glow,
            particle: profile.death.particle,
            burst: profile.death.burst,
            sound: profile.death.sound,
            pieces: profile.death.pieces,
        },
    );
}

/// Queues a death burst with an explicit look (the Wither's own final end). It starts and
/// ticks in [`tick`], so no display is summoned in the dying boss's own tick.
pub fn start_look(cx: &mut Ctx<'_>, look: DeathLook) {
    let Some(at) = cx.position() else {
        return;
    };
    let center = lift(at, 1.4);
    let want = look.pieces.max(1);
    let dimension = cx.dimension.to_owned();
    let mut bursts = BURSTS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if bursts.len() >= MAX_BURSTS {
        return;
    }
    bursts.push(Burst {
        dimension,
        center,
        tick: 0,
        look,
        want,
        pieces: Vec::new(),
    });
}

/// Ticks every burst; called from the server tick.
pub fn tick(host: &mut dyn ServerHost) {
    let bursts = {
        let mut bursts = BURSTS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        std::mem::take(&mut *bursts)
    };
    if bursts.is_empty() {
        return;
    }
    let mut keep = Vec::new();
    for mut burst in bursts {
        burst.tick += 1;
        let t = burst.tick;
        let total = IMPLODE + SCATTER;
        if t > total {
            for id in burst.pieces.drain(..) {
                fx::discard_helper(host, id);
            }
            continue;
        }
        let Some(level) = host.level(&burst.dimension) else {
            for id in burst.pieces.drain(..) {
                fx::discard_helper(host, id);
            }
            continue;
        };
        if t == 1 {
            if let Some(key) = burst.look.particle.key() {
                fx::burst(host, level, key, burst.center, [2.0; 3], 0.1, 60);
            }
            fx::sound(host, level, burst.look.sound, burst.center, 4.0, 0.6);
        }
        // A few pieces join the ring each tick until the look is whole.
        let spawn_to = (burst.pieces.len() + PIECES_PER_TICK).min(burst.want);
        while burst.pieces.len() < spawn_to {
            let index = burst.pieces.len();
            let angle = index as f64 / burst.want as f64 * std::f64::consts::TAU;
            let here = [
                burst.center[0] + angle.cos() * 2.8,
                burst.center[1] + (index % 5) as f64 * 0.8,
                burst.center[2] + angle.sin() * 2.8,
            ];
            let display = burst.look.display;
            let mut nbt = if let Some(block) = display.strip_prefix("block:") {
                fx::block_display(block, burst.look.glow, 2)
            } else {
                fx::item_display(display, 0.8, burst.look.glow, 2)
            };
            nbt.insert("Glowing".into(), Tag::Byte(1));
            let kind = if display.starts_with("block:") {
                "minecraft:block_display"
            } else {
                "minecraft:item_display"
            };
            match fx::summon_helper(host, &burst.dimension, kind, here, nbt) {
                Some(id) => burst.pieces.push(id),
                None => break,
            }
        }
        for (index, id) in burst.pieces.iter().enumerate() {
            let angle =
                index as f64 / burst.want as f64 * std::f64::consts::TAU;
            let at = if t <= IMPLODE {
                let p = t as f64 / IMPLODE as f64;
                [
                    burst.center[0] + angle.cos() * 2.8 * (1.0 - p),
                    burst.center[1] + (index % 5) as f64 * 0.8 * (1.0 - p),
                    burst.center[2] + angle.sin() * 2.8 * (1.0 - p),
                ]
            } else {
                let e = (t - IMPLODE) as f64;
                let speed = 0.25 + (index % 4) as f64 * 0.12;
                let up = 0.15 + (index % 3) as f64 * 0.1;
                [
                    burst.center[0] + angle.cos() * speed * e,
                    burst.center[1] + up * e - 0.015 * e * e,
                    burst.center[2] + angle.sin() * speed * e,
                ]
            };
            if let Some(entity) = host.entity(*id) {
                entity.teleport_to(
                    host,
                    at,
                    Some([t as f32 * 30.0 + index as f32 * 17.0, 0.0]),
                );
            }
        }
        if t == IMPLODE {
            if let Some(key) = burst.look.burst.key() {
                fx::burst(host, level, key, burst.center, [2.4; 3], 0.1, 70);
            }
            if let Some(key) = burst.look.particle.key() {
                fx::burst(host, level, key, burst.center, [1.8; 3], 0.1, 50);
            }
            fx::sound(host, level, burst.look.sound, burst.center, 4.0, 0.5);
        } else if t % 5 == 0
            && let Some(key) = burst.look.particle.key()
        {
            fx::burst(host, level, key, burst.center, [1.2; 3], 0.04, 12);
        }
        if t == total {
            for id in burst.pieces.drain(..) {
                fx::discard_helper(host, id);
            }
            continue;
        }
        keep.push(burst);
    }
    BURSTS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .extend(keep);
}

/// The server is stopping: remove every piece still playing.
pub fn forget(host: &mut dyn ServerHost) {
    let bursts = {
        let mut bursts = BURSTS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        std::mem::take(&mut *bursts)
    };
    for mut burst in bursts {
        for id in burst.pieces.drain(..) {
            fx::discard_helper(host, id);
        }
    }
}
