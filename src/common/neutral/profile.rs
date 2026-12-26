//! the common::neutral brain's boss profiles: every number, cue and line of one mob-boss in a single static.
//!
//! Unlike the older folders, a the `common::neutral` brain boss is described by a [`Profile`] instead of being
//! written out by hand: [`super::boss::MobBoss`] is the brain for all of them, and
//! [`super::attacks`] turns a [`Ability`] into its attack. The profile carries the identity
//! (kind, marker tag, names, advancement), the stats (health scale, armor, size), the phase
//! sections and the ability pool, and it writes the boss's whole default config file.
//!
//! A normal boss has one phase and two pools: `early` abilities above half health, the full
//! kit below it (the same rule as the signature bosses). A mini-boss has two phases: phase 1
//! (25% of the fight) only teases `tease` abilities, phase 2 (75%) uses `early` above half and
//! everything below.
use crate::common::advancements::{BossAdvancement, Encounter};
use crate::common::armor;
use crate::common::cadence;
use crate::common::cue::Cue;
use crate::common::damage::Kind;
use crate::common::health;
use crate::common::phases::PhaseSpec;

/// The movement an ability makes. [`super::attacks`] has one implementation per shape, and
/// [`super::shows`] holds the boss-specific showpieces (constructs, tethers, arena effects).
/// Every boss's kit uses a different shape per ability, so no two of its moves look alike.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(dead_code)]
pub enum Shape {
    /// A wide blow (or a short combo) in front of the boss.
    Cleave,
    /// Projectiles thrown at marked spots, each landing in turn.
    Volley,
    /// A locked lane the boss rushes down.
    Dash,
    /// Everything around the boss is dragged in, then slammed.
    Pull,
    /// A leap onto a target's spot, landing on the marked circle.
    Leap,
    /// Marks struck from above, one after another, laying an effect.
    Hex,
    /// A ring around the boss, expanding to its radius, then a shockwave.
    Nova,
    /// A self-buffing cry that calls the pack.
    Howl,
    /// A teleport above a target, then a drop onto its marked spot.
    Ambush,
    /// A heavy iron construct assembles above the mark and crashes down.
    Verdict,
    /// A ring of iron bars slams down around the mark: an annulus, safe in the centre.
    Cage,
    /// Two crossing slashes (or a short series of them) centred on the mark.
    Cross,
    /// A blink to the edge of a locked circle, then a slash across it.
    Blink,
    /// A giant floating eye locks a tether onto the mark, then bursts it.
    Gaze,
    /// A ring of eye-petals around the boss, each bursting at once with gaps between.
    Bloom,
    /// A cobweb patch that bursts, then lingers as a slowing web on the ground.
    Patch,
    /// Glowing spiderlings of light that scurry at the fighters and burst.
    Swarm,
    /// Thin web strands radiating from the boss; the wedges between them are safe.
    Spokes,
    /// A cone of venom thrown in front of the boss.
    Cone,
    /// A collapsing ring: the annulus bursts, then the centre core follows.
    Collapse,
    /// Pointed stalactites drop from the roof onto marked spots in turn.
    Drop,
    /// An anchor falls on the mark, then is dragged back down a locked lane.
    Anchor,
    /// A wide wall of tide rolls out from the boss, knocking down what it crosses.
    Wave,
    /// Geysers erupt in a line from the boss toward the target, one after another.
    Geysers,
    /// A placed vortex drags everything toward its centre, then bursts.
    Whirlpool,
    /// The boss bounds after a target across the ground, its body the danger.
    Pursuit,
}

/// One ability of a boss, as written in code; its numbers can be tuned in the config.
pub struct Ability {
    /// Its config section (`seismic_slam`) and the key the docs name it by.
    pub section: &'static str,
    pub shape: Shape,
    /// Its signature, played as it starts (`common::cue`).
    pub cue: Cue,
    /// The vanilla item its displays show (a projectile, a mark, a piece).
    pub item: &'static str,
    /// The dust colour of its telegraph and impact (0xRRGGBB as floats).
    pub color: [f32; 3],
    pub damage: f32,
    pub kind: Kind,
    /// Whether a raised shield facing the blow's source stops it. Only direct physical blows
    /// are marked: a melee cleave, a lane dash, a physical volley. Areas, pulls, hexes and
    /// every Soul attack stay dodge-only.
    pub blockable: bool,
    /// Blocks: the radius of the zone that hurts.
    pub radius: f64,
    /// Marks, projectiles, strikes or adds.
    pub count: i32,
    /// Ticks from the start to the hit (the readable tell).
    pub windup: i32,
    /// How likely it is to be chosen against the others.
    pub weight: f64,
    /// In a mini-boss's phase 1 (it only teases a few).
    pub tease: bool,
    /// Available above half health (below it, everything is).
    pub early: bool,
    /// The impact sound.
    pub sound: &'static str,
    /// For [`Shape::Howl`]: the vanilla mob the pack calls.
    pub summon: Option<&'static str>,
    /// An effect laid on those the strike actually hurts (poison, slowness, weakness).
    pub effect: Option<&'static str>,
}

/// One ability's numbers, read from the boss's config file.
#[derive(Clone, Copy)]
pub struct Tuning {
    pub damage: f32,
    pub radius: f64,
    pub count: i32,
    pub windup: i32,
    pub weight: f64,
    pub kind: Kind,
}

