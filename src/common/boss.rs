//! What every boss and attack is built on.
//!
//! ## How a boss should feel: Elden Ring-style, a notch easier
//! (the full list is "Design direction" in `CLAUDE.md`)
//! - Readable telegraphs: the danger zone shown is exactly the zone that hurts.
//! - Punishing but fair: big hits, every one dodgeable, no unavoidable chip damage.
//! - Break the rhythm: jittered timing and delayed attacks, each with its own tell.
//! - Openings: a recovery window after a big attack, to punish the boss.
//! - Phase 2: a dramatic transition at a health threshold, then a meaner moveset.
//! - Never spam: cooldowns between signature attacks; more players means more pressure,
//!   never a wall of damage.
//!
//! ## Clean-up: a fight must never leave anything behind
//! (the full rules are "Clean-up" in `CLAUDE.md`)
//! - Summon helper entities only with `fx::summon_helper`, remove them with
//!   `fx::discard_helper`: the server stopping sweeps every tracked one before the last save,
//!   and one saved anyway is refused when it loads.
//! - `clean_up` removes the helpers and undoes every saved change to the boss's own entity
//!   (AI pause, modifiers, effects...). It runs when the boss leaves and when the server stops.
//!
//! - A [`Boss`] is one entity's brain: it decides which attack to use and when.
//! - An [`Attack`] is one move, started by its boss and ticked until it says it's done.
//! - A [`Ctx`] is what both are handed each tick: the game, and the boss's entity and level.
use mod_api::{BlockState, EntityRef, HostBlockStates, LevelRef, LivingRef, ServerHost};

use crate::common::rng::Rng;

/// One tracked entity's boss logic. Made by `bosses::create` when the entity joins a level,
/// ticked once per server tick, dropped when it leaves.
pub trait Boss: Send {
    /// One server tick of the boss, while its entity is alive and loaded.
    fn tick(&mut self, cx: &mut Ctx<'_>);

    /// The fight is over for now: the entity left (death, unload, dimension change) or the
    /// server is stopping. Remove whatever the boss summoned and undo whatever it changed on
    /// its entity that would be saved with it (an AI pause). The entity may already be gone.
    fn clean_up(&mut self, host: &mut dyn ServerHost);
}

/// No single ability may run longer than this (60 s): shared brains force-end a stuck attack
/// and clean it up, so no boss can ever lock its own fight.
pub const ATTACK_WATCHDOG: i32 = 1200;

/// Whether an attack keeps going.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Progress {
    Running,
    Done,
}

/// One move of a boss, from its wind-up to its last hit.
pub trait Attack: Send {
    /// One tick of the attack. `Done` ends it; the boss then picks its next move.
    fn tick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng) -> Progress;

    /// Whether the boss can't be hurt while it runs (its shield).
    fn shields(&self) -> bool {
        false
    }

    /// The boss left mid-attack: remove what the attack summoned (display entities and such).
    fn clean_up(&mut self, host: &mut dyn ServerHost);
}

/// The boss an attack or brain is running for, this tick.
pub struct Ctx<'a> {
    pub host: &'a mut dyn ServerHost,
    /// The level's dimension id (`minecraft:overworld`), for calls such as `summon`.
    pub dimension: &'a str,
    pub level: LevelRef,
    pub entity: EntityRef,
    pub living: LivingRef,
}

