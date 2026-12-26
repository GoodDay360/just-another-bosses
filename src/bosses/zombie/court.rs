//! **Court of Echoes**: the Hollow Lord's summoned court.
//!
//! When his Audience completes, spectral courtiers (teal-armoured shapes of old diamond gear)
//! rise at his flanks. For the next few blows he lands, they **mimic** him — a beat later each
//! courtier repeats the shape of his blow from where it stands, drawn in pale teal (its own
//! wind-up, its own lock, and its own real hitbox: whatever the teal arc or ring covers hurts).
//! The Lord's own tells are violet to soul-white; the echoes' are teal, so you can read which
//! strike is his and which is the mimic's. When the mimics are used up the courtiers bow out.
//!
//! The court is pure state and helpers: the courtiers are display props (`Prop`) under the
//! tracked-helper path, removed when the court ends, on the lord's death and in `clean_up`
//! (`court::clear`). The state lives in a static map keyed by the lord's entity id; it is
//! always taken out of the lock before any host call and put back after.
use std::collections::HashMap;
use std::sync::Mutex;

use mod_api::ServerHost;

use crate::common::boss::Ctx;
use crate::common::cine::budget::Tier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::prop::{Body, Pose, Prop, Style};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound;
use crate::common::config;
use crate::common::damage::Kind;
use crate::common::rng::Rng;
use crate::common::strike::Blow;

use super::hit::{self, ECHO_AIM, ECHO_GLOW, LOCK};
use super::{NAME, REACH};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EchoKind {
    /// An echo of Hollow Cleave: the courtier's own arc toward its target.
    Cleave,
    /// An echo of Hollow Scepter: a disc at the courtier's feet.
    Scepter,
}

struct Settings {
    delay: i32,
    wind: i32,
    cleave_damage: f32,
    scepter_damage: f32,
    cleave_radius: f64,
    cleave_half: f64,
    scepter_radius: f64,
}

impl Settings {
    fn load() -> Self {
        let v = config::current(NAME);
        Self {
            delay: v.ranged("audience.echo_delay_ticks", 10.0, 2.0, 60.0) as i32,
            wind: v.ranged("audience.echo_wind_ticks", 12.0, 4.0, 60.0) as i32,
            cleave_damage: v.ranged("audience.echo_cleave_damage", 10.5, 0.0, 500.0) as f32,
            scepter_damage: v.ranged("audience.echo_scepter_damage", 10.5, 0.0, 500.0) as f32,
            cleave_radius: v.ranged("audience.echo_cleave_radius", 2.2, 0.5, 8.0),
            cleave_half: v.ranged("audience.echo_cleave_half_angle", 1.25, 0.3, 3.14),
            scepter_radius: v.ranged("audience.echo_scepter_radius", 2.4, 0.5, 8.0),
        }
    }
}

/// One spectral courtier: three floating pieces of old diamond gear in pale teal.
pub struct Courtier {
    props: Vec<Prop>,
    /// Where its feet are (and where its echo strikes from).
    pub at: P,
    phase: f64,
}

struct Echo {
    courtier: usize,
    delay: i32,
    kind: EchoKind,
    target: Option<u32>,
    started: bool,
    origin: P,
    dir: [f64; 2],
    left: i32,
}

struct Court {
    courtiers: Vec<Courtier>,
    mimics_left: i32,
    echoes: Vec<Echo>,
    tick: i32,
    k: f64,
}

static COURTS: Mutex<Option<HashMap<u32, Court>>> = Mutex::new(None);

fn lock() -> std::sync::MutexGuard<'static, Option<HashMap<u32, Court>>> {
    COURTS.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Whether a court is up for `cx`'s lord, still owing echoes.
pub fn active(cx: &Ctx<'_>) -> bool {
    let boss = cx.entity.id();
    let guard = lock();
    guard
        .as_ref()
        .and_then(|courts| courts.get(&boss))
        .is_some_and(|court| court.mimics_left > 0 && !court.courtiers.is_empty())
}

