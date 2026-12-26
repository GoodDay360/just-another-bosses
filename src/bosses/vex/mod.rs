//! The Unbidden Vex: a vex that was called once and never sent back. Two phases.
//!
//! Its fight is a rhythm puzzle: **Untouchable**. Between its moves the Vex is a ghost — hits
//! pass straight through it. It only turns solid in short **swing windows** (a golden glint rings
//! its feet) just before its cut lands; that is the only time it can be hurt. Its five moves each
//! open such windows: **Phase Slash** (it phases in beside you and cuts in a small circle),
//! **Spectral Echoes** (phantom copies of it sweep lanes crossing at you while the real Vex hangs
//! solid and can be struck to shatter them),
//! **Latched Grudge** (a grudge clings to its prey and pulses until you hit the Vex during one of
//! its wrenches), **Wail** (three widening rings of soul-scream; hit it in the wind-up to break
//! the scream) and **Grudge Blades** (spectral swords thrown at marked rings).
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crate::common::altar::{Altar, Trigger};
use mod_api::{EquipmentSlot, Host, ServerHost};

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::boss::{Attack, Boss, Ctx};
use crate::common::cine::budget::Tier as FxTier;
use crate::common::cine::look::{self, Look, Pt};
use crate::common::cine::shape::{self, P};
use crate::common::cine::sound::{Playing, Score, hit, roll};
use crate::common::cine::stage::{self, Column, Shockwave};
use crate::common::config;
use crate::common::health;
use crate::common::phases::PhaseSpec;
use crate::common::rng::Rng;
use crate::common::sizes;
use crate::common::variant::{self, Brain, Variant, VariantSpec};
use crate::common::rite::RiteSpec;

mod blades;
mod phantom;
mod grudge;
mod slash;
mod wail;
mod rite;

pub const KIND: &str = "minecraft:vex";
pub const NAME: &str = "vex";
pub const MARKER_TAG: &str = "just_another_bosses.vex";

const OWN_NAME: &str = "The Unbidden Vex";
const REACH: f64 = 32.0;
/// 26 x a vex's 14 HP = 364 effective HP: fast and small, but not a wall.
const FIGHT_SCALE: f64 = 26.0;

const SWORD: &str = "minecraft:iron_sword";

/// Its rite (`common::altar`).
pub const ALTAR: Altar = Altar {
    rows: &["L.P.L", ".....", "P.@.P", ".....", "L.P.L"],
    key: &[('L', "minecraft:soul_lantern"), ('P', "minecraft:dark_oak_planks")],
    trigger: Trigger::Offering("minecraft:iron_sword", 1),
};

const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: OWN_NAME,
        bar_color: "white",
        health_percent: 35.0,
        delay_seconds: None,
        death_line: "The summons frays, and the vex slips out of reach.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "An evoker summoned me and never dismissed me. I will not be sent back now.",
        text_color: "gray",
        // The shared size table (`common::sizes`) is the source of truth; this is its fallback.
        size: 3.0,
    },
    PhaseSpec {
        key: "phase_2",
        name: "The Grudge Unbound",
        bar_color: "yellow",
        health_percent: 65.0,
        delay_seconds: Some(7.0),
        death_line: "The summons is broken, and the vex is finally gone.",
        rise_title: "The Rift Opens",
        rise_subtitle: "The Grudge Unbound",
        rise_line: "The Rift answers the summons, and I am called back whole.",
        text_color: "gray",
        size: 3.0,
    },
];

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "vex",
    title: "The Unbidden Vex",
    description: "Send it back where it came from",
    icon: SWORD,
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Altar(&ALTAR),
};

pub const RITE: RiteSpec = RiteSpec {
    name: NAME,
    kind: KIND,
    marker: MARKER_TAG,
    altar: &ALTAR,
    icon: SWORD,
    glow: 0x8FA8D8,
    sound: "minecraft:entity.vex.ambient",
    show: Some(rite::grudge_takes_shape),
};

