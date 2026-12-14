//! The Yielding: the dragon's own mercy.
//!
//! It is a good creature, and it has held the Rift shut for longer than any of the players can
//! remember. Once, in its last phase and below `below_health` of its bar, it stops fighting. It
//! comes down to the fountain, folds its wings, and opens the light at its heart: for
//! `seconds`, every blow on it lands `damage_multiplier` times as hard. It is not a trick and
//! there is no second attack under it: a player who reads the moment can end the fight.
//!
//! The weak point is drawn by a display (`minecraft:end_crystal` in warm light) at its chest,
//! with a heartbeat and a light that gathers rather than threatens. It runs once per dragon
//! (`just_another_bosses.dragon_yielded` on the entity).
use mod_api::{DragonPhase, ServerHost};

use crate::common::boss::{Attack, Ctx, Progress};
use crate::common::config;
use crate::common::fx;
use crate::common::rng::Rng;
use crate::common::speech;

use super::art;
use super::effects::{self, sparks};
use super::guard;

/// Where it comes down to yield: above the fountain, low enough to be reached.
const PERCH: [f64; 3] = [0.0, 70.0, 0.0];
/// The light at its heart: what is shown, how big, and its warm glow.
const HEART_ITEM: &str = "minecraft:end_crystal";
const HEART_SCALE: f32 = 2.6;
const HEART_GLOW: i32 = 0xFFE6A8;
/// Ticks between its heartbeats.
const HEARTBEAT: i32 = 20;
/// The small motes that circle the opened heart.
const MOTES: usize = 3;
const MOTE_ITEM: &str = "minecraft:amethyst_shard";
const MOTE_SCALE: f32 = 1.8;

pub const CONFIG: &str = "\
[yield]
# Share of its health (0 to 1) in phase 3 at which it yields, once. 0 turns it off.
below_health = 0.5
# Seconds it stays yielded: it does not attack, and every hit on it is multiplied.
seconds = 7
# How much harder every hit lands while it yields.
damage_multiplier = 2.0
# What it says as it yields: the big text mid-screen and the chat line after its name.
title = \"I Yield\"
line = \"I have held this watch long enough. I am tired. Finish it.\"
# The colour of its words: light_purple, white, #RRGGBB...
text_color = \"light_purple\"
";

struct Settings {
    below_health: f32,
    ticks: i32,
    multiplier: f32,
    title: String,
    line: String,
    color: String,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(super::NAME);
        Self {
            below_health: values.ranged("yield.below_health", 0.5, 0.0, 1.0) as f32,
            ticks: (values.ranged("yield.seconds", 7.0, 1.0, 60.0) * 20.0) as i32,
            multiplier: values.ranged("yield.damage_multiplier", 2.0, 1.0, 10.0) as f32,
            title: values.text("yield.title", "I Yield"),
            line: values.text(
                "yield.line",
                "I have held this watch long enough. I am tired. Finish it.",
            ),
            color: values.text("yield.text_color", "light_purple"),
        }
    }

    /// Whether it is due: in the last phase, below its share of the bar, and not yet yielded.
    pub fn below_health(&self) -> f32 {
        self.below_health
    }
}

pub struct Yielding {
    id: u32,
    tick: i32,
    settings: Settings,
    heart: Option<u32>,
    motes: Vec<u32>,
}

impl Yielding {
    /// Whether the dragon should yield now (last phase, low bar, not yet). The boss reads the
    /// `yield.below_health` setting through [`Settings`] too, so this is its own copy.
    pub fn due(cx: &Ctx<'_>, yielded: bool) -> bool {
        let below = Settings::load().below_health();
        below > 0.0 && !yielded && cx.health_fraction() <= below
    }

    /// Begins the yielding: it comes down, opens its heart, and the fight is the players' to
    /// finish. Its line and title play as it lands.
    pub fn start(cx: &mut Ctx<'_>, _rng: &mut Rng, reach: f64) -> Self {
        let settings = Settings::load();
        guard::weaken(cx.entity.id(), settings.multiplier);
        cx.entity.teleport_to(cx.host, PERCH, Some([0.0, 0.0]));
        cx.entity.set_velocity(cx.host, [0.0, 0.0, 0.0]);
        if let Some(dragon) = cx.host.dragon(cx.entity) {
            // Perched and passive: the sitting phase neither strafes nor breathes.
            dragon.set_phase(cx.host, DragonPhase::SittingScanning);
        }
        // Its cue: a heartbeat under a dying light.
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.ender_dragon.growl",
            PERCH,
            4.0,
            0.5,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:block.beacon.deactivate",
            PERCH,
            2.0,
            0.6,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.warden.heartbeat",
            PERCH,
            1.2,
            0.7,
        );
        if let Some(sparks) = sparks() {
            effects::burst(
                cx.host,
                cx.level,
                sparks.end_rod,
                PERCH,
                [2.5; 3],
                0.2,
                80,
            );
            effects::dust(
                cx.host,
                cx.level,
                PERCH,
                [2.0; 3],
                0.05,
                40,
                effects::LIGHT,
                2.0,
            );
        }
        speech::title(
            cx.host,
            cx.entity,
            reach,
            &settings.title,
            "",
            &settings.color,
        );
        speech::say(
            cx.host,
            cx.entity,
            reach,
            super::OWN_NAME,
            &settings.line,
            &settings.color,
        );
        let mut motes = Vec::with_capacity(MOTES);
        for i in 0..MOTES {
            let a = i as f64 / MOTES as f64 * std::f64::consts::TAU;
            let at = [
                PERCH[0] + 2.2 * a.cos(),
                PERCH[1] - 3.0,
                PERCH[2] + 2.2 * a.sin(),
            ];
            motes.extend(art::display(cx, MOTE_ITEM, MOTE_SCALE, HEART_GLOW, at, 2));
        }
        Self {
            id: cx.entity.id(),
            tick: 0,
            settings,
            heart: None,
            motes,
        }
    }
}