/// Raises `count` courtiers at the lord's flanks, with `mimics` echoes left to spend.
pub fn call(cx: &mut Ctx<'_>, count: usize, mimics: i32) {
    let boss = cx.entity.id();
    clear(cx.host, boss);
    let Some(me) = cx.position() else { return };
    let k = hit::bulk(cx);
    let aim = cx.aim_at(None, REACH).unwrap_or([me[0], me[1], me[2] + 1.0]);
    let dir = shape::flat_dir(me, aim);
    let side = [-dir[1], dir[0]];
    let mut courtiers = Vec::new();
    for i in 0..count.max(1) {
        let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
        let ring = (i / 2) as f64;
        let offset = (2.4 + 0.6 * ring) * k * sign;
        let fx = me[0] + dir[0] * 1.6 * k + side[0] * offset;
        let fz = me[2] + dir[1] * 1.6 * k + side[1] * offset;
        let ground = cx
            .ground_below([fx, me[1] + 1.5, fz], 3.0, 6.0)
            .unwrap_or([fx, me[1], fz]);
        let at = shape::up(ground, 0.35);
        let mut props = Vec::new();
        let pieces: [(&str, f64); 3] = [
            ("minecraft:diamond_helmet", 2.5 * k),
            ("minecraft:diamond_chestplate", 1.55 * k),
            ("minecraft:diamond_sword", 0.75 * k),
        ];
        for (j, (item, y)) in pieces.iter().enumerate() {
            let scale = match j {
                0 => 1.15 * k,
                1 => 1.5 * k,
                _ => 1.6 * k,
            };
            let pose = Pose::sized(scale as f32);
            if let Some(prop) = Prop::spawn(
                cx.host,
                cx.dimension,
                Body::Item(item),
                shape::up(at, *y),
                [0.0, 0.0],
                pose,
                Style::glowing(ECHO_GLOW).glide(3),
            ) {
                props.push(prop);
            }
        }
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::Soul).spread(0.4, 0.9, 0.4).speed(0.06).count(12),
            shape::up(at, 1.5 * k),
            Tier::Show,
        );
        courtiers.push(Courtier {
            props,
            at,
            phase: i as f64 * 1.7,
        });
    }
    lock().get_or_insert_with(HashMap::new).insert(
        boss,
        Court {
            courtiers,
            mimics_left: mimics,
            echoes: Vec::new(),
            tick: 0,
            k,
        },
    );
}

/// Queues one echo of `kind` from every courtier, `delay` ticks from now. Spends one mimic.
pub fn mimic(cx: &mut Ctx<'_>, kind: EchoKind, victim: Option<u32>) {
    let boss = cx.entity.id();
    let settings = Settings::load();
    let mut guard = lock();
    let Some(court) = guard.as_mut().and_then(|courts| courts.get_mut(&boss)) else {
        return;
    };
    if court.mimics_left <= 0 || court.courtiers.is_empty() {
        return;
    }
    court.mimics_left -= 1;
    let n = court.courtiers.len();
    for index in 0..n {
        court.echoes.push(Echo {
            courtier: index,
            delay: settings.delay,
            kind,
            target: victim,
            started: false,
            origin: court.courtiers[index].at,
            dir: [0.0, 1.0],
            left: 0,
        });
    }
}

/// One tick of the court (hovering courtiers and any echo in flight).
pub fn tick(cx: &mut Ctx<'_>, _rng: &mut Rng) {
    let boss = cx.entity.id();
    let taken = lock().as_mut().and_then(|courts| courts.remove(&boss));
    let Some(mut court) = taken else { return };
    court.tick += 1;
    let k = court.k;
    let aim = cx.aim_at(None, REACH);
    for c in &mut court.courtiers {
        if court.tick % 2 == 0 {
            let bob = (court.tick as f64 * 0.12 + c.phase).sin() * 0.12 * k;
            let yaw = aim
                .map(|a| shape::yaw_of(shape::flat_dir(c.at, a)))
                .unwrap_or(0.0);
            let heights = [2.5 * k, 1.55 * k, 0.75 * k];
            for (j, prop) in c.props.iter().enumerate() {
                let y = heights.get(j).copied().unwrap_or(1.0);
                prop.glide(cx.host, shape::up(c.at, y + bob), Some([yaw, 0.0]));
            }
        }
        if court.tick % 8 == 0 {
            look::puff(
                cx.host,
                cx.level,
                &Look::of(Pt::Soul).spread(0.25, 0.4, 0.25).speed(0.02).count(1),
                shape::up(c.at, 1.2 * k),
                Tier::Ambient,
            );
        }
    }
    let mut keep = Vec::new();
    for mut echo in std::mem::take(&mut court.echoes) {
        if advance(cx, &court.courtiers, &mut echo, k) {
            keep.push(echo);
        }
    }
    court.echoes = keep;
    if court.mimics_left <= 0 && court.echoes.is_empty() {
        // The court bows out.
        for c in &court.courtiers {
            for prop in &c.props {
                if let Some(at) = prop.position(&*cx.host) {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::Poof).spread(0.2, 0.3, 0.2).speed(0.04).count(6),
                        at,
                        Tier::Show,
                    );
                }
                prop.remove(cx.host);
            }
        }
        sound::play(
            cx.host,
            cx.level,
            "block.amethyst_block.chime",
            shape::up(aim.unwrap_or(court.courtiers[0].at), 1.0),
            1.4,
            0.6,
            Tier::Show,
        );
    } else {
        lock().get_or_insert_with(HashMap::new).insert(boss, court);
    }
}

