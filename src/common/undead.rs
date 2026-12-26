//! Undead bosses never burn in the sun: the Rift's hold on them keeps the daylight off.
//!
//! `src/lib.rs` extinguishes an undead boss every tick and refuses `on_fire` damage, so a
//! player can never win by simply walking away and waiting for sunrise. The list is the
//! vanilla undead kinds (the Wither is undead too).
use mod_api::{EntityRef, Host};

/// Vanilla undead kinds that sunlight would burn.
pub const UNDEAD_KINDS: &[&str] = &[
    "minecraft:zombie",
    "minecraft:zombie_villager",
    "minecraft:husk",
    "minecraft:drowned",
    "minecraft:skeleton",
    "minecraft:stray",
    "minecraft:bogged",
    "minecraft:wither_skeleton",
    "minecraft:phantom",
    "minecraft:zombified_piglin",
    "minecraft:zoglin",
    "minecraft:wither",
];

/// Whether `kind` is an undead entity kind.
pub fn is_undead(kind: &str) -> bool {
    UNDEAD_KINDS.contains(&kind)
}

/// Whether `entity` is an undead kind.
pub fn entity_is_undead(host: &dyn Host, entity: EntityRef) -> bool {
    entity
        .kind(host)
        .is_some_and(|kind| is_undead(kind.id(host).as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn undead_kinds_are_recognised() {
        assert!(is_undead("minecraft:zombie"));
        assert!(is_undead("minecraft:stray"));
        assert!(is_undead("minecraft:zombie_villager"));
        assert!(is_undead("minecraft:skeleton"));
        assert!(is_undead("minecraft:phantom"));
        assert!(!is_undead("minecraft:blaze"));
        assert!(!is_undead("minecraft:player"));
    }
}