impl Ctx<'_> {
    /// The boss's feet.
    pub fn position(&self) -> Option<[f64; 3]> {
        self.entity.position(&*self.host)
    }

    /// The boss's eyes: where its beams and projectiles start.
    pub fn eyes(&self) -> Option<[f64; 3]> {
        self.entity.eye_position(&*self.host)
    }

    /// The ground under `at`: the first surface to stand on (with a block of air over it),
    /// searching down from `at` (or, when `at` is inside a hill, from the hill's top, at most
    /// `up` blocks above) to `down` below it, in half blocks so slabs count. Never climbs onto
    /// a roof over `at`. Keeps `at`'s x and z. None over a drop deeper than `down`, or in
    /// unloaded chunks.
    pub fn ground_below(&self, at: [f64; 3], up: f64, down: f64) -> Option<[f64; 3]> {
        let host = &*self.host;
        let [x, y, z] = at;
        let air = |feet: f64| [x - 0.2, feet + 0.01, z - 0.2, x + 0.2, feet + 1.0, z + 0.2];
        let base = (y * 2.0).floor() / 2.0;
        let mut top = base;
        while top < base + up && self.level.has_collisions(host, air(top))? {
            top += 0.5;
        }
        let steps = ((top - base + down) * 2.0) as i32;
        (0..=steps).find_map(|k| {
            let feet = top - k as f64 * 0.5;
            let floor = [x - 0.2, feet - 0.25, z - 0.2, x + 0.2, feet - 0.01, z + 0.2];
            let open = !self.level.has_collisions(host, air(feet))?;
            let solid = self.level.has_collisions(host, floor)?;
            (open && solid).then_some([x, feet, z])
        })
    }

    /// The mob's current attack target, when it has one.
    pub fn target(&self) -> Option<LivingRef> {
        self.host.mob(self.entity)?.target(&*self.host)
    }

    /// Where the current target stands, when it is within `reach` blocks and not one of the
    /// boss's own (its kind, or a helper).
    pub fn target_position(&self, reach: f64) -> Option<[f64; 3]> {
        let target = self.target()?.entity();
        if self.is_ally(target) {
            return None;
        }
        let at = target.position(&*self.host)?;
        let from = self.position()?;
        (distance(at, from) <= reach).then_some(at)
    }

    /// Whether `entity` is one of the boss's own: itself, a summoned helper, or its own kind
    /// (its kin, which it never attacks).
    pub fn is_ally(&self, entity: EntityRef) -> bool {
        let host = &*self.host;
        if entity.id() == self.entity.id() || crate::common::fx::is_helper(entity.id()) {
            return true;
        }
        let kind = |entity: EntityRef| {
            entity
                .kind(host)
                .map(|kind| kind.id(host).as_str().to_owned())
        };
        match (kind(entity), kind(self.entity)) {
            (Some(kind), Some(own)) => kind == own,
            _ => false,
        }
    }

    /// Whether an attack may fall on `entity`: it is alive, not one of the boss's own, and is
    /// either a player or the mob the boss is after. Bystander mobs are spared.
    pub fn hits(&self, entity: EntityRef) -> bool {
        if self.is_ally(entity) {
            return false;
        }
        let host = &*self.host;
        let alive = host
            .living(entity)
            .and_then(|living| living.health(host))
            .is_some_and(|health| health > 0.0);
        if !alive {
            return false;
        }
        let player = entity
            .kind(host)
            .is_some_and(|kind| kind.id(host).as_str() == "minecraft:player");
        player
            || self
                .target()
                .is_some_and(|target| target.entity().id() == entity.id())
    }

    /// The players in the fight, plus the mob the boss is after when that is not one of its
    /// own. Attacks may fall on them; other nearby mobs are not pulled in.
    pub fn victims(&self, reach: f64) -> Vec<EntityRef> {
        let mut victims = self.fighter_entities(reach);
        if let Some(target) = self.target().map(|living| living.entity())
            && !victims.contains(&target)
            && self.hits(target)
            && let (Some(at), Some(from)) = (target.position(&*self.host), self.position())
            && distance(at, from) <= reach
        {
            victims.push(target);
        }
        victims
    }

    /// Where each player in the fight stands: alive, in survival or adventure, in this level and
    /// within `reach` blocks of the boss.
    /// Health over max health, 0 to 1 (1 when unknown).
    pub fn health_fraction(&self) -> f32 {
        let host = &*self.host;
        match (self.living.health(host), self.living.max_health(host)) {
            (Some(health), Some(max)) if max > 0.0 => (health / max).clamp(0.0, 1.0),
            _ => 1.0,
        }
    }

    pub fn fighters(&self, reach: f64) -> Vec<[f64; 3]> {
        let host = &*self.host;
        self.fighter_entities(reach)
            .into_iter()
            .filter_map(|entity| entity.position(host))
            .collect()
    }

    /// The players in the fight (alive, in survival or adventure, within `reach`).
    pub fn fighter_entities(&self, reach: f64) -> Vec<EntityRef> {
        let host = &*self.host;
        let Some(from) = self.position() else {
            return Vec::new();
        };
        let players = self.level.online_players(host).unwrap_or_default();
        players
            .into_iter()
            .filter(|player| {
                player.is_creative(host) == Some(false) && player.is_spectator(host) == Some(false)
            })
            .map(|player| player.entity())
            .filter(|entity| {
                host.living(*entity)
                    .and_then(|living| living.health(host))
                    .is_some_and(|health| health > 0.0)
            })
            .filter(|entity| {
                entity
                    .position(host)
                    .is_some_and(|at| distance(at, from) <= reach)
            })
            .collect()
    }

    /// Who an attack goes after: one of the players in the fight or what the boss is already
    /// after, at random, the nearer likelier, and `last` (the previous attack's) less likely,
    /// so it turns from one to another. Its own AI is turned on the pick too.
    pub fn pick_target(
        &mut self,
        rng: &mut Rng,
        reach: f64,
        last: Option<u32>,
    ) -> Option<EntityRef> {
        let from = self.position()?;
        let mut options = self.fighter_entities(reach);
        if let Some(target) = self.target().map(|living| living.entity())
            && !options.contains(&target)
            && self.hits(target)
            && target
                .position(&*self.host)
                .is_some_and(|at| distance(at, from) <= reach)
        {
            options.push(target);
        }
        let host = &*self.host;
        let weights: Vec<f64> = options
            .iter()
            .map(|entity| {
                let d = entity.position(host).map_or(reach, |at| distance(at, from));
                let near = 1.0 / (1.0 + d / NEAR_WEIGHT_BLOCKS);
                if Some(entity.id()) == last && options.len() > 1 {
                    near * REPEAT_TARGET_WEIGHT
                } else {
                    near
                }
            })
            .collect();
        let total: f64 = weights.iter().sum();
        if options.is_empty() || total <= 0.0 {
            return None;
        }
        let mut pick = rng.unit() * total;
        let index = weights
            .iter()
            .position(|w| {
                pick -= w;
                pick < 0.0
            })
            .unwrap_or(options.len() - 1);
        let chosen = options[index];
        if let (Some(mob), Some(living)) = (self.host.mob(self.entity), self.host.living(chosen)) {
            mob.set_target(self.host, Some(living));
        }
        Some(chosen)
    }

    /// Where an attack aims: its `focus` while it's alive and within `reach`; else the nearest
    /// player in the fight, else what the boss is after. None when there's nobody.
    pub fn aim_at(&self, focus: Option<u32>, reach: f64) -> Option<[f64; 3]> {
        let host = &*self.host;
        let from = self.position()?;
        let alive = |entity: EntityRef| {
            host.living(entity)
                .and_then(|living| living.health(host))
                .is_some_and(|health| health > 0.0)
        };
        if let Some(entity) = focus.and_then(|id| host.entity(id))
            && alive(entity)
            && let Some(at) = entity.position(host)
            && distance(at, from) <= reach
        {
            return Some(at);
        }
        self.fighters(reach)
            .into_iter()
            .min_by(|a, b| distance(*a, from).total_cmp(&distance(*b, from)))
            .or_else(|| self.target_position(reach))
    }
}