impl Attack for Yielding {
    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng) -> Progress {
        let t = self.tick;
        self.tick += 1;
        // It holds its place over the fountain: it is not fighting back.
        if let Some(at) = cx.position()
            && (at[0] - PERCH[0]).abs() + (at[1] - PERCH[1]).abs() + (at[2] - PERCH[2]).abs()
                > 2.0
        {
            cx.entity.teleport_to(cx.host, PERCH, None);
        }
        cx.entity.set_velocity(cx.host, [0.0, 0.0, 0.0]);
        if let Some(dragon) = cx.host.dragon(cx.entity)
            && !matches!(
                dragon.phase(&*cx.host),
                Some(DragonPhase::SittingScanning)
            )
        {
            dragon.set_phase(cx.host, DragonPhase::SittingScanning);
        }
        // The light at its heart: one display, kept at its chest, pulsing with its heartbeat.
        if self.heart.is_none()
            && let Some(eyes) = cx.eyes()
        {
            let nbt = fx::item_display(HEART_ITEM, HEART_SCALE, HEART_GLOW, 2);
            self.heart = fx::summon_helper(
                cx.host,
                cx.dimension,
                "minecraft:item_display",
                [eyes[0], eyes[1] - 3.0, eyes[2]],
                nbt,
            );
        }
        if let Some(heart) = self.heart
            && let (Some(eyes), Some(mote)) = (cx.eyes(), cx.host.entity(heart))
        {
            let pulse = if (t / 10) % 2 == 0 { 0.25 } else { 0.0 };
            mote.teleport_to(
                cx.host,
                [eyes[0], eyes[1] - 3.0 + pulse, eyes[2]],
                Some([(t * 9 % 360) as f32, 0.0]),
            );
        }
        if let Some(sparks) = sparks() {
            if let Some(eyes) = cx.eyes() {
                let heart = [eyes[0], eyes[1] - 3.0, eyes[2]];
                // The motes circle the opened heart.
                for i in 0..self.motes.len() {
                    let id = self.motes[i];
                    let a = i as f64 / self.motes.len().max(1) as f64 * std::f64::consts::TAU
                        - t as f64 * 0.07;
                    let at = [
                        heart[0] + 2.2 * a.cos(),
                        heart[1] + 0.4 * (t as f64 * 0.15 + i as f64).sin(),
                        heart[2] + 2.2 * a.sin(),
                    ];
                    art::place(cx, id, at, (t * 13) as f32, 0.0);
                }
                effects::burst(
                    cx.host,
                    cx.level,
                    sparks.end_rod,
                    heart,
                    [0.7; 3],
                    0.02,
                    3,
                );
                effects::dust(
                    cx.host,
                    cx.level,
                    heart,
                    [0.8; 3],
                    0.03,
                    4,
                    effects::LIGHT,
                    1.2,
                );
                if t % HEARTBEAT == 0 {
                    fx::sound(
                        cx.host,
                        cx.level,
                        "minecraft:entity.warden.heartbeat",
                        heart,
                        1.4,
                        0.8,
                    );
                }
            }
        }
        if t + 1 >= self.settings.ticks {
            self.finish(cx);
            return Progress::Done;
        }
        Progress::Running
    }

    fn clean_up(&mut self, host: &mut dyn ServerHost) {
        guard::unweaken(self.id);
        if let Some(heart) = self.heart.take() {
            fx::discard_helper(host, heart);
        }
        for id in self.motes.drain(..) {
            fx::discard_helper(host, id);
        }
    }
}

impl Yielding {
    fn finish(&mut self, cx: &mut Ctx<'_>) {
        guard::unweaken(cx.entity.id());
        if let Some(heart) = self.heart.take() {
            fx::discard_helper(cx.host, heart);
        }
        for id in self.motes.drain(..) {
            fx::discard_helper(cx.host, id);
        }
        if let Some(dragon) = cx.host.dragon(cx.entity) {
            // Back to the sky, and the last stretch of the fight.
            dragon.set_phase(cx.host, DragonPhase::Takeoff);
        }
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.ender_dragon.growl",
            PERCH,
            4.0,
            1.0,
        );
    }
}
