//! The Gilded Warden, keeper of a golden hall that outlived its lord: a piglin brute made a
//! mini-boss. Phase 1 is the vanilla brute with one gore charge; phase 2 is the full warband.
use mod_api::{ActiveEffect, EquipmentSlot, Host, ServerHost};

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

use crate::common::summoned::moves::{self, Charge, ChargeDefaults, Style};
use crate::common::summoned::specials::{self, Line, LineDefaults, Steps, StepsDefaults};

pub const KIND: &str = "minecraft:piglin_brute";
pub const NAME: &str = "piglin_brute";
pub const MARKER_TAG: &str = "just_another_bosses.piglin_brute";

const OWN_NAME: &str = "The Gilded Warden";
const REACH: f64 = 40.0;
/// The fight's health, in times a vanilla brute's 50 HP: 800 effective HP for one player.
const FIGHT_SCALE: f64 = 16.0;

const GOLD_BLOCK: &str = "minecraft:gold_block";
const NETHER_BRICKS: &str = "minecraft:nether_bricks";
const GOLDEN_AXE: &str = "minecraft:golden_axe";

/// Its altar, top-down: gold corners, nether-brick cross, the axe offered in the middle.
const RITE_GRID: [[Option<&'static str>; 3]; 3] = [
    [Some(GOLD_BLOCK), Some(GOLD_BLOCK), Some(GOLD_BLOCK)],
    [Some(NETHER_BRICKS), None, Some(NETHER_BRICKS)],
    [Some(NETHER_BRICKS), Some(NETHER_BRICKS), Some(NETHER_BRICKS)],
];

const PHASES: [PhaseSpec; 2] = [
    PhaseSpec {
        key: "phase_1",
        name: OWN_NAME,
        bar_color: "yellow",
        health_percent: 25.0,
        delay_seconds: None,
        death_line: "The hall has lost its last warden.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "This hall still has a warden. Its gold stays where it is.",
        text_color: "gold",
        size: 1.3,
    },
    PhaseSpec {
        key: "phase_2",
        name: OWN_NAME,
        bar_color: "red",
        health_percent: 75.0,
        delay_seconds: Some(5.0),
        death_line: "The hall's gold is unguarded at last.",
        rise_title: "",
        rise_subtitle: "",
        rise_line: "I will not yield|The gold in this hall is my charge, and I will not leave it.",
        text_color: "gold",
        size: 1.7,
    },
];

pub const ADVANCEMENT: BossAdvancement = BossAdvancement {
    key: "piglin_brute",
    title: "The Gilded Warden",
    description: "Take the golden hall from its warden",
    icon: GOLDEN_AXE,
    head: None,
    tier: Tier::MiniBoss,
    encounter: Encounter::Rite {
        grid: RITE_GRID,
        note: &[
            "Lay it flat on the ground",
            "Drop a golden axe at the center",
        ],
        offering: Some((GOLDEN_AXE, 1)),
    },
};

pub const RITE: RiteSpec = RiteSpec {
    name: NAME,
    kind: KIND,
    marker: MARKER_TAG,
    grid: RITE_GRID,
    offering: GOLDEN_AXE,
    count: 1,
    icon: GOLDEN_AXE,
    glow: 0xF2C230,
    sound: "minecraft:entity.piglin_brute.angry",
};

/// The ability defaults. Every one is a key of the boss's config file.
const CHARGE: ChargeDefaults = ChargeDefaults {
    wind_up: 1.5,
    jitter: 0.6,
    lock: 0.4,
    lunge: 0.45,
    path_half: 1.8,
    crash_radius: 3.5,
    damage: 14.0,
    crash_damage: 14.0,
    crash_edge_damage: 7.0,
    max_lunge: 20.0,
    range: 36.0,
};

const LINE: LineDefaults = LineDefaults {
    wind_up: 1.2,
    jitter: 0.5,
    lock: 0.4,
    width: 1.8,
    range: 34.0,
    damage: 14.0,
    travel: 0.3,
    scale: 2.6,
    blocks: true,
};

const TRIBUTE: StepsDefaults = StepsDefaults {
    count: 4.0,
    interval: 0.55,
    wind_up: 0.9,
    jitter: 0.3,
    warn: 0.4,
    radius: 2.8,
    damage: 12.0,
    drop_height: 16.0,
    scale: 1.3,
};

const WAR_CRY: moves::BurstDefaults = moves::BurstDefaults {
    charge: 1.2,
    radius: 10.0,
    speed: 0.7,
    band: 0.8,
    height: 1.2,
    damage: 8.0,
};

const CHARGE_CUE: Cue = &[
    cue::layer(0, "entity.hoglin.angry", 0.7, 2.0),
    cue::layer(0, "block.anvil.land", 0.6, 1.5),
    cue::layer(4, "entity.piglin_brute.angry", 0.6, 2.0),
];
const LINE_CUE: Cue = &[
    cue::layer(0, "block.anvil.place", 0.8, 1.4),
    cue::layer(0, "item.trident.throw", 0.9, 1.5),
    cue::layer(5, "entity.piglin_brute.angry", 0.7, 1.6),
];
const CRY_CUE: Cue = &[
    cue::layer(0, "event.raid.horn", 0.8, 3.0),
    cue::layer(0, "entity.ravager.roar", 0.7, 2.5),
    cue::layer(5, "entity.piglin_brute.angry", 0.7, 2.0),
];
const TRIBUTE_CUE: Cue = &[
    cue::layer(0, "entity.piglin.celebrate", 0.7, 1.3),
    cue::layer(0, "block.netherite_block.break", 0.8, 1.2),
    cue::layer(6, "block.anvil.land", 0.8, 1.4),
];
const CALL_CUE: Cue = &[
    cue::layer(0, "event.raid.horn", 0.6, 2.5),
    cue::layer(0, "entity.piglin.celebrate", 0.8, 2.0),
    cue::layer(6, "block.netherite_block.place", 0.7, 1.5),
];

static SPEC: VariantSpec = VariantSpec {
    name: NAME,
    kind: KIND,
    own_name: OWN_NAME,
    reach: REACH,
    phases: &PHASES,
    advancement: &ADVANCEMENT,
    fight_scale: FIGHT_SCALE,
    vanilla_melee: 7.0,
    vanilla_armor: 0.0,
    vanilla_toughness: 0.0,
    vanilla_knockback: 0.0,
    first_cooldown: 60,
    recovery_seconds: 2.0,
    base_armor: 16.0,
    base_toughness: 4.0,
    melee_damage: 16.0,
    knockback: 1.0,
    fire_resistance: false,
    icon: GOLDEN_AXE,
    glow: 0xF2C230,
    transition_sound: "minecraft:entity.piglin_brute.angry",
    death_sound: "minecraft:entity.piglin_brute.death",
};

/// Whether `id` is the summoned brute (the marker tag), not a natural one.
pub fn is_marked(host: &dyn Host, id: u32) -> bool {
    host.entity(id)
        .and_then(|entity| entity.tags(host))
        .is_some_and(|tags| tags.iter().any(|tag| tag == MARKER_TAG))
}

pub fn new(id: u32) -> Box<dyn Boss> {
    Box::new(Variant::new(id, &SPEC, Brute::new(id)))
}

pub fn config_text() -> String {
    let mut text = String::from(
        "# The Gilded Warden, keeper of the golden hall. Saved changes apply within a second.\n",
    );
    text.push_str(&variant::config_text(&SPEC));
    for phase in &PHASES {
        text.push('\n');
        text.push_str(&phase.config());
    }
    text.push_str(&moves::charge_config("gore_charge", &CHARGE));
    text.push_str(&specials::line_config("goldtooth", &LINE));
    text.push_str(&moves::burst_config("war_cry", &WAR_CRY));
    text.push_str(
        "# The war cry also fills it with speed and strength for this long.\n\
         buff_seconds = 8\n\
         strength = 1\n",
    );
    text.push_str(&specials::steps_config("tribute", &TRIBUTE));
    text.push_str(
        "\n[reinforcements]\n\
         # How many piglin brutes it calls to the hall.\n\
         count = 2\n",
    );
    text.push_str(
        "\n[rite]\n\
         # How many golden axes the altar's offering needs.\n\
         offering_count = 1\n",
    );
    text
}

struct Settings {
    reinforcements: usize,
    buff: i32,
    strength: i32,
}

impl Settings {
    fn load() -> Self {
        let values = config::current(NAME);
        Self {
            reinforcements: values.count("reinforcements.count", 2, 0, 8),
            buff: (values.ranged("war_cry.buff_seconds", 8.0, 0.0, 60.0) * 20.0).round() as i32,
            strength: values.ranged("war_cry.strength", 1.0, 0.0, 5.0) as i32,
        }
    }
}

/// The brute's own half: gear, moves and the warband.
pub struct Brute {
    id: u32,
    last: Option<u32>,
    adds: Vec<u32>,
    summon_in: i32,
    aura_in: i32,
}

impl Brute {
    fn new(id: u32) -> Self {
        Self {
            id,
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

    fn war_cry(&mut self, cx: &mut Ctx<'_>, style: Style) -> Option<Box<dyn Attack>> {
        let settings = Settings::load();
        if let Some(key) = cx.host.effect_key("minecraft:speed") {
            let effect = ActiveEffect::new(key, settings.buff, 1, true, false, true);
            cx.living.add_effect(cx.host, &effect);
        }
        if let Some(key) = cx.host.effect_key("minecraft:strength") {
            let effect = ActiveEffect::new(key, settings.buff, settings.strength, true, false, true);
            cx.living.add_effect(cx.host, &effect);
        }
        moves::Burst::start(cx, NAME, "war_cry", &WAR_CRY, style)
            .map(|burst| Box::new(burst) as Box<dyn Attack>)
    }

    fn call(&mut self, cx: &mut Ctx<'_>, style: Style) -> Option<Box<dyn Attack>> {
        let settings = Settings::load();
        if settings.reinforcements == 0 || self.summon_in > 0 || !self.adds.is_empty() {
            return None;
        }
        self.adds = moves::summon_adds(cx, KIND, settings.reinforcements, 4.0);
        self.summon_in = 400;
        if let Some(eyes) = cx.eyes() {
            // The ability's own call: its cue, played out at once, and the horn over it.
            let mut cue = crate::common::cue::Playing::new(style.cue);
            while cue.tick(cx.host, cx.level, eyes) {}
            fx::sound(
                cx.host,
                cx.level,
                style.impact_sound,
                eyes,
                4.0,
                0.7,
            );
            if let Some(particles) = fx::particles() {
                fx::burst(cx.host, cx.level, particles.flame, eyes, [1.5; 3], 0.05, 30);
            }
        }
        None
    }
}

impl Brain for Brute {
    fn dress(&mut self, cx: &mut Ctx<'_>) {
        let gear = [
            ("minecraft:golden_helmet", EquipmentSlot::Head, "Crown of the Hall"),
            (
                "minecraft:golden_chestplate",
                EquipmentSlot::Chest,
                "Gilded Plate",
            ),
            (
                "minecraft:golden_leggings",
                EquipmentSlot::Legs,
                "Gilded Greaves",
            ),
            (
                "minecraft:golden_boots",
                EquipmentSlot::Feet,
                "Gilded Sabatons",
            ),
            (GOLDEN_AXE, EquipmentSlot::MainHand, "Goldtooth"),
        ];
        for (id, slot, name) in gear {
            if let Some(item) = variant::gear(cx.host, id, name, true) {
                let _ = cx.living.set_equipment(cx.host, slot, Some(item));
            }
        }
    }

    fn pick(&mut self, cx: &mut Ctx<'_>, rng: &mut Rng, phase: usize) -> Option<Box<dyn Attack>> {
        let Some(particles) = fx::particles() else {
            return None;
        };
        let target = cx.pick_target(rng, REACH, self.last)?;
        self.last = Some(target.id());
        let kind = Kind::Physical;

        let charge = Style {
            cue: CHARGE_CUE,
            ground: particles.electric_spark,
            warn: particles.flame,
            air: particles.electric_spark,
            impact_sound: "minecraft:entity.hoglin.angry",
            kind,
            icon: "",
            glow: 0,
        };
        let line = Style {
            cue: LINE_CUE,
            ground: particles.electric_spark,
            warn: particles.flame,
            air: particles.flame,
            impact_sound: "minecraft:entity.piglin_brute.angry",
            kind,
            icon: GOLDEN_AXE,
            glow: 0xF2C230,
        };
        let cry = Style {
            cue: CRY_CUE,
            ground: particles.flame,
            warn: particles.electric_spark,
            air: particles.electric_spark,
            impact_sound: "minecraft:entity.ravager.roar",
            kind,
            icon: "minecraft:bell",
            glow: 0xF2C230,
        };
        let tribute = Style {
            cue: TRIBUTE_CUE,
            ground: particles.electric_spark,
            warn: particles.flame,
            air: particles.flame,
            impact_sound: "minecraft:block.anvil.land",
            kind,
            icon: GOLD_BLOCK,
            glow: 0xF2C230,
        };
        let call = Style {
            cue: CALL_CUE,
            ground: particles.flame,
            warn: particles.flame,
            air: particles.large_smoke,
            impact_sound: "minecraft:event.raid.horn",
            kind,
            icon: "",
            glow: 0,
        };

        // Phase 1: the vanilla brute, with one signature move now and then.
        if phase == 0 {
            if rng.unit() < 0.35 {
                return Charge::start(cx, rng, target.id(), NAME, "gore_charge", &CHARGE, charge)
                    .map(|move_| Box::new(move_) as Box<dyn Attack>);
            }
            return None;
        }

        // Phase 2: a smaller kit above half health, the whole warband below it.
        let low = cx.health_fraction() <= 0.5;
        if !low {
            return if rng.unit() < 0.5 {
                Charge::start(cx, rng, target.id(), NAME, "gore_charge", &CHARGE, charge)
                    .map(|move_| Box::new(move_) as Box<dyn Attack>)
            } else {
                Line::start(cx, rng, target.id(), NAME, "goldtooth", &LINE, line)
                    .map(|move_| Box::new(move_) as Box<dyn Attack>)
            };
        }
        let roll = rng.unit();
        if roll < 0.16 {
            Charge::start(cx, rng, target.id(), NAME, "gore_charge", &CHARGE, charge)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.34 {
            Line::start(cx, rng, target.id(), NAME, "goldtooth", &LINE, line)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.52 {
            Steps::start(cx, rng, target.id(), NAME, "tribute", &TRIBUTE, tribute)
                .map(|move_| Box::new(move_) as Box<dyn Attack>)
        } else if roll < 0.68 {
            self.war_cry(cx, cry)
        } else {
            self.adds.retain(|id| Self::alive(cx, *id));
            if self.adds.is_empty() {
                self.call(cx, call)
            } else {
                Line::start(cx, rng, target.id(), NAME, "goldtooth", &LINE, line)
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
                let ring = fx::ring([at[0], at[1] + 0.2, at[2]], 2.4, 12, 0.0);
                fx::points(cx.host, cx.level, particles.electric_spark, &ring);
            }
        }
    }

    fn enter(&mut self, cx: &mut Ctx<'_>, _phase: usize) {
        if let (Some(eyes), Some(particles)) = (cx.eyes(), fx::particles()) {
            fx::sound(
                cx.host,
                cx.level,
                "minecraft:entity.piglin_brute.angry",
                eyes,
                4.0,
                0.6,
            );
            fx::burst(cx.host, cx.level, particles.flame, eyes, [1.5; 3], 0.06, 40);
            fx::burst(cx.host, cx.level, particles.large_smoke, eyes, [1.5; 3], 0.05, 30);
        }
    }

    fn rate(&self, phase: usize, health: f32) -> f64 {
        if phase == 0 {
            0.6
        } else if health > 0.5 {
            1.0
        } else {
            1.35
        }
    }

    fn death(&mut self, cx: &mut Ctx<'_>) {
        if let (Some(at), Some(particles)) = (cx.position(), fx::particles()) {
            fx::burst(
                cx.host,
                cx.level,
                particles.electric_spark,
                [at[0], at[1] + 1.5, at[2]],
                [1.5; 3],
                0.1,
                60,
            );
            fx::burst(
                cx.host,
                cx.level,
                particles.flame,
                [at[0], at[1] + 1.0, at[2]],
                [1.5; 3],
                0.1,
                50,
            );
        }
    }

    fn clean(&mut self, host: &mut dyn ServerHost) {
        moves::discard(host, &mut self.adds);
        if let Some(living) = host.entity(self.id).and_then(|entity| host.living(entity)) {
            for name in ["minecraft:speed", "minecraft:strength"] {
                if let Some(key) = host.effect_key(name) {
                    living.remove_effect(host, key);
                }
            }
        }
    }
}
