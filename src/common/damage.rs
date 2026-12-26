//! What kind of harm a boss's attack does. Every attack declares one [`Kind`], and the kind
//! decides the rest: the vanilla damage type it's dealt as (so armor, enchantments and death
//! messages follow vanilla's rules for it) and whether a raised shield can stop it.
//!
//! - [`Kind::Physical`]: steel and bodies (a sword, a lunge). Armor reduces it, a shield
//!   facing it blocks it (`boss::guarding`).
//! - [`Kind::Soul`]: soul magic (meteors, soul fire). Ignores armor (vanilla magic; Protection
//!   still reduces it), can't be blocked: dodge it. Hit harder by nothing, so keep its numbers
//!   lower than a physical hit's.
//!
//! To add a kind: a variant here, its damage type and its rules below. Only vanilla damage
//! types (the mod registers nothing).
use mod_api::{EntityRef, ServerHost};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Physical,
    Soul,
}

impl Kind {
    /// The vanilla damage type, `attributed` when a boss (the causing entity) is named.
    pub fn damage_type(self, attributed: bool) -> &'static str {
        match self {
            Kind::Physical => "minecraft:mob_attack",
            // Indirect magic names its caster in the death message; without one, plain magic.
            Kind::Soul if attributed => "minecraft:indirect_magic",
            Kind::Soul => "minecraft:magic",
        }
    }

    /// Whether a raised shield facing the blow stops it.
    pub fn blockable(self) -> bool {
        match self {
            Kind::Physical => true,
            Kind::Soul => false,
        }
    }

    /// Hurts `target` for `amount` of this kind: `direct` deals it (a sword, the boss), `boss`
    /// is credited. True when it took damage.
    pub fn hurt(
        self,
        host: &mut dyn ServerHost,
        target: EntityRef,
        amount: f32,
        direct: Option<EntityRef>,
        boss: Option<EntityRef>,
    ) -> bool {
        let kind = self.damage_type(boss.is_some());
        let amount = crate::common::tuning::scale_damage(&*host, boss, target, amount);
        target.hurt(host, kind, amount, direct, boss) == Some(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn soul_ignores_shields_and_names_its_caster_only_when_there_is_one() {
        assert!(Kind::Physical.blockable());
        assert!(!Kind::Soul.blockable());
        assert_eq!(Kind::Soul.damage_type(true), "minecraft:indirect_magic");
        assert_eq!(Kind::Soul.damage_type(false), "minecraft:magic");
        assert_eq!(Kind::Physical.damage_type(true), "minecraft:mob_attack");
    }
}
