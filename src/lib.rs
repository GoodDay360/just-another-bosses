//! Just Another Bosses: overhauls vanilla bosses and mini-bosses with new attacks.
//!
//! Server-side only. Every effect is made of vanilla parts (particles, sounds, explosions,
//! effects, display entities), so a vanilla client sees it with nothing installed.
//!
//! This file only wires hooks: entities that `bosses::create` knows are tracked as they join
//! and leave a level, and their boss logic runs once per server tick. The mod does not use
//! `entity_tick_*`, which would call into the WASM module for every ticking mob, every tick.
//!
//! Clean-up, so a fight never leaves anything behind (see "Clean-up" in `CLAUDE.md`):
//! - a boss leaving its level cleans up after itself (`Boss::clean_up`);
//! - the server stopping (closing a world, quitting) cleans up every boss and removes every
//!   helper entity, before the world's last save (`server_stopping`);
//! - the mod's custom boss bars (saved with the world) go with their boss, and any left over
//!   are swept when the server starts and stops (`common::phases::sweep_bars`);
//! - a helper saved anyway (its chunk unloaded mid-attack, a crash or quit after an autosave)
//!   is swept from the world when the server starts, every few seconds after (its chunk may
//!   load late) and when it stops (`common::fx::sweep`). Displays never reach
//!   `entity_join_level`; other helper kinds are also refused there.
//!
//! - `bosses`: the registry, and one folder per overhauled entity
//! - `common`: the `Boss`/`Attack` traits and shared effect helpers
use std::collections::HashMap;
use std::sync::Mutex;

use mod_api::{
    self, AttackEntityEvent, Config, ConfigKind, ConfigLoadingEvent, ConfigReloadingEvent,
    ConfigUnloadingEvent, DataPackFilesEvent, EntityJoinLevelEvent, EntityLeaveLevelEvent, EntityPlaceEvent,
    EntityTravelToDimensionEvent, Flow, Hooks, HostSide, LevelRandomHost, LivingDamagePostEvent,
    LivingDamagePreEvent, LivingDeathEvent, LivingDropsEvent, LivingExperienceDropEvent,
    LivingHealEvent, LivingIncomingDamageEvent, LivingKnockbackEvent, LoopContext,
    MenuClickedEvent, MenuClosedEvent, MobSpawnedEvent, PlayerLoggedInEvent, RegisterCommandsEvent,
    RegisterConfigsEvent, Registrar, RegistrationContext, RunModCommandEvent, ServerHost,
    ServerStoppingEvent, ServerTickEvent, ServerTickPhase,
};

use common::boss::{Boss, Ctx};

mod bosses;
mod common;

pub const MOD_ID: &str = "just_another_bosses";

/// Ticks between sweeps of leftover helpers (`common::fx::sweep`).
const SWEEP_EVERY: i32 = 100;

/// Tag put on every helper entity the mod summons (display-entity meteors and the like), so a
/// leftover one saved mid-attack is removed when it's loaded again (`common::fx::sweep`).
pub const FX_TAG: &str = "just_another_bosses.fx";

/// A tracked boss: dimension and entity id.
type BossKey = (String, u32);

/// A tracked boss and what keeps it ticking past the simulation distance (`common::vigil`).
struct Tracked {
    boss: Box<dyn Boss>,
    vigil: common::vigil::Vigil,
}

impl Tracked {
    fn new(boss: Box<dyn Boss>) -> Self {
        Self {
            boss,
            vigil: common::vigil::Vigil::new(),
        }
    }
}

/// The tracked bosses.
///
/// Never hold the lock across a call into the game: a call can fire another of this mod's hooks
/// at once (summoning an entity fires `entity_join_level` inside it), and a WASM mutex taken
/// twice panics, which stops the mod. So the tick takes the bosses out, ticks them unlocked, and
/// puts them back with whatever joined or left meanwhile.
#[derive(Default)]
struct Tracker {
    bosses: HashMap<BossKey, Tracked>,
    /// Set while the tick has the bosses out.
    ticking: bool,
    /// Bosses that left while the tick had them out.
    left: Vec<BossKey>,
    /// Ticks to the next sweep of leftover helpers (`common::fx::sweep`); 0 on the first tick,
    /// which also sweeps leftover boss bars.
    sweep_in: i32,
    /// The first tick since the server started is done.
    started: bool,
}