// --- The palette: spectral blue while a danger is choosing, sold amber once it is locked ------

/// A danger still being aimed.
pub const BLUE: u32 = 0x8FB4FF;
/// A danger locked in: sold amber.
pub const AMBER: u32 = 0xFFE27A;
/// A "this is where it appears" hint.
pub const GHOST: u32 = 0x4C6BAA;
/// The golden glint of a swing window: the Vex is solid.
pub const SOLID: u32 = 0xFFD75A;
/// Ticks a danger stays amber before it lands.
pub const LOCK: i32 = 7;

pub const AIM: Look = Look::dust(BLUE, 1.5);
pub const LOCKED: Look = Look::dust(AMBER, 1.8);
pub const PALETTE: crate::common::cine::tell::Palette =
    crate::common::cine::tell::Palette::new(AIM, LOCKED, LOCK);

const ARRIVAL: Score = &[
    hit(0, "entity.vex.ambient", 0.65, 4.0),
    hit(0, "entity.vex.charge", 0.7, 3.0),
    roll(5, "entity.vex.ambient", 0.85, 2.5, 3, 5, 0.07),
    hit(24, "entity.vex.attack", 0.8, 3.5),
];
const DEATH: Score = &[
    hit(0, "entity.vex.death", 0.6, 4.5),
    hit(0, "entity.vex.hurt", 0.7, 4.0),
    roll(4, "entity.vex.ambient", 0.9, 2.5, 3, 5, -0.08),
    hit(22, "block.glass.break", 0.75, 3.0),
];

static SPEC: VariantSpec = VariantSpec {
    name: NAME,
    kind: KIND,
    own_name: OWN_NAME,
    reach: REACH,
    phases: &PHASES,
    advancement: &ADVANCEMENT,
    fight_scale: FIGHT_SCALE,
    vanilla_melee: 3.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    first_cooldown: 30,
    recovery_seconds: 1.0,
    base_armor: 5.0,
    base_toughness: 2.0,
    melee_damage: 12.0,
    knockback: 0.1,
    fire_resistance: false,
    icon: SWORD,
    glow: 0x8FA8D8,
    transition_sound: "minecraft:entity.vex.ambient",
    death_sound: "minecraft:entity.vex.death",
};

pub fn is_marked(host: &dyn Host, id: u32) -> bool {
    crate::common::phases::is_marked(host, id, MARKER_TAG)
}

pub fn new(id: u32) -> Box<dyn Boss> {
    Box::new(Variant::new(id, &SPEC, Hex::new()))
}

pub fn config_text() -> String {
    let mut text = String::from(
        "# The Unbidden Vex, a vex that was called once and never dismissed. Saved changes apply\n\
         # within a second.\n",
    );
    text.push_str(&variant::config_text(&SPEC));
    for phase in &PHASES {
        text.push('\n');
        text.push_str(&phase.config());
    }
    text.push_str(slash::CONFIG);
    text.push_str(phantom::CONFIG);
    text.push_str(grudge::CONFIG);
    text.push_str(wail::CONFIG);
    text.push_str(blades::CONFIG);
    text.push_str(
        "\n[rite]\n\
         # How many iron swords the altar's offering needs.\n\
         offerings = 1\n",
    );
    text
}

// --- Shared helpers -------------------------------------------------------------------------

/// The boss's scale relative to this folder's tuned constants (1.0 at the shared table's scale).
pub fn scaled(base: f64) -> f64 {
    base * sizes::scale_for(NAME, PHASES[0].key, PHASES[0].size) / PHASES[0].size
}

/// Draws a danger: blue while it can still move, amber once locked.
pub fn danger(cx: &mut Ctx<'_>, points: &[P], left: i32) {
    PALETTE.draw(cx, points, left);
}

