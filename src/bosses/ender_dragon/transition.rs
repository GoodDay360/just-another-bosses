//! A phase change: the dragon is invulnerable and does not fight while it remakes itself.
//!
//! It is drawn to the fountain at the centre of the island, hangs above it with its wings
//! spread, and the End answers: its light gathers in a crown of end rods, the deep chimneys of
//! the island send up crystal shards, the sky cracks with silent lightning, and the dragon's
//! health bar refills as the next phase begins. The transition's length varies a little, so
//! players cannot count the seconds.
use mod_api::{DragonPhase, EntityRef, ServerHost};

use crate::common::boss::Ctx;
use crate::common::fx;
use crate::common::phases::Phase;
use crate::common::rng::Rng;
use crate::common::speech;

use super::effects::{self, sparks};

/// Where the dragon hangs during the change: above the fountain at the island's heart.
const PERCH: [f64; 3] = [0.0, 78.0, 0.0];
/// The crown of end-rod light: how many, and its radius at the start and the end.
const CROWN: usize = 8;
const CROWN_FROM: f64 = 10.0;
const CROWN_TO: f64 = 3.0;
const CROWN_SCALE: f32 = 2.2;
/// The item shown as a mote of the crown.
const CROWN_ITEM: &str = "minecraft:end_rod";
const CROWN_GLOW: i32 = 0xC9B6FF;
/// How many shards rise from the fountain and how far apart they start.
const SHARDS: usize = 4;
const SHARD_ITEM: &str = "minecraft:end_crystal";
const SHARD_GLOW: i32 = 0x8A5CFF;
/// Ticks into the change that its title shows, and then its line.
const TITLE_AT: i32 = 2;
const LINE_AT: i32 = 26;
/// Ticks before the end over which the health bar refills.
const REFILL: i32 = 34;
/// Ticks between the silent lightning strikes.
const LIGHTNING_EVERY: i32 = 19;
/// The last moment: how far the ring's light reaches, and the push of the closing shockwave.
const WAKE_RADIUS: f32 = 9.0;
const WAKE_KNOCKBACK: f32 = 1.2;

pub struct Transition {
    /// The phase being entered (used to name and speak it).
    entering: usize,
    tick: i32,
    length: i32,
    /// The crown's displays, in order; and the shards'.
    crown: Vec<u32>,
    shards: Vec<u32>,
    titled: bool,
    spoke: bool,
    /// The health the bar is at when the refill starts (read once).
    refill_from: f32,
    /// Its words, read from the phase as it began.
    title: String,
    subtitle: String,
    line: String,
    speaker: String,
    color: String,
    reach: f64,
    /// What the dragon's bar refills to.
    max_health: f32,
}