pub fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// `at` moved up by `dy`.
pub fn lift(at: [f64; 3], dy: f64) -> [f64; 3] {
    [at[0], at[1] + dy, at[2]]
}

/// Whether `entity` holds up a shield (or any blocking item) against a blow from `from`:
/// blocking, and facing it (within 90 degrees, as vanilla's shield; or looking up, against a
/// blow from above). The hand it guards with, or None. Bosses check this themselves before a
/// hit, so a guard holds whatever the hit's source is.
/// How quickly a target's pull fades with distance (`Ctx::pick_target`): at this many blocks,
/// half as likely as one right beside it.
const NEAR_WEIGHT_BLOCKS: f64 = 12.0;
/// How likely the previous attack's target is picked again, against another as near.
const REPEAT_TARGET_WEIGHT: f64 = 0.35;

/// [`guarding`], for a blow of `kind`: only a kind a shield can stop (`damage::Kind::blockable`).
pub fn guarding_against(
    host: &dyn mod_api::Host,
    entity: EntityRef,
    from: [f64; 3],
    kind: crate::common::damage::Kind,
) -> Option<mod_api::EquipmentSlot> {
    if kind.blockable() {
        guarding(host, entity, from)
    } else {
        None
    }
}

pub fn guarding(
    host: &dyn mod_api::Host,
    entity: EntityRef,
    from: [f64; 3],
) -> Option<mod_api::EquipmentSlot> {
    let living = host.living(entity)?;
    if living.is_blocking(host) != Some(true) {
        return None;
    }
    let slot = match living.used_item_hand(host)? {
        mod_api::Hand::Main => mod_api::EquipmentSlot::MainHand,
        mod_api::Hand::Off => mod_api::EquipmentSlot::OffHand,
    };
    let at = entity.eye_position(host)?;
    let look = entity.view_vector(host)?;
    faces(at, look, from).then_some(slot)
}