/// A marked circle: the outer ring is the true hitbox and the inner ring grows to meet it as
/// `left` runs out (the last `LOCK` ticks in the locked look).
pub fn mark_points(at: P, radius: f64, left: i32, total: i32) -> Vec<P> {
    let ground = shape::up(at, 0.12);
    let n = ((radius * 8.0) as usize).clamp(12, 52);
    let mut points = shape::ring(ground, radius, n, 0.0);
    let grow = 1.0 - (left - 1).max(0) as f64 / total.max(1) as f64;
    let inner = (radius * grow).max(0.22);
    points.extend(shape::ring(
        ground,
        inner,
        ((n as f64) * grow) as usize + 4,
        left as f64 * 0.15,
    ));
    points
}

/// The ground under a spot.
pub fn ground_at(cx: &Ctx<'_>, spot: P) -> P {
    cx.ground_below(shape::up(spot, 0.5), 2.0, 8.0)
        .unwrap_or([spot[0], spot[1], spot[2]])
}

/// The ground under a spot where a strike will land.
pub fn landing(cx: &Ctx<'_>, target: P) -> P {
    cx.ground_below(shape::up(target, 0.5), 2.0, 6.0).unwrap_or(target)
}

/// Hits everyone inside `radius` of `center` (flat, within `height`), falloff from full at the
/// centre to `edge` at the rim. The blow arrives from `from`.
pub fn hit_disc(
    cx: &mut Ctx<'_>,
    center: P,
    radius: f64,
    height: f64,
    from: P,
    blow: crate::common::strike::Blow,
    edge: f32,
) -> Vec<mod_api::EntityRef> {
    use crate::common::strike;
    let mut struck = Vec::new();
    for (entity, at) in strike::within(cx, center, radius, height) {
        let d = shape::flat_distance(at, center);
        let k = 1.0 - (1.0 - edge) * (d / radius.max(0.01)) as f32;
        let b = crate::common::strike::Blow {
            damage: blow.damage * k,
            ..blow
        };
        if strike::land(cx, entity, from, b, None) {
            struck.push(entity);
        }
    }
    struck
}

/// Puts Slowness on `victims` for `ticks`. Milk clears it.
pub fn apply_slow(cx: &mut Ctx<'_>, victims: &[mod_api::EntityRef], ticks: i32) {
    let Some(key) = cx.host.effect_key("minecraft:slowness") else {
        return;
    };
    let active = mod_api::ActiveEffect::new(key, ticks.max(1), 0, false, true, true);
    for &entity in victims {
        if let Some(living) = cx.host.living(entity) {
            living.add_effect(cx.host, &active);
        }
    }
}

/// Queue a score at a spot for an attack to tick.
pub fn score(sound: &mut Vec<(P, Playing)>, at: P, s: Score) {
    sound.push((at, Playing::new(s)));
}

/// A single sound now, paid from the danger pool.
pub fn warn_sound(cx: &mut Ctx<'_>, sound_id: &str, at: P, volume: f32, pitch: f32) {
    crate::common::cine::sound::play(cx.host, cx.level, sound_id, at, volume, pitch, FxTier::Danger);
}

/// Whether the Vex took damage since `start_health`.
pub fn struck(cx: &Ctx<'_>, start_health: f32) -> bool {
    cx.living
        .health(&*cx.host)
        .is_some_and(|health| health < start_health - 0.001)
}

/// The swing-window glint: a golden ring and sparks at its feet. Drawn every tick it is solid.
pub fn solid(cx: &mut Ctx<'_>, k: f64, tick: i32) {
    let Some(feet) = cx.position() else { return };
    let ring = shape::ring(shape::up(feet, 0.15), 1.15 * k, 14, tick as f64 * 0.2);
    look::draw(cx.host, cx.level, &Look::dust(SOLID, 1.7), &ring, FxTier::Danger);
    look::puff(
        cx.host,
        cx.level,
        &Look::tinted(Pt::EnchantedHit, SOLID)
            .spread(0.5 * k, 0.7 * k, 0.5 * k)
            .count(2),
        shape::up(feet, 1.2 * k),
        FxTier::Danger,
    );
}