/// The server is stopping / the lord died or left: remove every prop still belonging to `boss`.
pub fn clear(host: &mut dyn ServerHost, boss: u32) {
    let removed = lock().as_mut().and_then(|courts| courts.remove(&boss));
    if let Some(mut court) = removed {
        for c in &mut court.courtiers {
            for prop in c.props.drain(..) {
                prop.remove(host);
            }
        }
    }
}

fn play_cue(cx: &mut Ctx<'_>, at: P) {
    sound::play(
        cx.host,
        cx.level,
        "entity.vex.charge",
        shape::up(at, 1.2),
        1.6,
        0.6,
        Tier::Danger,
    );
    sound::play(
        cx.host,
        cx.level,
        "block.amethyst_block.chime",
        shape::up(at, 1.2),
        1.4,
        0.5,
        Tier::Danger,
    );
}

/// Advances one echo: its delay, its wind-up (teal danger, locked for the last ticks) and its
/// hit. False once it has landed.
fn advance(cx: &mut Ctx<'_>, courtiers: &[Courtier], echo: &mut Echo, k: f64) -> bool {
    let settings = Settings::load();
    let Some(courtier) = courtiers.get(echo.courtier) else {
        return false;
    };
    let origin = courtier.at;
    if echo.delay > 0 {
        echo.delay -= 1;
        if echo.delay <= 6 {
            // It gathers: a small teal ring turns at its feet.
            let ring = shape::ring(
                shape::up(origin, 0.14),
                0.9 * k,
                12,
                echo.delay as f64 * 0.3,
            );
            look::draw(cx.host, cx.level, &ECHO_AIM, &ring, Tier::Danger);
        }
        return true;
    }
    if !echo.started {
        echo.started = true;
        echo.origin = origin;
        let aim = cx
            .aim_at(echo.target, REACH * 1.5)
            .unwrap_or([origin[0], origin[1], origin[2] + 1.0]);
        echo.dir = shape::flat_dir(origin, aim);
        echo.left = settings.wind.max(2);
        play_cue(cx, origin);
    }
    let locked = echo.left <= LOCK;
    match echo.kind {
        EchoKind::Cleave => {
            let radius = settings.cleave_radius * k;
            let half = settings.cleave_half;
            let pts = hit::arc_points(origin, echo.dir, radius, half);
            hit::echo_danger(cx, &pts, locked);
            if echo.left == LOCK {
                sound::play(
                    cx.host,
                    cx.level,
                    "block.amethyst_block.chime",
                    shape::up(origin, 1.0),
                    1.6,
                    0.7,
                    Tier::Danger,
                );
            }
            if echo.left <= 1 {
                let blow = Blow::new(settings.cleave_damage, Kind::Physical).push(0.8, 0.3);
                let _ = hit::arc_hit(cx, origin, echo.dir, radius, half, 2.6 * k, blow);
                let trail = shape::arc(
                    shape::up(origin, 0.9 * k),
                    radius * 0.9,
                    echo.dir,
                    half * 2.0,
                    18,
                );
                look::draw(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Soul).spread(0.2, 0.2, 0.2).count(2),
                    &trail,
                    Tier::Show,
                );
                sound::play(
                    cx.host,
                    cx.level,
                    "entity.vex.ambient",
                    shape::up(origin, 1.0),
                    2.0,
                    0.8,
                    Tier::Danger,
                );
                return false;
            }
            echo.left -= 1;
            true
        }
        EchoKind::Scepter => {
            let radius = settings.scepter_radius * k;
            let pts = hit::disc_points(origin, radius);
            hit::echo_danger(cx, &pts, locked);
            if echo.left <= 1 {
                let blow = Blow::new(settings.scepter_damage, Kind::Physical).push(0.6, 0.3);
                hit::disc_hit(cx, origin, radius, 2.6 * k, blow);
                let ring = shape::ring(shape::up(origin, 0.16), radius, 24, 0.0);
                look::draw(
                    cx.host,
                    cx.level,
                    &Look::of(Pt::Soul).spread(0.15, 0.1, 0.15).count(2),
                    &ring,
                    Tier::Show,
                );
                sound::play(
                    cx.host,
                    cx.level,
                    "entity.vex.ambient",
                    shape::up(origin, 1.0),
                    2.0,
                    0.7,
                    Tier::Danger,
                );
                return false;
            }
            echo.left -= 1;
            true
        }
    }
}
