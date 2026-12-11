//! Armor a boss puts on once it's worn down (below a share of its health), and sheds if it
//! heals back above. Transient attribute modifiers: never saved with the entity, and removed
//! in `clean_up` all the same.
//!
//! A boss puts [`CONFIG`] in its `[boss]` section, keeps an [`Armor`], ticks it while it
//! fights (not while it rises: its health is refilling) and calls [`Armor::clear`] in
//! `clean_up`.
use mod_api::{
    AttributeModifier, AttributeOperation, Identifier, LivingRef, ModifierLifetime, ServerHost,
};

use crate::common::boss::{Ctx, lift};
use crate::common::config::Values;
use crate::common::fx;

pub const CONFIG: &str = "\
# Armor it puts on below this share of its health (0 to 1; 0 for none), and sheds if it heals
# back above: armor points and toughness added to its own.
armor_below_health = 0.5
armor = 12
armor_toughness = 6
";

const ARMOR_MODIFIER: &str = "just_another_bosses:worn_armor";
const TOUGHNESS_MODIFIER: &str = "just_another_bosses:worn_armor_toughness";

pub struct Settings {
    below_health: f32,
    armor: f64,
    toughness: f64,
}

impl Settings {
    pub fn load(values: &Values) -> Self {
        Self {
            below_health: values.ranged("boss.armor_below_health", 0.5, 0.0, 1.0) as f32,
            armor: values.ranged("boss.armor", 12.0, 0.0, 30.0),
            toughness: values.ranged("boss.armor_toughness", 6.0, 0.0, 20.0),
        }
    }
}

/// Whether a boss wears its armor now.
#[derive(Default)]
pub struct Armor {
    worn: bool,
    /// Ticks to setting it again (a reload or `/attribute` may have dropped it).
    refresh_in: i32,
}

impl Armor {
    /// Puts it on or sheds it by the boss's health; call every tick it fights.
    pub fn tick(&mut self, cx: &mut Ctx<'_>, settings: &Settings) {
        let wear = settings.below_health > 0.0 && cx.health_fraction() <= settings.below_health;
        self.refresh_in -= 1;
        if wear == self.worn && self.refresh_in > 0 {
            return;
        }
        self.refresh_in = 20;
        if wear {
            set(
                cx.host,
                cx.living,
                ARMOR_MODIFIER,
                "minecraft:armor",
                settings.armor,
            );
            set(
                cx.host,
                cx.living,
                TOUGHNESS_MODIFIER,
                "minecraft:armor_toughness",
                settings.toughness,
            );
        } else {
            remove(cx.host, cx.living);
        }
        if wear != self.worn {
            self.worn = wear;
            show(cx, wear);
        }
    }

    /// Takes it off: for `clean_up`. The entity may be gone already.
    pub fn clear(&mut self, host: &mut dyn ServerHost, id: u32) {
        self.worn = false;
        self.refresh_in = 0;
        if let Some(living) = host.entity(id).and_then(|entity| host.living(entity)) {
            remove(host, living);
        }
    }

    /// Whether the armor is on now.
    pub fn worn(&self) -> bool {
        self.worn
    }
}

fn set(host: &mut dyn ServerHost, living: LivingRef, id: &str, attribute: &str, amount: f64) {
    let Ok(id) = Identifier::parse(id) else {
        return;
    };
    if amount <= 0.0 {
        living.remove_attribute_modifier(host, attribute, &id);
        return;
    }
    let modifier = AttributeModifier::new(id, amount, AttributeOperation::AddValue);
    living.replace_attribute_modifier(host, attribute, modifier, ModifierLifetime::Transient);
}

fn remove(host: &mut dyn ServerHost, living: LivingRef) {
    for (id, attribute) in [
        (ARMOR_MODIFIER, "minecraft:armor"),
        (TOUGHNESS_MODIFIER, "minecraft:armor_toughness"),
    ] {
        if let Ok(id) = Identifier::parse(id) {
            living.remove_attribute_modifier(host, attribute, &id);
        }
    }
}

/// The armor going on (a heavy clank, sparks) or coming off.
fn show(cx: &mut Ctx<'_>, on: bool) {
    let Some(at) = cx.position() else { return };
    let chest = lift(at, 1.5);
    if on {
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:item.armor.equip_netherite",
            chest,
            3.0,
            0.6,
        );
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:block.anvil.place",
            chest,
            1.5,
            0.5,
        );
        if let Some(particles) = fx::particles() {
            fx::burst(
                cx.host,
                cx.level,
                particles.large_smoke,
                chest,
                [0.8, 1.2, 0.8],
                0.02,
                20,
            );
            fx::burst(
                cx.host,
                cx.level,
                particles.soul,
                chest,
                [0.8, 1.2, 0.8],
                0.04,
                15,
            );
        }
    } else {
        fx::sound(
            cx.host,
            cx.level,
            "minecraft:item.armor.equip_generic",
            chest,
            2.0,
            0.5,
        );
    }
}