/// Whether one at `at` looking along `look` faces a blow from `from`: within 90 degrees of it
/// on the flat (or right on top of it), or looking up.
fn faces(at: [f64; 3], look: [f64; 3], from: [f64; 3]) -> bool {
    let to = [from[0] - at[0], from[2] - at[2]];
    let len = (to[0] * to[0] + to[1] * to[1]).sqrt();
    len < 0.5 || look[0] * to[0] + look[2] * to[1] > 0.0 || look[1] > 0.5
}

/// A guard taking a blow of `damage`, as vanilla's shield does: its clang, and its wear
/// (1 + the damage, for blows of 3 or more).
pub fn block(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: EntityRef,
    slot: mod_api::EquipmentSlot,
    damage: f32,
) {
    if let Some(living) = host.living(entity) {
        let wear = if damage >= 3.0 {
            1 + damage.floor() as i32
        } else {
            0
        };
        if wear > 0 {
            living.hurt_and_break(host, slot, wear);
        }
    }
    if let Some(at) = entity.position(&*host) {
        crate::common::fx::sound(host, level, "minecraft:item.shield.block", at, 1.0, 0.8);
    }
}

/// A block must reach this far inside the body to be broken: one it merely leans against stays.
const BREAK_INSET: f64 = 1.0 / 64.0;

/// A block whose breaking would spill or delete stored items: the bosses must leave these
/// where they are, so players can come back for what they dropped.
pub fn keeps_items(cx: &Ctx<'_>, state: BlockState) -> bool {
    let Some(name) = cx.host.block_state_string(state) else {
        return false;
    };
    let base = name.split('[').next().unwrap_or(&name);
    base.contains("shulker_box")
        || matches!(
            base,
            "minecraft:chest"
                | "minecraft:trapped_chest"
                | "minecraft:barrel"
                | "minecraft:hopper"
                | "minecraft:dispenser"
                | "minecraft:dropper"
                | "minecraft:furnace"
                | "minecraft:blast_furnace"
                | "minecraft:smoker"
                | "minecraft:brewing_stand"
                | "minecraft:beacon"
                | "minecraft:lectern"
                | "minecraft:decorated_pot"
                | "minecraft:flower_pot"
                | "minecraft:campfire"
                | "minecraft:soul_campfire"
                | "minecraft:jukebox"
                | "minecraft:chiseled_bookshelf"
                | "minecraft:crafter"
                | "minecraft:ender_chest"
                | "minecraft:enchanting_table"
                | "minecraft:anvil"
                | "minecraft:chipped_anvil"
                | "minecraft:damaged_anvil"
                | "minecraft:grindstone"
                | "minecraft:smithing_table"
                | "minecraft:cartography_table"
                | "minecraft:loom"
                | "minecraft:stonecutter"
                | "minecraft:fletching_table"
        )
}