/// One boss of the `common::neutral` brain.
pub struct Profile {
    /// The entity kind it is (`minecraft:iron_golem`).
    pub kind: &'static str,
    /// Its config file and section names (`iron_golem`).
    pub name: &'static str,
    /// Its spoken name when a phase keeps the entity's own.
    pub own_name: &'static str,
    /// The tag a rite puts on the summoned entity: only the marked one is the boss.
    pub marker: &'static str,
    pub reach: f64,
    /// Ticks before its first attack.
    pub first_cooldown: i32,
    /// Its health in times vanilla's (the default for `boss.health_scale`).
    pub fight_scale: f64,
    pub phases: &'static [PhaseSpec],
    pub abilities: &'static [Ability],
    /// Base armor and toughness, and how hard it is to push.
    pub armor: f64,
    pub toughness: f64,
    pub knockback: f64,
    /// Armor it puts on once below half health (`common::armor`).
    pub worn_below_half: bool,
    /// Its entry in the advancement tab; its rite is the same one the `/boss` page shows.
    pub advancement: &'static BossAdvancement,
    /// The main-hand weapon it carries, and its enchantments (an empty list for none).
    pub weapon: Option<&'static str>,
    pub weapon_enchantments: &'static [(&'static str, i32)],
    /// The colour and item of its final death burst.
    pub death_color: [f32; 3],
    pub death_item: &'static str,
    /// The vanilla sound it makes when it arrives and when it falls.
    pub voice: &'static str,
    /// Default cadence speed above and below half health (the config can change them).
    pub cadence_rate_above: f64,
    pub cadence_rate_below: f64,
    /// Its kit (`common::kit`): its own moves, look, turn and death. None uses the shared
    /// shapes above.
    pub kit: Option<&'static dyn crate::common::kit::Kit>,
}

impl Profile {
    /// The number of phases it has.
    pub fn phase_count(&self) -> usize {
        self.phases.len()
    }

    /// Its altar, when the advancement carries one.
    pub fn rite(&self) -> Option<&'static crate::common::altar::Altar> {
        match self.advancement.encounter {
            Encounter::Altar(altar) => Some(altar),
            _ => None,
        }
    }

    /// Whether `index` is available in these conditions. `phase` is 0-based; mini-bosses use
    /// their phase 1 pool only in their first phase.
    pub fn picks(&self, index: usize, phase: usize, enraged: bool, mini: bool) -> bool {
        let Some(ability) = self.abilities.get(index) else {
            return false;
        };
        if mini && phase == 0 {
            return ability.tease;
        }
        // A later phase brings the whole kit out from the start, not only below half health.
        phase > 0 || enraged || ability.early
    }

    /// One ability's numbers right now.
    pub fn tuning(&self, ability: &Ability) -> Tuning {
        let values = crate::common::config::current(self.name);
        let key = |name: &str| format!("{}.{name}", ability.section);
        Tuning {
            damage: values.ranged(&key("damage"), ability.damage.into(), 0.0, 200.0) as f32,
            radius: values.ranged(&key("radius"), ability.radius, 0.5, 30.0),
            count: values.count(&key("count"), ability.count.max(0) as usize, 0, 32) as i32,
            windup: (values.ranged(
                &key("windup_seconds"),
                ability.windup as f64 / 20.0,
                0.1,
                10.0,
            ) * 20.0)
                .round() as i32,
            weight: values.ranged(&key("weight"), ability.weight, 0.0, 100.0),
            kind: ability.kind,
        }
    }

    /// The boss's whole default config file.
    pub fn config_text(&self) -> String {
        let mut text = format!(
            "# {}.\n\
             # Saved changes apply within a second.\n\
             #\n\
             # Stats (easy tuning): health {} x vanilla, armor {}, toughness {}, size {}x.\n\
             # Summon item: {}.\n\n[boss]\n",
            self.advancement.title,
            self.fight_scale,
            self.armor,
            self.toughness,
            self.phases
                .first()
                .map(|phase| phase.size)
                .unwrap_or(1.0),
            self.summon_item().unwrap_or("none")
        );
        text.push_str(&health::config(self.fight_scale));
        text.push_str(cadence::CONFIG);
        text.push_str(&format!(
            "# Its hide: armor points, toughness and knockback resistance, added to vanilla's.\n\
             base_armor = {}\n\
             base_toughness = {}\n\
             knockback_resistance = {}\n\
             # Seconds between signature attacks above half health and below it (the second is\n\
             # faster: the full kit, at full pressure).\n\
             cadence_rate_above = {}\n\
             cadence_rate_below = {}\n",
            self.armor, self.toughness, self.knockback, self.cadence_rate_above, self.cadence_rate_below
        ));
        if self.worn_below_half {
            text.push_str(armor::CONFIG);
        }
        for phase in self.phases {
            text.push('\n');
            text.push_str(&phase.config());
        }
        if let Some(kit) = self.kit {
            text.push('\n');
            text.push_str(&kit.config());
            return text;
        }
        for ability in self.abilities {
            text.push('\n');
            text.push_str(&format!(
                "[{}]\n\
                 # Damage of a hit.\n\
                 damage = {}\n\
                 # The reach or radius of the danger zone (its exact meaning per ability).\n\
                 radius = {}\n\
                 # Marks, projectiles, pieces or pulses (per ability).\n\
                 count = {}\n\
                 # The readable wind-up, in seconds.\n\
                 windup_seconds = {:.1}\n\
                 # How likely it is, against the others in its pool.\n\
                 weight = {}\n",
                ability.section,
                ability.damage,
                ability.radius,
                ability.count,
                ability.windup as f64 / 20.0,
                ability.weight
            ));
        }
        text
    }

    /// The summon item its rite asks for.
    pub fn summon_item(&self) -> Option<&'static str> {
        let altar = self.rite()?;
        altar.offering().map(|(item, _)| item).or(altar.keystone())
    }
}

/// An ability that calls helpers gets them from this kind of mob.
pub const SUMMONED_LIFETIME: i32 = 200;
