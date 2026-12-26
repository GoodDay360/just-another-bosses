//! Undead bosses never burn in the sun: the Rift's hold on them keeps the daylight off.
//!
//! The vanilla way: an undead mob wearing a head-slot item does not catch fire in sunlight.
//! Each undead boss is given its kind's own non-damageable head item (a zombie head, a skeleton
//! skull, a carved pumpkin) when its head slot is empty, so the sun never burns it and the
//! item never wears out. `src/lib.rs` also refuses `on_fire` damage as a backstop, and puts out
//! a boss that is already alight (e.g., one that walked into fire).
use mod_api::{EntityRef, EquipmentSlot, Host, Identifier, ItemStack, ServerHost};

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

/// The non-damageable head item that keeps the sun off each undead kind. The Wither keeps its
/// own look and is left out (it does not burn in the sun anyway).
pub fn head_item(kind: &str) -> Option<&'static str> {
    match kind {
        "minecraft:zombie"
        | "minecraft:zombie_villager"
        | "minecraft:husk"
        | "minecraft:drowned"
        | "minecraft:zombified_piglin"
        | "minecraft:zoglin" => Some("minecraft:zombie_head"),
        "minecraft:skeleton" | "minecraft:stray" | "minecraft:bogged" => {
            Some("minecraft:skeleton_skull")
        }
        "minecraft:wither_skeleton" => Some("minecraft:wither_skeleton_skull"),
        "minecraft:phantom" => Some("minecraft:carved_pumpkin"),
        _ => None,
    }
}

/// Keeps the sun off an undead boss: if its head slot is empty, puts its kind's head item on.
/// Returns true when it equipped one.
pub fn ward(host: &mut dyn ServerHost, entity: EntityRef) -> bool {
    let Some(kind) = entity
        .kind(&*host)
        .map(|kind| kind.id(&*host).as_str().to_owned())
    else {
        return false;
    };
    let Some(item_id) = head_item(&kind) else {
        return false;
    };
    let Some(living) = host.living(entity) else {
        return false;
    };
    if living.equipment(&*host, EquipmentSlot::Head).is_some() {
        return false;
    }
    let Ok(id) = Identifier::parse(item_id) else {
        return false;
    };
    let Some(key) = host.item_key(&id) else {
        return false;
    };
    living
        .set_equipment(host, EquipmentSlot::Head, Some(ItemStack::of(key)))
        .is_ok()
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

    #[test]
    fn every_undead_kind_but_the_wither_has_a_head_item() {
        for kind in UNDEAD_KINDS {
            if *kind == "minecraft:wither" {
                assert!(head_item(kind).is_none());
            } else {
                assert!(head_item(kind).is_some(), "{kind}");
            }
        }
    }
}