/// Switches the Vex's tangibility (and its hitbox of visibility in the hit hooks).
pub fn set_solid(flag: &AtomicBool, on: bool) {
    flag.store(on, Ordering::Relaxed);
}

/// Writes the Vex's real health scale back, for a tick it is solid (undoing `set_invulnerable`).
fn refresh_scale(cx: &Ctx<'_>) {
    let v = config::current(NAME);
    let health_scale = v.ranged("boss.health_scale", FIGHT_SCALE, 0.01, 1000.0);
    let extra = v.ranged(
        "boss.extra_player_health_scale",
        health::EXTRA_PLAYER_HEALTH_SCALE,
        0.0,
        100.0,
    );
    let max_players = v.count("boss.max_scaled_players", health::MAX_SCALED_PLAYERS, 0, 1000);
    let players = cx.fighters(REACH).len();
    let fight = health::scale_for(health_scale, extra, players, max_players);
    health::update(cx.entity.id(), fight);
}

// --- The brain ------------------------------------------------------------------------------

struct Hex {
    last: Option<u32>,
    last_move: Option<u8>,
    tangible: Arc<AtomicBool>,
    aura_in: i32,
}

impl Hex {
    fn new() -> Self {
        Self {
            last: None,
            last_move: None,
            tangible: Arc::new(AtomicBool::new(false)),
            aura_in: 0,
        }
    }

    fn choose(&self, rng: &mut Rng, low: bool, phase: usize) -> u8 {
        let mut options: Vec<(u8, f64)> = if phase == 0 {
            // Phase 1: Phase Slash, Wail and Grudge Blades only.
            vec![
                (0, 1.2),  // Phase Slash
                (3, 0.8),  // Wail
                (4, 1.0),  // Grudge Blades
            ]
        } else {
            vec![
                (0, 1.2),                            // Phase Slash
                (1, 1.0),                            // Spectral Echoes
                (2, 0.9),                            // Latched Grudge
                (3, if low { 1.15 } else { 0.7 }),   // Wail
                (4, 1.0),                            // Grudge Blades
            ]
        };
        if let Some(last) = self.last_move {
            for (move_, weight) in options.iter_mut() {
                if *move_ == last {
                    *weight *= 0.25;
                }
            }
        }
        let total: f64 = options.iter().map(|(_, w)| w).sum();
        let mut roll = rng.unit() * total;
        for (move_, weight) in &options {
            roll -= weight;
            if roll < 0.0 {
                return *move_;
            }
        }
        options.last().map_or(0, |(m, _)| *m)
    }
}

impl Brain for Hex {
    fn transition(
        &mut self,
        _from: usize,
    ) -> Option<Box<dyn crate::common::phases::Prelude>> {
        Some(Box::new(rite::GrudgeUnbound::new()))
    }

    fn dress(&mut self, cx: &mut Ctx<'_>) {
        if let Some(item) = variant::gear(cx.host, SWORD, "The Grudge", true) {
            let _ = cx.living.set_equipment(cx.host, EquipmentSlot::MainHand, Some(item));
        }
    }

