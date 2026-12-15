//! A the `common::neutral` brain boss's last breath: its body breaks into glowing pieces that scatter outward and
//! fall, with a burst of its colour. Displays only, removed when it ends (and swept if a crash
//! saves them).
use std::sync::Mutex;

use mod_api::ServerHost;

use crate::common::boss::Ctx;
use crate::common::fx;

struct Burst {
    dimension: String,
    center: [f64; 3],
    rgb: [f32; 3],
    tick: i32,
    ticks: i32,
    pieces: Vec<u32>,
}

static BURSTS: Mutex<Vec<Burst>> = Mutex::new(Vec::new());

fn bursts() -> std::sync::MutexGuard<'static, Vec<Burst>> {
    BURSTS.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The pieces the body breaks into.
const PIECES: usize = 14;
/// The most bursts playing at once: a mass kill of bosses must not summon hundreds of displays
/// in one tick. Further deaths still play their sound and their bar goes away.
const MAX_BURSTS: usize = 6;

/// Starts the burst at the boss's feet. `roar` is the sound its kin make as it ends.
pub fn start(cx: &mut Ctx<'_>, item: &str, rgb: [f32; 3], roar: &str, ticks: i32) {
    let Some(at) = cx.position() else {
        return;
    };
    let allowed = bursts().len() < MAX_BURSTS;
    if !allowed {
        fx::sound(cx.host, cx.level, roar, at, 2.0, 0.7);
        return;
    }
    let mut pieces = Vec::new();
    for index in 0..PIECES {
        let angle = index as f64 / PIECES as f64 * std::f64::consts::TAU;
        let radius = 0.8 + (index % 3) as f64 * 0.5;
        let spot = [
            at[0] + angle.cos() * radius,
            at[1] + 0.6 + (index % 4) as f64 * 0.55,
            at[2] + angle.sin() * radius,
        ];
        let nbt = fx::item_display(item, 1.3, glow(rgb), 2);
        if let Some(id) = fx::summon_helper(
            cx.host,
            cx.dimension,
            "minecraft:item_display",
            spot,
            nbt,
        ) {
            pieces.push(id);
        }
    }
    if let Some(particles) = fx::particles() {
        fx::burst(
            cx.host,
            cx.level,
            particles.explosion,
            at,
            [0.8; 3],
            0.0,
            3,
        );
        fx::burst(
            cx.host,
            cx.level,
            particles.large_smoke,
            at,
            [1.6; 3],
            0.12,
            50,
        );
        let ring = fx::ring([at[0], at[1] + 0.2, at[2]], 4.0, 48, 0.0);
        fx::dust_points(cx.host, cx.level, rgb, 1.7, &ring);
    }
    fx::sound(cx.host, cx.level, roar, at, 3.0, 0.7);
    fx::sound(
        cx.host,
        cx.level,
        "minecraft:entity.generic.explode",
        at,
        3.0,
        0.55,
    );
    bursts().push(Burst {
        dimension: cx.dimension.to_owned(),
        center: at,
        rgb,
        tick: 0,
        ticks: ticks.max(20),
        pieces,
    });
}

fn glow(rgb: [f32; 3]) -> i32 {
    let channel = |c: f32| (c.clamp(0.0, 1.0) * 255.0).round() as i32;
    (channel(rgb[0]) << 16) | (channel(rgb[1]) << 8) | channel(rgb[2])
}

/// Moves each burst on: the pieces fly out and sink, then are removed.
pub fn tick(host: &mut dyn ServerHost) {
    let all = std::mem::take(&mut *bursts());
    let mut keep = Vec::new();
    for mut burst in all {
        burst.tick += 1;
        let p = burst.tick as f64 / burst.ticks as f64;
        for (index, id) in burst.pieces.iter().enumerate() {
            let angle = index as f64 / PIECES as f64 * std::f64::consts::TAU;
            let radius = 1.2 + p * (4.0 + (index % 3) as f64);
            let at = [
                burst.center[0] + angle.cos() * radius,
                burst.center[1] + 1.2 + p * 3.0 - p * p * 4.0,
                burst.center[2] + angle.sin() * radius,
            ];
            if let Some(entity) = host.entity(*id) {
                entity.teleport_to(host, at, Some([20.0, 0.0]));
            }
        }
        if let Some(level) = host.level(&burst.dimension) {
            if let Some(particles) = fx::particles() {
                if burst.tick % 3 == 0 {
                    fx::burst(
                        host,
                        level,
                        particles.smoke,
                        burst.center,
                        [2.4, 1.4, 2.4],
                        0.03,
                        6,
                    );
                }
            }
            if burst.tick == burst.ticks / 2 {
                fx::dust(
                    host,
                    level,
                    burst.rgb,
                    2.0,
                    burst.center,
                    [1.6, 1.0, 1.6],
                    0.1,
                    40,
                );
                fx::sound(
                    host,
                    level,
                    "minecraft:entity.generic.explode",
                    burst.center,
                    2.0,
                    0.6,
                );
            }
        }
        if burst.tick >= burst.ticks {
            for id in burst.pieces.drain(..) {
                fx::discard_helper(host, id);
            }
            continue;
        }
        keep.push(burst);
    }
    bursts().extend(keep);
}

/// The server is stopping: every burst's pieces go with the world.
pub fn forget(host: &mut dyn ServerHost) {
    let all = std::mem::take(&mut *bursts());
    for mut burst in all {
        for id in burst.pieces.drain(..) {
            fx::discard_helper(host, id);
        }
    }
}
