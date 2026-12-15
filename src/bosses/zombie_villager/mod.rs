//! The Rotting Villager: a villager the rot never finished taking. One phase.
//! It lurches, calls rot down on its mark, leaves a lingering cloud where it walks, drops grave
//! dirt on its prey, and still keeps its talisman.
use mod_api::{EquipmentSlot, Host, ServerHost};

use crate::common::advancements::{BossAdvancement, Encounter, Tier};
use crate::common::boss::{Attack, Boss, Ctx};
use crate::common::config;
use crate::common::cue::{self, Cue};
use crate::common::damage::Kind;
use crate::common::fx;
use crate::common::phases::PhaseSpec;
use crate::common::rng::Rng;
use crate::common::variant::{self, Brain, Variant, VariantSpec};
use crate::common::rite::RiteSpec;

use crate::common::summoned::moves::{self, Charge, ChargeDefaults, Ring, RingDefaults, Style};
use crate::common::summoned::specials::{self, Steps, StepsDefaults, Zone, ZoneDefaults};

pub const KIND: &str = "minecraft:zombie_villager";
pub const NAME: &str = "zombie_villager";
pub const MARKER_TAG: &str = "just_another_bosses.zombie_villager";

const OWN_NAME: &str = "The Rotting Villager";
const REACH: f64 = 28.0;
/// 22 x a zombie villager's 20 HP = 440 effective HP.
const FIGHT_SCALE: f64 = 22.0;

const EMERALD: &str = "minecraft:emerald";
const DIRT: &str = "minecraft:dirt";
const GRAVEL: &str = "minecraft:gravel";

const RITE_GRID: [[Option<&'static str>; 3]; 3] = [
    [Some(DIRT), Some(GRAVEL), Some(DIRT)],
    [Some(GRAVEL), None, Some(GRAVEL)],
    [Some(DIRT), Some(GRAVEL), Some(DIRT)],
];

const PHASES: [PhaseSpec; 1] = [PhaseSpec {
    key: "phase_1",
    name: OWN_NAME,
    bar_color: "green",
    health_percent: 100.0,
    delay_seconds: None,
    death_line: "The rot is gone, and the villager finally rests.",
    rise_title: "",
    rise_subtitle: "",
    rise_line: "I kept my emerald, and I am still waiting for a customer.",
    text_color: "dark_green",
    size: 1.15,
}];

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "zombie_villager",
    title: "The Rotting Villager",
    description: "End what the rot kept standing",
    icon: EMERALD,
    head: None,
    tier: Tier::MobBoss,
    encounter: Encounter::Rite {
        grid: RITE_GRID,
        note: &[
            "Lay it flat on the ground",
            "Drop 8 emeralds at the center",
        ],
        offering: Some((EMERALD, 8)),
    },
};

pub const RITE: RiteSpec = RiteSpec {
    name: NAME,
    kind: KIND,
    marker: MARKER_TAG,
    grid: RITE_GRID,
    offering: EMERALD,
    count: 8,
    icon: EMERALD,
    glow: 0x50A060,
    sound: "minecraft:entity.zombie_villager.ambient",
};

const PLAGUE: ZoneDefaults = ZoneDefaults {
    wind_up: 1.2,
    jitter: 0.4,
    warn: 0.5,
    radius: 4.5,
    duration: 5.0,
    pulse: 0.9,
    damage: 4.0,
    scale: 1.4,
};

const ROT: RingDefaults = RingDefaults {
    wind_up: 1.0,
    jitter: 0.4,
    warn: 0.5,
    radius: 3.5,
    damage: 6.0,
    ground: 1.2,
    height: 1.0,
    scale: 1.0,
};

const LURCH: ChargeDefaults = ChargeDefaults {
    wind_up: 0.8,
    jitter: 0.45,
    lock: 0.3,
    lunge: 0.3,
    path_half: 1.3,
    crash_radius: 2.8,
    damage: 10.0,
    crash_damage: 9.0,
    crash_edge_damage: 5.0,
    max_lunge: 14.0,
    range: 26.0,
};

const GRAVE: StepsDefaults = StepsDefaults {
    count: 4.0,
    interval: 0.55,
    wind_up: 0.95,
    jitter: 0.35,
    warn: 0.4,
    radius: 2.4,
    damage: 8.0,
    drop_height: 12.0,
    scale: 1.0,
};