    fn pick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, phase: usize) -> Option<Box<dyn Attack>> {
        let target = cx.pick_target(rng, REACH, self.last)?;
        self.last = Some(target.id());
        self.tangible.store(false, Ordering::Relaxed);
        // Phase 2 fights with the full kit from the very start.
        let low = phase > 0;
        let move_ = self.choose(rng, low, phase);
        let k = scaled(1.0);
        let flag = &self.tangible;
        let attack: Option<Box<dyn Attack>> = match move_ {
            0 => slash::PhaseSlash::start(cx, rng, target.id(), low, k, flag)
                .map(|a| Box::new(a) as Box<dyn Attack>),
            1 => phantom::SpectralEchoes::start(cx, rng, target.id(), low, k, flag)
                .map(|a| Box::new(a) as Box<dyn Attack>),
            2 => grudge::LatchedGrudge::start(cx, rng, target.id(), low, k, flag)
                .map(|a| Box::new(a) as Box<dyn Attack>),
            3 => wail::Wail::start(cx, rng, target.id(), low, k, flag)
                .map(|a| Box::new(a) as Box<dyn Attack>),
            _ => blades::GrudgeBlades::start(cx, rng, target.id(), low, k, flag)
                .map(|a| Box::new(a) as Box<dyn Attack>),
        };
        if attack.is_some() {
            self.last_move = Some(move_);
        }
        attack
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, _phase: usize) {
        // Untouchable: only solid during a swing window an attack opened.
        if self.tangible.load(Ordering::Relaxed) {
            refresh_scale(cx);
        } else {
            health::set_invulnerable(cx.entity.id());
        }
        self.aura_in -= 1;
        if self.aura_in <= 0 {
            self.aura_in = 5;
            if let Some(feet) = cx.position() {
                let k = scaled(1.0);
                // Spectral wisps trail off it while it is a ghost.
                let ghost = !self.tangible.load(Ordering::Relaxed);
                let look = if ghost {
                    Look::dust(BLUE, 1.1)
                } else {
                    Look::dust(SOLID, 1.2)
                };
                look::puff(
                    cx.host,
                    cx.level,
                    &look.spread(0.4 * k, 0.5 * k, 0.4 * k).speed(0.02).count(1),
                    shape::up(feet, 1.1 * k),
                    FxTier::Ambient,
                );
                if ghost && rng.unit() < 0.4 {
                    look::puff(
                        cx.host,
                        cx.level,
                        &Look::of(Pt::LargeSmoke).spread(0.25 * k, 0.3 * k, 0.25 * k).count(1),
                        shape::up(feet, 0.8 * k),
                        FxTier::Ambient,
                    );
                }
            }
        }
    }

    fn enter(&mut self, cx: &mut Ctx<'_>, _phase: usize) {
        let Some(feet) = cx.position() else { return };
        let k = scaled(1.0);
        let at = shape::up(feet, 0.1);
        stage::play(
            cx.host,
            cx.dimension,
            stage::Sound::new(shape::up(feet, 1.2 * k), ARRIVAL),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(at, 4.6 * k, 14, Look::dust(BLUE, 1.7)).trail(Look::of(Pt::LargeSmoke)),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(
                at,
                3.2 * k,
                0.5 * k,
                12,
                18,
                Look::of(Pt::EnchantedHit).spread(0.15, 0.35, 0.15),
            ),
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::LargeSmoke).spread(0.6 * k, 0.5 * k, 0.6 * k).count(20),
            shape::up(feet, 0.8 * k),
            FxTier::Show,
        );
    }

    fn rate(&self, phase: usize, health: f32) -> f64 {
        if phase == 0 {
            0.75
        } else if health > 0.5 {
            1.0
        } else {
            1.45
        }
    }

    fn death(&mut self, cx: &mut Ctx<'_>) {
        self.tangible.store(false, Ordering::Relaxed);
        let Some(feet) = cx.position() else { return };
        let k = scaled(1.0);
        let at = shape::up(feet, 0.1);
        stage::play(
            cx.host,
            cx.dimension,
            stage::Sound::new(shape::up(feet, 1.0 * k), DEATH),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Column::new(
                at,
                4.0 * k,
                0.6 * k,
                16,
                28,
                Look::of(Pt::LargeSmoke).spread(0.2, 0.4, 0.2),
            ),
        );
        stage::play(
            cx.host,
            cx.dimension,
            Shockwave::new(at, 5.5 * k, 18, Look::dust(BLUE, 1.8)).trail(Look::of(Pt::EnchantedHit)),
        );
        look::puff(
            cx.host,
            cx.level,
            &Look::of(Pt::EnchantedHit).spread(0.7 * k, 0.7 * k, 0.7 * k).count(24),
            shape::up(feet, 1.0 * k),
            FxTier::Show,
        );
    }

    fn clean(&mut self, _host: &mut dyn ServerHost) {
        self.tangible.store(false, Ordering::Relaxed);
    }
}
