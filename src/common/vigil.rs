//! Keeps a boss fighting whatever the simulation distance.
//!
//! Vanilla ticks entities only in chunks a player's simulation distance reaches, and (dynamic
//! activation of brain) runs a mob's AI only near a player. A player could then stand off at
//! range and wear a boss down with projectiles while it stands inert. While a player who could
//! still hit it is anywhere near (within [`VIGIL_RADIUS`], comfortably past a vanilla bow), a
//! tracked boss holds a transient ticket on its chunk (so the chunk stays entity ticking) and a
//! matching activation range (so its AI runs), and the ticket follows it from chunk to chunk.
//! The ticket is released when the boss leaves, the server stops, or no player is near enough
//! to matter; a target further away is dropped, so a boss never chases someone thousands of
//! blocks off.
//!
//! Transient tickets are runtime only and never saved: a restart leaves nothing behind, and a
//! boss reloaded from disk takes a fresh ticket on its next tick.

use std::sync::OnceLock;

use mod_api::{EntityRef, LevelRef, ServerHost, TicketController, TicketFootprint};

use crate::common::boss::distance;

/// How near a player has to be for the boss to keep ticking and fighting: farther than a
/// vanilla bow or crossbow reaches (about 120 blocks), and far short of the thousands of
/// blocks a player would expect to be left alone at.
const VIGIL_RADIUS: f64 = 256.0;

/// The mod's ticket controller, registered once in `Hooks::register`.
static CONTROLLER: OnceLock<TicketController> = OnceLock::new();

/// Registers the ticket controller bosses hold their chunks with: one chunk entity ticking, its
/// 3x3 neighbours loaded.
pub fn register(r: &mut dyn mod_api::Registrar) {
    let _ = CONTROLLER.set(r.register_ticket_controller_with_footprint(
        "boss_vigil",
        false,
        TicketFootprint::Compact1x1,
    ));
}

/// What a tracked boss needs to keep ticking (`lib.rs` keeps one per boss).
#[derive(Default)]
pub struct Vigil {
    /// The boss's UUID, used as the ticket's operation id.
    uuid: Option<u128>,
    /// The chunk the boss's transient ticket is held on, when one is.
    chunk: Option<[i32; 2]>,
    /// Its activation range has been widened.
    active: bool,
}

impl Vigil {
    pub fn new() -> Self {
        Self::default()
    }

    /// One tick of keeping the boss up: widen its activation range once, then hold its chunk
    /// entity ticking while a player is near enough to hit it.
    pub fn hold(
        &mut self,
        host: &mut dyn ServerHost,
        dimension: &str,
        entity: EntityRef,
        level: LevelRef,
    ) {
        let Some(at) = entity.position(&*host) else {
            return;
        };
        // Safeguard: never chase a target that has got away (a player a thousand blocks off):
        // drop the target so no goal (or the boss's own brain) sends it running.
        if let Some(mob) = host.mob(entity)
            && let Some(target) = mob.target(&*host).map(|target| target.entity())
            && target
                .position(&*host)
                .is_some_and(|p| distance(p, at) > VIGIL_RADIUS)
        {
            mob.set_target(host, None);
        }
        // Full AI within `VIGIL_RADIUS` (not the server setting, which under dynamic
        // activation keeps mobs to a short range); beyond it the boss goes back to sleep.
        if !self.active && entity.set_activation_range(host, Some(VIGIL_RADIUS)) {
            self.active = true;
        }
        let near = level.online_players(&*host).is_some_and(|players| {
            players.iter().any(|player| {
                player
                    .entity()
                    .position(&*host)
                    .is_some_and(|p| distance(p, at) <= VIGIL_RADIUS)
            })
        });
        if !near {
            self.release(host, dimension);
            return;
        }
        let chunk = chunk_of(at);
        if self.chunk == Some(chunk) {
            return;
        }
        let Some(controller) = CONTROLLER.get().copied() else {
            return;
        };
        let Some(uuid) = self.owner(host, entity) else {
            return;
        };
        // It moved on (or was let go earlier): drop the old chunk before taking the new one.
        self.release(host, dimension);
        let Some(chunk_ref) = level.chunk_ref(&*host, chunk) else {
            return;
        };
        if chunk_ref.set_transient_forced(host, controller, uuid, true, false) {
            self.chunk = Some(chunk);
        }
    }

    fn owner(&mut self, host: &mut dyn ServerHost, entity: EntityRef) -> Option<u128> {
        if self.uuid.is_none() {
            self.uuid = entity.uuid(host);
        }
        self.uuid
    }

    /// Lets go of the chunk ticket, if one is held (boss gone, chunk moved on, nobody near).
    pub fn release(&mut self, host: &mut dyn ServerHost, dimension: &str) {
        let Some(chunk) = self.chunk.take() else {
            return;
        };
        let (Some(controller), Some(uuid), Some(level)) = (
            CONTROLLER.get().copied(),
            self.uuid,
            host.level(dimension),
        ) else {
            return;
        };
        if let Some(chunk_ref) = level.chunk_ref(&*host, chunk) {
            let _ = chunk_ref.set_transient_forced(host, controller, uuid, false, false);
        }
    }
}

/// The chunk (column) holding `at`.
pub fn chunk_of(at: [f64; 3]) -> [i32; 2] {
    [
        (at[0].floor() as i32).div_euclid(16),
        (at[2].floor() as i32).div_euclid(16),
    ]
}

#[cfg(test)]
mod tests {
    use super::chunk_of;

    #[test]
    fn chunks_floor_toward_negative() {
        assert_eq!(chunk_of([0.0, 0.0, 0.0]), [0, 0]);
        assert_eq!(chunk_of([15.9, 0.0, 16.0]), [0, 1]);
        assert_eq!(chunk_of([-0.1, 0.0, -16.0]), [-1, -1]);
        assert_eq!(chunk_of([-16.0, 0.0, -16.1]), [-1, -2]);
    }
}