/// Whether the body would enter a block that even a boss cannot break. Breakable blocks
/// merely slow it by being torn away at each lunge tick.
pub fn blocked_by_unbreakable(cx: &Ctx<'_>, body: [f64; 6]) -> bool {
    let states = cx.host.block_states();
    let (x0, x1) = (
        (body[0] + BREAK_INSET).floor() as i32,
        (body[3] - BREAK_INSET).floor() as i32,
    );
    let (y0, y1) = (
        (body[1] + BREAK_INSET).floor() as i32,
        (body[4] - BREAK_INSET).floor() as i32,
    );
    let (z0, z1) = (
        (body[2] + BREAK_INSET).floor() as i32,
        (body[5] - BREAK_INSET).floor() as i32,
    );
    for x in x0..=x1 {
        for y in y0..=y1 {
            for z in z0..=z1 {
                let Some(state) = cx.level.block_state(&*cx.host, [x, y, z]) else {
                    continue;
                };
                if states.replaceable(state) != Some(false) {
                    continue;
                }
                if states.destroy_speed(state).is_some_and(|speed| speed < 0.0) {
                    return true;
                }
            }
        }
    }
    false
}

/// Tear away every breakable block the boss's body around `at` is inside. Bedrock, barriers and
/// the like stay, and nothing drops: the boss eats the world's walls, not its loot.
pub fn break_path(cx: &mut Ctx<'_>, at: [f64; 3]) {
    let [width, height] = cx.entity.dimensions(&*cx.host).unwrap_or([0.9, 2.0]);
    let half = width / 2.0;
    let body = [
        at[0] - half,
        at[1],
        at[2] - half,
        at[0] + half,
        at[1] + height,
        at[2] + half,
    ];
    let (x0, x1) = (
        (body[0] + BREAK_INSET).floor() as i32,
        (body[3] - BREAK_INSET).floor() as i32,
    );
    let (y0, y1) = (
        (body[1] + BREAK_INSET).floor() as i32,
        (body[4] - BREAK_INSET).floor() as i32,
    );
    let (z0, z1) = (
        (body[2] + BREAK_INSET).floor() as i32,
        (body[5] - BREAK_INSET).floor() as i32,
    );
    for x in x0..=x1 {
        for y in y0..=y1 {
            for z in z0..=z1 {
                let Some(state) = cx.level.block_state(&*cx.host, [x, y, z]) else {
                    continue;
                };
                let states = cx.host.block_states();
                if states.replaceable(state) != Some(false) {
                    continue;
                }
                if states.destroy_speed(state).is_some_and(|speed| speed < 0.0) {
                    continue;
                }
                if keeps_items(cx, state) {
                    continue;
                }
                let _ = cx
                    .level
                    .destroy_block(cx.host, [x, y, z], false, None, false);
            }
        }
    }
}

#[cfg(test)]
mod guard_tests {
    use super::faces;

    #[test]
    fn a_guard_holds_toward_the_blow_or_up() {
        let at = [0.0, 65.6, 0.0];
        let east = [10.0, 64.0, 0.0];
        assert!(faces(at, [1.0, 0.0, 0.0], east));
        assert!(faces(at, [0.6, 0.0, 0.8], east));
        assert!(!faces(at, [-1.0, 0.0, 0.0], east));
        assert!(!faces(at, [0.0, 0.0, 1.0], east));
        assert!(faces(at, [-0.3, 0.9, 0.0], east));
    }
}
