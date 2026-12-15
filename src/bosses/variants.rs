//! The registry of the summoned variants: the hostile-mob boss variants, behind one delegating entry point so
//! `bosses/mod.rs` only gains a handful of append-only lines. Each boss is a marker-tagged
//! summoned variant with its own rite; natural mobs of the same kind are left alone.
#[allow(unused_imports)]
use super::{piglin_brute, pillager, ravager, silverfish, slime, stray, vex, vindicator, witch, wither_skeleton, zoglin, zombie_villager};

use mod_api::{Host, ServerHost};

use crate::common::advancements::BossAdvancement;
use crate::common::boss::Boss;
use crate::common::rite::{self, RiteSpec};
use crate::common::variant;

/// The boss logic for a marked entity of `kind`, or None for a kind the `common::summoned` brain leaves alone.
pub fn create(host: &dyn Host, kind: &str, id: u32) -> Option<Box<dyn Boss>> {
    match kind {
        piglin_brute::KIND if piglin_brute::is_marked(host, id) => Some(piglin_brute::new(id)),
        pillager::KIND if pillager::is_marked(host, id) => Some(pillager::new(id)),
        ravager::KIND if ravager::is_marked(host, id) => Some(ravager::new(id)),
        silverfish::KIND if silverfish::is_marked(host, id) => Some(silverfish::new(id)),
        slime::KIND if slime::is_marked(host, id) => Some(slime::new(id)),
        stray::KIND if stray::is_marked(host, id) => Some(stray::new(id)),
        vex::KIND if vex::is_marked(host, id) => Some(vex::new(id)),
        vindicator::KIND if vindicator::is_marked(host, id) => Some(vindicator::new(id)),
        witch::KIND if witch::is_marked(host, id) => Some(witch::new(id)),
        wither_skeleton::KIND if wither_skeleton::is_marked(host, id) => Some(wither_skeleton::new(id)),
        zoglin::KIND if zoglin::is_marked(host, id) => Some(zoglin::new(id)),
        zombie_villager::KIND if zombie_villager::is_marked(host, id) => {
            Some(zombie_villager::new(id))
        }
        _ => None,
    }
}

/// The advancement of the boss of entity `kind`.
pub fn advancement_for_kind(kind: &str) -> Option<&'static BossAdvancement> {
    match kind {
        piglin_brute::KIND => Some(&piglin_brute::ADVANCEMENT),
        pillager::KIND => Some(&pillager::ADVANCEMENT),
        ravager::KIND => Some(&ravager::ADVANCEMENT),
        silverfish::KIND => Some(&silverfish::ADVANCEMENT),
        slime::KIND => Some(&slime::ADVANCEMENT),
        stray::KIND => Some(&stray::ADVANCEMENT),
        vex::KIND => Some(&vex::ADVANCEMENT),
        vindicator::KIND => Some(&vindicator::ADVANCEMENT),
        witch::KIND => Some(&witch::ADVANCEMENT),
        wither_skeleton::KIND => Some(&wither_skeleton::ADVANCEMENT),
        zoglin::KIND => Some(&zoglin::ADVANCEMENT),
        zombie_villager::KIND => Some(&zombie_villager::ADVANCEMENT),
        _ => None,
    }
}

/// Every the `common::summoned` brain boss's config file and default text.
pub fn configs() -> Vec<(&'static str, String)> {
    vec![
        (piglin_brute::NAME, piglin_brute::config_text()),
        (pillager::NAME, pillager::config_text()),
        (ravager::NAME, ravager::config_text()),
        (silverfish::NAME, silverfish::config_text()),
        (slime::NAME, slime::config_text()),
        (stray::NAME, stray::config_text()),
        (vex::NAME, vex::config_text()),
        (vindicator::NAME, vindicator::config_text()),
        (witch::NAME, witch::config_text()),
        (wither_skeleton::NAME, wither_skeleton::config_text()),
        (zoglin::NAME, zoglin::config_text()),
        (zombie_villager::NAME, zombie_villager::config_text()),
    ]
}

/// Every rite of the shared altar ritual: the Bonewright and the common::summoned brain's mob bosses.
pub static RITES: [RiteSpec; 13] = [
    crate::bosses::skeleton::RITE,
    piglin_brute::RITE,
    pillager::RITE,
    ravager::RITE,
    silverfish::RITE,
    slime::RITE,
    stray::RITE,
    vex::RITE,
    vindicator::RITE,
    witch::RITE,
    wither_skeleton::RITE,
    zoglin::RITE,
    zombie_villager::RITE,
];

/// A dropped offering joined a level: watch it for a rite.
pub fn on_item(host: &mut dyn ServerHost, id: u32, dimension: &str) {
    rite::on_item(host, id, dimension, &RITES);
}

/// One server tick: offerings find their altars, rituals advance, death bursts play.
pub fn tick_rites(host: &mut dyn ServerHost) {
    rite::tick(host, &RITES);
    variant::tick(host);
}

/// The server is stopping: remove every rite display and death burst.
pub fn forget_rites(host: &mut dyn ServerHost) {
    rite::forget(host);
    variant::forget(host);
}

/// Whether `block` is the keystone of one of these bosses' altars.
pub fn is_keystone(block: &str) -> bool {
    rite::is_keystone(block, &RITES)
}

/// A keystone was placed: begins the rite it completes, if any.
pub fn on_keystone(host: &mut dyn mod_api::ServerHost, keystone: &crate::common::altar::Keystone) -> bool {
    rite::on_keystone(host, keystone, &RITES)
}