const PLAGUE_CUE: Cue = &[
    cue::layer(0, "entity.zombie_villager.ambient", 0.9, 1.8),
    cue::layer(0, "block.soul_sand.break", 0.7, 1.7),
    cue::layer(5, "entity.zombie.ambient", 0.7, 1.4),
];
const ROT_CUE: Cue = &[
    cue::layer(0, "entity.zombie_villager.ambient", 1.1, 2.0),
    cue::layer(0, "block.gravel.break", 0.7, 1.8),
    cue::layer(4, "entity.zombie.attack_wooden_door", 0.6, 1.5),
];
const LURCH_CUE: Cue = &[
    cue::layer(0, "entity.zombie_villager.ambient", 0.9, 2.0),
    cue::layer(0, "entity.zombie.step", 0.8, 1.8),
    cue::layer(4, "entity.zombie_villager.hurt", 0.6, 1.5),
];
const GRAVE_CUE: Cue = &[
    cue::layer(0, "block.dirt.break", 0.9, 1.6),
    cue::layer(0, "entity.zombie.step", 0.8, 1.4),
    cue::layer(4, "block.gravel.break", 0.8, 1.5),
];
const CALL_CUE: Cue = &[
    cue::layer(0, "entity.zombie_villager.ambient", 1.2, 2.2),
    cue::layer(0, "entity.zombie.ambient", 0.8, 2.0),
    cue::layer(4, "block.gravel.place", 0.7, 1.5),
];

static SPEC: VariantSpec = VariantSpec {
    name: NAME,
    kind: KIND,
    own_name: OWN_NAME,
    reach: REACH,
    phases: &PHASES,
    advancement: &ADVANCEMENT,
    fight_scale: FIGHT_SCALE,
    vanilla_melee: 3.0,
    vanilla_armor: 2.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    first_cooldown: 35,
    recovery_seconds: 1.3,
    base_armor: 4.0,
    base_toughness: 1.0,
    melee_damage: 8.0,
    knockback: 0.2,
    fire_resistance: false,
    icon: EMERALD,
    glow: 0x50A060,
    transition_sound: "minecraft:entity.zombie_villager.ambient",
    death_sound: "minecraft:entity.zombie_villager.death",
};

pub fn is_marked(host: &dyn Host, id: u32) -> bool {
    host.entity(id)
        .and_then(|entity| entity.tags(host))
        .is_some_and(|tags| tags.iter().any(|tag| tag == MARKER_TAG))
}

pub fn new(id: u32) -> Box<dyn Boss> {
    Box::new(Variant::new(id, &SPEC, Rot::new()))
}

pub fn config_text() -> String {
    let mut text = String::from(
        "# The Rotting Villager, a villager the rot never finished taking. Saved changes apply within\n\
         # a second.\n",
    );
    text.push_str(&variant::config_text(&SPEC));
    for phase in &PHASES {
        text.push('\n');
        text.push_str(&phase.config());
    }
    text.push_str(&specials::zone_config("plague_cloud", &PLAGUE));
    text.push_str(&moves::ring_config("rot", &ROT));
    text.push_str(&moves::charge_config("lurch", &LURCH));
    text.push_str(&specials::steps_config("grave_dirt", &GRAVE));
    text.push_str(
        "\n[call]\n\
         # How many of the taken answer it.\n\
         count = 2\n",
    );
    text.push_str(
        "\n[rite]\n\
         # How many emeralds the altar's offering needs.\n\
         offering_count = 8\n",
    );
    text
}

struct Settings {
    call: usize,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(NAME);
        Self {
            call: values.count("call.count", 2, 0, 8),
        }
    }
}

pub struct Rot {
    last: Option<u32>,
    adds: Vec<u32>,
    summon_in: i32,
    aura_in: i32,
}

impl Rot {
    fn new() -> Self {
        Self {
            last: None,
            adds: Vec::new(),
            summon_in: 0,
            aura_in: 0,
        }
    }

    fn alive(cx: &Ctx<'_>, id: u32) -> bool {
        cx.host
            .entity(id)
            .and_then(|entity| cx.host.living(entity))
            .and_then(|living| living.health(&*cx.host))
            .is_some_and(|health| health > 0.0)
    }

    fn call(&mut self, cx: &mut Ctx<'_>, style: Style) -> Option<Box<dyn Attack>> {
        let settings = Settings::load();
        if settings.call == 0 || self.summon_in > 0 || !self.adds.is_empty() {
            return None;
        }
        self.adds = moves::summon_adds(cx, KIND, settings.call, 3.0);
        self.summon_in = 300;
        if let Some(eyes) = cx.eyes() {
            let mut cue = cue::Playing::new(style.cue);
            while cue.tick(cx.host, cx.level, eyes) {}
            fx::sound(cx.host, cx.level, style.impact_sound, eyes, 3.0, 0.7);
            if let Some(particles) = fx::particles() {
                fx::burst(cx.host, cx.level, particles.large_smoke, eyes, [1.0; 3], 0.05, 30);
            }
        }
        None
    }
}

impl Brain for Rot {
    fn dress(&mut self, cx: &mut Ctx<'_>) {
        // The talisman it never let go of: a display only, no armour in it.
        if let Some(item) = variant::gear(cx.host, EMERALD, "Emerald Talisman", false) {
            let _ = cx
                .living
                .set_equipment(cx.host, EquipmentSlot::OffHand, Some(item));
        }
    }