impl Transition {
    /// Starts the change into `phase_index`. The boss sets it invulnerable first.
    pub fn start(
        cx: &mut Ctx<'_>,
        phase_index: usize,
        phase: &Phase,
        length: i32,
        reach: f64,
        rng: &mut Rng,
    ) -> Self {
        let max = cx.living.max_health(&*cx.host).unwrap_or(200.0);
        let refill_from = cx.living.health(&*cx.host).unwrap_or(0.0).max(0.5);
        // Bring it to the fountain and hold it there.
        cx.entity.teleport_to(cx.host, PERCH, Some([180.0, 0.0]));
        cx.entity.set_velocity(cx.host, [0.0, 0.0, 0.0]);
        if let Some(dragon) = cx.host.dragon(cx.entity) {
            dragon.set_phase(cx.host, DragonPhase::Hover);
        }
        // The roar: a deep growl under an old horn, then the sky answering.
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.ender_dragon.growl",
            PERCH,
            5.0,
            0.7,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:item.goat_horn.sound.7",
            PERCH,
            0.8,
            0.6,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:block.end_portal.spawn",
            PERCH,
            0.7,
            0.8,
        );
        if let Some(sparks) = sparks() {
            effects::burst(
                cx.host,
                cx.level,
                sparks.dragon_breath,
                PERCH,
                [3.0; 3],
                0.15,
                90,
            );
            effects::burst(
                cx.host,
                cx.level,
                sparks.portal,
                PERCH,
                [2.0; 3],
                0.3,
                120,
            );
        }
        // A crown of light around it, and crystal shards rising from the fountain.
        let mut crown = Vec::with_capacity(CROWN);
        for i in 0..CROWN {
            let a = i as f64 / CROWN as f64 * std::f64::consts::TAU;
            let at = [
                PERCH[0] + CROWN_FROM * a.cos(),
                PERCH[1],
                PERCH[2] + CROWN_FROM * a.sin(),
            ];
            let nbt = fx::item_display(CROWN_ITEM, CROWN_SCALE, CROWN_GLOW, 2);
            crown.extend(fx::summon_helper(
                cx.host,
                cx.dimension,
                "minecraft:item_display",
                at,
                nbt,
            ));
        }
        let mut shards = Vec::with_capacity(SHARDS);
        for i in 0..SHARDS {
            let a = i as f64 / SHARDS as f64 * std::f64::consts::TAU + 0.4;
            let at = [14.0 * a.cos(), 66.0, 14.0 * a.sin()];
            let nbt = fx::item_display(SHARD_ITEM, 1.4, SHARD_GLOW, 2);
            shards.extend(fx::summon_helper(
                cx.host,
                cx.dimension,
                "minecraft:item_display",
                at,
                nbt,
            ));
        }
        let _ = rng;
        Self {
            entering: phase_index,
            tick: 0,
            length,
            crown,
            shards,
            titled: false,
            spoke: false,
            refill_from,
            title: phase.rise_title.clone(),
            subtitle: phase.rise_subtitle.clone(),
            line: phase.rise_line.clone(),
            speaker: phase.name.clone(),
            color: phase.text_color.clone(),
            reach,
            max_health: max,
        }
    }

    /// The phase it is entering.
    pub fn entering(&self) -> usize {
        self.entering
    }

    /// One tick of it; true when the next phase is ready to begin.
    pub fn tick(&mut self, cx: &mut Ctx<'_>) -> bool {
        let t = self.tick;
        self.tick += 1;
        // Hold the dragon over the fountain: it does not move while it remakes itself.
        if let Some(at) = cx.position()
            && (at[0] - PERCH[0]).abs() + (at[1] - PERCH[1]).abs() + (at[2] - PERCH[2]).abs()
                > 2.0
        {
            cx.entity.teleport_to(cx.host, PERCH, None);
        }
        cx.entity.set_velocity(cx.host, [0.0, 0.0, 0.0]);
        if let Some(dragon) = cx.host.dragon(cx.entity)
            && !matches!(dragon.phase(&*cx.host), Some(DragonPhase::Hover))
        {
            // Its flight tries to take it away again: hold it in the hover phase.
            dragon.set_phase(cx.host, DragonPhase::Hover);
        }
        // Its title, then its line (the big text is the title; the line is chat).
        if !self.titled && t >= TITLE_AT {
            self.titled = true;
            speech::title(
                cx.host,
                cx.entity,
                self.reach,
                &self.title,
                &self.subtitle,
                &self.color,
            );
        }
        if !self.spoke && t >= LINE_AT {
            self.spoke = true;
            speech::say(
                cx.host,
                cx.entity,
                self.reach,
                &self.speaker,
                &self.line,
                &self.color,
            );
        }
        // The crown turns and closes in; the shards spiral up to it.
        let p = (t as f64 / self.length as f64).clamp(0.0, 1.0);
        let radius = CROWN_FROM + (CROWN_TO - CROWN_FROM) * p;
        let spin = t as f64 * 0.06;
        for (i, id) in self.crown.iter().enumerate() {
            if let Some(mote) = cx.host.entity(*id) {
                let a = spin + i as f64 / CROWN as f64 * std::f64::consts::TAU;
                let at = [
                    PERCH[0] + radius * a.cos(),
                    PERCH[1] + 1.5 * (t as f64 * 0.09 + i as f64).sin(),
                    PERCH[2] + radius * a.sin(),
                ];
                mote.teleport_to(cx.host, at, Some([(t * 11 % 360) as f32, 0.0]));
            }
        }
        for (i, id) in self.shards.iter().enumerate() {
            if let Some(shard) = cx.host.entity(*id) {
                let a = -spin * 0.7 + i as f64 / SHARDS as f64 * std::f64::consts::TAU;
                let r = 14.0 + p * 4.0;
                let at = [r * a.cos(), 66.0 + p * 10.0, r * a.sin()];
                shard.teleport_to(cx.host, at, Some([(t * 7 % 360) as f32, 0.0]));
            }
        }
        // Light and dust drawn into it, and the End's silent lightning in the distance.
        effects::dust(
            cx.host,
            cx.level,
            PERCH,
            [4.0, 2.0, 4.0],
            0.05,
            8,
            effects::LIGHT,
            1.6,
        );
        if let Some(sparks) = sparks() {
            let arms = fx::ring(PERCH, radius, 12, spin);
            effects::points(cx.host, cx.level, sparks.end_rod, &arms);
        }
        if t % LIGHTNING_EVERY == 0 {
            let a = (t as f64) * 1.7;
            let at = [26.0 * a.cos(), 70.0, 26.0 * a.sin()];
            cx.level.strike_lightning(cx.host, at, true);
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.lightning_bolt.thunder",
                at,
                1.2,
                0.6,
            );
        }
        // The bar refills over the last moment: the dragon's life coming back from the deep.
        let refill_start = self.length - REFILL;
        if t >= refill_start {
            let f = ((t - refill_start + 1) as f32 / REFILL as f32).clamp(0.0, 1.0);
            let target = self.refill_from + (self.max_health - self.refill_from) * f;
            effects::set_health(cx.host, cx.entity, target);
            if let Some(sparks) = sparks() {
                effects::burst(
                    cx.host,
                    cx.level,
                    sparks.portal,
                    PERCH,
                    [1.2, 1.0, 1.2],
                    0.15,
                    10,
                );
            }
            if t % 3 == 0 {
                fx::sound(
                    cx.host,
                    cx.level,
                    "minecraft:block.beacon.power_select",
                    PERCH,
                    1.5,
                    0.7,
                );
            }
        }
        if t < self.length {
            return false;
        }
        // The next phase: a last flare and a push that is not a hit.
        effects::set_health(cx.host, cx.entity, self.max_health);
        if let Some(sparks) = sparks() {
            effects::burst(
                cx.host,
                cx.level,
                sparks.explosion,
                PERCH,
                [2.0; 3],
                0.0,
                4,
            );
            effects::burst(
                cx.host,
                cx.level,
                sparks.end_rod,
                PERCH,
                [2.5; 3],
                0.4,
                160,
            );
            let ring = fx::ring([PERCH[0], PERCH[1] - 6.0, PERCH[2]], 6.0, 20, 0.0);
            effects::dense(cx.host, cx.level, sparks.dragon_breath, &ring, 2, 0.15);
        }
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.ender_dragon.growl",
            PERCH,
            6.0,
            0.9,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:entity.generic.explode",
            PERCH,
            4.0,
            0.7,
        );
        Self::wake(cx);
        if let Some(dragon) = cx.host.dragon(cx.entity) {
            // Back into the air, the vanilla way: the takeoff phase follows through.
            dragon.set_phase(cx.host, DragonPhase::Takeoff);
        }
        self.clean_up(cx.host);
        true
    }

    /// A push outward from the fountain: no damage, no blocks torn.
    fn wake(cx: &mut Ctx<'_>) {
        use mod_api::{ExplosionCalculator, ExplosionInteraction, ExplosionSettings};
        let calculator = ExplosionCalculator {
            explodes_blocks: false,
            damages_entities: false,
            knockback_multiplier: Some(WAKE_KNOCKBACK),
            immune_blocks: None,
        };
        let settings = ExplosionSettings {
            calculator: Some(calculator),
            ..ExplosionSettings::default()
        };
        let source: Option<EntityRef> = Some(cx.entity);
        let _ = cx.level.explode(
            cx.host,
            source,
            [PERCH[0], PERCH[1] - 10.0, PERCH[2]],
            WAKE_RADIUS,
            false,
            ExplosionInteraction::None,
            settings,
        );
    }

    /// Removes the crown and the shards (the phase is beginning, or the fight ended).
    pub fn clean_up(&mut self, host: &mut dyn ServerHost) {
        for id in self.crown.drain(..).chain(self.shards.drain(..)) {
            fx::discard_helper(host, id);
        }
    }
}