#[derive(Default)]
struct Mod {
    tracker: Mutex<Tracker>,
}

impl Mod {
    fn tracker(&self) -> std::sync::MutexGuard<'_, Tracker> {
        self.tracker
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        common::fx::register(r);
        common::cine::look::register(r);
        common::vigil::register(r);
        bosses::ender_dragon::register(r);
        bosses::passives::register(r);
    }

    /// `/boss`: the chest menu of every boss in the advancement tab (`common::compendium`).
    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        common::compendium::register(event);
    }

    /// A mod command ran: the compendium's own.
    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        if common::compendium::is_command(event.command) {
            common::compendium::run(host, event.source, bosses::ADVANCEMENTS);
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn register_configs(&self, _host: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        for (name, text) in bosses::configs() {
            let file = common::config::file_of(name);
            event
                .configs
                .push(Config::new(MOD_ID, ConfigKind::Server, &text).file(&file));
        }
    }

    fn config_loading(&self, _host: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        load_config(event.config);
    }

    fn config_reloading(&self, _host: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        load_config(event.config);
    }

    fn config_unloading(&self, _host: &mut dyn ServerHost, event: &mut ConfigUnloadingEvent<'_>) {
        if event.config.mod_id == MOD_ID
            && let Some(name) = common::config::name_of(&event.config.file)
        {
            common::config::unload(name);
        }
    }

    fn entity_join_level(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityJoinLevelEvent<'_>,
    ) -> Flow {
        // A player (re)enters a level: keep their Souls Power cache current.
        if event.kind == "minecraft:player" {
            common::souls_power::refresh(host, event.entity, bosses::ADVANCEMENTS);
        }
        // Dropped rotten flesh may be the Hollow's offering: watch it find its altar.
        if event.kind == "minecraft:item"
            && let Some(entity) = host.entity(event.entity)
        {
            bosses::zombie::on_item(host, entity, event.dimension);
            bosses::mobs::on_item(host, entity, event.dimension);
            // the common::neutral brain's rites watch their own offerings the same way.
            bosses::neutrals::on_item(host, entity, event.dimension);
            // the common::passive brain's rites, too.
            bosses::passives::on_item(host, entity, event.dimension);
        }
        if event.kind == "minecraft:item" {
            bosses::variants::on_item(host, event.entity, event.dimension);
        }
        // A helper a fight summoned (an add, a display) is never a boss, even when its kind has
        // one: the Warden's summoned Wardens are the case.
        if common::fx::is_fx(host, event.entity) {
            // A helper saved mid-attack: no attack drives it any more.
            if event.loaded_from_disk && event.kind.ends_with("_display") {
                return Flow::Cancel;
            }
            return Flow::Continue;
        }
        // A boss of a kind whose natural spawn was retired, saved by an older version: take
        // the old body out of the world instead of tracking it as a boss again.
        if event.loaded_from_disk && bosses::mobs::retire(host, event.kind, event.entity) {
            return Flow::Continue;
        }
        if let Some(boss) = bosses::create(&*host, event.kind, event.entity) {
            let key = (event.dimension.to_owned(), event.entity);
            self.tracker().bosses.insert(key, Tracked::new(boss));
        }
        Flow::Continue
    }

    /// The End is sealed: a player without every boss advancement is turned back from it, with
    /// a line in chat. Their blows would be refused anyway (`common::gate`), as a backstop.
    fn entity_travel_to_dimension(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityTravelToDimensionEvent<'_>,
    ) -> Flow {
        if event.dimension == "minecraft:the_end" && is_player(host, event.entity.id()) {
            // A Summoned boss (one with no encounter yet) is listed but cannot seal the End:
            // nobody can earn it.
            let keys: Vec<&str> = bosses::ADVANCEMENTS
                .iter()
                .filter(|a| !matches!(a.encounter, common::advancements::Encounter::Summoned(_)))
                .map(|a| a.key)
                .collect();
            if !common::gate::player_worthy(host, event.entity.id(), &keys) {
                common::gate::refuse_entry(event.entity.id());
                return Flow::Cancel;
            }
        }
        Flow::Continue
    }

    /// A player joined: reconcile their boss wins and cache the Souls Power they carry.
    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        let Some(player) = host.player(event.player) else {
            return;
        };
        common::advancements::sync(host, player, bosses::ADVANCEMENTS);
        common::souls_power::refresh(host, player.entity().id(), bosses::ADVANCEMENTS);
    }

    fn entity_leave_level(&self, host: &mut dyn ServerHost, event: &mut EntityLeaveLevelEvent<'_>) {
        // A player's cached Souls Power goes with the entity id (it may be reused).
        common::souls_power::forget(event.entity);
        let key = (event.dimension.to_owned(), event.entity);
        let removed = {
            let mut tracker = self.tracker();
            let removed = tracker.bosses.remove(&key);
            if removed.is_none() && tracker.ticking {
                tracker.left.push(key);
            }
            removed
        };
        if let Some(mut tracked) = removed {
            tracked.vigil.release(host, &event.dimension);
            tracked.boss.clean_up(host);
        }
    }

    /// The server is loading its data: add the mod's advancement tab.
    fn data_pack_files(&self, _host: &mut dyn ServerHost, event: &mut DataPackFilesEvent<'_>) {
        event
            .files
            .extend(common::advancements::files(bosses::ADVANCEMENTS));
    }

    /// A click in a menu the mod opened: the `/boss` compendium's.
    fn menu_clicked(&self, host: &mut dyn ServerHost, event: &mut MenuClickedEvent) {
        common::compendium::clicked(host, event, bosses::ADVANCEMENTS);
    }

    /// A menu the mod opened closed, or its player left: forget its page.
    fn menu_closed(&self, _host: &mut dyn ServerHost, event: &mut MenuClosedEvent) {
        common::compendium::closed(event);
    }

    /// Before the world's last save: end every fight, so nothing the mod summoned or changed is
    /// saved with the world.
    fn server_stopping(&self, host: &mut dyn ServerHost, _event: &mut ServerStoppingEvent) {
        // Phases still in their silence rise now, so they're saved and the fight goes on.
        common::phases::flush_pending(host);
        let bosses = {
            let mut tracker = self.tracker();
            tracker.left.clear();
            tracker.sweep_in = 0;
            tracker.started = false;
            std::mem::take(&mut tracker.bosses)
        };
        for ((dimension, _), mut tracked) in bosses {
            tracked.vigil.release(host, &dimension);
            tracked.boss.clean_up(host);
        }
        common::cine::stage::clear(host);
        common::fx::discard_all(host);
        // Anything of ours left in the loaded world, tracked or not, before the last save.
        common::fx::sweep(host);
        common::phases::sweep_bars(host);
        // Open compendium menus go with the connections.
        common::compendium::forget_all();
        // A rite still waiting to summon belongs to the world being closed.
        bosses::zombie::forget_rites(host);
        bosses::variants::forget_rites(host);
        // the `common::neutral` brain: its rites, adds and death bursts go with the world too.
        bosses::neutrals::forget(host);
        // the common::mob brain's death bursts still playing.
        bosses::mobs::forget(host);
        bosses::passives::forget(host);
        common::altar::forget();
    }

    /// A boss with a next phase dies for real, and that phase comes after a silence
    /// (`common::phases`).
    fn living_death(&self, host: &mut dyn ServerHost, event: &mut LivingDeathEvent<'_>) -> Flow {
        // The dragon's phases are worn in place: a death before its last one is held back
        // (`bosses::ender_dragon::guard`), so the vanilla fight is never told half-way.
        if bosses::ender_dragon::holds_death(event.entity, event.source.damage_type) {
            return Flow::Cancel;
        }
        common::phases::on_death(event.entity, event.source.damage_type);
        // A boss's killing blow on a player: note it for the boss's next tick (the Wither
        // drinks a share of its health back). Only players count, never a mob.
        if let Ok(killer) = u32::try_from(event.source.causing)
            && common::health::is_boss(killer)
            && is_player(host, event.entity)
        {
            common::kills::note(killer);
        }
        Flow::Continue
    }

    /// A phase that isn't the last drops nothing (the fight isn't won), nor do the mobs a boss
    /// summons.
    fn living_drops(&self, _host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) -> Flow {
        if common::phases::no_loot(event.entity) || common::fx::is_helper(event.entity) {
            return Flow::Cancel;
        }
        // The Warden's spoils are a quarter richer: each dropped stack has a 25% chance of
        // one more (it drops a sculk catalyst, so this is 1 or 2).
        if event.kind == "minecraft:warden" {
            let mut rng = common::rng::Rng::new(u64::from(event.entity) ^ 0x9e37_79b9_7f4a_7c15);
            for drop in event.drops.iter_mut() {
                if rng.unit() < 0.25 {
                    let _ = drop.stack.grow(1);
                }
            }
        }
        Flow::Continue
    }

    fn living_experience_drop(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut LivingExperienceDropEvent<'_>,
    ) -> Flow {
        if common::phases::no_loot(event.entity) || common::fx::is_helper(event.entity) {
            return Flow::Cancel;
        }
        // The Warden's final death is worth a full 150, ten times vanilla's five.
        if event.kind == "minecraft:warden" {
            event.amount = 150;
        }
        Flow::Continue
    }

    /// A hit on a scaled boss, past its armor: divided by the boss's health scale.
    /// A boss that can't be hurt right now (shielded, rising) refuses the hit outright: no
    /// damage, no flinch, no knockback.
    fn living_incoming_damage(
        &self,
        _level: &mut dyn LevelRandomHost,
        event: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        // The Warden breaks the blocks it is inside (`bosses::warden`); until it does, the
        // vanilla suffocation must not chip it.
        if event.kind == "minecraft:warden" && event.source.damage_type == "minecraft:in_wall" {
            return Flow::Cancel;
        }
        // Undead bosses never burn in the sun: the Rift's hold keeps the daylight off them.
        if event.source.damage_type == "minecraft:on_fire"
            && common::undead::is_undead(event.kind)
            && u32::try_from(event.entity).is_ok_and(common::health::is_boss)
        {
            return Flow::Cancel;
        }
        // The Hollow cannot be suffocated by being walled in: no cheap kill for the giant.
        if event.kind == "minecraft:zombie"
            && event.source.damage_type == "minecraft:in_wall"
            && u32::try_from(event.entity).is_ok_and(common::health::is_boss)
        {
            return Flow::Cancel;
        }
        // At half health the Hollow's hide turns arrows and throwables aside.
        if matches!(
            event.source.damage_type,
            "minecraft:arrow"
                | "minecraft:trident"
                | "minecraft:snowball"
                | "minecraft:egg"
                | "minecraft:thrown"
                | "minecraft:mob_projectile"
        ) && u32::try_from(event.entity).is_ok_and(bosses::zombie::arrow_immune)
        {
            return Flow::Cancel;
        }
        match u32::try_from(event.entity) {
            Ok(id) if common::health::shrugs_off(id, event.source.damage_type) => Flow::Cancel,
            _ => Flow::Continue,
        }
    }

    /// Nor is it pushed by anything else (explosions, other mobs) meanwhile.
    fn living_knockback(
        &self,
        _level: &mut dyn LevelRandomHost,
        event: &mut LivingKnockbackEvent<'_>,
    ) -> Flow {
        match u32::try_from(event.entity) {
            Ok(id) if common::health::shrugs_off(id, event.source.damage_type) => Flow::Cancel,
            _ => Flow::Continue,
        }
    }

    fn living_damage_pre(
        &self,
        _level: &mut dyn LevelRandomHost,
        event: &mut LivingDamagePreEvent<'_>,
    ) {
        let Ok(id) = u32::try_from(event.entity) else {
            return;
        };
        let damage = {
            let mut damage = event.container.new_damage();
            if let Ok(causing) = u32::try_from(event.source.causing) {
                if common::minis::is_mini(causing) {
                    // A mini Warden's blows are a quarter of the boss's.
                    damage *= common::minis::DAMAGE_SHARE;
                    event.container.set_new_damage(damage);
                } else {
                    // A player's Souls Power: the permanent bonus on every blow it causes —
                    // melee, arrows, throwables, potions.
                    let power = common::souls_power::power(causing);
                    if power > 0.0 {
                        damage *= 1.0 + power;
                        event.container.set_new_damage(damage);
                    }
                }
            }
            damage
        };
        if let Some(scaled) = common::health::scaled_damage(id, event.source.damage_type, damage) {
            // A phase of the dragon ends by its transition, never by a real death: the bar's
            // last sliver is kept (`bosses::ender_dragon::guard`).
            let scaled = bosses::ender_dragon::adjust_damage(id, scaled).unwrap_or(scaled);
            event.container.set_new_damage(scaled);
        }
    }

    /// A boss hurt something: its soul drain plays from the boss's tick (`common::souls`). A
    /// player hurt a boss: they are noted for its advancement (`common::advancements`).
    fn living_damage_post(
        &self,
        _level: &mut dyn LevelRandomHost,
        event: &mut LivingDamagePostEvent<'_>,
    ) {
        if event.container.health_damage() <= 0.0 {
            return;
        }
        let Ok(victim) = u32::try_from(event.entity) else {
            return;
        };
        // The dragon's health estimate follows each landed hit (`bosses::ender_dragon::guard`).
        bosses::ender_dragon::note_damage(victim, event.container.health_damage());
        if let Some(advancement) = bosses::advancement_for_kind(event.kind)
            && common::health::is_boss(victim)
            && let Ok(player) = u32::try_from(event.source.causing)
            && player != 0
        {
            common::advancements::hurt(advancement.key, player);
        }
        let Ok(boss) = u32::try_from(event.source.causing) else {
            return;
        };
        if common::health::is_boss(boss) {
            common::souls::on_hit(boss, victim);
        }
    }

    /// A block is placed: remembered, in case it is an altar's keystone (`common::altar`). No
    /// host calls here; the next server tick reads it.
    fn entity_place(&self, _host: &mut dyn ServerHost, event: &mut EntityPlaceEvent) -> Flow {
        common::altar::on_place(event);
        Flow::Continue
    }

    /// A player strikes something: a puzzle's target takes the blow (`common::strikes`).
    fn attack_entity(&self, host: &mut dyn ServerHost, event: &mut AttackEntityEvent<'_>) -> Flow {
        let flow = match u32::try_from(event.entity) {
            Ok(id) if common::strikes::on_attack(id) => Flow::Cancel,
            _ => Flow::Continue,
        };
        // A player's melee is about to land: make sure their Souls Power is cached for the
        // damage hook.
        if let Some(player) = host.players().acting_player() {
            common::souls_power::ensure(host, player.entity().id(), bosses::ADVANCEMENTS);
        }
        flow
    }

    /// A boss is healing: shown by its soul drain.
    fn living_heal(&self, _context: &dyn LoopContext, event: &mut LivingHealEvent) -> Flow {
        if common::health::is_boss(event.entity) {
            common::souls::on_heal(event.entity, event.amount);
        }
        Flow::Continue
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        let ServerTickPhase::ServerTickEnd {
            world_running: true,
        } = event.phase
        else {
            return;
        };
        let (mut bosses, first, sweep) = {
            let mut tracker = self.tracker();
            if tracker.ticking {
                return;
            }
            tracker.ticking = true;
            let first = !std::mem::replace(&mut tracker.started, true);
            tracker.sweep_in -= 1;
            let sweep = tracker.sweep_in <= 0;
            if sweep {
                tracker.sweep_in = SWEEP_EVERY;
            }
            (std::mem::take(&mut tracker.bosses), first, sweep)
        };
        // Every effect this tick is paid for from one budget (`common::cine::budget`).
        common::cine::budget::reset(bosses.len() + common::cine::stage::len() / 16);
        if first {
            // Bars a crash left in the world; live bosses make theirs again this tick.
            common::phases::sweep_bars(host);
        }
        if first {
            common::fx::sweep(host);
        } else if sweep {
            // Helpers a crash, a quit or an unloaded chunk saved, as their chunks load near a
            // player.
            common::fx::sweep_near_players(host);
        }
        // Keystones placed since the last tick wake the altars they complete.
        bosses::tick_keystones(host);
        // Rites completed since the last tick: their bosses join the tracker here.
        bosses::zombie::tick_offerings(host);
        bosses::zombie::tick_rites(host);
        bosses::zombie::tick_spawning(host);
        bosses::zombie::tick_deaths(host);
        // the common::summoned brain's rites and death bursts.
        bosses::variants::tick_rites(host);
        // the `common::neutral` brain: its rites, temporary adds and death bursts.
        bosses::neutrals::tick(host);
        // the `common::passive` brain: rites and death bursts.
        bosses::passives::tick(host);
        // The Ender Dragon's seal: who may hurt it (`common::gate`).
        common::gate::tick(host);
        // A `/boss` page being built a few slots a tick, and opening when ready.
        common::compendium::tick(host, bosses::ADVANCEMENTS);
        // the `common::mob` brain: a world-spawned mob's boss death burst.
        bosses::mobs::tick(host);
        // Phases rising after their silence; they join the tracker on their summon.
        common::phases::tick_pending(host);

        bosses.retain(|(dimension, id), tracked| {
            let found = host
                .entity(*id)
                .and_then(|entity| Some((entity, host.living(entity)?, host.level(dimension)?)));
            let Some((entity, living, level)) = found else {
                tracked.vigil.release(host, dimension);
                tracked.boss.clean_up(host);
                return false;
            };
            // Keep it ticking and active past the simulation distance (`common::vigil`).
            tracked.vigil.hold(host, dimension, entity, level);
            // Undead bosses never burn in the sun: a non-damageable head item keeps the sun
            // off them (the vanilla way); put out any fire they already caught as a backstop.
            if common::undead::entity_is_undead(host, entity) {
                common::undead::ward(host, entity);
                if entity.fire_ticks(&*host).unwrap_or(0) > 0 {
                    entity.extinguish_fire(host);
                }
            }
            let mut cx = Ctx {
                host: &mut *host,
                dimension,
                level,
                entity,
                living,
            };
            tracked.boss.tick(&mut cx);
            true
        });
        // The cinematic layer the bosses set off, from what's left of the budget.
        common::cine::stage::tick(host);

        let mut gone = Vec::new();
        {
            let mut tracker = self.tracker();
            tracker.ticking = false;
            for key in std::mem::take(&mut tracker.left) {
                if let Some(tracked) = bosses.remove(&key) {
                    gone.push((key, tracked));
                }
            }
            // Bosses that joined during the tick are in `tracker.bosses` already.
            let joined = std::mem::take(&mut tracker.bosses);
            bosses.extend(joined);
            tracker.bosses = bosses;
        }
        for ((dimension, _), mut tracked) in gone {
            tracked.vigil.release(host, &dimension);
            tracked.boss.clean_up(host);
        }
    }

    /// A new mob spawned: a world-spawned the `common::mob` brain mob may be its boss (configurable chance).
    fn mob_spawned(&self, host: &mut dyn ServerHost, event: &mut MobSpawnedEvent<'_>) {
        if let Some((dimension, id, boss)) = bosses::mobs::on_spawned(host, event) {
            self.tracker()
                .bosses
                .insert((dimension, id), Tracked::new(boss));
        }
    }
}

/// Whether entity `id` is a player.
fn is_player(host: &dyn ServerHost, id: u32) -> bool {
    host.entity(id)
        .and_then(|entity| entity.kind(host))
        .is_some_and(|kind| kind.id(host).as_str() == "minecraft:player")
}

/// Every mod hears every config: take ours only.
fn load_config(file: &mod_api::ConfigFile) {
    if file.mod_id != MOD_ID {
        return;
    }
    let Some(name) = common::config::name_of(&file.file) else {
        return;
    };
    for warning in common::config::load(name, &file.text) {
        eprintln!("{MOD_ID}: {}: {warning}", file.file);
    }
    let defaults = bosses::configs()
        .into_iter()
        .find(|(boss, _)| *boss == name);
    if let Some((_, defaults)) = defaults {
        let missing = common::config::missing(&file.text, &defaults);
        if !missing.is_empty() {
            eprintln!(
                "{MOD_ID}: {}: saved by an older version, using defaults for {}. Delete the file to get them written in.",
                file.file,
                missing.join(", ")
            );
        }
    }
}