    fn pick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, _phase: usize) -> Option<Box<dyn Attack>> {
        let Some(particles) = fx::particles() else {
            return None;
        };
        let target = cx.pick_target(rng, REACH, self.last)?;
        self.last = Some(target.id());

        let plague = Style {
            cue: PLAGUE_CUE,
            ground: particles.soul,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:entity.zombie_villager.ambient",
            kind: Kind::Soul,
            icon: "minecraft:rotten_flesh",
            glow: 0x50A060,
        };
        let rot = Style {
            cue: ROT_CUE,
            ground: particles.soul,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:block.gravel.break",
            kind: Kind::Soul,
            icon: EMERALD,
            glow: 0x50A060,
        };
        let lurch = Style {
            cue: LURCH_CUE,
            ground: particles.smoke,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:entity.zombie.attack_wooden_door",
            kind: Kind::Physical,
            icon: "",
            glow: 0,
        };
        let grave = Style {
            cue: GRAVE_CUE,
            ground: particles.smoke,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:block.dirt.break",
            kind: Kind::Physical,
            icon: DIRT,
            glow: 0x8B6B4A,
        };
        let call = Style {
            cue: CALL_CUE,
            ground: particles.smoke,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:entity.zombie_villager.ambient",
            kind: Kind::Soul,
            icon: "",
            glow: 0,
        };

        let low = cx.health_fraction() <= 0.5;
        let roll = rng.unit();
        if !low {
            if roll < 0.5 {
                Charge::start(cx, rng, target.id(), NAME, "lurch", &LURCH, lurch)
                    .map(|move_| Box::new(move_) as Box<dyn Attack>)
            } else if roll < 0.8 {
                let aim = cx.aim_at(Some(target.id()), REACH)?;
                Ring::start(cx, rng, aim, NAME, "rot", &ROT, rot)
                    .map(|move_| Box::new(move_) as Box<dyn Attack>)
            } else {
                self.adds.retain(|id| Self::alive(cx, *id));
                if self.adds.is_empty() {
                    self.call(cx, call)
                } else {
                    Charge::start(cx, rng, target.id(), NAME, "lurch", &LURCH, lurch)
                        .map(|move_| Box::new(move_) as Box<dyn Attack>)
                }
            }
        } else if roll < 0.38 {
            let aim = cx.aim_at(Some(target.id()), REACH)?;
            Ring::start(cx, rng, aim, NAME, "rot", &ROT, rot)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.58 {
            let aim = cx.aim_at(Some(target.id()), REACH)?;
            Zone::start(cx, rng, aim, NAME, "plague_cloud", &PLAGUE, plague)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.78 {
            Steps::start(cx, rng, target.id(), NAME, "grave_dirt", &GRAVE, grave)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else {
            self.adds.retain(|id| Self::alive(cx, *id));
            if self.adds.is_empty() {
                self.call(cx, call)
            } else {
                let aim = cx.aim_at(Some(target.id()), REACH)?;
                Zone::start(cx, rng, aim, NAME, "plague_cloud", &PLAGUE, plague)
                    .map(|move_| Box::new(move_) as Box<dyn Attack>)
            }
        }
    }

    fn tick(&mut self, cx: &mut Ctx<'_>, _rng: &mut Rng, _phase: usize) {
        if self.summon_in > 0 {
            self.summon_in -= 1;
        }
        self.aura_in -= 1;
        if self.aura_in <= 0 {
            self.aura_in = 6;
            if let (Some(particles), Some(at)) = (fx::particles(), cx.position()) {
                let ring = fx::ring([at[0], at[1] + 0.1, at[2]], 1.0, 8, 0.0);
                fx::points(cx.host, cx.level, particles.soul, &ring);
            }
        }
    }

    fn enter(&mut self, cx: &mut Ctx<'_>, _phase: usize) {
        if let (Some(eyes), Some(particles)) = (cx.eyes(), fx::particles()) {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.zombie_villager.ambient",
                eyes,
                3.0,
                0.7,
            );
            fx::burst(cx.host, cx.level, particles.large_smoke, eyes, [0.9; 3], 0.05, 30);
            fx::burst(cx.host, cx.level, particles.soul, eyes, [0.6; 3], 0.05, 20);
        }
    }

    fn rate(&self, _phase: usize, health: f32) -> f64 {
        if health > 0.5 { 1.1 } else { 1.5 }
    }

    fn death(&mut self, cx: &mut Ctx<'_>) {
        if let (Some(at), Some(particles)) = (cx.position(), fx::particles()) {
            fx::burst(
                cx.host,
                cx.level,
                particles.large_smoke,
                [at[0], at[1] + 0.6, at[2]],
                [0.9; 3],
                0.1,
                40,
            );
            fx::burst(cx.host, cx.level, particles.soul, at, [0.7; 3], 0.05, 25);
        }
    }

    fn clean(&mut self, host: &mut dyn ServerHost) {
        moves::discard(host, &mut self.adds);
    }
}
