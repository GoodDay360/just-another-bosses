//! The per-tick effect budget, across every boss, rite and entrance.
//!
//! Every boss ticks inside one `server_tick` hook call, and a hook call that runs past its
//! time budget stops the whole mod. Effects are the bulk of a fight's host calls, so each one
//! is paid for here first, by its [`Tier`]:
//! - [`Tier::Danger`]: telegraphs, hits, a danger zone's edge. Its own, large allowance: a
//!   danger zone is never dropped because the sky is busy.
//! - [`Tier::Show`]: the cinematic layer (impacts, debris, flashes, display keyframes).
//! - [`Tier::Ambient`]: auras, embers, idle dressing: the first to go.
//!
//! Positions (particles: a spot times its count) are counted apart from calls: the pinned API
//! sends one spot per call (`send_particles`), so a shape costs a call per point. Commands (display keyframes, titles) are the dearest and have
//! their own small pool.
//!
//! With many bosses ticking at once, [`detail`] scales down how many points a shape is drawn
//! with, so the fight thins out before it would ever run dry.
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    Danger,
    Show,
    Ambient,
}

impl Tier {
    fn index(self) -> usize {
        match self {
            Tier::Danger => 0,
            Tier::Show => 1,
            Tier::Ambient => 2,
        }
    }
}

/// Host calls per tick, by tier.
const CALLS: [usize; 3] = [700, 600, 160];
/// Particle positions per tick, by tier.
const POSITIONS: [usize; 3] = [2400, 2600, 700];
/// Commands per tick (display keyframes and the like), all tiers; danger may dip into a
/// reserve the others can't touch.
const COMMANDS: usize = 48;
const COMMAND_RESERVE: usize = 10;

static CALLS_LEFT: [AtomicUsize; 3] = [
    AtomicUsize::new(CALLS[0]),
    AtomicUsize::new(CALLS[1]),
    AtomicUsize::new(CALLS[2]),
];
static POSITIONS_LEFT: [AtomicUsize; 3] = [
    AtomicUsize::new(POSITIONS[0]),
    AtomicUsize::new(POSITIONS[1]),
    AtomicUsize::new(POSITIONS[2]),
];
static COMMANDS_LEFT: AtomicUsize = AtomicUsize::new(COMMANDS + COMMAND_RESERVE);
/// Bosses that ticked on the last tick (with running rites counted as one each).
static ACTIVE: AtomicUsize = AtomicUsize::new(1);

/// A new server tick: every pool is full again. `active`: the bosses and rites that will tick.
pub fn reset(active: usize) {
    for i in 0..3 {
        CALLS_LEFT[i].store(CALLS[i], Ordering::Relaxed);
        POSITIONS_LEFT[i].store(POSITIONS[i], Ordering::Relaxed);
    }
    COMMANDS_LEFT.store(COMMANDS + COMMAND_RESERVE, Ordering::Relaxed);
    ACTIVE.store(active.max(1), Ordering::Relaxed);
}

fn take(counter: &AtomicUsize, n: usize, floor: usize) -> bool {
    counter
        .try_update(Ordering::Relaxed, Ordering::Relaxed, |left| {
            (left >= n + floor).then(|| left - n)
        })
        .is_ok()
}

/// Pays for one host call of `tier` carrying `positions` particles: false when this tick's
/// pool can't cover it (draw nothing then).
pub fn spend(tier: Tier, positions: usize) -> bool {
    spend_calls(tier, 1, positions)
}

/// Pays for `calls` host calls of `tier` carrying `positions` particles in all.
pub fn spend_calls(tier: Tier, calls: usize, positions: usize) -> bool {
    let i = tier.index();
    if !take(&POSITIONS_LEFT[i], positions, 0) {
        return false;
    }
    if !take(&CALLS_LEFT[i], calls, 0) {
        POSITIONS_LEFT[i].fetch_add(positions, Ordering::Relaxed);
        return false;
    }
    true
}

/// Pays for one command of `tier`.
pub fn spend_command(tier: Tier) -> bool {
    let floor = if tier == Tier::Danger {
        0
    } else {
        COMMAND_RESERVE
    };
    take(&COMMANDS_LEFT, 1, floor)
}

/// How finely to draw this tick, 0.25 to 1: a shape's point count is multiplied by it. Danger
/// is always drawn whole; the rest thins out as more bosses share the tick.
pub fn detail(tier: Tier) -> f64 {
    if tier == Tier::Danger {
        return 1.0;
    }
    let active = ACTIVE.load(Ordering::Relaxed) as f64;
    let base = (2.0 / active.max(2.0)).sqrt();
    let left = POSITIONS_LEFT[tier.index()].load(Ordering::Relaxed) as f64
        / POSITIONS[tier.index()] as f64;
    (base * (0.4 + 0.6 * left)).clamp(0.25, 1.0)
}

/// `n` scaled by [`detail`], at least `min`.
pub fn points(tier: Tier, n: usize, min: usize) -> usize {
    ((n as f64 * detail(tier)).round() as usize).max(min)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pools_run_dry_refill_and_thin_with_crowds() {
        reset(1);
        let mut sent = 0;
        while spend(Tier::Ambient, 10) {
            sent += 1;
        }
        assert_eq!(sent, POSITIONS[2] / 10);
        assert!(spend(Tier::Danger, 10), "another tier's pool is untouched");
        reset(1);
        assert!(spend(Tier::Ambient, 10));

        // Danger keeps a command reserve.
        reset(1);
        let mut shown = 0;
        while spend_command(Tier::Show) {
            shown += 1;
        }
        assert_eq!(shown, COMMANDS);
        assert!(spend_command(Tier::Danger));

        // Detail thins with crowds, but never danger.
        reset(1);
        assert_eq!(detail(Tier::Show), 1.0);
        reset(12);
        assert!(detail(Tier::Show) < 0.6);
        assert_eq!(detail(Tier::Danger), 1.0);
    }
}
