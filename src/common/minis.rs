//! The Warden's summoned mini Wardens, by entity id: their blows are a quarter of the boss's
//! (`living_damage_pre` in `src/lib.rs`). In memory only: the ids are noted when a mini is
//! summoned and forgotten when the summoning boss cleans up.
use std::collections::HashSet;
use std::sync::Mutex;

/// What share of a mini's damage is dealt.
pub const DAMAGE_SHARE: f32 = 0.25;

static MINIS: Mutex<Option<HashSet<u32>>> = Mutex::new(None);

fn minis() -> std::sync::MutexGuard<'static, Option<HashSet<u32>>> {
    MINIS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Entity `id` is a mini the Warden summoned.
pub fn note(id: u32) {
    minis().get_or_insert_with(HashSet::new).insert(id);
}

/// Forget mini `id` (its summoning boss cleaned up).
pub fn forget(id: u32) {
    if let Some(minis) = minis().as_mut() {
        minis.remove(&id);
    }
}

/// Whether entity `id` is a summoned mini. Hook-safe.
pub fn is_mini(id: u32) -> bool {
    minis().as_ref().is_some_and(|minis| minis.contains(&id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minis_are_remembered_and_forgotten() {
        note(51);
        assert!(is_mini(51));
        forget(51);
        assert!(!is_mini(51));
    }
}
