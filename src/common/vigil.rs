//! Keeps a boss fighting whatever the simulation distance.
//!
//! Vanilla ticks entities only in chunks a player's simulation distance reaches, and (dynamic
//! activation of brain) runs a mob's AI only near a player. A player could then stand off at
//! range and wear a boss down with projectiles while it stands inert. This gives every tracked
//! boss a 256-block activation range, and while a player is within bow reach of it
//! ([`TICKET_RADIUS`]) whose chunk is not already entity ticking, holds a transient ticket on
//! its chunk (so it is entity ticking, and follows the boss from chunk to chunk). A chunk a
//! player's simulation distance already ticks is left alone: no ticket, no extra loaded chunks.
//!
//! The ticket is released when the boss leaves, the server stops, the boss moves on, or no
//! player is near enough to matter; a target further than the leash is dropped, so a boss
//! never chases someone thousands of blocks off.
//!
//! The checks are cheap and run five times a second, not every tick. Transient tickets are
//! runtime only and never saved: a restart leaves nothing behind, and a boss reloaded from
//! disk takes a fresh ticket on its next check.

use std::sync::OnceLock;

use mod_api::{EntityRef, FullChunkStatus, LevelRef, ServerHost, TicketController, TicketFootprint};

use crate::common::boss::distance;

/// How near a player has to be for the boss's chunk to be force-ticketed: past a vanilla bow's
/// longest shot (about 117 blocks at full charge), with a little margin.
const TICKET_RADIUS: f64 = 128.0;

/// How far a boss will chase: past any player who can still hit it, and far short of the
/// thousands of blocks a player expects to be left alone at. Also the boss's activation range,
/// so beyond this it goes back to sleep.
const LEASH: f64 = 256.0;

/// Ticks between the full checks (target, nearby players, chunk status): 0.25 s.
const CHECK_EVERY: i32 = 5;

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
    /// Its activation range has been raised.
    active: bool,
    /// Ticks to the next full check (`hold` runs it when this reaches 0).
    check_in: i32,
}

impl Vigil {
    pub fn new() -> Self {
        Self::default()
    }

    /// Called each tick while the boss is loaded. Widens its activation range once, and every
    /// few ticks leashes its target and keeps its chunk entity ticking if it needs it.
    pub fn hold(
        &mut self,
        host: &mut dyn ServerHost,
        dimension: &str,
        entity: EntityRef,
        level: LevelRef,
    ) {
        if !self.active && entity.set_activation_range(host, Some(LEASH)) {
            self.active = true;
        }
        self.check_in -= 1;
        if self.check_in > 0 {
            return;
        }
        self.check_in = CHECK_EVERY - 1;
        let Some(at) = entity.position(&*host) else {
            return;
        };
        // Safeguard: never chase a target that has got away (a player a thousand blocks off):
        // drop the target so no goal (or the boss's own brain) sends it running.
        if let Some(mob) = host.mob(entity)
            && let Some(target) = mob.target(&*host).map(|target| target.entity())
            && target
                .position(&*host)
                .is_some_and(|p| distance(p, at) > LEASH)
        {
            mob.set_target(host, None);
        }
        let Some(players) = level.online_players(&*host) else {
            self.release(host, dimension);
            return;
        };
        let near = players.iter().any(|player| {
            player
                .entity()
                .position(&*host)
                .is_some_and(|p| distance(p, at) <= TICKET_RADIUS)
        });
        if !near {
            self.release(host, dimension);
            return;
        }
        let chunk = chunk_of(at);
        if self.chunk == Some(chunk) {
            return;
        }
        self.release(host, dimension);
        let Some(chunk_ref) = level.chunk_ref(&*host, chunk) else {
            return;
        };
        // A chunk a player's simulation distance already ticks needs no ticket from us, and
        // force-loading 3x3 chunks around every boss near a player would cost far more than it
        // is worth.
        if chunk_ref.full_status(&*host) == Some(FullChunkStatus::EntityTicking) {
            return;
        }
        let Some(controller) = CONTROLLER.get().copied() else {
            return;
        };
        let Some(uuid) = self.owner(host, entity) else {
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
